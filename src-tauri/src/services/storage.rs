use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Instant, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::models::storage::{
    CategoryUsage, DuplicateFile, DuplicateGroup, DuplicateScan, FolderSummary, LargeFile,
    LargeFileScan, StorageAnalysis,
};

/// One regular file discovered during a scan. Sizes are apparent
/// (logical) bytes from metadata — never contents.
#[derive(Clone)]
pub struct ScannedFile {
    pub path: PathBuf,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

#[derive(Default)]
pub struct ScanOutcome {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub skipped: u64,
    pub cancelled: bool,
}

/// Progress cadence: every N files (plus one final report).
const PROGRESS_EVERY: u64 = 128;

/// Result cap for large-file scans (same spirit as search's 500).
pub const LARGE_FILE_CAP: usize = 500;

/// Iterative, stack-safe walk of `root`. Never follows symlinks
/// (they are not counted at all — by design, not an error), never
/// leaves `root`, never panics: unreadable entries become `skipped`.
/// `on_progress` receives (files, dirs) on a cadence and once at the
/// end; `on_file` streams metadata without collecting the tree.
pub fn walk(
    root: &Path,
    cancel: &AtomicBool,
    mut on_file: impl FnMut(&ScannedFile),
    mut on_progress: impl FnMut(u64, u64),
) -> ScanOutcome {
    let mut out = ScanOutcome::default();
    let mut stack = vec![root.to_path_buf()];

    'walk: while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            out.cancelled = true;
            break;
        }
        let read_dir = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => {
                out.skipped += 1;
                continue;
            }
        };
        if dir != root {
            out.dirs += 1;
        }
        for entry in read_dir {
            if cancel.load(Ordering::Relaxed) {
                out.cancelled = true;
                break 'walk;
            }
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    out.skipped += 1;
                    continue;
                }
            };
            let file_type = match entry.file_type() {
                Ok(t) => t,
                Err(_) => {
                    out.skipped += 1;
                    continue;
                }
            };

            // Symlinks are never followed and never counted: ponytail:
            // link targets excluded from totals; add du-style link sizes
            // only if users ever ask for OS-allocated parity.
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                stack.push(entry.path());
                continue;
            }

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => {
                    out.skipped += 1;
                    continue;
                }
            };
            out.files += 1;
            out.bytes = out.bytes.saturating_add(meta.len());
            let modified_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64);
            on_file(&ScannedFile {
                path: entry.path(),
                size: meta.len(),
                modified_ms,
            });
            if out.files % PROGRESS_EVERY == 0 {
                on_progress(out.files, out.dirs);
            }
        }
    }
    on_progress(out.files, out.dirs);
    out
}

/// Central classification rules: (category, file extensions). First
/// match wins; add new categories here only. Classification is
/// extension-based — file contents are never opened for this.
const CATEGORY_RULES: &[(&str, &[&str])] = &[
    (
        "Images",
        &[
            "png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "ico", "tif", "tiff", "avif", "heic",
        ],
    ),
    (
        "Videos",
        &[
            "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg",
        ],
    ),
    (
        "Audio",
        &["mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma"],
    ),
    (
        "Documents",
        &[
            "pdf", "doc", "docx", "odt", "rtf", "txt", "md", "xls", "xlsx", "ods", "csv", "ppt",
            "pptx", "odp", "epub",
        ],
    ),
    (
        "Archives",
        &["zip", "tar", "gz", "bz2", "xz", "7z", "rar", "tgz", "zst"],
    ),
    (
        "Code",
        &[
            "rs", "py", "js", "ts", "jsx", "tsx", "go", "java", "c", "h", "cpp", "hpp", "cs", "rb",
            "php", "sh", "html", "css", "json", "yaml", "yml", "toml", "xml", "sql", "kt", "swift",
            "vue", "svelte",
        ],
    ),
    (
        "Applications",
        &[
            "exe", "deb", "rpm", "appimage", "msi", "apk", "dmg", "pkg", "bin", "run",
        ],
    ),
];

