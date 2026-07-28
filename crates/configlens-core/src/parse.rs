use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::model::Value;
use crate::rules::RULES_FILE_NAME;

fn is_yaml_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("yaml") | Some("yml")
    )
}

/// Recursively lists YAML files under `root`, returned as paths relative to `root`
/// (using `/` as separator regardless of platform, for stable dot-path-adjacent
/// display and cross-platform comparison keys). `.configlens.yml` itself is
/// excluded since it's configuration for the tool, not a compared document.
pub fn list_yaml_files(root: &Path) -> anyhow::Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if !is_yaml_file(path) {
            continue;
        }
        if path.file_name().and_then(|n| n.to_str()) == Some(RULES_FILE_NAME) {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        out.insert(rel);
    }
    Ok(out)
}

/// Parses a single YAML file into the normalized [`Value`] tree.
pub fn parse_yaml_file(path: &Path) -> anyhow::Result<Value> {
    let content = std::fs::read_to_string(path)?;
    parse_yaml_str(&content)
}

pub fn parse_yaml_str(content: &str) -> anyhow::Result<Value> {
    let raw: serde_yaml::Value = serde_yaml::from_str(content)?;
    Ok(Value::from(raw))
}

/// A folder is treated as a Helm chart root if it directly contains `Chart.yaml`.
pub fn detect_helm_mode(root: &Path) -> bool {
    root.join("Chart.yaml").is_file()
}

pub fn resolve(root: &Path, rel_path: &str) -> PathBuf {
    root.join(rel_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn lists_only_yaml_files_and_skips_rules_file() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("values.yaml"), "a: 1").unwrap();
        fs::write(dir.path().join("notes.txt"), "hello").unwrap();
        fs::write(dir.path().join(RULES_FILE_NAME), "ignore: []").unwrap();
        fs::create_dir(dir.path().join("templates")).unwrap();
        fs::write(dir.path().join("templates/deployment.yaml"), "kind: Deployment").unwrap();

        let files = list_yaml_files(dir.path()).unwrap();
        assert_eq!(
            files,
            BTreeSet::from([
                "templates/deployment.yaml".to_string(),
                "values.yaml".to_string(),
            ])
        );
    }

    #[test]
    fn detects_helm_chart_root() {
        let dir = tempdir().unwrap();
        assert!(!detect_helm_mode(dir.path()));
        fs::write(dir.path().join("Chart.yaml"), "name: demo").unwrap();
        assert!(detect_helm_mode(dir.path()));
    }
}
