use std::path::PathBuf;

use crate::models::developer::RepositoryDetection;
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
