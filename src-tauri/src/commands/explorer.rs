use std::fs;
use std::path::{Path, PathBuf};

use crate::models::copy_report::{CopyReport, DeleteReport};
use crate::models::file_entry::{FileEntry, SearchResult};
use crate::services::filesystem;

/// Predictable cap on search results; the response flags `truncated`
/// when the walk stopped early.
const SEARCH_LIMIT: usize = 500;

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

// spawn_blocking so a long recursive walk never runs on the main thread
#[tauri::command]
pub async fn search_directory(root: String, query: String) -> Result<SearchResult, String> {
    let query = query.trim().to_string();
    if query.is_empty() {
        return Err("Empty search query".to_string());
    }
    let root = PathBuf::from(root);
    if !root.is_dir() {
        return Err(format!("Not a directory: {}", root.display()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        filesystem::search_directory(&root, &query, SEARCH_LIMIT)
    })
    .await
    .map_err(|e| format!("Search failed: {e}"))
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

#[tauri::command]
pub async fn delete_items(paths: Vec<String>) -> DeleteReport {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    filesystem::delete_items(&paths)
}

#[tauri::command]
pub fn rename_item(path: String, new_name: String) -> Result<(), String> {
    if new_name.is_empty() {
        return Err("Name cannot be empty".to_string());
    }
    if new_name.contains('/') || new_name.contains('\\') {
        return Err("Name cannot contain path separators".to_string());
    }
    if new_name == "." || new_name == ".." {
        return Err("Invalid name".to_string());
    }

    let path = PathBuf::from(path);
    let parent = path
        .parent()
        .ok_or_else(|| "Cannot determine parent".to_string())?;
    if fs::symlink_metadata(&path).is_err() {
        return Err("Item no longer exists".to_string());
    }

    let target = parent.join(&new_name);
    if target != path && fs::symlink_metadata(&target).is_ok() {
        return Err(format!("An item named \"{new_name}\" already exists"));
    }

    fs::rename(&path, &target).map_err(|e| format!("Cannot rename: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_file_rejects_missing_paths_and_directories() {
        assert!(open_file("/definitely/not/here_rust_explorer_xyz".into()).is_err());
        assert!(open_file(std::env::temp_dir().to_string_lossy().into()).is_err());
    }

    #[test]
    fn rename_item_validates_and_renames() {
        let dir = std::env::temp_dir().join(format!("rust_explorer_rename_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("old.txt");
        fs::write(&file, "x").unwrap();
        let path = file.to_string_lossy().into_owned();

        assert!(rename_item(path.clone(), "".into()).is_err());
        assert!(rename_item(path.clone(), "a/b.txt".into()).is_err());
        assert!(rename_item(path.clone(), "..".into()).is_err());
        assert!(
            rename_item(
                dir.join("gone.txt").to_string_lossy().into_owned(),
                "x".into()
            )
            .is_err()
        );

        assert!(rename_item(path.clone(), "new.txt".into()).is_ok());
        assert!(dir.join("new.txt").exists());
        assert!(!file.exists());

        fs::write(dir.join("other.txt"), "y").unwrap();
        assert!(
            rename_item(
                dir.join("new.txt").to_string_lossy().into_owned(),
                "other.txt".into()
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(dir.join("other.txt")).unwrap(), "y");

        let _ = fs::remove_dir_all(&dir);
    }
}
