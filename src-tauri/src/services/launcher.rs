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

type Terminal = (&'static str, fn(&Path) -> Vec<OsString>);

const TERMINALS: &[Terminal] = &[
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

pub fn open_terminal(dir: &Path) -> Result<(), String> {
    let path_dirs = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    open_terminal_with(dir, TERMINALS, &path_dirs)
}

fn open_terminal_with(
    dir: &Path,
    terminals: &[Terminal],
    path_dirs: &[PathBuf],
) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }
    for (bin, args_for) in terminals {
        let Some(exe) = find_in_path(bin, path_dirs) else {
            continue;
        };
        let spawned = Command::new(&exe)
            .args(args_for(dir))
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = spawned {
            // reap the child when the terminal eventually exits
            thread::spawn(move || {
                let _ = child.wait();
            });
            return Ok(());
        }
        // launch failed (stale PATH entry, wrong arch): try the next one
    }
    let tried = terminals
        .iter()
        .map(|(bin, _)| *bin)
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "No supported terminal found (tried: {tried}). Install a terminal emulator."
    ))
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

        let terminals: &[Terminal] = &[("faketerm", args_none)];
        open_terminal_with(&target, terminals, &[bin.clone()]).unwrap();

        // the child is reaped on its own thread: poll briefly for output
        for _ in 0..50 {
            if record.exists() {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(20));
        }
        let got = fs::read_to_string(&record).unwrap_or_default();
        assert_eq!(got.trim(), target.to_string_lossy());

        let _ = fs::remove_dir_all(&bin);
        let _ = fs::remove_dir_all(&target);
        let _ = fs::remove_dir_all(&out);
    }
}
