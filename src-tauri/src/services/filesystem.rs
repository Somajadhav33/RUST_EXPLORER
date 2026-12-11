use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::models::copy_report::{CopyReport, DeleteReport, OpFailure};
use crate::models::file_entry::{FileEntry, SearchResult};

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

/// Recursively collect entries under `root` whose names contain `query`
/// (case-insensitive). Stops at `limit` matches (`truncated = true`).
/// Symlinked directories are never descended into. Unreadable directories
/// are counted in `skipped`, not fatal.
pub fn search_directory(root: &Path, query: &str, limit: usize) -> SearchResult {
    let needle = query.to_lowercase();
    let mut out = SearchResult {
        results: Vec::new(),
        truncated: false,
        skipped: 0,
    };
    let mut stack = vec![root.to_path_buf()];

    'walk: while let Some(dir) = stack.pop() {
        let read_dir = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => {
                out.skipped += 1;
                continue;
            }
        };
        for entry in read_dir {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    out.skipped += 1;
                    continue;
                }
            };
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(t) => t,
                Err(_) => {
                    out.skipped += 1;
                    continue;
                }
            };
            let name = entry.file_name().to_string_lossy().into_owned();

            if name.to_lowercase().contains(&needle) {
                if out.results.len() >= limit {
                    out.truncated = true;
                    break 'walk;
                }
                // same one-level metadata resolution as list_directory
                let meta = fs::metadata(&path).ok();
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
                out.results.push(FileEntry {
                    name,
                    path: path.clone(),
                    is_directory,
                    size_bytes,
                    modified_at,
                });
            }

            // file_type() is lstat-based: symlinked dirs report is_symlink,
            // never is_dir, so they are not descended into
            if file_type.is_dir() {
                stack.push(path);
            }
        }
    }

    out
}

/// Copy `sources` into `dest`. Never overwrites: in a dry run existing
/// destination names are reported as conflicts; in a real run they get a
/// free "name (1).ext" alias. Per-item failures are collected, not fatal.
pub fn copy_items(sources: &[PathBuf], dest: &Path, dry_run: bool) -> CopyReport {
    transfer(sources, dest, dry_run, false)
}

/// Move `sources` into `dest`. Same conflict rules as copy. Uses rename,
/// falling back to copy-then-remove when rename fails (cross-filesystem);
/// the source is only removed after the copy fully succeeded.
pub fn move_items(sources: &[PathBuf], dest: &Path, dry_run: bool) -> CopyReport {
    transfer(sources, dest, dry_run, true)
}

