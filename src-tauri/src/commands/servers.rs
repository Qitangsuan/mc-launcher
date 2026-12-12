use crate::core::servers::{Server, ServerStore};

#[tauri::command]
pub fn list_servers() -> Result<Vec<Server>, String> {
    ServerStore::launcher().list()
}

#[tauri::command]
pub fn add_server(name: String, address: String) -> Result<Vec<Server>, String> {
    ServerStore::launcher().add(&name, &address)
}

#[tauri::command]
pub fn remove_server(address: String) -> Result<Vec<Server>, String> {
    ServerStore::launcher().remove(&address)
}
