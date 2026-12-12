use crate::services::workspace;

#[tauri::command]
pub fn load_bookmarks() -> Vec<String> {
    workspace::load_bookmarks()
}

#[tauri::command]
pub fn save_bookmarks(paths: Vec<String>) -> Result<(), String> {
    workspace::save_bookmarks(paths)
}

#[tauri::command]
pub fn validate_paths(paths: Vec<String>) -> Vec<bool> {
    workspace::validate_paths(&paths)
}

#[tauri::command]
pub fn load_recents() -> Vec<String> {
    workspace::load_recents()
}

#[tauri::command]
pub fn save_recents(paths: Vec<String>) -> Result<(), String> {
    workspace::save_recents(paths)
}
