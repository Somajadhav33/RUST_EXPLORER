use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Bound for the package.json peek: a huge file may lose the React
/// label (truncated JSON fails to parse) — bounded beats unbounded.
const PACKAGE_JSON_PEEK: u64 = 1024 * 1024;

/// Read-only project-type detection from marker files in `dir` only.
/// Never recurses, never executes anything, never follows symlinks
/// beyond the marker itself. Multiple labels are allowed (full-stack).
pub fn detect(dir: &Path) -> Vec<String> {
    // Central rule table: (label, any-of marker files) — extend here.
    const MARKERS: &[(&str, &[&str])] = &[
        ("Rust", &["Cargo.toml"]),
        ("Bun", &["bun.lock", "bun.lockb"]),
        (
            "Next.js",
            &[
                "next.config.js",
                "next.config.ts",
                "next.config.mjs",
                "next.config.cjs",
            ],
        ),
        ("Python", &["pyproject.toml", "requirements.txt", "Pipfile"]),
        ("Go", &["go.mod"]),
        ("Maven", &["pom.xml"]),
        ("Gradle", &["build.gradle", "build.gradle.kts"]),
        (".NET", &[".sln", ".csproj"]),
    ];

    let mut labels = Vec::new();
    for (label, markers) in MARKERS {
        if markers.iter().any(|m| dir.join(m).is_file()) {
            labels.push((*label).to_string());
        }
    }

    // package.json alone proves Node.js only; React needs a declared
    // dependency, Next.js needs its own config file (above).
    let package_json = dir.join("package.json");
    if package_json.is_file() {
        labels.push("Node.js".to_string());
        if has_react_dependency(&package_json) {
            labels.push("React".to_string());
        }
    }

    labels
}

/// Bounded read + strict JSON parse of package.json; malformed or
/// unreadable files simply mean "no React detected".
fn has_react_dependency(package_json: &Path) -> bool {
    let Ok(file) = File::open(package_json) else {
        return false;
    };
    let mut buf = String::new();
    if file
        .take(PACKAGE_JSON_PEEK)
        .read_to_string(&mut buf)
        .is_err()
    {
        return false;
    }
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&buf) else {
        return false;
    };
    ["dependencies", "devDependencies", "peerDependencies"]
        .iter()
        .any(|key| {
            json.get(key)
                .and_then(|deps| deps.get("react"))
                .is_some_and(|v| !v.is_null())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rust_explorer_proj_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sorted(dir: &Path) -> Vec<String> {
        let mut v = detect(dir);
        v.sort();
        v
    }

    #[test]
    fn rust_project() {
        let dir = temp_dir("rust");
        fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
        assert_eq!(sorted(&dir), vec!["Rust"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn generic_node_project_is_not_react_or_next() {
        let dir = temp_dir("node");
        fs::write(
            dir.join("package.json"),
            r#"{"name":"x","dependencies":{"lodash":"1"}}"#,
        )
        .unwrap();
        assert_eq!(sorted(&dir), vec!["Node.js"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bun_project() {
        let dir = temp_dir("bun");
        fs::write(dir.join("bun.lock"), "{}").unwrap();
        fs::write(dir.join("package.json"), "{}").unwrap();
        assert_eq!(sorted(&dir), vec!["Bun", "Node.js"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn react_dependency_detected() {
        let dir = temp_dir("react");
        fs::write(
            dir.join("package.json"),
            r#"{"dependencies":{"react":"18.0.0"}}"#,
        )
        .unwrap();
        assert_eq!(sorted(&dir), vec!["Node.js", "React"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn react_in_dev_dependencies_detected() {
        let dir = temp_dir("react_dev");
        fs::write(
            dir.join("package.json"),
            r#"{"devDependencies":{"react":"19"}}"#,
        )
        .unwrap();
        assert_eq!(sorted(&dir), vec!["Node.js", "React"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn next_js_project() {
        let dir = temp_dir("next");
        fs::write(dir.join("next.config.ts"), "export default {}").unwrap();
        fs::write(
            dir.join("package.json"),
            r#"{"dependencies":{"react":"18"}}"#,
        )
        .unwrap();
        assert_eq!(sorted(&dir), vec!["Next.js", "Node.js", "React"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn language_markers_detected() {
        let cases: &[(&str, &str)] = &[
            ("pyproject.toml", "Python"),
            ("requirements.txt", "Python"),
            ("go.mod", "Go"),
            ("pom.xml", "Maven"),
            ("build.gradle.kts", "Gradle"),
            (".csproj", ".NET"),
        ];
        for (marker, label) in cases {
            let dir = temp_dir("marker");
            fs::write(dir.join(marker), "x").unwrap();
            assert_eq!(sorted(&dir), vec![(*label).to_string()], "marker {marker}");
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn full_stack_project_shows_multiple_labels() {
        let dir = temp_dir("fullstack");
        fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
        fs::write(
            dir.join("package.json"),
            r#"{"dependencies":{"react":"18"}}"#,
        )
        .unwrap();
        fs::write(dir.join("go.mod"), "module x\n").unwrap();
        assert_eq!(sorted(&dir), vec!["Go", "Node.js", "React", "Rust"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn directory_without_markers_has_no_labels() {
        let dir = temp_dir("empty");
        assert!(detect(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn malformed_package_json_is_node_only_not_a_crash() {
        let dir = temp_dir("malformed");
        fs::write(dir.join("package.json"), "{ not json at all").unwrap();
        assert_eq!(sorted(&dir), vec!["Node.js"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nested_directory_does_not_inherit_parent_markers() {
        let parent = temp_dir("parent_markers");
        fs::write(parent.join("Cargo.toml"), "[package]\n").unwrap();
        let child = parent.join("src/deep");
        fs::create_dir_all(&child).unwrap();
        assert!(detect(&child).is_empty());
        let _ = fs::remove_dir_all(&parent);
    }

    #[test]
    fn marker_named_like_config_but_a_directory_is_ignored() {
        let dir = temp_dir("dir_marker");
        fs::create_dir_all(dir.join("Cargo.toml")).unwrap();
        assert!(detect(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
