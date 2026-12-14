//! authlib-injector：第三方验证服务器支持（国内皮肤站 / 私服）。
//!
//! 机制是一个 javaagent：启动时注入 `-javaagent:<jar>=<服务器地址>`，
//! 它会拦截游戏发出的认证请求，转发到第三方服务器。
//! 所以「账户」仍然可以用离线账号，验证交给服务器。

use std::path::PathBuf;

use tauri::{AppHandle, Emitter};

const LATEST_JSON: &str = "https://authlib-injector.yushi.moe/artifact/latest.json";
const LATEST_JSON_MIRROR: &str =
    "https://bmclapi2.bangbang93.com/mirrors/authlib-injector/artifact/latest.json";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InjectorInfo {
    pub version: String,
    pub download_url: String,
    pub build_number: u64,
}

fn push_log(app: &AppHandle, message: &str) {
    let _ = app.emit("launcher-log", serde_json::json!({ "message": message }));
}

/// 依次尝试镜像和官方源取 latest.json
pub async fn latest() -> Result<InjectorInfo, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;

    let mut last_err = String::from("未知错误");
    for url in [LATEST_JSON_MIRROR, LATEST_JSON] {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.json::<serde_json::Value>().await {
                Ok(value) => {
                    let version = value
                        .get("version")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    let download_url = value
                        .get("download_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    if version.is_empty() || download_url.is_empty() {
                        last_err = "latest.json 缺少 version 或 download_url".into();
                        continue;
                    }
                    return Ok(InjectorInfo {
                        version,
                        download_url,
                        build_number: value
                            .get("build_number")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0),
                    });
                }
                Err(e) => last_err = format!("解析失败: {e}"),
            },
            Ok(resp) => last_err = format!("HTTP {}", resp.status()),
            Err(e) => last_err = format!("连接失败: {e}"),
        }
    }
    Err(last_err)
}

/// jar 的缓存路径：<launcher_dir>/cache/authlib-injector.jar
/// （launcher_dir 含非 ASCII 时走 ProgramData 下的 ASCII 路径，见 paths::ascii_safe_base）
fn jar_path() -> PathBuf {
    crate::core::paths::authlib_cache_dir().join("authlib-injector.jar")
}

/// 确保 jar 存在（已存在就直接用，不重复下载）
pub async fn ensure_jar(app: &AppHandle) -> Result<PathBuf, String> {
    let path = jar_path();
    if path.exists() {
        return Ok(path);
    }

    let info = latest().await?;
    push_log(
        app,
        &format!("下载 authlib-injector {}…", info.version),
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;

    // 下载地址可能是官方源，失败时把域名换成镜像再试一次
    let mirrored = info
        .download_url
        .replace("https://authlib-injector.yushi.moe/", "https://bmclapi2.bangbang93.com/mirrors/authlib-injector/");

    let mut bytes: Option<Vec<u8>> = None;
    let mut last_err = String::from("未知错误");
    for url in [mirrored.as_str(), info.download_url.as_str()] {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(b) => {
                    bytes = Some(b.to_vec());
                    break;
                }
                Err(e) => last_err = format!("读取失败: {e}"),
            },
            Ok(resp) => last_err = format!("HTTP {}", resp.status()),
            Err(e) => last_err = format!("连接失败: {e}"),
        }
    }

    let bytes = bytes.ok_or_else(|| format!("下载 authlib-injector 失败：{last_err}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建缓存目录失败: {e}"))?;
    }
    std::fs::write(&path, &bytes).map_err(|e| format!("写入 jar 失败: {e}"))?;
    push_log(
        app,
        &format!(
            "authlib-injector {} 已就绪（{} KB）",
            info.version,
            bytes.len() / 1024
        ),
    );

    Ok(path)
}

/// 校验服务器地址：只允许 http/https
pub fn validate_server(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("服务器地址不能为空".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("服务器地址必须以 http:// 或 https:// 开头".into());
    }
    Ok(())
}


/// 皮肤站登录结果。
#[derive(Debug, Clone)]
pub struct AuthlibProfile {
    pub access_token: String,
    pub uuid: String,
    pub name: String,
}

/// 用皮肤站账号登录（Yggdrasil authenticate），拿该站签发的 access token。
///
/// 离线 token 皮肤站不认，所以要让皮肤生效必须走这一步。
pub async fn authenticate(
    server: &str,
    username: &str,
    password: &str,
) -> Result<AuthlibProfile, String> {
    validate_server(server)?;
    let base = server.trim().trim_end_matches('/');
    let url = format!("{base}/authserver/authenticate");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;
    let body = serde_json::json!({
        "agent": { "name": "Minecraft", "version": 1 },
        "username": username,
        "password": password,
        "requestUser": false
    });
    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("连接皮肤站失败：{e}"))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("读取皮肤站响应失败：{e}"))?;
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|_| format!("皮肤站返回了无法识别的内容（HTTP {status}）"))?;
    if !status.is_success() {
        if status.as_u16() == 404 {
            return Err(
                "皮肤站返回 404：地址可能不对。Yggdrasil 地址通常以 /api/yggdrasil 结尾，注意大小写"
                    .into(),
            );
        }
        let msg = value
            .get("errorMessage")
            .and_then(|v| v.as_str())
            .unwrap_or("登录被拒绝");
        return Err(format!("皮肤站登录失败：{msg}"));
    }
    let access_token = value
        .get("accessToken")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "皮肤站没有返回 accessToken".to_string())?;
    let profile = value
        .get("selectedProfile")
        .filter(|p| !p.is_null())
        .ok_or_else(|| "这个皮肤站账号还没有可用角色，先去皮肤站创建角色".to_string())?;
    let raw_id = profile.get("id").and_then(|v| v.as_str()).unwrap_or("");
    let name = profile.get("name").and_then(|v| v.as_str()).unwrap_or("");
    if raw_id.is_empty() || name.is_empty() {
        return Err("皮肤站返回的角色信息不完整".into());
    }
    Ok(AuthlibProfile {
        access_token: access_token.to_string(),
        uuid: dash_uuid(raw_id),
        name: name.to_string(),
    })
}

/// 皮肤站返回的 UUID 可能不带横线，统一成标准格式。
fn dash_uuid(raw: &str) -> String {
    let clean: String = raw.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if clean.len() != 32 {
        return raw.to_string();
    }
    format!(
        "{}-{}-{}-{}-{}",
        &clean[0..8],
        &clean[8..12],
        &clean[12..16],
        &clean[16..20],
        &clean[20..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_http_server() {
        assert!(validate_server("").is_err());
        assert!(validate_server("example.com").is_err());
        assert!(validate_server("ftp://example.com").is_err());
    }

    #[test]
    fn accepts_http_and_https() {
        assert!(validate_server("https://littleskin.cn/api/yggdrasil").is_ok());
        assert!(validate_server("http://localhost:8080/api/yggdrasil").is_ok());
    }
}