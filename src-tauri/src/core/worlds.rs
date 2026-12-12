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

/// 共享存档目录：`<game_dir>/saves`（隔离模式下版本看不到它，但可以复制过去）
fn shared_saves_dir() -> PathBuf {
    crate::core::paths::default_game_dir().join("saves")
}

/// 扫描存档
pub fn scan(version_id: &str) -> Result<Vec<WorldInfo>, String> {
    scan_dir(&saves_dir(version_id)?)
}

/// 扫描共享目录的存档（隔离模式下用于「从共享目录导入」）
pub fn scan_shared() -> Result<Vec<WorldInfo>, String> {
    scan_dir(&shared_saves_dir())
}

fn scan_dir(dir: &Path) -> Result<Vec<WorldInfo>, String> {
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

/// 递归复制世界目录（不覆盖已有目标）
fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// 跨版本复制世界：source 为空串表示共享目录，target 为空串表示共享目录。
/// 同名世界自动追加后缀，不覆盖已有存档。
pub fn copy(source_version_id: &str, dir_name: &str, target_version_id: &str) -> Result<String, String> {
    check_dir_name(dir_name)?;
    if source_version_id == target_version_id {
        return Err("源和目标相同，不需要复制".into());
    }
    let src_saves = if source_version_id.is_empty() {
        shared_saves_dir()
    } else {
        saves_dir(source_version_id)?
    };
    let dst_saves = if target_version_id.is_empty() {
        shared_saves_dir()
    } else {
        saves_dir(target_version_id)?
    };
    let src = src_saves.join(dir_name);
    if !src.is_dir() {
        return Err(format!("世界不存在: {dir_name}"));
    }
    if !src.join("level.dat").exists() {
        return Err(format!("不是有效的世界: {dir_name}"));
    }
    std::fs::create_dir_all(&dst_saves).map_err(|e| format!("创建目标存档目录失败: {e}"))?;
    let mut target = dst_saves.join(dir_name);
    let mut n = 1;
    while target.exists() {
        target = dst_saves.join(format!("{dir_name}-{n}"));
        n += 1;
    }
    copy_tree(&src, &target).map_err(|e| format!("复制世界失败: {e}"))?;
    Ok(target.display().to_string())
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

    #[test]
    fn copy_tree_copies_nested_world_files() {
        let base = std::env::temp_dir().join(format!("mc-worlds-copy-{}", std::process::id()));
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("region")).unwrap();
        std::fs::write(src.join("level.dat"), b"level").unwrap();
        std::fs::write(src.join("region").join("r.0.0.mca"), b"region").unwrap();
        copy_tree(&src, &dst).unwrap();
        assert_eq!(std::fs::read(dst.join("level.dat")).unwrap(), b"level");
        assert_eq!(std::fs::read(dst.join("region").join("r.0.0.mca")).unwrap(), b"region");
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn copy_rejects_same_source_and_target() {
        assert!(copy("a", "w", "a").is_err());
    }
}

/// 从 zip 导入一个世界到 `saves/`。
///
/// zip 里可能有两种结构：直接是 level.dat（根目录）、或者包了一层世界名目录。
/// 两种都认：找 level.dat 所在的层级，把它作为世界根。
pub fn import(version_id: &str, source: &std::path::Path) -> Result<String, String> {
    if !source.is_file() {
        return Err(format!("源文件不存在: {}", source.display()));
    }
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or_else(|| "取不到文件名".to_string())?;
    check_dir_name(&stem)?;

    let saves = saves_dir(version_id)?;
    std::fs::create_dir_all(&saves).map_err(|e| format!("创建存档目录失败: {e}"))?;

    // 同名世界已存在就加后缀，不覆盖用户现有存档
    let mut target = saves.join(&stem);
    let mut n = 1;
    while target.exists() {
        target = saves.join(format!("{stem}-{n}"));
        n += 1;
    }
    std::fs::create_dir_all(&target).map_err(|e| format!("创建目标目录失败: {e}"))?;

    let file = std::fs::File::open(source).map_err(|e| format!("打开 zip 失败: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("解析 zip 失败: {e}"))?;

    // 先扫一遍：level.dat 在哪一层？决定要不要剥掉一层目录
    let mut level_at_root = false;
    let mut level_prefix: Option<String> = None;
    for i in 0..zip.len() {
        let Ok(entry) = zip.by_index(i) else {
            continue;
        };
        let name = entry.name().to_string();
        let normalized = name.replace('\\', "/");
        if normalized == "level.dat" {
            level_at_root = true;
        } else if normalized.ends_with("/level.dat") && !normalized.starts_with("__MACOSX") {
            let prefix = normalized.trim_end_matches("level.dat").to_string();
            if level_prefix.is_none() {
                level_prefix = Some(prefix);
            }
        }
    }

    if !level_at_root && level_prefix.is_none() {
        let _ = std::fs::remove_dir_all(&target);
        return Err("这个 zip 里没有 level.dat，不是 MC 存档".into());
    }

    let strip = if level_at_root {
        String::new()
    } else {
        level_prefix.unwrap()
    };

    let mut written = 0;
    for i in 0..zip.len() {
        let mut entry = match zip.by_index(i) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let raw = entry.name().to_string().replace('\\', "/");
        // 跳过 macOS 压缩附带的垃圾目录
        if raw.starts_with("__MACOSX") || raw.ends_with('/') {
            continue;
        }
        let rel = match raw.strip_prefix(strip.as_str()) {
            Some(r) => r.to_string(),
            None => continue,
        };
        if rel.is_empty() || rel.contains("..") {
            continue;
        }
        let dest = target.join(&rel);
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let Ok(mut out) = std::fs::File::create(&dest) else {
            continue;
        };
        let _ = std::io::copy(&mut entry, &mut out);
        written += 1;
    }

    if written == 0 {
        let _ = std::fs::remove_dir_all(&target);
        return Err("解压后没有写出任何文件".into());
    }

    Ok(target.display().to_string())
}
