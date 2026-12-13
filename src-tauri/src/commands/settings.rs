//! 设置相关命令：读写启动器配置。

use crate::core::config::{self, LauncherConfig};

#[tauri::command]
pub fn get_config() -> LauncherConfig {
    config::load()
}

#[tauri::command]
pub fn set_config(mut config: LauncherConfig) -> Result<(), String> {
    crate::core::migration_task::ensure_not_running()?;
    // 游戏目录是运行上下文，只能通过 switch_game_dir 修改；
    // 普通设置保存（即使前端持有旧配置对象）也不能把目录写回旧值。
    config.game_dir = config::load().game_dir;
    // 内存值做个下限保护：低于 512 MB 基本起不来，直接拒掉比让游戏 OOM 好
    if let Some(max) = config.max_memory_mb {
        if max < 512 {
            return Err("最大内存不能低于 512 MB".into());
        }
    }
    if let Some(min) = config.min_memory_mb {
        if min < 256 {
            return Err("最小内存不能低于 256 MB".into());
        }
    }
    if let (Some(min), Some(max)) = (config.min_memory_mb, config.max_memory_mb) {
        if min > max {
            return Err("最小内存不能大于最大内存".into());
        }
    }
    config::save(&config)
}

/// 当前版本的隔离工作目录（前端用来显示「这个版本的 mods 在哪」）
#[tauri::command]
pub fn version_working_dir(version_id: String) -> Result<String, String> {
    crate::core::paths::validate_id(&version_id)?;
    let game_dir = crate::core::paths::game_dir();
    let cfg = config::load();
    let dir = crate::core::paths::working_dir(&game_dir, &version_id, cfg.isolate_versions);
    Ok(dir.display().to_string())
}
