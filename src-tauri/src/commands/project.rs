use std::path::PathBuf;

use crate::services::project_detection;

#[tauri::command]
pub async fn detect_project_types(path: String) -> Result<Vec<String>, String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    Ok(project_detection::detect(&dir))
}
