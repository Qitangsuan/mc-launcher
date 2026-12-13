use std::path::PathBuf;

/// 默认游戏目录：%APPDATA%\.minecraft
pub fn default_game_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join(".minecraft")
    } else {
        dirs::home_dir()
            .unwrap_or_default()
            .join(".minecraft")
    }
}

/// 当前生效的游戏根目录：配置里有自定义目录就用它，否则用默认目录。
/// 所有游戏数据路径（版本/安装/启动/模组/存档/资源包）都应从这里派生。
pub fn game_dir() -> PathBuf {
    let custom = crate::core::config::load().game_dir;
    let trimmed = custom.trim();
    if trimmed.is_empty() {
        default_game_dir()
    } else {
        PathBuf::from(trimmed)
    }
}

/// 启动器自己的配置目录：%APPDATA%\mc-launcher
pub fn launcher_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("mc-launcher")
    } else {
        dirs::home_dir()
            .unwrap_or_default()
            .join(".mc-launcher")
    }
}

/// 版本 JSON 所在目录
pub fn version_json_path(game_dir: &std::path::Path, id: &str) -> PathBuf {
    game_dir.join("versions").join(id).join(format!("{id}.json"))
}

/// 版本隔离目录：`.minecraft/versions/<id>/`
///
/// 隔离开启时，这个目录就是 `--gameDir` 指向的位置，
/// 里面的 `mods/` `saves/` `config/` `resourcepacks/` 各版本独立。
pub fn version_working_dir(game_dir: &std::path::Path, version_id: &str) -> PathBuf {
    game_dir.join("versions").join(version_id)
}

/// 实际传给游戏的 `--gameDir`：隔离开就指向版本目录，关就用根目录。
pub fn working_dir(
    game_dir: &std::path::Path,
    version_id: &str,
    isolate: bool,
) -> PathBuf {
    if isolate {
        version_working_dir(game_dir, version_id)
    } else {
        game_dir.to_path_buf()
    }
}

/// 隔离模式下需要预建的子目录。开着隔离但目录不存在时，
/// MC 会自己去根目录找 mods，表现就是「隔离没生效」。
pub fn ensure_isolated_dirs(working_dir: &std::path::Path) -> std::io::Result<()> {
    for sub in ["mods", "resourcepacks", "saves", "config", "logs"] {
        std::fs::create_dir_all(working_dir.join(sub))?;
    }
    Ok(())
}

/// 在资源管理器里打开一个目录。
///
/// 用 `explorer` 直接打开，不经 `cmd /C start`——那条路是 http 链接用的，
/// 目录路径里如果有空格或 `&` 会被 cmd 解释。
pub fn open_in_explorer(dir: &std::path::Path) -> Result<(), String> {
    if !dir.exists() {
        return Err(format!("目录不存在: {}", dir.display()));
    }
    std::process::Command::new("explorer")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("打开资源管理器失败: {e}"))
}

/// 会参与路径拼接的标识符（版本 id、loader 版本号）必须先过这关，
/// 否则 `..\..\..\Users\Public\x` 这类值能让安装写到游戏目录之外。
pub fn validate_id(id: &str) -> Result<(), String> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err("版本标识不能为空".into());
    }
    if trimmed == "." || trimmed == ".." {
        return Err(format!("版本标识不合法: {id}"));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
    {
        return Err(format!("版本标识含非法字符: {id}"));
    }
    Ok(())
}
