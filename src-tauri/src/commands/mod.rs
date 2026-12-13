pub mod auth;
pub mod content;
pub mod game_dir;
pub mod migration;
pub mod mods;
pub mod servers;
pub mod settings;
pub mod version;

#[tauri::command]
pub fn cancel_install(version_id: String) -> Result<(), String> {
    crate::core::download::cancel_install(&version_id)
}