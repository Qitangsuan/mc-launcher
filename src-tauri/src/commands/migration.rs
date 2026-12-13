//! 游戏数据复制迁移命令。
//!
//! 计划（提交一）、后台复制与恢复（提交二）；校验、发布与切换在提交三接。

use tauri::AppHandle;

use crate::core::migration::{self, MigrationPlan};
use crate::core::migration_task::{self, MigrationSelection, TaskStatus};

/// 预扫描：枚举当前游戏目录、分类、估算空间并检查目标目录。
#[tauri::command]
pub async fn plan_game_migration(target: String) -> Result<MigrationPlan, String> {
    let revision = crate::commands::game_dir::revision();
    // 数万文件的递归统计会阻塞线程，放阻塞池里跑，别卡住 IPC。
    tokio::task::spawn_blocking(move || migration::plan(&target, revision))
        .await
        .map_err(|e| format!("扫描游戏目录失败：{e}"))?
}

/// 开始复制到新目录：复制在后台线程进行，命令立即返回任务状态。
#[tauri::command]
pub fn start_game_migration(
    app: AppHandle,
    target: String,
    selection: MigrationSelection,
    auto_switch: Option<bool>,
) -> Result<TaskStatus, String> {
    migration_task::start(app, &target, selection, auto_switch.unwrap_or(false))
}

/// 当前迁移任务状态；没有进行中的任务时返回上次留下的任务记录。
#[tauri::command]
pub fn get_game_migration_status() -> Option<TaskStatus> {
    migration_task::status()
}

/// 请求安全停止：保留已复制的文件，任务进入「已停止，可继续」。
#[tauri::command]
pub fn cancel_game_migration() -> Result<TaskStatus, String> {
    migration_task::cancel()
}

/// 继续未完成的复制任务（重新检查源目录身份与暂存目录）。
#[tauri::command]
pub fn resume_game_migration(app: AppHandle) -> Result<TaskStatus, String> {
    migration_task::resume(app)
}

/// 副本已就绪但切换失败：重试切换。
#[tauri::command]
pub fn apply_game_migration() -> Result<TaskStatus, String> {
    migration_task::apply()
}

/// 用户确认后清理本次任务创建的未完成副本，不改动源目录。
#[tauri::command]
pub fn discard_game_migration() -> Result<(), String> {
    migration_task::discard()
}