use std::path::PathBuf;

use tauri::{AppHandle, Emitter};

use crate::models::storage::{StorageAnalysis, StorageProgress};
use crate::services::storage;

/// Analyze the selected directory (read-only). Progress events are
/// emitted as `storage://progress` tagged with `scan_id`; the scan
/// stops promptly after `cancel_storage_scan(scan_id)`.
#[tauri::command]
pub async fn analyze_storage(
    app: AppHandle,
    root: String,
    scan_id: String,
) -> Result<StorageAnalysis, String> {
    let dir = PathBuf::from(root);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    if scan_id.is_empty() {
        return Err("Missing scan id".to_string());
    }
    let flag = storage::register_scan(&scan_id);
    let id = scan_id.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        storage::analyze(&dir, &flag, move |files, dirs| {
            let _ = app.emit(
                "storage://progress",
                StorageProgress {
                    scan_id: id.clone(),
                    files,
                    dirs,
                },
            );
        })
    })
    .await;
    storage::unregister_scan(&scan_id);
    match result {
        Ok(analysis) => Ok(analysis),
        Err(e) => Err(format!("Storage analysis failed: {e}")),
    }
}

/// Request cancellation of an in-flight scan. Returns whether the id
/// was known.
#[tauri::command]
pub fn cancel_storage_scan(scan_id: String) -> bool {
    storage::cancel_scan(&scan_id)
}
