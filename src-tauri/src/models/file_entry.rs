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
