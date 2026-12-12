//! 模组管理：扫描本地 mods、启用/禁用/删除、Modrinth 搜索与安装。
//!
//! 本地部分与 Tauri 无关，可单独测试。mods 目录必须走
//! `paths::working_dir`（版本隔离开着时指向 versions/<id>/），别自己拼。
//!
//! jar 元数据按加载器分三种格式：
//! - Fabric/Quilt：`fabric.mod.json` / `quilt.mod.json`
//! - Forge/NeoForge：`META-INF/mods.toml` / `META-INF/neoforge.mods.toml`
//! - 老 Forge（1.12 及以前）：`mcmod.info`
//!
//! 很多 jar 是坏的或根本不是模组，解析一律 gracefully 退化成文件名，不报错。

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::{config, download, paths};

// ---------------------------------------------------------------------------
// 本地模组
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModInfo {
    pub file_name: String,
    pub name: String,
    pub mod_id: String,
    pub version: String,
    pub enabled: bool,
    pub size_bytes: u64,
    /// 元数据来源："fabric" / "quilt" / "forge" / "neoforge" / "legacy"；
    /// None = jar 里没找到任何可识别的元数据
    pub loader: Option<String>,
    /// jar 里写的介绍（可能为空）
    pub description: String,
    /// 作者列表（可能为空）
    pub authors: Vec<String>,
    /// 声明的依赖 modId（已剔除 minecraft / fabricloader / java 等运行时依赖）
    pub depends: Vec<String>,
}

/// 模组文件名会参与路径拼接，必须先过这关。
/// 规则：非空、不含 `..` `/` `\`、以 `.jar` 或 `.jar.disabled` 结尾。
pub fn validate_mod_file_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("模组文件名不能为空".into());
    }
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return Err(format!("模组文件名不合法: {name}"));
    }
    if !name.ends_with(".jar") && !name.ends_with(".jar.disabled") {
        return Err(format!("只支持 .jar / .jar.disabled 文件: {name}"));
    }
    Ok(())
}

/// 当前实例的 mods 目录（尊重版本隔离开关）。
pub fn mods_dir_for(version_id: &str) -> Result<PathBuf, String> {
    paths::validate_id(version_id)?;
    let game_dir = paths::default_game_dir();
    let cfg = config::load();
    let work = paths::working_dir(&game_dir, version_id, cfg.isolate_versions);
    Ok(work.join("mods"))
}

/// 扫描本地模组。目录不存在 = 还没装过模组，返回空列表而不是报错。
pub fn scan_mods(version_id: &str) -> Result<Vec<ModInfo>, String> {
    let dir = mods_dir_for(version_id)?;
    scan_dir(&dir)
}

/// 扫描指定目录（单测直接调这个，不碰真实游戏目录）。
pub fn scan_dir(mods_dir: &Path) -> Result<Vec<ModInfo>, String> {
    let entries = match std::fs::read_dir(mods_dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("读取 mods 目录失败: {e}")),
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if !file_name.ends_with(".jar") && !file_name.ends_with(".jar.disabled") {
            continue;
        }
        out.push(mod_info_for(&path));
    }
    out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    Ok(out)
}

/// 单个 jar 文件 → ModInfo（元数据取不到就退化成文件名）。
fn mod_info_for(path: &Path) -> ModInfo {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let enabled = file_name.ends_with(".jar");
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let meta = parse_jar_meta(path);
    let stem = file_name
        .trim_end_matches(".disabled")
        .trim_end_matches(".jar")
        .to_string();
    ModInfo {
        name: meta
            .name
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| stem.clone()),
        mod_id: meta.mod_id.unwrap_or_default(),
        // `${version}` 这类是 Gradle 没填的占位符，不算真版本号
        version: meta
            .version
            .filter(|s| !s.is_empty() && !s.contains("${"))
            .unwrap_or_default(),
        enabled,
        size_bytes,
        loader: meta.loader.map(String::from),
        description: meta.description.unwrap_or_default(),
        authors: meta.authors,
        depends: meta.depends,
        file_name,
    }
}

