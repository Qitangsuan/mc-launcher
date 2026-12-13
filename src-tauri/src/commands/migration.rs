//! 游戏数据复制迁移命令（提交一：计划）。
//!
//! 这里只生成计划，不复制文件、不修改配置。复制与校验在后续提交里接。

use crate::core::migration::{self, MigrationPlan};

/// 预扫描：枚举当前游戏目录、分类、估算空间并检查目标目录。
#[tauri::command]
pub async fn plan_game_migration(target: String) -> Result<MigrationPlan, String> {
    let revision = crate::commands::game_dir::revision();
    // 数万文件的递归统计会阻塞线程，放阻塞池里跑，别卡住 IPC。
    tokio::task::spawn_blocking(move || migration::plan(&target, revision))
        .await
        .map_err(|e| format!("扫描游戏目录失败：{e}"))?
}