/// One category per file: matched extension (case-insensitive),
/// `Unknown` when there is no usable extension, `Other` for
/// recognized-but-unlisted extensions.
fn category_of(path: &Path) -> &'static str {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return "Unknown";
    };
    let lower = ext.to_ascii_lowercase();
    CATEGORY_RULES
        .iter()
        .find(|(_, exts)| exts.contains(&lower.as_str()))
        .map(|(name, _)| *name)
        .unwrap_or("Other")
}

/// Read-only analysis of `root`: totals, duration, per-top-level
/// folder aggregation, and per-category usage — all from the same
/// walk, so folder and category sums are disjoint subsets of the
/// total (loose files under the root are counted in totals and in a
/// category but belong to no folder row).
pub fn analyze(
    root: &Path,
    cancel: &AtomicBool,
    on_progress: impl FnMut(u64, u64),
) -> StorageAnalysis {
    let started = Instant::now();
    let mut folders: HashMap<PathBuf, FolderSummary> = HashMap::new();
    let mut categories: HashMap<&'static str, CategoryUsage> = HashMap::new();

    let outcome = walk(
        root,
        cancel,
        |f| {
            // every measured file lands in exactly one category
            let cat = category_of(&f.path);
            let row = categories.entry(cat).or_insert_with(|| CategoryUsage {
                name: cat.to_string(),
                bytes: 0,
                files: 0,
            });
            row.files += 1;
            row.bytes = row.bytes.saturating_add(f.size);

            let Ok(rel) = f.path.strip_prefix(root) else {
                return;
            };
            let mut components = rel.components();
            // two components = file inside a top-level folder; loose
            // files under the root belong to totals only
            let (Some(top), Some(_)) = (components.next(), components.next()) else {
                return;
            };
            let top_path = root.join(top.as_os_str());
            let row = folders
                .entry(top_path.clone())
                .or_insert_with(|| FolderSummary {
                    name: top.as_os_str().to_string_lossy().into_owned(),
                    path: top_path.to_string_lossy().into_owned(),
                    files: 0,
                    bytes: 0,
                });
            row.files += 1;
            row.bytes = row.bytes.saturating_add(f.size);
        },
        on_progress,
    );

    let mut top_folders: Vec<FolderSummary> = folders.into_values().collect();
    top_folders.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    let mut categories: Vec<CategoryUsage> = categories.into_values().collect();
    categories.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));

    StorageAnalysis {
        files: outcome.files,
        dirs: outcome.dirs,
        bytes: outcome.bytes,
        skipped: outcome.skipped,
        partial: outcome.skipped > 0,
        cancelled: outcome.cancelled,
        duration_ms: started.elapsed().as_millis() as u64,
        top_folders,
        categories,
    }
}

/// Read-only large-file discovery: every regular file at or above
/// `threshold` within `root`, sorted by size (desc), capped at
/// [`LARGE_FILE_CAP`] with `truncated` reported honestly.
pub fn find_large_files(
    root: &Path,
    threshold: u64,
    cancel: &AtomicBool,
    on_progress: impl FnMut(u64, u64),
) -> LargeFileScan {
    let started = Instant::now();
    // ponytail: all matches held in memory before sort+cap — fine for
    // realistic thresholds; switch to bounded top-k if a threshold of 0
    // on huge trees ever matters
    let mut matches: Vec<LargeFile> = Vec::new();

    let outcome = walk(
        root,
        cancel,
        |f| {
            if f.size >= threshold {
                matches.push(LargeFile {
                    name: f
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    path: f.path.to_string_lossy().into_owned(),
                    size: f.size,
                    modified_ms: f.modified_ms,
                });
            }
        },
        on_progress,
    );

    matches.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    let total_matches = matches.len();
    matches.truncate(LARGE_FILE_CAP);

    LargeFileScan {
        files: matches,
        threshold,
        scanned_files: outcome.files,
        scanned_bytes: outcome.bytes,
        skipped: outcome.skipped,
        partial: outcome.skipped > 0,
        cancelled: outcome.cancelled,
        truncated: total_matches > LARGE_FILE_CAP,
        duration_ms: started.elapsed().as_millis() as u64,
    }
}