/// 启用 / 禁用：改后缀。返回新的文件名（幂等：已是目标状态就原样返回）。
pub fn set_mod_enabled(version_id: &str, file_name: &str, enabled: bool) -> Result<String, String> {
    let dir = mods_dir_for(version_id)?;
    set_enabled_in(&dir, file_name, enabled)
}

/// 在指定目录里启用 / 禁用（单测直接调这个）。
pub fn set_enabled_in(mods_dir: &Path, file_name: &str, enabled: bool) -> Result<String, String> {
    validate_mod_file_name(file_name)?;
    let src = mods_dir.join(file_name);
    if !src.is_file() {
        return Err(format!("模组文件不存在: {file_name}"));
    }
    let target_name = if enabled {
        match file_name.strip_suffix(".jar.disabled") {
            Some(stem) => format!("{stem}.jar"),
            None => file_name.to_string(), // 本来就是 .jar
        }
    } else if file_name.ends_with(".jar.disabled") {
        file_name.to_string() // 本来就禁用了
    } else {
        format!("{file_name}.disabled")
    };
    if target_name == file_name {
        return Ok(target_name);
    }
    let dst = mods_dir.join(&target_name);
    if dst.exists() {
        return Err(format!("目标文件已存在，为避免覆盖已停止: {target_name}"));
    }
    std::fs::rename(&src, &dst).map_err(|e| format!("重命名模组文件失败: {e}"))?;
    Ok(target_name)
}

/// 删除模组文件。
pub fn delete_mod(version_id: &str, file_name: &str) -> Result<(), String> {
    let dir = mods_dir_for(version_id)?;
    delete_in(&dir, file_name)
}

/// 在指定目录里删除（单测直接调这个）。
pub fn delete_in(mods_dir: &Path, file_name: &str) -> Result<(), String> {
    validate_mod_file_name(file_name)?;
    let path = mods_dir.join(file_name);
    if !path.is_file() {
        return Err(format!("模组文件不存在: {file_name}"));
    }
    std::fs::remove_file(&path).map_err(|e| format!("删除模组文件失败: {e}"))
}

// ---------------------------------------------------------------------------
// jar 元数据解析
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct JarMeta {
    mod_id: Option<String>,
    name: Option<String>,
    version: Option<String>,
    loader: Option<&'static str>,
    description: Option<String>,
    authors: Vec<String>,
    depends: Vec<String>,
}

/// 依次尝试各种元数据格式，全失败就返回空（调用方退化成文件名）。
fn parse_jar_meta(path: &Path) -> JarMeta {
    let Ok(file) = std::fs::File::open(path) else {
        return JarMeta::default();
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return JarMeta::default();
    };

    // Fabric
    if let Some(text) = read_entry(&mut archive, "fabric.mod.json") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            let meta = json_meta(&v, "fabric");
            if meta.mod_id.is_some() {
                return meta;
            }
        }
    }
    // Quilt：字段嵌在 quilt_loader 里
    if let Some(text) = read_entry(&mut archive, "quilt.mod.json") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(inner) = v.get("quilt_loader") {
                let meta = json_meta(inner, "quilt");
                if meta.mod_id.is_some() {
                    return meta;
                }
            }
        }
    }
    // NeoForge / Forge（TOML）
    for (entry_name, loader) in [
        ("META-INF/neoforge.mods.toml", "neoforge"),
        ("META-INF/mods.toml", "forge"),
    ] {
        if let Some(text) = read_entry(&mut archive, entry_name) {
            let mut meta = extract_toml_mod(&text);
            if meta.mod_id.is_some() {
                // Forge 惯用 ${file.jarVersion}，真版本在 MANIFEST.MF 里
                if meta.version.as_deref() == Some("${file.jarVersion}") {
                    meta.version = read_entry(&mut archive, "META-INF/MANIFEST.MF")
                        .and_then(|mf| manifest_value(&mf, "Implementation-Version"));
                }
                meta.loader = Some(loader);
                return meta;
            }
        }
    }
    // 老 Forge（1.12 及以前）
    if let Some(text) = read_entry(&mut archive, "mcmod.info") {
        if let Some(meta) = extract_mcmod_info(&text) {
            return meta;
        }
    }
    JarMeta::default()
}

fn read_entry(archive: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut file = archive.by_name(name).ok()?;
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    Some(text)
}

