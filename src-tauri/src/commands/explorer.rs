use std::path::{Path, PathBuf};

use crate::models::copy_report::CopyReport;
use crate::models::file_entry::FileEntry;
use crate::services::filesystem;

#[tauri::command]
pub fn get_home_directory() -> Result<String, String> {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .ok_or_else(|| "Home directory not found".to_string())
}

#[tauri::command]
pub fn open_file(path: String) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    if path.is_dir() {
        return Err(format!("Is a directory: {}", path.display()));
    }
    tauri_plugin_opener::open_path(&path, None::<&str>)
        .map_err(|e| format!("Cannot open {}: {e}", path.display()))
}

// async so directory reads don't run on the main thread and freeze the UI
#[tauri::command]
pub async fn list_directory(path: String) -> Result<Vec<FileEntry>, String> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("Not a directory: {}", path.display()));
    }
    filesystem::list_directory(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}

// async so recursive copies don't run on the main thread and freeze the UI
#[tauri::command]
pub async fn copy_items(sources: Vec<String>, dest: String, dry_run: bool) -> CopyReport {
    let sources: Vec<PathBuf> = sources.into_iter().map(PathBuf::from).collect();
    filesystem::copy_items(&sources, Path::new(&dest), dry_run)
}

#[tauri::command]
pub async fn move_items(sources: Vec<String>, dest: String, dry_run: bool) -> CopyReport {
    let sources: Vec<PathBuf> = sources.into_iter().map(PathBuf::from).collect();
    filesystem::move_items(&sources, Path::new(&dest), dry_run)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_file_rejects_missing_paths_and_directories() {
        assert!(open_file("/definitely/not/here_rust_explorer_xyz".into()).is_err());
        assert!(open_file(std::env::temp_dir().to_string_lossy().into()).is_err());
    }
}
