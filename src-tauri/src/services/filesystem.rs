use std::fs;
use std::io;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::models::file_entry::FileEntry;

/// List the direct children of `path`.
///
/// Metadata is read per entry; entries whose metadata cannot be read are
/// still returned with `None` size/modified. Symlinks are resolved one
/// level (never recursively). Sorted: directories first, then name.
pub fn list_directory(path: &Path) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();

        let meta = fs::metadata(&file_path).ok();
        let (is_directory, size_bytes, modified_at) = match &meta {
            Some(m) => (
                m.is_dir(),
                if m.is_dir() { None } else { Some(m.len()) },
                m.modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as u64),
            ),
            None => (false, None, None),
        };

        entries.push(FileEntry {
            name,
            path: file_path,
            is_directory,
            size_bytes,
            modified_at,
        });
    }

    entries.sort_by(|a, b| {
        b.is_directory
            .cmp(&a.is_directory)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("rust_explorer_test_{}_{}", tag, std::process::id()))
    }

    #[test]
    fn lists_files_and_directories() {
        let dir = temp_dir("list");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("subdir")).unwrap();
        File::create(dir.join("a.txt")).unwrap();

        let entries = list_directory(&dir).unwrap();
        assert_eq!(entries.len(), 2);

        // directories sort first
        assert!(entries[0].is_directory);
        assert_eq!(entries[0].name, "subdir");
        assert_eq!(entries[0].size_bytes, None);

        assert!(!entries[1].is_directory);
        assert_eq!(entries[1].name, "a.txt");
        assert_eq!(entries[1].size_bytes, Some(0));
        assert!(entries[1].modified_at.is_some());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_directory_errors() {
        let dir = temp_dir("missing");
        let _ = fs::remove_dir_all(&dir);
        assert!(list_directory(&dir).is_err());
    }
}
