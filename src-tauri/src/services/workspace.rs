use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Maximum stored paths per list; bounds corruption and file size.
const MAX_PATHS: usize = 500;
const MAX_PATH_LEN: usize = 4096;

#[derive(Default, Serialize, Deserialize)]
struct PathsFile {
    #[serde(default)]
    paths: Vec<String>,
}

fn app_data_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("rust-explorer"))
}

fn bookmarks_path() -> Option<PathBuf> {
    app_data_dir().map(|d| d.join("bookmarks.json"))
}

fn recents_path() -> Option<PathBuf> {
    app_data_dir().map(|d| d.join("recents.json"))
}

/// POSIX-only app: only absolute, sane paths are persisted.
fn sanitize(paths: Vec<String>) -> Vec<String> {
    paths
        .into_iter()
        .filter(|p| p.starts_with('/') && !p.contains('\0') && p.len() <= MAX_PATH_LEN)
        .take(MAX_PATHS)
        .collect()
}

/// Missing or malformed data yields an empty list — never an error.
fn read_paths(path: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    serde_json::from_slice::<PathsFile>(&bytes)
        .map(|f| sanitize(f.paths))
        .unwrap_or_default()
}

/// Temp file + rename so a crash mid-write cannot corrupt the store.
fn write_paths(path: &Path, paths: Vec<String>) -> Result<(), String> {
    let dir = path
        .parent()
        .ok_or_else(|| "Invalid storage path".to_string())?;
    fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let json = serde_json::to_vec_pretty(&PathsFile { paths })
        .map_err(|e| format!("Cannot serialize: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Cannot write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("Cannot replace {}: {e}", path.display()))
}

pub fn load_bookmarks() -> Vec<String> {
    bookmarks_path().map(|p| read_paths(&p)).unwrap_or_default()
}

pub fn save_bookmarks(paths: Vec<String>) -> Result<(), String> {
    let path = bookmarks_path().ok_or_else(|| "No application data directory".to_string())?;
    write_paths(&path, sanitize(paths))
}

/// Availability check for display only; `is_dir` follows symlinks.
/// Input is untrusted (webview-invokable): cap the batch.
pub fn validate_paths(paths: &[String]) -> Vec<bool> {
    paths
        .iter()
        .take(MAX_PATHS)
        .map(|p| PathBuf::from(p).is_dir())
        .collect()
}

pub fn load_recents() -> Vec<String> {
    recents_path().map(|p| read_paths(&p)).unwrap_or_default()
}

pub fn save_recents(paths: Vec<String>) -> Result<(), String> {
    let path = recents_path().ok_or_else(|| "No application data directory".to_string())?;
    write_paths(&path, sanitize(paths))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "rust_explorer_ws_{tag}_{}.json",
            std::process::id()
        ))
    }

    #[test]
    fn roundtrip() {
        let path = temp_file("roundtrip");
        let _ = fs::remove_file(&path);
        write_paths(&path, vec!["/a".into(), "/b".into()]).unwrap();
        assert_eq!(read_paths(&path), vec!["/a", "/b"]);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn missing_file_is_empty() {
        let path = temp_file("missing");
        let _ = fs::remove_file(&path);
        assert!(read_paths(&path).is_empty());
    }

    #[test]
    fn malformed_file_is_empty_not_an_error() {
        let path = temp_file("malformed");
        fs::write(&path, b"{ not json at all").unwrap();
        assert!(read_paths(&path).is_empty());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn sanitize_filters_relative_and_caps() {
        let mut input: Vec<String> = vec!["/ok".into(), "relative".into(), "nul\0byte".into()];
        input.extend((0..MAX_PATHS + 10).map(|i| format!("/p{i}")));
        let out = sanitize(input);
        assert_eq!(out[0], "/ok");
        assert!(!out.contains(&"relative".to_string()));
        assert_eq!(out.len(), MAX_PATHS);
    }

    #[test]
    fn write_failure_is_an_error_not_a_panic() {
        let blocker = temp_file("blocker");
        fs::write(&blocker, b"x").unwrap();
        // parent path is a file → create_dir_all fails → Err, no panic
        let path = blocker.join("bookmarks.json");
        assert!(write_paths(&path, Vec::new()).is_err());
        let _ = fs::remove_file(&blocker);
    }

    #[test]
    fn validate_paths_reports_dirs() {
        let dir = std::env::temp_dir();
        let file = temp_file("validate");
        fs::write(&file, b"x").unwrap();
        let out = validate_paths(&[
            dir.to_string_lossy().into_owned(),
            file.to_string_lossy().into_owned(),
            "/definitely/not/here".into(),
        ]);
        assert_eq!(out, vec![true, false, false]);
        let _ = fs::remove_file(&file);
    }
}