fn json_meta(v: &serde_json::Value, loader: &'static str) -> JarMeta {
    let get = |key: &str| {
        v.get(key)
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    // fabric.mod.json 的 authors：["名字"] 或 [{"name":"名字"}]
    let mut authors = Vec::new();
    if let Some(arr) = v.get("authors").and_then(|a| a.as_array()) {
        for a in arr {
            if let Some(name) = a.as_str() {
                authors.push(name.to_string());
            } else if let Some(name) = a.get("name").and_then(|x| x.as_str()) {
                authors.push(name.to_string());
            }
        }
    }
    // depends：只留模组依赖，运行时依赖不展示
    const RUNTIME: &[&str] = &[
        "minecraft",
        "fabricloader",
        "fabric",
        "java",
        "quilt_loader",
        "quilt-standard-libraries",
    ];
    let mut depends = Vec::new();
    if let Some(obj) = v.get("depends").and_then(|d| d.as_object()) {
        for key in obj.keys() {
            if !RUNTIME.contains(&key.as_str()) {
                depends.push(key.clone());
            }
        }
    }
    depends.sort();
    JarMeta {
        mod_id: get("id"),
        name: get("name"),
        version: get("version"),
        loader: Some(loader),
        description: get("description"),
        authors,
        depends,
    }
}

/// 手写轻量 TOML 提取（项目没有 toml 依赖，也不为此新增）。
/// 只认第一个 `[[mods]]` 块里的 modId / displayName / version，
/// 支持单行双/单引号和三引号多行字符串，够覆盖 mods.toml 的实际写法。
fn extract_toml_mod(text: &str) -> JarMeta {
    let mut out = JarMeta::default();
    let mut in_mods = false;
    let mut seen_mods = false;
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let t = line.trim();
        if t.starts_with('[') {
            // 任何表头都结束当前块；只取第一个 [[mods]]
            in_mods = !seen_mods && t.starts_with("[[mods]]");
            if in_mods {
                seen_mods = true;
            }
            continue;
        }
        if !in_mods {
            continue;
        }
        let Some((key, raw)) = t.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if !matches!(key, "modId" | "displayName" | "version" | "description") {
            continue;
        }
        let raw = raw.trim();
        let value = if raw.starts_with("\"\"\"") || raw.starts_with("'''") {
            let quote = &raw[..3];
            let rest = &raw[3..];
            if let Some(end) = rest.find(quote) {
                rest[..end].to_string()
            } else {
                let mut buf = rest.to_string();
                for l in lines.by_ref() {
                    buf.push('\n');
                    if let Some(end) = l.find(quote) {
                        buf.push_str(&l[..end]);
                        break;
                    }
                    buf.push_str(l);
                }
                buf
            }
        } else if raw.len() >= 2
            && ((raw.starts_with('"') && raw.ends_with('"'))
                || (raw.starts_with('\'') && raw.ends_with('\'')))
        {
            raw[1..raw.len() - 1].to_string()
        } else {
            continue;
        };
        match key {
            "modId" => out.mod_id = Some(value),
            "displayName" => out.name = Some(value),
            "version" => out.version = Some(value),
            "description" => out.description = Some(value),
            _ => {}
        }
    }
    out
}

/// MANIFEST.MF 里取某个头（`Key: Value` 一行一个）。
fn manifest_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case(key) {
                let v = v.trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

/// mcmod.info：可能是数组，也可能是 `{"modList": [...]}`。取第一个模组。
fn extract_mcmod_info(text: &str) -> Option<JarMeta> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let first = if let Some(arr) = v.as_array() {
        arr.first()?
    } else {
        v.get("modList")
            .or_else(|| v.get("modlist"))
            .and_then(|x| x.as_array())
            .and_then(|arr| arr.first())?
    };
    let get = |key: &str| {
        first
            .get(key)
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let mut authors = Vec::new();
    if let Some(arr) = first.get("authorList").and_then(|x| x.as_array()) {
        for a in arr {
            if let Some(name) = a.as_str() {
                authors.push(name.to_string());
            }
        }
    } else if let Some(name) = first.get("authorList").and_then(|x| x.as_str()) {
        authors.push(name.to_string());
    }
    let meta = JarMeta {
        mod_id: get("modid"),
        name: get("name"),
        version: get("version"),
        loader: Some("legacy"),
        description: get("description"),
        authors,
        depends: Vec::new(),
    };
    if meta.mod_id.is_some() {
        Some(meta)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Modrinth
// ---------------------------------------------------------------------------

const MODRINTH_API: &str = "https://api.modrinth.com/v2";
/// Modrinth 要求的 UA 格式：<项目名>/<版本> (联系方式或主页)
const USER_AGENT: &str = "MCLauncher/0.1.0 (github.com/Qitangsuan/mc-launcher)";

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))
}

