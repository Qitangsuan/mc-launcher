//! 启动器配置。

use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_source() -> String {
    "mirror".to_string()
}

fn default_concurrency() -> u32 {
    8
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherConfig {
    #[serde(default)]
    pub microsoft_client_id: String,

    /// 版本隔离：每个版本独立的 mods / saves / config / resourcepacks。
    /// 默认开，行为对齐 HMCL。
    #[serde(default = "default_true")]
    pub isolate_versions: bool,

    /// 最大堆内存（MB）。None = 不传 -Xmx，用 JVM 默认。
    #[serde(default)]
    pub max_memory_mb: Option<u32>,

    /// 最小堆内存（MB）。None = 不传 -Xms。
    #[serde(default)]
    pub min_memory_mb: Option<u32>,

    /// 追加的 JVM 参数（空格分隔，支持 -Dkey=value 和 -XX:... ）
    #[serde(default)]
    pub jvm_args: String,

    /// 追加的游戏参数（空格分隔）
    #[serde(default)]
    pub game_args: String,

    /// 下载源："mirror"（BMCLAPI，默认）或 "official"
    #[serde(default = "default_source")]
    pub download_source: String,

    /// 并发下载数（1-16，默认 8）
    #[serde(default = "default_concurrency")]
    pub download_concurrency: u32,

    /// 第三方验证服务器（authlib-injector），空 = 不启用。
    /// 填了之后启动会注入 `-javaagent:authlib-injector.jar=<地址>`。
    #[serde(default)]
    pub authlib_server: String,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            microsoft_client_id: String::new(),
            isolate_versions: true,
            max_memory_mb: None,
            min_memory_mb: None,
            jvm_args: String::new(),
            game_args: String::new(),
            download_source: default_source(),
            download_concurrency: default_concurrency(),
            authlib_server: String::new(),
        }
    }
}

fn path() -> std::path::PathBuf {
    crate::core::paths::launcher_dir().join("config.json")
}

pub fn load() -> LauncherConfig {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(config: &LauncherConfig) -> Result<(), String> {
    let dir = crate::core::paths::launcher_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    let text = serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {e}"))?;
    std::fs::write(path(), text).map_err(|e| format!("写入配置失败: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_isolated_and_mirror() {
        let c = LauncherConfig::default();
        assert!(c.isolate_versions, "版本隔离应默认开启");
        assert_eq!(c.download_source, "mirror");
        assert_eq!(c.download_concurrency, 8);
        assert!(c.max_memory_mb.is_none());
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        // 老配置文件里只有 microsoftClientId，新字段应自动补默认值
        let json = r#"{"microsoftClientId":"abc"}"#;
        let c: LauncherConfig = serde_json::from_str(json).unwrap();
        assert_eq!(c.microsoft_client_id, "abc");
        assert!(c.isolate_versions);
        assert_eq!(c.download_source, "mirror");
        assert_eq!(c.download_concurrency, 8);
    }
}
