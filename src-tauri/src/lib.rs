mod commands;
pub mod core;

pub fn run() {
    crate::boot_log("lib::run: building tauri app");
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::version::scan_versions,
            commands::version::list_remote_versions,
            commands::version::install_version,
            commands::cancel_install,
            commands::version::install_fabric,
            commands::version::install_quilt,
            commands::version::list_forge_versions,
            commands::version::list_neoforge_versions,
            commands::version::install_forge,
            commands::version::launch_game,
            commands::version::running_game_pid,
            commands::version::stop_game,
            commands::version::delete_version,
            commands::auth::get_account,
            commands::auth::get_accounts,
            commands::auth::switch_account,
            commands::auth::remove_account,
            commands::auth::login_offline,
            commands::auth::login_authlib,
            commands::auth::logout,
            commands::auth::open_mods_dir,
            commands::auth::get_client_id,
            commands::auth::set_client_id,
            commands::auth::open_url,
            commands::auth::ms_request_code,
            commands::auth::ms_complete_login,
            commands::auth::ms_refresh,
            commands::settings::get_config,
            commands::settings::set_config,
            commands::settings::version_working_dir,
            commands::content::scan_resourcepacks,
            commands::content::delete_resourcepack,
            commands::content::import_resourcepack,
            commands::content::open_resourcepacks_dir,
            commands::content::scan_worlds,
            commands::content::backup_world,
            commands::content::delete_world,
            commands::content::open_saves_dir,
            commands::content::import_world,
            commands::content::scan_shared_worlds,
            commands::content::copy_world,
            commands::game_dir::inspect_game_dir,
            commands::game_dir::switch_game_dir,
            commands::game_dir::open_game_dir,
            commands::game_dir::game_dir_revision,
            commands::migration::plan_game_migration,
            commands::migration::start_game_migration,
            commands::migration::get_game_migration_status,
            commands::migration::cancel_game_migration,
            commands::migration::resume_game_migration,
            commands::migration::apply_game_migration,
            commands::migration::discard_game_migration,
            commands::servers::list_servers,
            commands::servers::add_server,
            commands::servers::remove_server,
            commands::mods::scan_mods,
            commands::mods::set_mod_enabled,
            commands::mods::delete_mod,
            commands::mods::search_modrinth,
            commands::mods::install_modrinth_mod,
            commands::mods::check_mod_updates,
            commands::mods::apply_mod_update,
        ])
        .build(tauri::generate_context!());

    match app {
        Ok(app) => {
            crate::boot_log("lib::run: build ok, entering run");
            app.run(|_app, event| {
                match event {
                    tauri::RunEvent::Ready => crate::boot_log("lib::run: app ready"),
                    tauri::RunEvent::Exit => crate::boot_log("lib::run: app exit event"),
                    _ => {}
                }
            });
            crate::boot_log("lib::run: run returned");
        }
        Err(e) => {
            crate::boot_log(&format!("lib::run: build FAILED: {e}"));
            std::process::exit(1);
        }
    }
}

/// 给 main.rs 用的启动日志
pub fn boot_log(msg: &str) {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = std::path::PathBuf::from(appdata).join("mc-launcher");
        let _ = std::fs::create_dir_all(&dir);
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("boot.log"))
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}