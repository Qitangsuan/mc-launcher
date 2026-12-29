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

/// 给 Java 8 用的根基目录：launcher_dir 含非 ASCII 时退到 \ProgramData。
///
/// Java 8 的 JVM 在含非 ASCII 的路径下加载不了原生库（`java.library.path`
/// 走 ANSI 编码，zip.dll 报 no zip）。下载的 Java 运行时放在这个纯 ASCII 目录下。
/// 用户名本身是 ASCII 的机器不受影响，直接沿用 launcher_dir。
pub fn ascii_safe_base() -> PathBuf {
    let base = launcher_dir();
    if base.to_string_lossy().is_ascii() {
        return base;
    }
    let program_data = std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    program_data.join("mc-launcher")
}

/// 启动器下载的 Java 运行时根目录（ASCII 安全路径）。
pub fn runtime_dir() -> PathBuf {
    ascii_safe_base().join("runtime")
}

/// 给 Java 8 的游戏目录联接：game_dir 含非 ASCII 时，在 ascii_safe_base 下建
/// `game` junction 指向它并返回 junction 路径；纯 ASCII 直接原样返回。
///
/// Java 8 的 classpath 同样走 ANSI 编码，jar 在中文路径下会「找不到主类」。
pub fn ensure_ascii_game_link(game_dir: &std::path::Path) -> Result<PathBuf, String> {
    if game_dir.to_string_lossy().is_ascii() {
        return Ok(game_dir.to_path_buf());
    }
    let link = ascii_safe_base().join("game");
    let want = std::fs::canonicalize(game_dir).ok();
    if link.exists() {
        let have = std::fs::canonicalize(&link).ok();
        if want.is_some() && have == want {
            return Ok(link);
        }
        // 指向别处了：删掉重连（remove_dir 对 junction 只删链接本身）
        let _ = std::fs::remove_dir(&link);
    }
    if let Some(parent) = link.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建联接父目录失败: {e}"))?;
    }
    // mklink /J 普通用户可以执行，不需要管理员
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(game_dir)
        .status()
        .map_err(|e| format!("创建游戏目录联接失败: {e}"))?;
    if !status.success() {
        return Err("创建游戏目录联接失败（mklink /J 返回失败）".into());
    }
    Ok(link)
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
///
/// 允许标识符内部出现 ASCII 空格：HMCL 等第三方启动器会把版本目录命名成
/// `26.4-Fabric 0.20.1` 这种带空格的形式，空格本身不构成路径穿越。
/// 首尾空白和末尾的点仍然拒绝——Windows 会悄悄去掉目录名末尾的空格/点，
/// 让校验用的名字和实际落盘的名字对不上。
pub fn validate_id(id: &str) -> Result<(), String> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err("版本标识不能为空".into());
    }
    if id != trimmed {
        return Err(format!("版本标识含非法字符: {id}"));
    }
    if trimmed == "." || trimmed == ".." {
        return Err(format!("版本标识不合法: {id}"));
    }
    if trimmed.ends_with('.') {
        return Err(format!("版本标识含非法字符: {id}"));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | ' '))
    {
        return Err(format!("版本标识含非法字符: {id}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_id;

    #[test]
    fn accepts_official_and_loader_ids() {
        for id in [
            "26.4",
            "1.21.11",
            "fabric-loader-0.20.1-26.4",
            "26.2-Forge_54.0.0",
            "26.2-NeoForge_21.1.1",
            "quilt-loader-1.2.3",
        ] {
            assert!(validate_id(id).is_ok(), "{id} should be accepted");
        }
    }

    #[test]
    fn accepts_interior_spaces_from_third_party_launchers() {
        // 本机真实版本名：HMCL 生成的 `26.4-Fabric 0.20.1`
        assert!(validate_id("26.4-Fabric 0.20.1").is_ok());
        assert!(validate_id("my version 1").is_ok());
    }

    #[test]
    fn rejects_traversal_and_separators() {
        for id in [
            "..",
            ".",
            "../evil",
            "..\\..\\evil",
            "a/b",
            "a\\b",
            "a:b",
            "a*b",
            "a?b",
            "a\"b",
            "a<b",
            "a>b",
            "a|b",
            "a\0b",
            "a\nb",
            "a\tb",
            "中文版本",
        ] {
            assert!(validate_id(id).is_err(), "{id:?} should be rejected");
        }
    }

    #[test]
    fn rejects_empty_surrounding_whitespace_and_trailing_dot() {
        for id in ["", "   ", " 26.4", "26.4 ", " 26.4 ", "26.4-Fabric 0.20.1 ", "abc."] {
            assert!(validate_id(id).is_err(), "{id:?} should be rejected");
        }
    }
}
