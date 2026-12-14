use serde::Serialize;

/// One top-level folder of the scan root, aggregated from the same
/// walk as the totals (disjoint subsets — never double-counted).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderSummary {
    pub name: String,
    pub path: String,
    pub files: u64,
    pub bytes: u64,
}

/// Read-only storage analysis of a selected directory. Sizes are
/// apparent (logical) bytes. `partial` means some entries were
/// skipped; `cancelled` means the user stopped the scan early —
/// both are never presented as a complete clean scan.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageAnalysis {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub skipped: u64,
    pub partial: bool,
    pub cancelled: bool,
    pub duration_ms: u64,
    pub top_folders: Vec<FolderSummary>,
}

/// Progress event payload; `scan_id` lets the frontend drop events
/// from a superseded scan.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageProgress {
    pub scan_id: String,
    pub files: u64,
    pub dirs: u64,
}

/// One file at or above the requested size threshold.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LargeFile {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

/// Result of a large-file scan: matches sorted by size (desc), capped,
/// plus the scan context needed to label the result honestly.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LargeFileScan {
    pub files: Vec<LargeFile>,
    pub threshold: u64,
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub skipped: u64,
    pub partial: bool,
    pub cancelled: bool,
    pub truncated: bool,
    pub duration_ms: u64,
}
