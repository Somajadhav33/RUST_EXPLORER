use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

/// Known Linux terminals: (executable, extra args for the cwd).
/// `args_none` terminals inherit the working directory; the rest take
/// an explicit per-terminal flag — always an argument list, never a
/// shell string. Extend the table to support more terminals.
fn args_none(_: &Path) -> Vec<OsString> {
    vec![]
}

fn args_working_dir(dir: &Path) -> Vec<OsString> {
    let mut arg = OsString::from("--working-directory=");
    arg.push(dir.as_os_str());
    vec![arg]
}

fn args_konsole(dir: &Path) -> Vec<OsString> {
    let mut workdir = OsString::from("workdir=");
    workdir.push(dir.as_os_str());
    vec!["-p".into(), workdir]
}

fn args_path(path: &Path) -> Vec<OsString> {
    vec![path.as_os_str().into()]
}

type Launcher = (&'static str, fn(&Path) -> Vec<OsString>);

/// Known Linux terminals: (executable, extra args for the cwd).
/// `args_none` terminals inherit the working directory; the rest take
/// an explicit per-terminal flag — always an argument list, never a
/// shell string. Extend the table to support more terminals.
const TERMINALS: &[Launcher] = &[
    ("x-terminal-emulator", args_none),
    ("kgx", args_none),
    ("gnome-terminal", args_working_dir),
    ("konsole", args_konsole),
    ("xfce4-terminal", args_working_dir),
    ("tilix", args_working_dir),
    ("alacritty", args_none),
    ("kitty", args_none),
    ("foot", args_none),
    ("xterm", args_none),
];

/// Known editors: (executable, args). Opens the current directory as
/// a workspace. VSCodium (`codium`) is the initial target; `editor` is
/// the generic update-alternatives command. No silent xdg-open
/// fallback — if none is installed the caller gets a clear error.
const EDITORS: &[Launcher] = &[
    ("codium", args_path),
    ("code", args_path),
    ("cursor", args_path),
    ("zed", args_path),
    ("subl", args_path),
    ("sublime_text", args_path),
    ("editor", args_path),
];

pub fn open_terminal(dir: &Path) -> Result<(), String> {
    let path_dirs = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    open_terminal_with(dir, TERMINALS, &path_dirs)
}

fn open_terminal_with(
    dir: &Path,
    terminals: &[Launcher],
    path_dirs: &[PathBuf],
) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    spawn_first(terminals, dir, dir, path_dirs).map_err(|detail| {
        format!(
            "No supported terminal found (tried: {}). Install a terminal emulator. ({detail})",
            tried_names(terminals)
        )
    })
}

pub fn open_editor(file: &Path) -> Result<(), String> {
    let path_dirs = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    open_editor_with(file, EDITORS, &path_dirs)
}

fn open_editor_with(dir: &Path, editors: &[Launcher], path_dirs: &[PathBuf]) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    spawn_first(editors, dir, dir, path_dirs).map_err(|detail| {
        format!(
            "No supported editor found (tried: {}). Install an editor. ({detail})",
            tried_names(editors)
        )
    })
}

fn tried_names(table: &[Launcher]) -> String {
    table
        .iter()
        .map(|(bin, _)| *bin)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Try each (binary, args-for-target) until one spawns; the child is
/// reaped on its own thread. `cwd` is the working directory to launch
/// with (terminal: the directory itself, editor: the file's parent).
fn spawn_first(
    table: &[Launcher],
    target: &Path,
    cwd: &Path,
    path_dirs: &[PathBuf],
) -> Result<(), String> {
    let mut detail = String::new();
    for (bin, args_for) in table {
        let Some(exe) = find_in_path(bin, path_dirs) else {
            detail = format!("{bin}: not found in search path");
            continue;
        };
        match spawn_launch(&exe, args_for(target), cwd) {
            Ok(mut child) => {
                thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(e) => detail = format!("{bin}: {e}"),
        }
    }
    Err(detail)
}

/// Spawn an already-discovered executable with an explicit argument
/// list. ETXTBSY (file momentarily open for write elsewhere) is
/// transient: retry once after a short pause.
fn spawn_launch(
    exe: &Path,
    args: Vec<OsString>,
    cwd: &Path,
) -> std::io::Result<std::process::Child> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match cmd.spawn() {
        Err(e) if e.raw_os_error() == Some(26) => {
            thread::sleep(std::time::Duration::from_millis(50));
            cmd.spawn()
        }
        other => other,
    }
}

/// Locate `name` in the given search directories; must be a file with
/// at least one execute bit (unix). Pure so tests can control the PATH.
fn find_in_path(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(name)).find(|p| is_executable(p))
}

