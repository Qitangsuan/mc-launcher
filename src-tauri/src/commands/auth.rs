use crate::core::account::{self, Account, AccountStore};
use crate::core::microsoft::{self, DeviceCodeInfo, APP_CLIENT_ID};

#[tauri::command]
pub fn get_account() -> Result<Option<Account>, String> {
    Ok(account::current_account())
}

#[tauri::command]
pub fn get_accounts() -> Result<AccountStore, String> {
    Ok(account::load_store())
}

#[tauri::command]
pub fn switch_account(index: usize) -> Result<Option<Account>, String> {
    account::switch(index)?;
    Ok(account::current_account())
}

#[tauri::command]
pub fn remove_account(index: usize) -> Result<Option<Account>, String> {
    account::remove(index)?;
    Ok(account::current_account())
}

#[tauri::command]
pub fn logout() -> Result<(), String> {
    let store = account::load_store();
    if store.accounts.is_empty() {
        return Ok(());
    }
    account::remove(store.current)
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("只允许打开 http/https 链接".into());
    }
    // 这个 URL 会被拼进 `cmd /C start "" <url>`，cmd 会解释 & | ^ < > % "
    // 而这些值来自外部 API 响应（微软 Device Code 的 verification_uri），
    // 不校验就是一条现成的命令注入链
    if url
        .chars()
        .any(|c| matches!(c, '&' | '|' | '^' | '<' | '>' | '%' | '"' | '\r' | '\n'))
    {
        return Err("链接里含有不安全字符".into());
    }

    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url.as_str()])
            .spawn()
            .map_err(|e| format!("打开浏览器失败: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
    Ok(())
}

/// 打开 mods 目录（不存在就建一个）
/// 传了 version_id 就按该实例解析（尊重版本隔离），与 scan_mods / launch_game 使用同一工作目录；
/// 没传时退回游戏根目录下的 mods。
#[tauri::command]
pub fn open_mods_dir(version_id: Option<String>) -> Result<String, String> {
    let mods = match version_id.as_deref().map(str::trim).filter(|id| !id.is_empty()) {
        Some(id) => crate::core::mods::mods_dir_for(id)?,
        None => crate::core::paths::game_dir().join("mods"),
    };
    std::fs::create_dir_all(&mods).map_err(|e| format!("创建 mods 目录失败: {e}"))?;

    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(&mods)
            .spawn()
            .map_err(|e| format!("打开资源管理器失败: {e}"))?;
    }

    Ok(mods.display().to_string())
}

#[tauri::command]
pub async fn ms_request_code() -> Result<DeviceCodeInfo, String> {
    microsoft::request_device_code(APP_CLIENT_ID).await
}

#[tauri::command]
pub async fn ms_complete_login(
    device_code: String,
    interval: u64,
    expires_in: u64,
) -> Result<Account, String> {
    let acc = microsoft::complete_login(APP_CLIENT_ID, &device_code, interval, expires_in).await?;
    account::upsert(acc)
}

#[tauri::command]
pub async fn ms_refresh() -> Result<Account, String> {
    let Some(existing) = account::current_account() else {
        return Err("没有已保存的账号".into());
    };
    let Some(refresh_token) = existing.refresh_token.clone() else {
        return Err("这个账号没有 refresh token，重新登录一次".into());
    };
    let acc = microsoft::refresh_microsoft_token(APP_CLIENT_ID, &refresh_token).await?;
    account::upsert(acc)
}
