use serde::Serialize;
use std::path::PathBuf;

/// One entry in a directory listing.
/// `modified_at` is milliseconds since the Unix epoch (None when unavailable).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_directory: bool,
    pub size_bytes: Option<u64>,
    pub modified_at: Option<u64>,
}

/// Recursive filename-search result.
/// `truncated` = the result limit stopped the walk early; `skipped` = number
/// of directories that could not be read (partial results).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub results: Vec<FileEntry>,
    pub truncated: bool,
    pub skipped: u32,
}