/// Hashing chunk size: files are streamed, never held in memory.
const HASH_CHUNK: usize = 64 * 1024;

enum HashResult {
    Hashed(Vec<u8>),
    Unreadable,
    Changed,
}

/// SHA-256 a file in fixed-size chunks. Metadata is re-checked after
/// reading: a size or mtime that moved means the content is not
/// trustworthy, so the file is reported as `Changed` instead of being
/// grouped. `expected_size` guards against edits between the walk and
/// the hash stage.
fn hash_file(path: &Path, expected_size: u64) -> HashResult {
    let Ok(pre) = fs::metadata(path) else {
        return HashResult::Unreadable;
    };
    if pre.len() != expected_size {
        return HashResult::Changed;
    }
    let Ok(mut file) = fs::File::open(path) else {
        return HashResult::Unreadable;
    };
    let mut hasher = Sha256::new();
    let mut buf = [0u8; HASH_CHUNK];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(_) => return HashResult::Unreadable,
        }
    }
    let Ok(post) = fs::metadata(path) else {
        return HashResult::Unreadable;
    };
    if post.len() != pre.len() || post.modified().ok() != pre.modified().ok() {
        return HashResult::Changed;
    }
    HashResult::Hashed(hasher.finalize().to_vec())
}

/// Exact-duplicate detection, staged per spec: group by size during
/// the walk, hash only sizes with two or more candidates (each file
/// hashed at most once), then keep hash groups of two or more.
/// Read-only; never follows symlinks (the walk handles that).
pub fn find_duplicates(
    root: &Path,
    cancel: &AtomicBool,
    on_progress: impl FnMut(u64, u64),
) -> DuplicateScan {
    let started = Instant::now();
    // ponytail: candidate paths for every distinct size held until the
    // walk ends; two-pass count-then-collect if multi-million-file
    // trees ever matter
    let mut by_size: HashMap<u64, Vec<ScannedFile>> = HashMap::new();
    let outcome = walk(
        root,
        cancel,
        |f| {
            by_size.entry(f.size).or_default().push(f.clone());
        },
        on_progress,
    );

    let mut cancelled = outcome.cancelled;
    let mut skipped = outcome.skipped;
    let mut changed = 0u64;
    let mut by_hash: HashMap<Vec<u8>, Vec<ScannedFile>> = HashMap::new();

    for (size, files) in by_size {
        if files.len() < 2 {
            continue;
        }
        for f in files {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                break;
            }
            match hash_file(&f.path, size) {
                HashResult::Hashed(hash) => {
                    by_hash.entry(hash).or_default().push(f);
                }
                HashResult::Unreadable => skipped += 1,
                HashResult::Changed => changed += 1,
            }
        }
        if cancelled {
            break;
        }
    }

    let mut groups: Vec<DuplicateGroup> = by_hash
        .into_values()
        .filter(|files| files.len() >= 2)
        .map(|mut files| {
            files.sort_by(|a, b| a.path.cmp(&b.path));
            let size = files[0].size;
            DuplicateGroup {
                size,
                redundant_bytes: size.saturating_mul(files.len() as u64 - 1),
                files: files
                    .into_iter()
                    .map(|f| DuplicateFile {
                        name: f
                            .path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        path: f.path.to_string_lossy().into_owned(),
                        modified_ms: f.modified_ms,
                    })
                    .collect(),
            }
        })
        .collect();
    groups.sort_by(|a, b| {
        b.redundant_bytes
            .cmp(&a.redundant_bytes)
            .then_with(|| b.size.cmp(&a.size))
    });

    DuplicateScan {
        redundant_bytes: groups.iter().map(|g| g.redundant_bytes).sum(),
        groups,
        scanned_files: outcome.files,
        scanned_bytes: outcome.bytes,
        skipped,
        changed,
        partial: skipped > 0 || changed > 0,
        cancelled,
        duration_ms: started.elapsed().as_millis() as u64,
    }
}

