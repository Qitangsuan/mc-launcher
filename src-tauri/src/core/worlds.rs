//! 世界（存档）管理：扫描 / 备份 / 删除。
//!
//! 世界名不解析 `level.dat`——那是 NBT 二进制，为了读一个显示名引入 NBT 解析器不值得。
//! 直接用目录名（MC 默认也是把目录名当世界名展示，玩家自己改的中文名才会不一致）。

use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldInfo {
    /// 目录名，也是操作时用的标识
    pub dir_name: String,
    /// 展示名（目前同 dir_name）
    pub display_name: String,
    pub size_bytes: u64,
    /// 最后修改时间（Unix 秒）
    pub last_played: u64,
    pub path: String,
}

/// 存档目录：`<working_dir>/saves`
fn saves_dir(version_id: &str) -> Result<PathBuf, String> {
    crate::core::paths::validate_id(version_id)?;
    let game_dir = crate::core::paths::default_game_dir();
    let cfg = crate::core::config::load();
    let work = crate::core::paths::working_dir(&game_dir, version_id, cfg.isolate_versions);
    Ok(work.join("saves"))
}

/// 递归算目录大小
fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            total += dir_size(&entry.path());
        } else {
            total += meta.len();
        }
    }
    total
}

/// 扫描存档
pub fn scan(version_id: &str) -> Result<Vec<WorldInfo>, String> {
    let dir = saves_dir(version_id)?;
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("读取存档目录失败: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        // 没有 level.dat 的不是世界（可能是 backups 之类的残留目录）
        if !path.join("level.dat").exists() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().to_string();
        let meta = entry.metadata().ok();
        let last_played = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        out.push(WorldInfo {
            dir_name: name.clone(),
            display_name: name,
            size_bytes: dir_size(&path),
            last_played,
            path: path.display().to_string(),
        });
    }

    // 最近玩的排前面
    out.sort_by(|a, b| b.last_played.cmp(&a.last_played));
    Ok(out)
}

/// 世界目录名校验
fn check_dir_name(dir_name: &str) -> Result<(), String> {
    if dir_name.is_empty() {
        return Err("世界名不能为空".into());
    }
    if dir_name.contains("..") || dir_name.contains('/') || dir_name.contains('\\') {
        return Err(format!("世界名不合法: {dir_name}"));
    }
    Ok(())
}

/// 备份世界：打包成 `<working_dir>/backups/<name>-<时间戳>.zip`
pub fn backup(version_id: &str, dir_name: &str) -> Result<String, String> {
    check_dir_name(dir_name)?;
    let saves = saves_dir(version_id)?;
    let world_dir = saves.join(dir_name);
    if !world_dir.is_dir() {
        return Err(format!("世界不存在: {dir_name}"));
    }

    let backup_dir = saves
        .parent()
        .ok_or_else(|| "取不到工作目录".to_string())?
        .join("backups");
    std::fs::create_dir_all(&backup_dir).map_err(|e| format!("创建备份目录失败: {e}"))?;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let zip_path = backup_dir.join(format!("{dir_name}-{stamp}.zip"));

    let file = std::fs::File::create(&zip_path).map_err(|e| format!("创建备份文件失败: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    // 递归写入；zip 里保留世界目录名作为顶层
    let mut stack = vec![world_dir.clone()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            let rel = path
                .strip_prefix(&world_dir)
                .map_err(|_| "路径解析失败".to_string())?;
            let zip_rel = format!("{dir_name}/{}", rel.display()).replace('\\', "/");

            if meta.is_dir() {
                zip.add_directory(&zip_rel, options)
                    .map_err(|e| format!("写入目录失败: {e}"))?;
                stack.push(path);
            } else {
                zip.start_file(&zip_rel, options)
                    .map_err(|e| format!("写入文件失败: {e}"))?;
                let mut src = std::fs::File::open(&path)
                    .map_err(|e| format!("读取 {} 失败: {e}", path.display()))?;
                std::io::copy(&mut src, &mut zip)
                    .map_err(|e| format!("压缩 {} 失败: {e}", path.display()))?;
            }
        }
    }

    zip.finish().map_err(|e| format!("收尾失败: {e}"))?;
    Ok(zip_path.display().to_string())
}

/// 删除世界
pub fn delete(version_id: &str, dir_name: &str) -> Result<(), String> {
    check_dir_name(dir_name)?;
    let world_dir = saves_dir(version_id)?.join(dir_name);
    if !world_dir.is_dir() {
        return Err(format!("世界不存在: {dir_name}"));
    }
    std::fs::remove_dir_all(&world_dir).map_err(|e| format!("删除失败: {e}"))
}

/// 打开存档目录
pub fn open_dir(version_id: &str) -> Result<String, String> {
    let dir = saves_dir(version_id)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建存档目录失败: {e}"))?;
    Ok(dir.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_in_dir_name() {
        assert!(check_dir_name("../evil").is_err());
        assert!(check_dir_name("a/b").is_err());
        assert!(check_dir_name("a\\b").is_err());
        assert!(check_dir_name("").is_err());
    }

    #[test]
    fn accepts_normal_world_name() {
        assert!(check_dir_name("新的世界").is_ok());
        assert!(check_dir_name("World 1").is_ok());
    }
}
