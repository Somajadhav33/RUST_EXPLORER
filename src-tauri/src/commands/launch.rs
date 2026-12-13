use std::path::PathBuf;

use crate::services::launcher;

#[tauri::command]
pub async fn open_in_terminal(path: String) -> Result<(), String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    launcher::open_terminal(&dir)
}

#[tauri::command]
pub async fn open_in_editor(path: String) -> Result<(), String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    launcher::open_editor(&dir)
}
