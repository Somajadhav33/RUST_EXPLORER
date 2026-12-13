use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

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
}