/// Registry of active scans: scan id → cancellation flag. One global
/// map is enough while the app runs at most a handful of scans;
/// upgrade to per-view handles if concurrent views ever need isolation.
fn cancels() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static CANCELS: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    CANCELS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn register_scan(id: &str) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    cancels()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id.to_string(), flag.clone());
    flag
}

/// Request cancellation of a registered scan. Returns whether the id
/// was known (an already-finished scan simply reports false).
pub fn cancel_scan(id: &str) -> bool {
    match cancels().lock().unwrap_or_else(|e| e.into_inner()).get(id) {
        Some(flag) => {
            flag.store(true, Ordering::SeqCst);
            true
        }
        None => false,
    }
}

pub fn unregister_scan(id: &str) {
    cancels()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rust_explorer_scan_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn run(root: &Path) -> (ScanOutcome, Vec<PathBuf>, Vec<(u64, u64)>) {
        let mut files = Vec::new();
        let mut progress = Vec::new();
        let cancel = AtomicBool::new(false);
        let out = walk(
            root,
            &cancel,
            |f| files.push(f.path.clone()),
            |fl, d| progress.push((fl, d)),
        );
        (out, files, progress)
    }

    #[test]
    fn fixture_counts_match_known_sizes() {
        let root = temp_dir("fixture");
        fs::write(root.join("a.txt"), "abc").unwrap();
        fs::write(root.join(".hidden"), "h").unwrap();
        fs::create_dir(root.join("sub")).unwrap();
        fs::write(root.join("sub/b.bin"), "0123456789").unwrap();
        fs::write(root.join("sub/c.txt"), "xy").unwrap();

        let (out, files, _) = run(&root);
        assert_eq!(out.files, 4);
        assert_eq!(out.bytes, 3 + 1 + 10 + 2);
        assert_eq!(out.dirs, 1); // sub; root itself not counted
        assert_eq!(out.skipped, 0);
        assert!(!out.cancelled);
        assert_eq!(files.len(), 4);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_directory_is_all_zeros() {
        let root = temp_dir("empty");
        let (out, files, progress) = run(&root);
        assert_eq!((out.files, out.dirs, out.bytes, out.skipped), (0, 0, 0, 0));
        assert!(!out.cancelled);
        assert!(files.is_empty());
        assert_eq!(progress.last(), Some(&(0, 0)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn symlinks_are_neither_followed_nor_counted() {
        let root = temp_dir("links");
        fs::create_dir(root.join("sub")).unwrap();
        fs::write(root.join("sub/deep.txt"), "12345").unwrap();
        symlink(root.join("sub"), root.join("link_to_sub")).unwrap();
        symlink(root.join("does_not_exist"), root.join("broken")).unwrap();

        let (out, files, _) = run(&root);
        assert_eq!(out.files, 1);
        assert_eq!(out.dirs, 1);
        assert_eq!(out.skipped, 0);
        assert_eq!(files, vec![root.join("sub/deep.txt")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unreadable_directory_is_skipped_not_fatal() {
        let root = temp_dir("denied");
        let guarded = root.join("guarded");
        fs::create_dir(&guarded).unwrap();
        fs::write(root.join("ok.txt"), "x").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&guarded, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(&guarded).is_ok() {
            // running as root: permissions do not apply, skip assertion
            let _ = fs::set_permissions(&guarded, fs::Permissions::from_mode(0o755));
            let _ = fs::remove_dir_all(&root);
            return;
        }

        let (out, _, _) = run(&root);
        assert_eq!(out.files, 1);
        assert_eq!(out.skipped, 1);
        assert_eq!(out.dirs, 0); // guarded never opened successfully

        let _ = fs::set_permissions(&guarded, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn preset_cancel_flag_stops_before_traversal() {
        let root = temp_dir("preset_cancel");
        fs::write(root.join("a"), "x").unwrap();
        let cancel = AtomicBool::new(true);
        let out = walk(root.as_path(), &cancel, |_| {}, |_, _| {});
        assert!(out.cancelled);
        assert_eq!(out.files, 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cancel_from_callback_stops_mid_walk() {
        let root = temp_dir("mid_cancel");
        for i in 0..10 {
            fs::write(root.join(format!("f{i}")), "x").unwrap();
        }
        let cancel = AtomicBool::new(false);
        let mut seen = 0u64;
        let out = walk(
            &root,
            &cancel,
            |_| {
                seen += 1;
                if seen == 3 {
                    cancel.store(true, Ordering::SeqCst);
                }
            },
            |_, _| {},
        );
        assert!(out.cancelled);
        assert_eq!(out.files, 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn walk_never_escapes_the_selected_root() {
        let base = temp_dir("escape_base");
        let root = base.join("root");
        let sibling = base.join("sibling");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&sibling).unwrap();
        fs::write(root.join("inside.txt"), "x").unwrap();
        fs::write(sibling.join("outside.txt"), "y").unwrap();

        let (_, files, _) = run(&root);
        assert_eq!(files, vec![root.join("inside.txt")]);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn deep_tree_is_stack_safe() {
        let root = temp_dir("deep");
        let mut deep = root.clone();
        for i in 0..60 {
            deep = deep.join(format!("l{i}"));
        }
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("bottom.txt"), "z").unwrap();

        let (out, files, _) = run(&root);
        assert_eq!(out.files, 1);
        assert_eq!(out.dirs, 60);
        assert_eq!(files, vec![deep.join("bottom.txt")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn final_progress_matches_outcome() {
        let root = temp_dir("progress");
        for i in 0..300 {
            fs::write(root.join(format!("f{i}")), "x").unwrap();
        }
        let (out, _, progress) = run(&root);
        assert!(progress.len() >= 3); // 128, 256, final
        assert_eq!(progress.last(), Some(&(out.files, out.dirs)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn registry_registers_cancels_and_unregisters() {
        let id = format!("scan-test-{}", std::process::id());
        let flag = register_scan(&id);
        assert!(!flag.load(Ordering::SeqCst));
        assert!(cancel_scan(&id));
        assert!(flag.load(Ordering::SeqCst));
        unregister_scan(&id);
        assert!(!cancel_scan(&id));
    }

    fn analyze_run(root: &Path) -> StorageAnalysis {
        let cancel = AtomicBool::new(false);
        analyze(root, &cancel, |_, _| {})
    }

    #[test]
    fn analysis_totals_and_folder_summaries_reconcile() {
        let root = temp_dir("analysis_fixture");
        fs::write(root.join("a.txt"), "abc").unwrap();
        fs::write(root.join("loose.bin"), "12").unwrap();
        fs::create_dir(root.join("dir1")).unwrap();
        fs::create_dir(root.join("dir2")).unwrap();
        fs::write(root.join("dir1/x"), "0123456789").unwrap();
        fs::write(root.join("dir1/y"), "012345").unwrap();
        fs::write(root.join("dir2/z"), "1").unwrap();

        let out = analyze_run(&root);
        assert_eq!(out.files, 5);
        assert_eq!(out.bytes, 3 + 2 + 10 + 6 + 1);
        assert_eq!(out.dirs, 2);
        assert!(!out.partial);
        assert!(!out.cancelled);

        // folders sorted by bytes desc; disjoint subsets of the total
        assert_eq!(out.top_folders.len(), 2);
        assert_eq!(out.top_folders[0].name, "dir1");
        assert_eq!(
            (out.top_folders[0].files, out.top_folders[0].bytes),
            (2, 16)
        );
        assert_eq!(out.top_folders[1].name, "dir2");
        assert_eq!((out.top_folders[1].files, out.top_folders[1].bytes), (1, 1));
        let folder_bytes: u64 = out.top_folders.iter().map(|f| f.bytes).sum();
        let folder_files: u64 = out.top_folders.iter().map(|f| f.files).sum();
        // root-level loose files (a.txt + loose.bin = 5 bytes) are in
        // totals but belong to no folder row
        assert_eq!(folder_bytes + 5, out.bytes);
        assert_eq!(folder_files + 2, out.files);
        assert!(out.duration_ms < 60_000);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn analysis_of_empty_directory() {
        let root = temp_dir("analysis_empty");
        let out = analyze_run(&root);
        assert_eq!((out.files, out.dirs, out.bytes, out.skipped), (0, 0, 0, 0));
        assert!(out.top_folders.is_empty());
        assert!(!out.partial);
        assert!(!out.cancelled);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn analysis_partial_when_entries_are_skipped() {
        let root = temp_dir("analysis_partial");
        let guarded = root.join("guarded");
        fs::create_dir(&guarded).unwrap();
        fs::write(root.join("ok.txt"), "x").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&guarded, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(&guarded).is_ok() {
            let _ = fs::set_permissions(&guarded, fs::Permissions::from_mode(0o755));
            let _ = fs::remove_dir_all(&root);
            return;
        }

        let out = analyze_run(&root);
        assert!(out.partial);
        assert_eq!(out.skipped, 1);
        assert!(!out.cancelled);

        let _ = fs::set_permissions(&guarded, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn analysis_cancelled_is_distinct_from_partial() {
        let root = temp_dir("analysis_cancel");
        fs::write(root.join("a"), "x").unwrap();
        let cancel = AtomicBool::new(true);
        let out = analyze(&root, &cancel, |_, _| {});
        assert!(out.cancelled);
        assert!(!out.partial);
        assert_eq!(out.files, 0);
        let _ = fs::remove_dir_all(&root);
    }

    fn large_run(root: &Path, threshold: u64) -> LargeFileScan {
        let cancel = AtomicBool::new(false);
        find_large_files(root, threshold, &cancel, |_, _| {})
    }

    #[test]
    fn large_files_respect_threshold_and_sort_by_size_desc() {
        let root = temp_dir("large_fixture");
        fs::write(root.join("small.bin"), vec![b'a'; 10]).unwrap();
        fs::write(root.join("equal.txt"), vec![b'b'; 20]).unwrap();
        fs::write(root.join("big.dat"), vec![b'c'; 30]).unwrap();

        let out = large_run(&root, 20);
        assert!(!out.cancelled);
        assert!(!out.truncated);
        assert_eq!(out.threshold, 20);
        assert_eq!(out.scanned_files, 3);
        // at-or-above threshold only; sorted by size desc
        assert_eq!(out.files.len(), 2);
        assert_eq!(out.files[0].name, "big.dat");
        assert_eq!(out.files[0].size, 30);
        assert_eq!(out.files[1].name, "equal.txt");
        assert_eq!(out.files[1].size, 20);
        assert!(out.files[0].modified_ms.is_some());

        // scan is read-only: content untouched
        assert_eq!(fs::read(root.join("small.bin")).unwrap(), vec![b'a'; 10]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn large_files_fresh_scan_with_changed_threshold() {
        let root = temp_dir("large_thresholds");
        fs::write(root.join("a"), vec![b'a'; 5]).unwrap();
        fs::write(root.join("b"), vec![b'b'; 50]).unwrap();

        assert_eq!(large_run(&root, 1).files.len(), 2);
        assert_eq!(large_run(&root, 10).files.len(), 1);
        assert_eq!(large_run(&root, 100).files.len(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn large_files_cap_is_reported_as_truncated() {
        let root = temp_dir("large_cap");
        for i in 0..(LARGE_FILE_CAP + 10) {
            fs::write(root.join(format!("f{i:04}")), b"x").unwrap();
        }

        let out = large_run(&root, 0);
        assert!(out.truncated);
        assert_eq!(out.files.len(), LARGE_FILE_CAP);
        assert_eq!(out.scanned_files as usize, LARGE_FILE_CAP + 10);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn large_files_empty_and_cancelled_states() {
        let root = temp_dir("large_empty");
        let out = large_run(&root, 1024);
        assert!(out.files.is_empty());
        assert_eq!(out.scanned_files, 0);
        assert!(!out.cancelled);
        assert!(!out.partial);

        let cancel = AtomicBool::new(true);
        let out = find_large_files(&root, 0, &cancel, |_, _| {});
        assert!(out.cancelled);
        assert!(out.files.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    fn dup_run(root: &Path) -> DuplicateScan {
        let cancel = AtomicBool::new(false);
        find_duplicates(root, &cancel, |_, _| {})
    }

    #[test]
    fn duplicates_group_by_content_not_filename() {
        let root = temp_dir("dup_content");
        let content = b"hello world!!"; // 13 bytes
        fs::write(root.join("a.bin"), content).unwrap();
        fs::write(root.join("renamed.copy"), content).unwrap();
        fs::write(root.join("other.txt"), b"different!").unwrap();

        let out = dup_run(&root);
        assert!(!out.cancelled);
        assert!(!out.partial);
        assert_eq!(out.groups.len(), 1);
        let g = &out.groups[0];
        assert_eq!(g.size, 13);
        assert_eq!(g.files.len(), 2);
        let names: Vec<&str> = g.files.iter().map(|f| f.name.as_str()).collect();
        assert!(names.contains(&"a.bin"));
        assert!(names.contains(&"renamed.copy"));
        assert_eq!(g.redundant_bytes, 13);
        assert_eq!(out.redundant_bytes, 13);
        // read-only: contents untouched
        assert_eq!(fs::read(root.join("a.bin")).unwrap(), content);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn same_size_different_content_is_not_grouped() {
        let root = temp_dir("dup_samesize");
        fs::write(root.join("x.bin"), b"AAAAAAAAAA").unwrap();
        fs::write(root.join("y.bin"), b"BBBBBBBBBB").unwrap();

        let out = dup_run(&root);
        assert!(out.groups.is_empty());
        assert_eq!(out.redundant_bytes, 0);
        assert_eq!(out.scanned_files, 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_files_are_grouped_with_zero_redundancy() {
        let root = temp_dir("dup_empty");
        fs::write(root.join("e1"), b"").unwrap();
        fs::write(root.join("e2"), b"").unwrap();

        let out = dup_run(&root);
        assert_eq!(out.groups.len(), 1);
        assert_eq!(out.groups[0].size, 0);
        assert_eq!(out.groups[0].files.len(), 2);
        assert_eq!(out.groups[0].redundant_bytes, 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn large_duplicates_hash_across_chunks() {
        let root = temp_dir("dup_large");
        let content = vec![b'z'; 200_000]; // > 64 KiB chunk
        fs::write(root.join("l1"), &content).unwrap();
        fs::write(root.join("l2"), &content).unwrap();

        let out = dup_run(&root);
        assert_eq!(out.groups.len(), 1);
        assert_eq!(out.groups[0].size, 200_000);
        assert_eq!(out.groups[0].redundant_bytes, 200_000);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn multiple_groups_sort_by_redundancy_and_total_correctly() {
        let root = temp_dir("dup_multi");
        for name in ["g1a", "g1b", "g1c"] {
            fs::write(root.join(name), vec![b'1'; 10]).unwrap();
        }
        fs::write(root.join("g2a"), b"4444").unwrap();
        fs::write(root.join("g2b"), b"4444").unwrap();

        let out = dup_run(&root);
        assert_eq!(out.groups.len(), 2);
        // 3×10B → redundant 20; 2×4B → redundant 4; sorted desc
        assert_eq!(out.groups[0].redundant_bytes, 20);
        assert_eq!(out.groups[0].files.len(), 3);
        assert_eq!(out.groups[1].redundant_bytes, 4);
        assert_eq!(out.redundant_bytes, 24);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unreadable_candidate_is_skipped_and_never_grouped() {
        let root = temp_dir("dup_unreadable");
        fs::write(root.join("readable"), b"55555").unwrap();
        let locked = root.join("locked");
        fs::write(&locked, b"55555").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::File::open(&locked).is_ok() {
            // running as root: permissions do not apply, skip assertion
            let _ = fs::set_permissions(&locked, fs::Permissions::from_mode(0o644));
            let _ = fs::remove_dir_all(&root);
            return;
        }

        let out = dup_run(&root);
        assert!(out.partial);
        assert_eq!(out.skipped, 1);
        assert!(out.groups.is_empty());

        let _ = fs::set_permissions(&locked, fs::Permissions::from_mode(0o644));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn hash_file_reports_changed_unreadable_and_hashed() {
        let root = temp_dir("dup_hashunit");
        let path = root.join("f");
        fs::write(&path, b"12345").unwrap();

        assert!(matches!(hash_file(&path, 5), HashResult::Hashed(_)));
        // expected size no longer matches: changed between walk and hash
        assert!(matches!(hash_file(&path, 999), HashResult::Changed));
        // disappeared before hashing
        assert!(matches!(
            hash_file(&root.join("missing"), 5),
            HashResult::Unreadable
        ));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn duplicate_scan_cancelled_returns_no_groups() {
        let root = temp_dir("dup_cancel");
        fs::write(root.join("a"), b"same").unwrap();
        fs::write(root.join("b"), b"same").unwrap();
        let cancel = AtomicBool::new(true);
        let out = find_duplicates(&root, &cancel, |_, _| {});
        assert!(out.cancelled);
        assert!(out.groups.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn categories_cover_every_bucket_and_reconcile_with_totals() {
        let root = temp_dir("categories");
        // one file per bucket, sizes 1..9 bytes so ordering is strict
        fs::write(root.join("pic.PNG"), vec![b'1'; 9]).unwrap(); // uppercase → Images
        fs::write(root.join("vid.mp4"), vec![b'2'; 8]).unwrap();
        fs::write(root.join("aud.mp3"), vec![b'3'; 7]).unwrap();
        fs::write(root.join("doc.pdf"), vec![b'4'; 6]).unwrap();
        fs::write(root.join("arc.zip"), vec![b'5'; 5]).unwrap();
        fs::write(root.join("code.rs"), vec![b'6'; 4]).unwrap();
        fs::write(root.join("app.deb"), vec![b'7'; 3]).unwrap();
        fs::write(root.join("noext"), vec![b'8'; 2]).unwrap(); // extensionless
        fs::write(root.join("weird.xyzzy"), vec![b'9'; 1]).unwrap(); // unlisted

        let out = analyze_run(&root);
        let names: Vec<&str> = out.categories.iter().map(|c| c.name.as_str()).collect();
        for expected in [
            "Images",
            "Videos",
            "Audio",
            "Documents",
            "Archives",
            "Code",
            "Applications",
            "Unknown",
            "Other",
        ] {
            assert!(names.contains(&expected), "missing category {expected}");
        }
        // sorted by bytes desc: Images (9) first
        assert_eq!(out.categories[0].name, "Images");
        // every measured file in exactly one category; totals reconcile
        let cat_bytes: u64 = out.categories.iter().map(|c| c.bytes).sum();
        let cat_files: u64 = out.categories.iter().map(|c| c.files).sum();
        assert_eq!(cat_bytes, out.bytes);
        assert_eq!(cat_bytes, 9 + 8 + 7 + 6 + 5 + 4 + 3 + 2 + 1);
        assert_eq!(cat_files, out.files);
        assert_eq!(cat_files, 9);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn categories_empty_on_empty_directory() {
        let root = temp_dir("categories_empty");
        let out = analyze_run(&root);
        assert!(out.categories.is_empty());
        assert_eq!(out.bytes, 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn category_of_handles_extension_edge_cases() {
        assert_eq!(category_of(Path::new("/a/.gitignore")), "Unknown");
        assert_eq!(category_of(Path::new("/a/archive.tar.gz")), "Archives");
        assert_eq!(category_of(Path::new("/a/UPPER.JS")), "Code");
        assert_eq!(category_of(Path::new("/a/file")), "Unknown");
        assert_eq!(category_of(Path::new("/a/x.qqq")), "Other");
    }
}
