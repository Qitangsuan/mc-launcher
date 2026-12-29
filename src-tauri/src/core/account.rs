//! 账号管理（公开版：只支持 Microsoft 正版账号）。
//!
//! 合规口径：公开版不提供离线/皮肤站登录，也不会用未验证所有权的账号启动游戏。
//! 历史 `account.json` 里可能残留旧的 offline/authlib 条目：读取时只过滤暴露给
//! 前端的 Microsoft 正版账号、不原地改写旧文件；首次保存时把旧文件副本留作备份。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const LOGIN_REQUIRED: &str =
    "需要先登录拥有 Minecraft: Java 版的 Microsoft 账号才能启动游戏（公开版不支持离线或第三方账号）";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub user_type: String,
    /// 只会使用 "microsoft"；保留旧值是为了读取旧文件时识别并过滤掉。
    pub kind: String,
    /// 微软账号才有，用来刷新 access token
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// 历史字段（旧皮肤站地址）；公开版不再使用，仅为兼容反序列化旧 account.json 保留。
    #[serde(default)]
    pub auth_server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccountStore {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub current: usize,
}

fn account_path() -> PathBuf {
    crate::core::paths::launcher_dir().join("account.json")
}

/// 是否是通过微软 OAuth 登录、拿到过 Minecraft Java 档案的正版账号。
/// `microsoft::complete_login` 只有在这两步都成功之后才会构造 kind=microsoft / user_type=msa。
fn is_verified_microsoft(account: &Account) -> bool {
    account.kind == "microsoft"
        && account.user_type == "msa"
        && !account.username.trim().is_empty()
        && !account.uuid.trim().is_empty()
        && !account.access_token.trim().is_empty()
}

/// 把原始存储过滤成公开版可见的 Microsoft 账号列表，并重映射当前账号下标。
fn public_store(raw: &AccountStore) -> AccountStore {
    let mut accounts = Vec::new();
    let mut current = 0;
    let mut found_current = false;
    for (index, account) in raw.accounts.iter().enumerate() {
        if !is_verified_microsoft(account) {
            continue;
        }
        if index == raw.current {
            current = accounts.len();
            found_current = true;
        }
        accounts.push(account.clone());
    }
    if accounts.is_empty() {
        return AccountStore::default();
    }
    if !found_current {
        current = 0;
    }
    AccountStore { accounts, current }
}

fn parse_store(text: &str) -> Option<AccountStore> {
    if let Ok(store) = serde_json::from_str::<AccountStore>(text) {
        if !store.accounts.is_empty() {
            return Some(store);
        }
    }
    // 兼容旧版本的单账号格式
    serde_json::from_str::<Account>(text).ok().map(|single| AccountStore {
        accounts: vec![single],
        current: 0,
    })
}

pub fn load_store() -> AccountStore {
    let Ok(text) = std::fs::read_to_string(account_path()) else {
        return AccountStore::default();
    };
    parse_store(&text)
        .map(|raw| public_store(&raw))
        .unwrap_or_default()
}

pub fn save_store(store: &AccountStore) -> Result<(), String> {
    let dir = crate::core::paths::launcher_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    let target = account_path();

    // 公开版第一次写回时，旧文件里的离线/皮肤站账号先留一份原样副本，避免静默丢失用户历史记录。
    if let Ok(old_text) = std::fs::read_to_string(&target) {
        let has_legacy = parse_store(&old_text)
            .map(|raw| raw.accounts.iter().any(|a| !is_verified_microsoft(a)))
            .unwrap_or(false);
        if has_legacy {
            let backup = dir.join("account.json.pre-public.bak");
            if !backup.exists() {
                let _ = std::fs::copy(&target, &backup);
            }
        }
    }

    let clean = public_store(store);
    let text = serde_json::to_string_pretty(&clean).map_err(|e| format!("序列化账号失败: {e}"))?;
    std::fs::write(target, text).map_err(|e| format!("写入账号失败: {e}"))
}

pub fn current_account() -> Option<Account> {
    let store = load_store();
    store.accounts.get(store.current).cloned()
}

/// 启动前在核心层强制校验的账号门槛（前端隐藏入口不能替代这一层）。
fn verified_launch_account(store: &AccountStore) -> Result<Account, String> {
    let account = store
        .accounts
        .get(store.current)
        .cloned()
        .ok_or_else(|| LOGIN_REQUIRED.to_string())?;
    if !is_verified_microsoft(&account) {
        return Err(LOGIN_REQUIRED.to_string());
    }
    Ok(account)
}

/// 取当前可用于启动的账号；未登录、离线或第三方账号一律拒绝。
pub fn launch_account() -> Result<Account, String> {
    let store = load_store();
    verified_launch_account(&store)
}

