use std::path::PathBuf;

use crate::models::file_entry::FileEntry;
use crate::services::filesystem;

#[tauri::command]
pub fn list_directory(path: String) -> Result<Vec<FileEntry>, String> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("Not a directory: {}", path.display()));
    }
    filesystem::list_directory(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}
