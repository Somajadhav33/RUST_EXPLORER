use serde::Serialize;

/// Result of checking whether a directory sits inside a Git working
/// tree. `root: None` means "not a repository" (including invalid or
/// inaccessible `.git` markers — never an error, never a crash).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryDetection {
    pub root: Option<String>,
}
