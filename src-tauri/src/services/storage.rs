use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::UNIX_EPOCH;

/// One regular file discovered during a scan. Sizes are apparent
/// (logical) bytes from metadata — never contents.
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
}
