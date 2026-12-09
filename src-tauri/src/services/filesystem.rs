use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::models::copy_report::{CopyReport, OpFailure};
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

/// Copy `sources` into `dest`. Never overwrites: in a dry run existing
/// destination names are reported as conflicts; in a real run they get a
/// free "name (1).ext" alias. Per-item failures are collected, not fatal.
pub fn copy_items(sources: &[PathBuf], dest: &Path, dry_run: bool) -> CopyReport {
    let mut report = CopyReport::default();

    if !dest.is_dir() {
        report.failures.push(OpFailure {
            path: dest.display().to_string(),
            message: "Destination is not a directory".to_string(),
        });
        return report;
    }
    let dest_canon = fs::canonicalize(dest).ok();

    for src in sources {
        let Some(name) = src.file_name() else {
            report.failures.push(OpFailure {
                path: src.display().to_string(),
                message: "Invalid source name".to_string(),
            });
            continue;
        };
        let name = name.to_string_lossy().into_owned();

        if fs::symlink_metadata(src).is_err() {
            report.failures.push(OpFailure {
                path: src.display().to_string(),
                message: "No such file or folder".to_string(),
            });
            continue;
        }

        if let (Some(dc), Ok(sc)) = (&dest_canon, fs::canonicalize(src)) {
            if sc.is_dir() && dc.starts_with(&sc) {
                report.failures.push(OpFailure {
                    path: src.display().to_string(),
                    message: "Cannot copy a folder into itself".to_string(),
                });
                continue;
            }
        }

        let mut target = dest.join(&name);
        if fs::symlink_metadata(&target).is_ok() {
            if dry_run {
                report.conflicts.push(name);
                continue;
            }
            target = dest.join(free_name(dest, &name));
        }
        if dry_run {
            continue;
        }

        match copy_entry(src, &target) {
            Ok(()) => report.copied += 1,
            Err(e) => {
                let _ = fs::remove_dir_all(&target).or_else(|_| fs::remove_file(&target));
                report.failures.push(OpFailure {
                    path: src.display().to_string(),
                    message: e.to_string(),
                });
            }
        }
    }

    report
}

fn free_name(dir: &Path, name: &str) -> String {
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    let mut n = 1u32;
    loop {
        let candidate = format!("{stem} ({n}){ext}");
        if fs::symlink_metadata(dir.join(&candidate)).is_err() {
            return candidate;
        }
        n += 1;
    }
}

fn copy_entry(src: &Path, dst: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        let target = fs::read_link(src)?;
        // recreate the link itself; never follow it
        #[cfg(unix)]
        {
            return std::os::unix::fs::symlink(target, dst);
        }
        #[cfg(not(unix))]
        {
            let _ = target;
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "copying symlinks is not supported on this platform",
            ));
        }
    }
    if meta.is_dir() {
        copy_tree(src, dst)
    } else {
        fs::copy(src, dst).map(|_| ())
    }
}

fn copy_tree(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        copy_entry(&entry.path(), &dst.join(entry.file_name()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("rust_explorer_test_{}_{}", tag, std::process::id()))
    }

    fn setup(tag: &str) -> (PathBuf, PathBuf) {
        let root = temp_dir(tag);
        let _ = fs::remove_dir_all(&root);
        let src = root.join("src");
        let dest = root.join("dest");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dest).unwrap();
        (src, dest)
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

    #[test]
    fn copies_file_and_reports_conflicts_without_overwriting() {
        let (src, dest) = setup("copy1");
        let source_file = src.join("a.txt");
        let mut f = File::create(&source_file).unwrap();
        write!(f, "original").unwrap();
        fs::write(dest.join("a.txt"), "existing").unwrap();

        let sources = vec![source_file.clone()];

        let dry = copy_items(&sources, &dest, true);
        assert_eq!(dry.conflicts, vec!["a.txt".to_string()]);
        assert_eq!(dry.copied, 0);
        assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "existing");

        let real = copy_items(&sources, &dest, false);
        assert_eq!(real.copied, 1);
        assert!(real.failures.is_empty());
        assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "existing");
        assert_eq!(
            fs::read_to_string(dest.join("a (1).txt")).unwrap(),
            "original"
        );

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn copies_directories_recursively() {
        let (src, dest) = setup("copy2");
        fs::create_dir_all(src.join("tree/nested")).unwrap();
        fs::write(src.join("tree/top.txt"), "t").unwrap();
        fs::write(src.join("tree/nested/deep.txt"), "d").unwrap();

        let report = copy_items(&[src.join("tree")], &dest, false);
        assert_eq!(report.copied, 1);
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert_eq!(fs::read_to_string(dest.join("tree/top.txt")).unwrap(), "t");
        assert_eq!(
            fs::read_to_string(dest.join("tree/nested/deep.txt")).unwrap(),
            "d"
        );

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn rejects_copying_folder_into_its_own_descendant() {
        let (src, dest) = setup("copy3");
        let tree = src.join("tree");
        fs::create_dir_all(tree.join("sub")).unwrap();
        fs::write(tree.join("a.txt"), "x").unwrap();

        let report = copy_items(&[tree.clone()], &tree.join("sub"), false);
        assert_eq!(report.copied, 0);
        assert_eq!(report.failures.len(), 1);
        assert!(report.failures[0].message.contains("into itself"));
        assert!(!tree.join("sub/tree").exists());

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn missing_source_is_reported_not_fatal() {
        let (src, dest) = setup("copy4");
        let good = src.join("good.txt");
        fs::write(&good, "g").unwrap();
        let missing = src.join("missing.txt");

        let report = copy_items(&[missing.clone(), good.clone()], &dest, false);
        assert_eq!(report.copied, 1);
        assert_eq!(report.failures.len(), 1);
        assert!(dest.join("good.txt").exists());

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }
}
