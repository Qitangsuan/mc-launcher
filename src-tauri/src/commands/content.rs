//! 资源包与世界（存档）命令。

use crate::core::resourcepacks::{self, ResourcePackInfo};
use crate::core::worlds::{self, WorldInfo};

// ── 资源包 ──

#[tauri::command]
pub fn scan_resourcepacks(version_id: String) -> Result<Vec<ResourcePackInfo>, String> {
    resourcepacks::scan(&version_id)
}

#[tauri::command]
pub fn delete_resourcepack(version_id: String, file_name: String) -> Result<(), String> {
    resourcepacks::delete(&version_id, &file_name)
}

#[tauri::command]
pub fn import_resourcepack(version_id: String, source_path: String) -> Result<String, String> {
    resourcepacks::import(&version_id, std::path::Path::new(&source_path))
}

#[tauri::command]
pub fn open_resourcepacks_dir(version_id: String) -> Result<String, String> {
    let dir = resourcepacks::open_dir(&version_id)?;
    crate::core::paths::open_in_explorer(std::path::Path::new(&dir))?;
    Ok(dir)
}

// ── 世界 ──

#[tauri::command]
pub fn scan_worlds(version_id: String) -> Result<Vec<WorldInfo>, String> {
    worlds::scan(&version_id)
}

#[tauri::command]
pub fn backup_world(version_id: String, dir_name: String) -> Result<String, String> {
    worlds::backup(&version_id, &dir_name)
}

#[tauri::command]
pub fn delete_world(version_id: String, dir_name: String) -> Result<(), String> {
    worlds::delete(&version_id, &dir_name)
}

#[tauri::command]
pub fn open_saves_dir(version_id: String) -> Result<String, String> {
    let dir = worlds::open_dir(&version_id)?;
    crate::core::paths::open_in_explorer(std::path::Path::new(&dir))?;
    Ok(dir)
}

#[tauri::command]
pub fn import_world(version_id: String, source_path: String) -> Result<String, String> {
    worlds::import(&version_id, std::path::Path::new(&source_path))
}

#[tauri::command]
pub fn scan_shared_worlds() -> Result<Vec<WorldInfo>, String> {
    worlds::scan_shared()
}

#[tauri::command]
pub fn copy_world(
    source_version_id: String,
    dir_name: String,
    target_version_id: String,
) -> Result<String, String> {
    worlds::copy(&source_version_id, &dir_name, &target_version_id)
}