/// 把 reqwest 错误翻译成人话（裸 `error sending request` 没法看）。
fn net_err(action: &str, e: &reqwest::Error) -> String {
    if e.is_timeout() {
        format!("{action}失败: 连接 Modrinth 超时（api.modrinth.com 在国内可能不稳定，请稍后重试）")
    } else if e.is_connect() {
        format!("{action}失败: 无法连接 api.modrinth.com（{e}）")
    } else {
        format!("{action}失败: {e}")
    }
}

/// 解码错误要带上原因链：reqwest 外层只说 `error decoding response body`，
/// 真正的原因（比如 missing field）藏在 source 里。
fn decode_err(action: &str, e: &reqwest::Error) -> String {
    let mut msg = format!("{action}失败: {e}");
    let mut src = std::error::Error::source(e);
    while let Some(s) = src {
        msg.push_str(&format!("（{s}）"));
        src = s.source();
    }
    msg
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthHit {
    // camelCase 是给前端的；API 返回 snake_case，靠 alias 两边都认
    #[serde(alias = "project_id")]
    pub project_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default, alias = "icon_url")]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthSearchResult {
    pub hits: Vec<ModrinthHit>,
    pub total_hits: u64,
}

#[derive(Deserialize)]
struct SearchResponse {
    #[serde(default)]
    hits: Vec<ModrinthHit>,
    #[serde(default)]
    total_hits: u64,
}

/// 搜索模组。loader / game_version 传空串 = 不过滤。
pub async fn search_modrinth(
    query: &str,
    game_version: &str,
    loader: &str,
    offset: u32,
    limit: u32,
) -> Result<ModrinthSearchResult, String> {
    let mut facets: Vec<Vec<String>> = vec![vec!["project_type:mod".into()]];
    if !loader.is_empty() {
        facets.push(vec![format!("categories:{}", loader.to_ascii_lowercase())]);
    }
    if !game_version.is_empty() {
        facets.push(vec![format!("versions:{game_version}")]);
    }
    let facets_json =
        serde_json::to_string(&facets).map_err(|e| format!("构造搜索条件失败: {e}"))?;
    let limit = limit.clamp(1, 100);

    let client = http_client()?;
    let resp = client
        .get(format!("{MODRINTH_API}/search"))
        .query(&[
            ("query", query),
            ("facets", facets_json.as_str()),
            ("offset", &offset.to_string()),
            ("limit", &limit.to_string()),
        ])
        .send()
        .await
        .map_err(|e| net_err("搜索 Modrinth", &e))?;
    if !resp.status().is_success() {
        return Err(format!("搜索 Modrinth 失败: HTTP {}", resp.status()));
    }
    let parsed: SearchResponse = resp
        .json()
        .await
        .map_err(|e| decode_err("解析 Modrinth 搜索结果", &e))?;
    Ok(ModrinthSearchResult {
        hits: parsed.hits,
        total_hits: parsed.total_hits,
    })
}

