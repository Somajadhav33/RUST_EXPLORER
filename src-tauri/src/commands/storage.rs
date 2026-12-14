use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use tauri::{AppHandle, Emitter};

use crate::models::storage::{DuplicateScan, LargeFileScan, StorageAnalysis, StorageProgress};
use crate::services::storage;

/// Shared scan plumbing: validate the root, register cancellation,
/// run `body` on a blocking thread, emit throttled progress events
/// tagged with `scan_id`, and always unregister afterwards.
async fn run_scan<R>(
    app: AppHandle,
    root: String,
    scan_id: String,
    body: impl FnOnce(&PathBuf, &AtomicBool, &dyn Fn(u64, u64)) -> R + Send + 'static,
) -> Result<R, String>
where
    R: Send + 'static,
{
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
        let progress = move |files: u64, dirs: u64| {
            let _ = app.emit(
                "storage://progress",
                StorageProgress {
                    scan_id: id.clone(),
                    files,
                    dirs,
                },
            );
        };
        body(&dir, &flag, &progress)
    })
    .await;
    storage::unregister_scan(&scan_id);
    result.map_err(|e| format!("Storage scan failed: {e}"))
}

/// Analyze the selected directory (read-only). Progress events are
/// emitted as `storage://progress` tagged with `scan_id`; the scan
/// stops promptly after `cancel_storage_scan(scan_id)`.
#[tauri::command]
pub async fn analyze_storage(
    app: AppHandle,
    root: String,
    scan_id: String,
) -> Result<StorageAnalysis, String> {
    run_scan(app, root, scan_id, |dir, flag, progress| {
        storage::analyze(dir, flag, progress)
    })
    .await
}

/// Find regular files at or above `threshold` bytes within `root`
/// (read-only, capped, sorted by size desc).
#[tauri::command]
pub async fn find_large_files(
    app: AppHandle,
    root: String,
    threshold: u64,
    scan_id: String,
) -> Result<LargeFileScan, String> {
    run_scan(app, root, scan_id, move |dir, flag, progress| {
        storage::find_large_files(dir, threshold, flag, progress)
    })
    .await
}

/// Find byte-identical files within `root` (read-only, staged
/// size-grouping then SHA-256, bounded memory).
#[tauri::command]
pub async fn find_duplicates(
    app: AppHandle,
    root: String,
    scan_id: String,
) -> Result<DuplicateScan, String> {
    run_scan(app, root, scan_id, |dir, flag, progress| {
        storage::find_duplicates(dir, flag, progress)
    })
    .await
}

/// Request cancellation of an in-flight scan. Returns whether the id
/// was known.
#[tauri::command]
pub fn cancel_storage_scan(scan_id: String) -> bool {
    storage::cancel_scan(&scan_id)
}