/// 添加或更新 Microsoft 账号（同 UUID 视为同一账号），并切到它。
pub fn upsert(account: Account) -> Result<Account, String> {
    if !is_verified_microsoft(&account) {
        return Err("只允许保存已验证的 Microsoft 正版账号".into());
    }
    let mut store = load_store();
    match store.accounts.iter().position(|a| a.uuid == account.uuid) {
        Some(index) => {
            store.accounts[index] = account.clone();
            store.current = index;
        }
        None => {
            store.accounts.push(account.clone());
            store.current = store.accounts.len() - 1;
        }
    }
    save_store(&store)?;
    Ok(account)
}

pub fn switch(index: usize) -> Result<(), String> {
    let mut store = load_store();
    if index >= store.accounts.len() {
        return Err("账号不存在".into());
    }
    store.current = index;
    save_store(&store)
}

pub fn remove(index: usize) -> Result<(), String> {
    let mut store = load_store();
    if index >= store.accounts.len() {
        return Err("账号不存在".into());
    }
    store.accounts.remove(index);
    // 删掉的是当前账号之前的账号时，索引要跟着前移，
    // 否则「当前账号」会莫名其妙漂移成列表里的下一个
    if index < store.current {
        store.current -= 1;
    }
    if store.accounts.is_empty() {
        store.current = 0;
    } else if store.current >= store.accounts.len() {
        store.current = store.accounts.len() - 1;
    }
    save_store(&store)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(kind: &str, user_type: &str, name: &str, uuid: &str, token: &str) -> Account {
        Account {
            username: name.into(),
            uuid: uuid.into(),
            access_token: token.into(),
            user_type: user_type.into(),
            kind: kind.into(),
            refresh_token: if kind == "microsoft" { Some("refresh".into()) } else { None },
            auth_server: if kind == "authlib" { "https://example.invalid/api/yggdrasil".into() } else { String::new() },
        }
    }

    #[test]
    fn public_store_keeps_only_verified_microsoft_accounts() {
        let raw = AccountStore {
            accounts: vec![
                account("offline", "legacy", "Steve", "offline-uuid", "0"),
                account("authlib", "mojang", "Alex", "authlib-uuid", "third-party-token"),
                account("microsoft", "msa", "Owner", "ms-uuid", "mc-token"),
            ],
            current: 1,
        };
        let filtered = public_store(&raw);
        assert_eq!(filtered.accounts.len(), 1);
        assert_eq!(filtered.accounts[0].username, "Owner");
        assert_eq!(filtered.current, 0, "原当前是第三方账号时应回退到第一个正版账号");
    }

    #[test]
    fn public_store_remaps_current_microsoft_index() {
        let raw = AccountStore {
            accounts: vec![
                account("offline", "legacy", "Steve", "offline-uuid", "0"),
                account("microsoft", "msa", "Owner1", "ms-1", "token-1"),
                account("microsoft", "msa", "Owner2", "ms-2", "token-2"),
            ],
            current: 2,
        };
        let filtered = public_store(&raw);
        assert_eq!(filtered.accounts.len(), 2);
        assert_eq!(filtered.current, 1);
        assert_eq!(filtered.accounts[filtered.current].username, "Owner2");
    }

    #[test]
    fn public_store_rejects_incomplete_or_spoofed_microsoft_entries() {
        let raw = AccountStore {
            accounts: vec![
                account("microsoft", "legacy", "WrongType", "u1", "token"),
                account("microsoft", "msa", "EmptyToken", "u2", ""),
                account("microsoft", "msa", "", "u3", "token"),
                account("microsoft", "msa", "NoUuid", "", "token"),
            ],
            current: 0,
        };
        let filtered = public_store(&raw);
        assert!(filtered.accounts.is_empty());
        assert_eq!(filtered.current, 0);
    }

    #[test]
    fn launch_gate_requires_a_verified_microsoft_account() {
        assert!(verified_launch_account(&AccountStore::default()).is_err());
        let offline = AccountStore {
            accounts: vec![account("offline", "legacy", "Steve", "u", "0")],
            current: 0,
        };
        assert!(verified_launch_account(&offline).is_err());
        let authlib = AccountStore {
            accounts: vec![account("authlib", "mojang", "Alex", "u", "tok")],
            current: 0,
        };
        assert!(verified_launch_account(&authlib).is_err());
        let valid = AccountStore {
            accounts: vec![account("microsoft", "msa", "Owner", "u", "tok")],
            current: 0,
        };
        let ok = verified_launch_account(&valid).expect("已验证正版账号应通过启动门槛");
        assert_eq!(ok.username, "Owner");
    }

    #[test]
    fn upsert_rejects_legacy_or_incomplete_accounts() {
        let legacy = account("offline", "legacy", "Steve", "u", "0");
        assert!(upsert(legacy).is_err());
        let incomplete = account("microsoft", "msa", "Owner", "u", "");
        assert!(upsert(incomplete).is_err());
    }
}