/// 从版本 JSON 推断实例的 (loader, game_version)。
///
/// - game_version：有 inheritsFrom 就是它（Fabric/Forge/NeoForge 都继承原版），
///   没有就是版本 id 本身（原版）
/// - loader：libraries 里有 fabric-loader / quilt-loader 坐标就是 Fabric/Quilt；
///   否则按版本 id 里的 neoforge / forge 字样判断；都不是 = None（原版）
pub fn detect_instance(
    game_dir: &Path,
    version_id: &str,
) -> Result<(Option<String>, String), String> {
    let path = paths::version_json_path(game_dir, version_id);
    let text = std::fs::read_to_string(&path)
        .map_err(|_| format!("版本 {version_id} 未安装（找不到版本 JSON）"))?;
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("解析版本 JSON 失败: {e}"))?;

    let game_version = v
        .get("inheritsFrom")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(version_id)
        .to_string();

    let mut loader: Option<&str> = None;
    if let Some(libs) = v.get("libraries").and_then(|x| x.as_array()) {
        for lib in libs {
            let name = lib.get("name").and_then(|x| x.as_str()).unwrap_or("");
            if name.starts_with("org.quiltmc:quilt-loader") {
                loader = Some("quilt");
                break;
            }
            if name.starts_with("net.fabricmc:fabric-loader") {
                loader = Some("fabric");
                break;
            }
        }
    }
    if loader.is_none() {
        let id_lower = version_id.to_ascii_lowercase();
        if id_lower.contains("neoforge") {
            loader = Some("neoforge");
        } else if id_lower.contains("forge") {
            loader = Some("forge");
        }
    }
    Ok((loader.map(String::from), game_version))
}

/// 拉项目的全部版本（API 默认按发布时间倒序）。
pub async fn fetch_project_versions(project_id: &str) -> Result<Vec<serde_json::Value>, String> {
    paths::validate_id(project_id)?;
    let client = http_client()?;
    let resp = client
        .get(format!("{MODRINTH_API}/project/{project_id}/version"))
        .send()
        .await
        .map_err(|e| net_err("获取 Modrinth 版本列表", &e))?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(format!("Modrinth 上找不到项目: {project_id}"));
    }
    if !resp.status().is_success() {
        return Err(format!("获取 Modrinth 版本列表失败: HTTP {}", resp.status()));
    }
    resp.json::<Vec<serde_json::Value>>()
        .await
        .map_err(|e| decode_err("解析 Modrinth 版本列表", &e))
}