fn transfer(sources: &[PathBuf], dest: &Path, dry_run: bool, move_mode: bool) -> CopyReport {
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

        // a move into the folder the item already lives in is a no-op
        if move_mode && src.parent() == Some(dest) {
            report.failures.push(OpFailure {
                path: src.display().to_string(),
                message: "Item is already in this folder".to_string(),
            });
            continue;
        }

        if let (Some(dc), Ok(sc)) = (&dest_canon, fs::canonicalize(src)) {
            if sc.is_dir() && dc.starts_with(&sc) {
                report.failures.push(OpFailure {
                    path: src.display().to_string(),
                    message: if move_mode {
                        "Cannot move a folder into itself".to_string()
                    } else {
                        "Cannot copy a folder into itself".to_string()
                    },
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

        if move_mode {
            move_one(src, &target, &mut report);
        } else {
            copy_one(src, &target, &mut report);
        }
    }

    report
}

fn copy_one(src: &Path, target: &Path, report: &mut CopyReport) {
    match copy_entry(src, target) {
        Ok(()) => report.copied += 1,
        Err(e) => {
            cleanup(target);
            report.failures.push(OpFailure {
                path: src.display().to_string(),
                message: e.to_string(),
            });
        }
    }
}

fn move_one(src: &Path, target: &Path, report: &mut CopyReport) {
    if fs::rename(src, target).is_ok() {
        report.copied += 1;
        return;
    }
    // rename failed — typically cross-device: copy first, remove source only after
    match copy_entry(src, target) {
        Ok(()) => match remove_entry(src) {
            Ok(()) => report.copied += 1,
            Err(e) => report.failures.push(OpFailure {
                path: src.display().to_string(),
                message: format!("Copied, but source could not be removed: {e}"),
            }),
        },
        Err(e) => {
            cleanup(target);
            report.failures.push(OpFailure {
                path: src.display().to_string(),
                message: e.to_string(),
            });
        }
    }
}

fn cleanup(path: &Path) {
    let _ = fs::remove_dir_all(path).or_else(|_| fs::remove_file(path));
}

fn remove_entry(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() && !meta.is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Delete each path. `remove_dir_all` unlinks symlinks inside a tree
/// without recursing into them. Per-item failures are collected.
pub fn delete_items(paths: &[PathBuf]) -> DeleteReport {
    let mut report = DeleteReport::default();
    for path in paths {
        if path.file_name().is_none() {
            report.failures.push(OpFailure {
                path: path.display().to_string(),
                message: "Refusing to delete a filesystem root".to_string(),
            });
            continue;
        }
        match remove_entry(path) {
            Ok(()) => report.deleted += 1,
            Err(e) => report.failures.push(OpFailure {
                path: path.display().to_string(),
                message: e.to_string(),
            }),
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
    fn search_matches_names_case_insensitively_and_recursively() {
        let root = temp_dir("search1");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs")).unwrap();
        File::create(root.join("docs/README.md")).unwrap();
        File::create(root.join("notes.txt")).unwrap();
        fs::create_dir_all(root.join("sub")).unwrap();
        File::create(root.join("sub/readme.txt")).unwrap();

        let out = search_directory(&root, "README", 500);
        let mut names: Vec<String> = out.results.iter().map(|e| e.name.clone()).collect();
        names.sort();
        assert_eq!(
            names,
            vec!["README.md".to_string(), "readme.txt".to_string()]
        );
        assert!(!out.truncated);
        assert_eq!(out.skipped, 0);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn search_matches_folder_names() {
        let root = temp_dir("search2");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("photos")).unwrap();
        File::create(root.join("photos/img.jpg")).unwrap();

        let out = search_directory(&root, "photo", 500);
        assert_eq!(out.results.len(), 1);
        assert!(out.results[0].is_directory);
        assert_eq!(out.results[0].name, "photos");

        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn search_does_not_follow_symlinked_directories() {
        use std::os::unix::fs::symlink;
        let root = temp_dir("search3");
        let outside = temp_dir("search3_outside");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(root.join("inner")).unwrap();
        File::create(root.join("inner/target.txt")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        File::create(outside.join("target_leak.txt")).unwrap();
        symlink(&outside, root.join("link")).unwrap();

        let out = search_directory(&root, "target", 500);
        let names: Vec<&str> = out.results.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["target.txt"]);

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn search_stops_at_limit_and_flags_truncation() {
        let root = temp_dir("search4");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        for i in 0..5 {
            File::create(root.join(format!("match_{i}.txt"))).unwrap();
        }

        let out = search_directory(&root, "match", 3);
        assert_eq!(out.results.len(), 3);
        assert!(out.truncated);

        let exact = search_directory(&root, "match", 5);
        assert_eq!(exact.results.len(), 5);
        assert!(!exact.truncated);

        let _ = fs::remove_dir_all(&root);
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

    #[test]
    fn moves_files_and_directories() {
        let (src, dest) = setup("move1");
        fs::write(src.join("a.txt"), "moved").unwrap();
        fs::create_dir_all(src.join("dir/sub")).unwrap();
        fs::write(src.join("dir/sub/b.txt"), "deep").unwrap();

        let report = move_items(&[src.join("a.txt"), src.join("dir")], &dest, false);
        assert_eq!(report.copied, 2, "{:?}", report.failures);
        assert!(report.failures.is_empty());
        assert!(!src.join("a.txt").exists());
        assert!(!src.join("dir").exists());
        assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "moved");
        assert_eq!(
            fs::read_to_string(dest.join("dir/sub/b.txt")).unwrap(),
            "deep"
        );

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn move_never_overwrites_and_dry_run_reports_conflicts() {
        let (src, dest) = setup("move2");
        fs::write(src.join("a.txt"), "source").unwrap();
        fs::write(dest.join("a.txt"), "existing").unwrap();

        let sources = vec![src.join("a.txt")];

        let dry = move_items(&sources, &dest, true);
        assert_eq!(dry.conflicts, vec!["a.txt".to_string()]);
        assert!(src.join("a.txt").exists());

        let real = move_items(&sources, &dest, false);
        assert_eq!(real.copied, 1);
        assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "existing");
        assert_eq!(
            fs::read_to_string(dest.join("a (1).txt")).unwrap(),
            "source"
        );
        assert!(!src.join("a.txt").exists());

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn move_rejects_folder_into_own_descendant_and_same_folder() {
        let (src, dest) = setup("move3");
        let tree = src.join("tree");
        fs::create_dir_all(tree.join("sub")).unwrap();
        fs::write(tree.join("a.txt"), "x").unwrap();

        let into_descendant = move_items(&[tree.clone()], &tree.join("sub"), false);
        assert_eq!(into_descendant.copied, 0);
        assert!(into_descendant.failures[0].message.contains("into itself"));
        assert!(tree.join("a.txt").exists());

        let same_folder = move_items(&[tree.join("a.txt")], &tree, false);
        assert_eq!(same_folder.copied, 0);
        assert!(
            same_folder.failures[0]
                .message
                .contains("already in this folder")
        );
        assert!(tree.join("a.txt").exists());

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn deletes_files_and_non_empty_directories() {
        let (src, _dest) = setup("del1");
        fs::write(src.join("a.txt"), "x").unwrap();
        fs::create_dir_all(src.join("dir/sub")).unwrap();
        fs::write(src.join("dir/sub/b.txt"), "y").unwrap();

        let report = delete_items(&[src.join("a.txt"), src.join("dir")]);
        assert_eq!(report.deleted, 2, "{:?}", report.failures);
        assert!(report.failures.is_empty());
        assert!(!src.join("a.txt").exists());
        assert!(!src.join("dir").exists());

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn delete_missing_item_is_partial_failure_not_fatal() {
        let (src, _dest) = setup("del2");
        fs::write(src.join("a.txt"), "x").unwrap();

        let report = delete_items(&[src.join("gone.txt"), src.join("a.txt")]);
        assert_eq!(report.deleted, 1);
        assert_eq!(report.failures.len(), 1);
        assert!(!src.join("a.txt").exists());

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn delete_does_not_follow_symlinks() {
        let (src, _dest) = setup("del3");
        let target = src.join("target");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("keep.txt"), "safe").unwrap();
        std::os::unix::fs::symlink(&target, src.join("link")).unwrap();

        let report = delete_items(&[src.join("link")]);
        assert_eq!(report.deleted, 1, "{:?}", report.failures);
        assert!(!src.join("link").exists());
        assert_eq!(fs::read_to_string(target.join("keep.txt")).unwrap(), "safe");

        let _ = fs::remove_dir_all(src.parent().unwrap());
    }

    #[test]
    fn delete_refuses_filesystem_roots() {
        let report = delete_items(&[PathBuf::from("/")]);
        assert_eq!(report.deleted, 0);
        assert!(report.failures[0].message.contains("root"));
    }
}
