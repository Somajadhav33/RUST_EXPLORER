use std::path::PathBuf;

use crate::models::developer::{GitStatus, RepositoryDetection};
use crate::services::git;

#[tauri::command]
pub async fn detect_repository(path: String) -> Result<RepositoryDetection, String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    Ok(RepositoryDetection {
        root: git::detect_repository(&dir).map(|r| r.to_string_lossy().into_owned()),
    })
}

// spawn_blocking: a slow git status must never run on the main thread
#[tauri::command]
pub async fn git_status(path: String) -> Result<GitStatus, String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    tauri::async_runtime::spawn_blocking(move || git::status(&dir))
        .await
        .map_err(|e| format!("Git status failed: {e}"))
}