/// 下载安装：按实例的 loader + game_version 过滤版本，取 primary 文件下到 mods/。
/// 已存在且 SHA1 一致 = 跳过；已存在但内容不同 = 报错，不覆盖。
pub async fn install_modrinth_mod(version_id: &str, project_id: &str) -> Result<ModInfo, String> {
    paths::validate_id(version_id)?;
    paths::validate_id(project_id)?;
    let mods_dir = mods_dir_for(version_id)?;
    std::fs::create_dir_all(&mods_dir).map_err(|e| format!("创建 mods 目录失败: {e}"))?;

    let game_dir = paths::default_game_dir();
    let (loader, game_version) = detect_instance(&game_dir, version_id)?;

    let versions = fetch_project_versions(project_id).await?;
    let str_array_contains = |v: &serde_json::Value, key: &str, needle: &str| {
        v.get(key)
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().any(|x| x.as_str() == Some(needle)))
            .unwrap_or(false)
    };
    let chosen = versions.iter().find(|v| {
        let loader_ok = match &loader {
            Some(l) => str_array_contains(v, "loaders", l),
            None => true,
        };
        loader_ok && str_array_contains(v, "game_versions", &game_version)
    });
    let chosen = chosen.ok_or_else(|| {
        format!(
            "该项目没有兼容当前实例的版本（loader: {}，游戏版本: {game_version}）",
            loader.as_deref().unwrap_or("原版")
        )
    })?;

    let files = chosen
        .get("files")
        .and_then(|x| x.as_array())
        .filter(|arr| !arr.is_empty())
        .ok_or_else(|| "该版本没有可下载的文件".to_string())?;
    let file = files
        .iter()
        .find(|f| f.get("primary").and_then(|x| x.as_bool()) == Some(true))
        .unwrap_or(&files[0]);

    let url = file
        .get("url")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "文件缺少下载地址".to_string())?;
    let file_name = file
        .get("filename")
        .and_then(|x| x.as_str())
        .unwrap_or_default();
    validate_mod_file_name(file_name)?;
    let expected_sha1 = file
        .get("hashes")
        .and_then(|h| h.get("sha1"))
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();

    let dst = mods_dir.join(file_name);
    if dst.is_file() {
        if !expected_sha1.is_empty()
            && download::sha1_file(&dst)
                .map(|s| s.eq_ignore_ascii_case(&expected_sha1))
                .unwrap_or(false)
        {
            return Ok(mod_info_for(&dst)); // 已装过，跳过
        }
        return Err(format!("mods 目录里已有同名文件且内容不同: {file_name}"));
    }

    let client = http_client()?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| net_err("下载模组", &e))?;
    if !resp.status().is_success() {
        return Err(format!("下载模组失败: HTTP {}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("读取模组文件失败: {e}"))?;
    if !expected_sha1.is_empty() && !download::sha1_bytes(&bytes).eq_ignore_ascii_case(&expected_sha1)
    {
        return Err(format!("模组文件 SHA1 校验失败: {file_name}"));
    }
    std::fs::write(&dst, &bytes).map_err(|e| format!("写入模组文件失败: {e}"))?;
    Ok(mod_info_for(&dst))
}

// ---------------------------------------------------------------------------
// 单测
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// 单测临时目录统一放 target/test-temp/（本机 cargo test 拿不到可写的 TEMP）。
    /// 每个测试用自己的子目录，测完清理。
    fn test_dir(name: &str) -> PathBuf {
        let dir = Path::new("target/test-temp").join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// 构造一个只含指定条目的小 jar（zip）。
    fn make_jar(path: &Path, entries: &[(&str, &str)]) {
        let file = std::fs::File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, content) in entries {
            writer.start_file(*name, opts).unwrap();
            std::io::Write::write_all(&mut writer, content.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn file_name_validation_rejects_traversal_and_wrong_ext() {
        assert!(validate_mod_file_name("../x.jar").is_err());
        assert!(validate_mod_file_name("a/b.jar").is_err());
        assert!(validate_mod_file_name("a\\b.jar").is_err());
        assert!(validate_mod_file_name("..\\x.jar").is_err());
        assert!(validate_mod_file_name("x.txt").is_err());
        assert!(validate_mod_file_name("").is_err());
        assert!(validate_mod_file_name("sodium.jar").is_ok());
        assert!(validate_mod_file_name("sodium.jar.disabled").is_ok());
    }

    #[test]
    fn disabled_roundtrip_renames_both_ways() {
        let dir = test_dir("mods-roundtrip");
        std::fs::write(dir.join("a.jar"), b"fake jar").unwrap();

        let name = set_enabled_in(&dir, "a.jar", false).unwrap();
        assert_eq!(name, "a.jar.disabled");
        assert!(!dir.join("a.jar").exists());
        assert!(dir.join("a.jar.disabled").is_file());

        // 幂等：再禁用一次不报错、不改名
        assert_eq!(set_enabled_in(&dir, "a.jar.disabled", false).unwrap(), "a.jar.disabled");

        let name = set_enabled_in(&dir, "a.jar.disabled", true).unwrap();
        assert_eq!(name, "a.jar");
        assert!(dir.join("a.jar").is_file());
        assert!(!dir.join("a.jar.disabled").exists());

        // 目标已存在时拒绝覆盖
        std::fs::write(dir.join("b.jar"), b"1").unwrap();
        std::fs::write(dir.join("b.jar.disabled"), b"2").unwrap();
        assert!(set_enabled_in(&dir, "b.jar", false).is_err());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fabric_meta_parsed_from_jar() {
        let dir = test_dir("mods-fabric");
        let jar = dir.join("sodium.jar");
        make_jar(
            &jar,
            &[(
                "fabric.mod.json",
                r#"{"schemaVersion":1,"id":"sodium","name":"Sodium","version":"0.5.8","description":"渲染优化，帧率提升 40%","authors":["CaffeineMC",{"name":"jellysquid3"}],"depends":{"minecraft":">=1.20","fabricloader":">=0.14","fabric-api":"*"}}"#,
            )],
        );
        let meta = parse_jar_meta(&jar);
        assert_eq!(meta.mod_id.as_deref(), Some("sodium"));
        assert_eq!(meta.name.as_deref(), Some("Sodium"));
        assert_eq!(meta.version.as_deref(), Some("0.5.8"));
        assert_eq!(meta.loader, Some("fabric"));
        assert_eq!(meta.description.as_deref(), Some("渲染优化，帧率提升 40%"));
        assert_eq!(meta.authors, vec!["CaffeineMC".to_string(), "jellysquid3".to_string()]);
        assert_eq!(meta.depends, vec!["fabric-api".to_string()]);

        // 坏 jar / 非模组 jar：不报错，退化成文件名
        let bad = dir.join("broken.jar");
        std::fs::write(&bad, b"not a zip at all").unwrap();
        let info = mod_info_for(&bad);
        assert_eq!(info.name, "broken");
        assert_eq!(info.mod_id, "");
        assert!(info.loader.is_none());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn forge_toml_meta_with_manifest_version_fallback() {
        let dir = test_dir("mods-forge");
        let jar = dir.join("examplemod.jar");
        let toml = r#"modLoader="javafml"
loaderVersion="[47,)"
license="MIT"
[[mods]]
modId="examplemod"
version="${file.jarVersion}"
displayName="Example Mod"
[[dependencies.examplemod]]
modId="forge"
mandatory=true
"#;
        make_jar(
            &jar,
            &[
                ("META-INF/mods.toml", toml),
                (
                    "META-INF/MANIFEST.MF",
                    "Manifest-Version: 1.0\r\nImplementation-Version: 1.2.3\r\n",
                ),
            ],
        );
        let meta = parse_jar_meta(&jar);
        assert_eq!(meta.mod_id.as_deref(), Some("examplemod"));
        assert_eq!(meta.name.as_deref(), Some("Example Mod"));
        // ${file.jarVersion} 应回落到 MANIFEST.MF 的 Implementation-Version
        assert_eq!(meta.version.as_deref(), Some("1.2.3"));
        assert_eq!(meta.loader, Some("forge"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn legacy_mcmod_info_parsed_from_jar() {
        let dir = test_dir("mods-legacy");
        let jar = dir.join("oldmod.jar");
        make_jar(
            &jar,
            &[(
                "mcmod.info",
                r#"[{"modid":"oldmod","name":"Old Mod","version":"1.0","mcversion":"1.12.2"}]"#,
            )],
        );
        let meta = parse_jar_meta(&jar);
        assert_eq!(meta.mod_id.as_deref(), Some("oldmod"));
        assert_eq!(meta.name.as_deref(), Some("Old Mod"));
        assert_eq!(meta.version.as_deref(), Some("1.0"));
        assert_eq!(meta.loader, Some("legacy"));

        // modList 包裹形式也要认
        let jar2 = dir.join("wrapped.jar");
        make_jar(
            &jar2,
            &[(
                "mcmod.info",
                r#"{"modList":[{"modid":"wrapped","name":"Wrapped","version":"2.0"}]}"#,
            )],
        );
        let meta2 = parse_jar_meta(&jar2);
        assert_eq!(meta2.mod_id.as_deref(), Some("wrapped"));

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
// ── 更新检查 ──

/// 一条可用的更新
///
/// 既要 Serialize（返回给前端），也要 Deserialize（前端把整条传回来应用更新）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModUpdate {
    /// 本地文件名（用来定位是哪一条）
    pub file_name: String,
    pub name: String,
    /// 本地版本（从 jar 元数据读到的）
    pub current_version: String,
    pub latest_version: String,
    pub download_url: String,
    pub new_file_name: String,
}

/// 检查单个本地 mod 有没有新版本。
///
/// Modrinth 的接口按**文件哈希**查：`POST /version_file/{sha1}/update`，
/// body 里带 loaders / game_versions 过滤，返回可用的更新版本数组（空 = 已最新）。
pub async fn check_mod_update(
    version_id: &str,
    file_name: &str,
) -> Result<Option<ModUpdate>, String> {
    validate_mod_file_name(file_name)?;
    let mods_dir = mods_dir_for(version_id)?;
    let path = mods_dir.join(file_name);
    if !path.exists() {
        return Err(format!("文件不存在: {file_name}"));
    }

    let sha1 = crate::core::download::sha1_file(&path)
        .ok_or_else(|| format!("计算 {file_name} 的 SHA1 失败"))?;

    let game_dir = crate::core::paths::default_game_dir();
    let (loader, game_version) = detect_instance(&game_dir, version_id)?;

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;

    let mut body = serde_json::Map::new();
    if let Some(l) = &loader {
        body.insert("loaders".into(), serde_json::json!([l]));
    }
    if !game_version.is_empty() {
        body.insert("game_versions".into(), serde_json::json!([game_version]));
    }

    let resp = client
        .post(format!("{MODRINTH_API}/version_file/{sha1}/update"))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("查询更新失败: {e}"))?;

    if !resp.status().is_success() {
        // 404 = 这个文件不在 Modrinth 上（自己改过、或者不是从它下的），不当成错误
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        return Err(format!("查询更新失败：HTTP {}", resp.status()));
    }

    let list: Vec<serde_json::Value> = resp
        .json()
        .await
        .map_err(|e| format!("解析更新结果失败: {e}"))?;

    let Some(latest) = list.first() else {
        return Ok(None); // 空数组 = 已是最新
    };

    let latest_version = latest
        .get("version_number")
        .and_then(|v| v.as_str())
        .unwrap_or("?")
        .to_string();

    let (download_url, new_file_name) = latest
        .get("files")
        .and_then(|f| f.as_array())
        .and_then(|files| {
            files
                .iter()
                .find(|f| f.get("primary").and_then(|p| p.as_bool()).unwrap_or(false))
                .or_else(|| files.first())
        })
        .map(|f| {
            (
                f.get("url")
                    .and_then(|u| u.as_str())
                    .unwrap_or_default()
                    .to_string(),
                f.get("filename")
                    .and_then(|n| n.as_str())
                    .unwrap_or_default()
                    .to_string(),
            )
        })
        .unwrap_or_default();

    if download_url.is_empty() || new_file_name.is_empty() {
        return Err("Modrinth 返回的更新里没有下载地址".into());
    }

    // 本地版本号：翻一次 jar 元数据
    let current_version = scan_dir(&mods_dir)
        .ok()
        .and_then(|list| {
            list.into_iter()
                .find(|m| m.file_name == file_name)
                .map(|m| m.version)
        })
        .unwrap_or_else(|| "?".into());

    let name = scan_dir(&mods_dir)
        .ok()
        .and_then(|list| list.into_iter().find(|m| m.file_name == file_name).map(|m| m.name))
        .unwrap_or_else(|| file_name.to_string());

    Ok(Some(ModUpdate {
        file_name: file_name.to_string(),
        name,
        current_version,
        latest_version,
        download_url,
        new_file_name,
    }))
}

/// 批量检查所有本地 mod，只返回有更新的
pub async fn check_all_updates(version_id: &str) -> Result<Vec<ModUpdate>, String> {
    let mods_dir = mods_dir_for(version_id)?;
    if !mods_dir.exists() {
        return Ok(Vec::new());
    }
    let list = scan_dir(&mods_dir)?;

    let mut updates = Vec::new();
    for m in list {
        // 单个查询失败不影响其他，记日志由上层决定
        match check_mod_update(version_id, &m.file_name).await {
            Ok(Some(u)) => updates.push(u),
            Ok(None) => {}
            Err(_) => {}
        }
    }
    Ok(updates)
}

/// 下载一个更新替换掉旧文件。
///
/// 旧文件先删再写新的（文件名可能变化），失败时尽量不留下半截文件。
pub async fn apply_mod_update(version_id: &str, update: ModUpdate) -> Result<(), String> {
    validate_mod_file_name(&update.file_name)?;
    validate_mod_file_name(&update.new_file_name)?;

    let mods_dir = mods_dir_for(version_id)?;
    std::fs::create_dir_all(&mods_dir).map_err(|e| format!("创建 mods 目录失败: {e}"))?;

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;

    let resp = client
        .get(&update.download_url)
        .send()
        .await
        .map_err(|e| format!("下载更新失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("下载更新失败：HTTP {}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("读取更新内容失败: {e}"))?;

    let target = mods_dir.join(&update.new_file_name);
    std::fs::write(&target, &bytes).map_err(|e| format!("写入新版本失败: {e}"))?;

    // 新文件写好了再删旧的，避免下载失败把 mod 弄丢
    if update.new_file_name != update.file_name {
        let old = mods_dir.join(&update.file_name);
        let _ = std::fs::remove_file(old);
    }

    Ok(())
}
