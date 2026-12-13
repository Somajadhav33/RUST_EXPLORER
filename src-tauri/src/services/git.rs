use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::models::developer::GitStatus;

/// A slow or hung `git status` must not freeze anything: kill after this.
const GIT_TIMEOUT: Duration = Duration::from_secs(3);

/// Walk ancestors of `path` looking for a valid `.git` marker.
/// Bounded by the path depth (no disk-wide scan). A `.git` directory
/// counts only with a HEAD file; a `.git` file (worktree/linked) must
/// contain a `gitdir:` line whose target has a HEAD file — a random
/// folder named `.git` is not proof of a repository.
pub fn detect_repository(path: &Path) -> Option<PathBuf> {
    let mut current = Some(path);
    while let Some(dir) = current {
        let git = dir.join(".git");
        if git.is_dir() && git.join("HEAD").is_file() {
            return Some(dir.to_path_buf());
        }
        if git.is_file() && gitfile_target(&git).is_some_and(|t| t.join("HEAD").is_file()) {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}

/// Resolve the `gitdir:` pointer inside a `.git` file. The first line
/// only (bounded read — the file is untrusted input); relative targets
/// resolve against the `.git` file's directory per Git's rules.
fn gitfile_target(gitfile: &Path) -> Option<PathBuf> {
    let mut head = String::new();
    File::open(gitfile)
        .ok()?
        .take(4096)
        .read_to_string(&mut head)
        .ok()?;
    let target = head.lines().next()?.strip_prefix("gitdir:")?.trim();
    if target.is_empty() {
        return None;
    }
    let target = PathBuf::from(target);
    Some(if target.is_absolute() {
        target
    } else {
        gitfile.parent()?.join(target)
    })
}

enum RunError {
    Spawn(std::io::Error),
    Timeout,
}

struct GitOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

/// Run `git status --porcelain=v2 --branch` in `root` with an explicit
/// argument list (never a shell), bounded runtime, and pipe-draining
/// reader threads so a large status cannot deadlock the child.
fn run_git(root: &Path) -> Result<GitOutput, RunError> {
    let mut child = Command::new("git")
        .args(["status", "--porcelain=v2", "--branch"])
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(RunError::Spawn)?;

    let mut stdout_pipe = child.stdout.take().expect("piped stdout");
    let mut stderr_pipe = child.stderr.take().expect("piped stderr");
    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        buf
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        buf
    });

    let deadline = Instant::now() + GIT_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_thread.join();
                    let _ = err_thread.join();
                    return Err(RunError::Timeout);
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(RunError::Spawn(e));
            }
        }
    };

    let stdout = out_thread.join().unwrap_or_default();
    let stderr = err_thread.join().unwrap_or_default();
    Ok(GitOutput {
        success: status.success(),
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// First line only, trimmed and length-capped: stderr must not leak
/// environment detail or grow without bound.
fn sanitize_stderr(stderr: &str) -> String {
    stderr
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .chars()
        .take(200)
        .collect()
}

/// Parse `git status --porcelain=v2 --branch` output. Machine-readable
/// format only — never human-formatted tables.
pub fn parse_status(stdout: &str) -> GitStatus {
    let mut branch = None;
    let mut detached = false;
    let mut oid = None;
    let mut staged = 0usize;
    let mut modified = 0usize;
    let mut untracked = 0usize;
    let mut entries = 0usize;

    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("# branch.head ") {
            if rest == "(detached)" {
                detached = true;
            } else {
                branch = Some(rest.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("# branch.oid ") {
            if rest != "(initial)" {
                oid = Some(rest.chars().take(12).collect());
            }
        } else if line.starts_with("? ") {
            untracked += 1;
            entries += 1;
        } else if line.len() > 3
            && (line.starts_with("1 ") || line.starts_with("2 ") || line.starts_with("u "))
        {
            // 1/2/u entries: bytes 2..4 are the XY status pair;
            // X = index (staged), Y = worktree (modified), '.' = unchanged
            let xy = &line[2..4];
            let x = xy.as_bytes()[0];
            let y = xy.as_bytes()[1];
            entries += 1;
            if x != b'.' {
                staged += 1;
            }
            if y != b'.' {
                modified += 1;
            }
        }
    }

    GitStatus {
        available: true,
        branch,
        detached,
        oid,
        clean: entries == 0,
        staged,
        modified,
        untracked,
        error: None,
    }
}

/// Read-only status for the repository rooted at (or above) `root`.
/// Never panics; every failure maps to a typed state.
pub fn status(root: &Path) -> GitStatus {
    match run_git(root) {
        Err(RunError::Spawn(e)) if e.kind() == ErrorKind::NotFound => {
            GitStatus::failed(false, None)
        }
        Err(RunError::Spawn(e)) => GitStatus::failed(
            true,
            Some(format!(
                "Cannot run git: {}",
                sanitize_stderr(&e.to_string())
            )),
        ),
        Err(RunError::Timeout) => GitStatus::failed(true, Some("Git status timed out".to_string())),
        Ok(out) if !out.success => GitStatus::failed(
            true,
            Some(sanitize_stderr(&out.stderr)).filter(|s| !s.is_empty()),
        ),
        Ok(out) => parse_status(&out.stdout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rust_explorer_git_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn detects_repository_root() {
        let dir = temp_dir("root");
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        assert_eq!(detect_repository(&dir), Some(dir.clone()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_from_nested_directory() {
        let dir = temp_dir("nested");
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        let sub = dir.join("a/b");
        fs::create_dir_all(&sub).unwrap();
        assert_eq!(detect_repository(&sub), Some(dir.clone()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_repository_reports_none() {
        let dir = temp_dir("plain");
        assert_eq!(detect_repository(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn random_git_folder_without_head_is_not_a_repository() {
        let dir = temp_dir("fake");
        fs::create_dir_all(dir.join(".git")).unwrap();
        assert_eq!(detect_repository(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn linked_git_file_with_absolute_target() {
        let dir = temp_dir("linked");
        let gitdir = dir.join("realgit");
        fs::create_dir_all(&gitdir).unwrap();
        fs::write(gitdir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(dir.join(".git"), format!("gitdir: {}\n", gitdir.display())).unwrap();
        assert_eq!(detect_repository(&dir), Some(dir.clone()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn linked_git_file_with_relative_target() {
        let dir = temp_dir("linked_rel");
        let gitdir = dir.join("meta/worktrees/feature");
        fs::create_dir_all(&gitdir).unwrap();
        fs::write(gitdir.join("HEAD"), "ref: refs/heads/feature\n").unwrap();
        fs::write(dir.join(".git"), "gitdir: meta/worktrees/feature\n").unwrap();
        assert_eq!(detect_repository(&dir), Some(dir.clone()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn garbage_git_file_is_not_a_repository() {
        let dir = temp_dir("garbage");
        fs::write(dir.join(".git"), "this is not a gitdir pointer\n").unwrap();
        assert_eq!(detect_repository(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dangling_gitdir_pointer_is_not_a_repository() {
        let dir = temp_dir("dangling");
        fs::write(dir.join(".git"), "gitdir: /nowhere/at/all\n").unwrap();
        assert_eq!(detect_repository(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_branch_and_clean_tree() {
        let out = "# branch.oid 1234567890abcdef1234567890abcdef12345678\n\
                   # branch.head main\n\
                   # branch.upstream origin/main\n\
                   # branch.ab +0 -0\n";
        let s = parse_status(out);
        assert_eq!(s.branch.as_deref(), Some("main"));
        assert_eq!(s.oid.as_deref(), Some("1234567890ab"));
        assert!(!s.detached);
        assert!(s.clean);
        assert!(s.error.is_none());
    }

    #[test]
    fn parses_detached_head() {
        let out =
            "# branch.oid abcdef1234567890abcdef1234567890abcdef12\n# branch.head (detached)\n";
        let s = parse_status(out);
        assert!(s.detached);
        assert_eq!(s.branch, None);
        assert_eq!(s.oid.as_deref(), Some("abcdef123456"));
    }

    #[test]
    fn parses_initial_repository_without_commits() {
        let out = "# branch.oid (initial)\n# branch.head master\n";
        let s = parse_status(out);
        assert_eq!(s.branch.as_deref(), Some("master"));
        assert_eq!(s.oid, None);
        assert!(s.clean);
    }

    #[test]
    fn distinguishes_staged_modified_and_untracked() {
        let out = "# branch.oid 1111111111111111111111111111111111111111\n\
                   # branch.head main\n\
                   1 M. N... 100644 100644 100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb staged.txt\n\
                   1 .M N... 100644 100644 100644 cccccccccccccccccccccccccccccccccccccccc dddddddddddddddddddddddddddddddddddddddd modified.txt\n\
                   1 MM N... 100644 100644 100644 eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee ffffffffffffffffffffffffffffffffffffffff both.txt\n\
                   ? untracked.txt\n";
        let s = parse_status(out);
        assert!(!s.clean);
        assert_eq!(s.staged, 2); // staged.txt + both.txt
        assert_eq!(s.modified, 2); // modified.txt + both.txt
        assert_eq!(s.untracked, 1);
    }

    fn git_available() -> bool {
        Command::new("git")
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn init_repo(tag: &str) -> PathBuf {
        let dir = temp_dir(tag);
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&dir)
                .status()
                .unwrap()
                .success()
        );
        dir
    }

    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }

    #[test]
    fn real_repository_status_clean_then_dirty() {
        if !git_available() {
            return;
        }
        let dir = init_repo("status_clean");
        fs::write(dir.join("a.txt"), "one\n").unwrap();
        git(
            &dir,
            &["-c", "user.email=t@t", "-c", "user.name=t", "add", "a.txt"],
        );
        git(
            &dir,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "init",
            ],
        );

        let clean = status(&dir);
        assert!(clean.available);
        assert!(clean.error.is_none(), "error: {:?}", clean.error);
        assert!(clean.clean);
        assert_eq!(clean.untracked, 0);

        // staged new file + unstaged modification + untracked file
        fs::write(dir.join("b.txt"), "two\n").unwrap();
        git(&dir, &["add", "b.txt"]);
        fs::write(dir.join("a.txt"), "one\ntwo\n").unwrap();
        fs::write(dir.join("c.txt"), "three\n").unwrap();

        let dirty = status(&dir);
        assert_eq!(dirty.staged, 1);
        assert_eq!(dirty.modified, 1);
        assert_eq!(dirty.untracked, 1);
        assert!(!dirty.clean);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn real_repository_detached_head() {
        if !git_available() {
            return;
        }
        let dir = init_repo("status_detached");
        fs::write(dir.join("a.txt"), "x\n").unwrap();
        git(
            &dir,
            &["-c", "user.email=t@t", "-c", "user.name=t", "add", "."],
        );
        git(
            &dir,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "c",
            ],
        );
        git(&dir, &["checkout", "-q", "--detach", "HEAD"]);

        let s = status(&dir);
        assert!(s.detached);
        assert_eq!(s.branch, None);
        assert!(s.clean);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn real_repository_no_commits_yet() {
        if !git_available() {
            return;
        }
        let dir = init_repo("status_initial");
        let s = status(&dir);
        assert!(s.available, "error: {:?}", s.error);
        assert_eq!(s.oid, None);
        assert!(s.branch.is_some());

        let _ = fs::remove_dir_all(&dir);
    }
}
