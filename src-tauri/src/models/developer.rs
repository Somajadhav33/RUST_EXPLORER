use serde::Serialize;

/// Result of checking whether a directory sits inside a Git working
/// tree. `root: None` means "not a repository" (including invalid or
/// inaccessible `.git` markers — never an error, never a crash).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryDetection {
    pub root: Option<String>,
}

/// Read-only working-tree status for a detected repository.
/// `available: false` means the git executable could not be launched;
/// `error` carries a sanitized message for other failures (timeout,
/// non-zero exit). Counts are 0 when no status could be read.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatus {
    pub available: bool,
    pub branch: Option<String>,
    pub detached: bool,
    pub oid: Option<String>,
    pub clean: bool,
    pub staged: usize,
    pub modified: usize,
    pub untracked: usize,
    pub error: Option<String>,
}

impl GitStatus {
    pub fn failed(available: bool, error: Option<String>) -> Self {
        GitStatus {
            available,
            branch: None,
            detached: false,
            oid: None,
            clean: false,
            staged: 0,
            modified: 0,
            untracked: 0,
            error,
        }
    }
}