fn is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rust_explorer_term_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_exec(dir: &Path, name: &str, script: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn finds_executable_and_skips_others() {
        let bin = temp_dir("bin");
        make_exec(&bin, "myterm", "#!/bin/sh\nexit 0\n");
        fs::write(bin.join("not_exec"), "#!/bin/sh\n").unwrap();
        assert_eq!(
            find_in_path("myterm", &[bin.clone()]),
            Some(bin.join("myterm"))
        );
        assert_eq!(find_in_path("not_exec", &[bin.clone()]), None);
        assert_eq!(find_in_path("missing", &[bin.clone()]), None);
        let _ = fs::remove_dir_all(&bin);
    }

    #[test]
    fn working_directory_arguments_are_lossless() {
        let dir = Path::new("/tmp/dir with spaces & symbols");
        let args = args_working_dir(dir);
        assert_eq!(args.len(), 1);
        assert_eq!(
            args[0],
            OsString::from("--working-directory=/tmp/dir with spaces & symbols")
        );
        let kargs = args_konsole(dir);
        assert_eq!(kargs[0], OsString::from("-p"));
        assert_eq!(
            kargs[1],
            OsString::from("workdir=/tmp/dir with spaces & symbols")
        );
    }

    #[test]
    fn missing_directory_is_a_clear_error() {
        let result = open_terminal_with(Path::new("/definitely/not/here"), &[], &[]);
        assert!(result.unwrap_err().contains("Not a directory"));
    }

    #[test]
    fn no_terminals_available_is_a_clear_error() {
        let dir = temp_dir("empty_path");
        let result = open_terminal_with(&dir, TERMINALS, &[]);
        let err = result.unwrap_err();
        assert!(err.contains("No supported terminal found"));
        assert!(err.contains("x-terminal-emulator"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn launches_terminal_with_the_intended_directory() {
        let bin = temp_dir("fakebin");
        let target = temp_dir("my target dir"); // spaces on purpose
        let out = temp_dir("out");
        let record = out.join("pwd.txt");
        let script = format!("#!/bin/sh\npwd > '{}'\n", record.display());
        make_exec(&bin, "faketerm", &script);

        let terminals: &[Launcher] = &[("faketerm", args_none)];
        open_terminal_with(&target, terminals, &[bin.clone()]).unwrap();

        // the shell truncates the file before writing: poll for content
        let mut got = String::new();
        for _ in 0..100 {
            got = fs::read_to_string(&record).unwrap_or_default();
            if !got.is_empty() {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(
            !got.is_empty(),
            "terminal did not record its working directory in time"
        );
        assert_eq!(got.trim(), target.to_string_lossy());

        let _ = fs::remove_dir_all(&bin);
        let _ = fs::remove_dir_all(&target);
        let _ = fs::remove_dir_all(&out);
    }

    #[test]
    fn missing_directory_for_editor_is_a_clear_error() {
        let result = open_editor_with(Path::new("/definitely/not/here"), &[], &[]);
        assert!(result.unwrap_err().contains("Not a directory"));
    }

    #[test]
    fn no_editors_available_is_a_clear_error_not_a_default_open() {
        let dir = temp_dir("editor_target");
        let err = open_editor_with(&dir, EDITORS, &[]).unwrap_err();
        assert!(err.contains("No supported editor found"));
        assert!(err.contains("codium"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn launches_editor_with_the_current_directory() {
        let bin = temp_dir("fakebin_editor");
        let target = temp_dir("my project dir"); // spaces on purpose
        let out = temp_dir("out_editor");
        let record = out.join("args.txt");
        // record argv[1] and the working directory the editor received
        let script = format!(
            "#!/bin/sh\n{{ printf '%s\\n' \"$1\"; pwd; }} > '{}'\n",
            record.display()
        );
        make_exec(&bin, "fakeeditor", &script);

        let editors: &[Launcher] = &[("fakeeditor", args_path)];
        open_editor_with(&target, editors, &[bin.clone()]).unwrap();

        // the shell truncates the file before writing: poll for content
        let mut lines = String::new();
        for _ in 0..100 {
            lines = fs::read_to_string(&record).unwrap_or_default();
            if lines.lines().count() >= 2 {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(
            lines.lines().count() >= 2,
            "editor did not record its arguments in time"
        );
        let mut it = lines.lines();
        assert_eq!(it.next(), Some(target.to_string_lossy().as_ref()));
        assert_eq!(it.next(), Some(target.to_string_lossy().as_ref()));

        let _ = fs::remove_dir_all(&bin);
        let _ = fs::remove_dir_all(&target);
        let _ = fs::remove_dir_all(&out);
    }
}
