//! 游戏目录：预检、切换、打开。
//!
//! 目录切换是「运行上下文」变更：先预检候选目录，再在无安装/无游戏运行时
//! 原子保存配置，最后递增目录代次；前端用代次识别旧上下文。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use crate::core::config;
use crate::core::paths;

/// 目录代次：每次成功切换 +1。
static DIRECTORY_REVISION: AtomicU64 = AtomicU64::new(0);

pub(crate) fn revision() -> u64 {
    DIRECTORY_REVISION.load(Ordering::Relaxed)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDirInfo {
    pub resolved_path: String,
    pub is_default: bool,
    pub exists: bool,
    pub readable: bool,
    pub writable: bool,
    pub version_count: usize,
    pub warnings: Vec<String>,
    pub can_switch: bool,
    pub directory_revision: u64,
}

fn resolve_target(path: Option<String>) -> Result<(PathBuf, bool), String> {
    match path {
        Some(p) => {
            let trimmed = p.trim();
            if trimmed.is_empty() {
                return Ok((paths::default_game_dir(), true));
            }
            let pb = PathBuf::from(trimmed);
            if !pb.is_absolute() {
                return Err("请选择绝对路径".into());
            }
            Ok((pb, false))
        }
        None => Ok((paths::default_game_dir(), true)),
    }
}

fn normalized(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn probe_writable(dir: &Path) -> bool {
    let probe_dir = if dir.exists() {
        Some(dir.to_path_buf())
    } else {
        dir.parent().filter(|p| p.exists()).map(|p| p.to_path_buf())
    };
    let Some(target) = probe_dir else {
        return false;
    };
    let probe = target.join(format!(".mc-launcher-write-probe-{}", std::process::id()));
    match std::fs::write(&probe, b"probe") {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn inspect_dir(dir: &Path, is_default: bool, rev: u64) -> Result<GameDirInfo, String> {
    let exists = dir.exists();
    let readable = exists && std::fs::read_dir(dir).map(|_| ()).is_ok();
    let writable = probe_writable(dir);
    let mut warnings = Vec::new();
    let mut version_count = 0;
    if readable {
        version_count = crate::core::manifest::scan_installed(dir).len();
        let versions_dir = dir.join("versions");
        if let Ok(entries) = std::fs::read_dir(&versions_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let id = entry.file_name().to_string_lossy().to_string();
                if !path.join(format!("{id}.json")).exists() {
                    warnings.push(format!("版本目录缺少 JSON：{id}"));
                }
            }
        }
        if warnings.len() > 5 {
            let extra = warnings.len() - 5;
            warnings.truncate(5);
            warnings.push(format!("另有 {extra} 个版本目录无法识别"));
        }
    }
    let can_switch = readable && writable;
    Ok(GameDirInfo {
        resolved_path: dir.display().to_string(),
        is_default,
        exists,
        readable,
        writable,
        version_count,
        warnings,
        can_switch,
        directory_revision: rev,
    })
}

/// 预检候选目录，不修改配置。
#[tauri::command]
pub fn inspect_game_dir(path: Option<String>) -> Result<GameDirInfo, String> {
    let (dir, is_default) = resolve_target(path)?;
    inspect_dir(&dir, is_default, revision())
}

/// 正式切换目录：忙碌检查 → 重新预检 → 原子保存 → 递增代次。
#[tauri::command]
pub async fn switch_game_dir(path: Option<String>) -> Result<GameDirInfo, String> {
    crate::core::migration_task::ensure_not_running()?;
    if crate::core::download::has_active_install() {
        return Err("有下载或安装任务正在进行，先等待完成或取消再切换目录".into());
    }
    if crate::commands::version::game_running() {
        return Err("游戏正在运行，先停止游戏再切换目录".into());
    }
    switch_inner(path)
}

/// 切换事务本体：预检 + 原子保存 + 代次递增。
///
/// 迁移任务发布完副本后直接调这里，不能走命令层——那样会撞上自己的迁移独占检查。
pub(crate) fn switch_inner(path: Option<String>) -> Result<GameDirInfo, String> {
    let (dir, is_default) = resolve_target(path)?;
    let current_dir = paths::game_dir();
    if normalized(&current_dir) == normalized(&dir) {
        return inspect_dir(&dir, is_default, revision());
    }
    let info = inspect_dir(&dir, is_default, revision())?;
    if !info.readable {
        return Err(format!("目录不可读或不存在：{}", dir.display()));
    }
    if !info.writable {
        return Err(format!("目录不可写：{}", dir.display()));
    }
    let mut cfg = config::load();
    cfg.game_dir = if is_default {
        String::new()
    } else {
        dir.display().to_string()
    };
    config::save(&cfg)?;
    let rev = DIRECTORY_REVISION.fetch_add(1, Ordering::Relaxed) + 1;
    // 保存后 paths::game_dir() 已指向新目录，重新按实际生效路径扫描
    let mut effective = inspect_dir(&paths::game_dir(), is_default, rev)?;
    effective.directory_revision = rev;
    Ok(effective)
}

/// 打开当前实际生效的游戏根目录。
#[tauri::command]
pub fn open_game_dir() -> Result<String, String> {
    let dir = paths::game_dir();
    crate::core::paths::open_in_explorer(&dir)?;
    Ok(dir.display().to_string())
}

/// 当前目录代次（前端启动时校验）。
#[tauri::command]
pub fn game_dir_revision() -> u64 {
    revision()
}
