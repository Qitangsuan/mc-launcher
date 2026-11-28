//! 模组管理的 Tauri 命令层：薄封装，逻辑都在 core::mods。

use crate::core::mods;

#[tauri::command]
pub async fn scan_mods(version_id: String) -> Result<Vec<mods::ModInfo>, String> {
    mods::scan_mods(&version_id)
}

/// 返回重命名后的新文件名，前端拿它更新列表。
#[tauri::command]
pub async fn set_mod_enabled(
    version_id: String,
    file_name: String,
    enabled: bool,
) -> Result<String, String> {
    mods::set_mod_enabled(&version_id, &file_name, enabled)
}

#[tauri::command]
pub async fn delete_mod(version_id: String, file_name: String) -> Result<(), String> {
    mods::delete_mod(&version_id, &file_name)
}

/// loader / game_version 传空串 = 不过滤；offset / limit 可省略（默认 0 / 20）。
#[tauri::command]
pub async fn search_modrinth(
    query: String,
    game_version: Option<String>,
    loader: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<mods::ModrinthSearchResult, String> {
    mods::search_modrinth(
        &query,
        game_version.as_deref().unwrap_or(""),
        loader.as_deref().unwrap_or(""),
        offset.unwrap_or(0),
        limit.unwrap_or(20),
    )
    .await
}

#[tauri::command]
pub async fn install_modrinth_mod(
    version_id: String,
    project_id: String,
) -> Result<mods::ModInfo, String> {
    mods::install_modrinth_mod(&version_id, &project_id).await
}
#[tauri::command]
pub async fn check_mod_updates(version_id: String) -> Result<Vec<mods::ModUpdate>, String> {
    mods::check_all_updates(&version_id).await
}

#[tauri::command]
pub async fn apply_mod_update(version_id: String, update: mods::ModUpdate) -> Result<(), String> {
    mods::apply_mod_update(&version_id, update).await
}
