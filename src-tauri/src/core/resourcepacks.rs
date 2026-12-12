//! 资源包管理（纯本地：扫描 / 删除 / 导入）。
//!
//! **不做启用禁用**：MC 的启用列表存在 `options.txt` 的 `resourcePacks` 里，
//! 游戏运行时会把整个文件重写一遍，启动器改完立刻被覆盖。要正确做必须等游戏退出后改，
//! 收益不如风险，所以只提供「看、删、拖进来」三件事。

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcePackInfo {
    pub file_name: String,
    pub display_name: String,
    pub size_bytes: u64,
    pub path: String,
}

/// 资源包目录：`<working_dir>/resourcepacks`
fn dir(version_id: &str) -> Result<PathBuf, String> {
    crate::core::paths::validate_id(version_id)?;
    let game_dir = crate::core::paths::default_game_dir();
    let cfg = crate::core::config::load();
    let work = crate::core::paths::working_dir(&game_dir, version_id, cfg.isolate_versions);
    Ok(work.join("resourcepacks"))
}

/// 读 `pack.mcmeta` 里的显示名，读不到就退回文件名
fn read_mcmeta_name(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let mut zip = zip::ZipArchive::new(file).ok()?;
    let mut entry = zip.by_name("pack.mcmeta").ok()?;
    let mut text = String::new();
    entry.read_to_string(&mut text).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    // 结构：{"pack":{"pack_format":15,"description":"名称"}}
    let desc = value.get("pack")?.get("description")?;
    match desc {
        serde_json::Value::String(s) => Some(s.clone()),
        // 1.20.2+ 允许 description 是文本组件对象
        _ => desc
            .get("text")
            .and_then(|t| t.as_str())
            .map(|s| s.to_string()),
    }
}

/// 扫描资源包目录
pub fn scan(version_id: &str) -> Result<Vec<ResourcePackInfo>, String> {
    let dir = dir(version_id)?;
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("读取资源包目录失败: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        // 只要 .zip 文件；目录形式的资源包（很少见）跳过
        if !name.to_ascii_lowercase().ends_with(".zip") {
            continue;
        }
        if !path.is_file() {
            continue;
        }

        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let display = read_mcmeta_name(&path).unwrap_or_else(|| {
            name.trim_end_matches(".zip")
                .trim_end_matches(".ZIP")
                .to_string()
        });

        out.push(ResourcePackInfo {
            file_name: name,
            display_name: display,
            size_bytes: size,
            path: path.display().to_string(),
        });
    }

    out.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
    Ok(out)
}

/// 文件名安全校验：不能带路径分隔符或上跳
fn check_file_name(file_name: &str) -> Result<(), String> {
    if file_name.is_empty() {
        return Err("文件名不能为空".into());
    }
    if file_name.contains("..") || file_name.contains('/') || file_name.contains('\\') {
        return Err(format!("文件名不合法: {file_name}"));
    }
    if !file_name.to_ascii_lowercase().ends_with(".zip") {
        return Err("资源包必须是 .zip 文件".into());
    }
    Ok(())
}

/// 删除一个资源包
pub fn delete(version_id: &str, file_name: &str) -> Result<(), String> {
    check_file_name(file_name)?;
    let path = dir(version_id)?.join(file_name);
    if !path.exists() {
        return Err(format!("文件不存在: {file_name}"));
    }
    std::fs::remove_file(&path).map_err(|e| format!("删除失败: {e}"))
}

/// 把外部 zip 复制进资源包目录（同名覆盖）
/// 校验 ZIP 是资源包：能打开，且任意层级存在 pack.mcmeta
fn validate_zip(source: &Path) -> Result<(), String> {
    let file = std::fs::File::open(source).map_err(|e| format!("打开 ZIP 失败: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("不是有效的 ZIP: {e}"))?;
    for i in 0..zip.len() {
        if let Ok(entry) = zip.by_index(i) {
            let name = entry.name().replace('\\', "/");
            if name == "pack.mcmeta" || name.ends_with("/pack.mcmeta") {
                return Ok(());
            }
        }
    }
    Err("不是资源包：ZIP 里没有 pack.mcmeta".into())
}

pub fn import(version_id: &str, source: &Path) -> Result<String, String> {
    let file_name = source
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| "取不到源文件名".to_string())?;
    check_file_name(&file_name)?;
    if !source.is_file() {
        return Err(format!("源文件不存在: {}", source.display()));
    }
    validate_zip(source)?;

    let dir = dir(version_id)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建资源包目录失败: {e}"))?;
    let target = dir.join(&file_name);
    if target.exists() {
        return Err(format!("资源包已存在：{file_name}，先删除或改名再导入"));
    }
    // 先写同目录临时文件，成功了再改名发布，避免半截文件占用正式名
    let temp = dir.join(format!(".{file_name}.{}.tmp", std::process::id()));
    if let Err(e) = std::fs::copy(source, &temp) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("复制失败: {e}"));
    }
    if let Err(e) = std::fs::rename(&temp, &target) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("发布资源包失败: {e}"));
    }
    Ok(target.display().to_string())
}

/// 打开资源包目录，返回路径
pub fn open_dir(version_id: &str) -> Result<String, String> {
    let dir = dir(version_id)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建资源包目录失败: {e}"))?;
    Ok(dir.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_in_file_name() {
        assert!(check_file_name("../evil.zip").is_err());
        assert!(check_file_name("sub/evil.zip").is_err());
        assert!(check_file_name("sub\\evil.zip").is_err());
        assert!(check_file_name("").is_err());
    }

    #[test]
    fn rejects_non_zip() {
        assert!(check_file_name("pack.jar").is_err());
        assert!(check_file_name("pack.txt").is_err());
    }

    #[test]
    fn accepts_normal_zip() {
        assert!(check_file_name("清爽材质.zip").is_ok());
        assert!(check_file_name("Pack.ZIP").is_ok());
    }

    #[test]
    fn rejects_zip_without_pack_mcmeta() {
        let base = std::env::temp_dir().join(format!("mc-rp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let zip_path = base.join("bad.zip");
        let file = std::fs::File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("readme.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, b"hi").unwrap();
        zip.finish().unwrap();
        assert!(validate_zip(&zip_path).is_err());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn accepts_zip_with_nested_pack_mcmeta() {
        let base = std::env::temp_dir().join(format!("mc-rp-ok-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let zip_path = base.join("ok.zip");
        let file = std::fs::File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("MyPack/pack.mcmeta", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, br#"{"pack":{"pack_format":34,"description":"t"}}"#).unwrap();
        zip.finish().unwrap();
        assert!(validate_zip(&zip_path).is_ok());
        let _ = std::fs::remove_dir_all(&base);
    }
}
