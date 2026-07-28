use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::Severity;

pub const RULES_FILE_NAME: &str = ".configlens.yml";

/// Parsed contents of a `.configlens.yml` rules file.
///
/// All lists use dot-notation YAML paths (e.g. `metadata.creationTimestamp`),
/// matched as either an exact path or an ancestor of a path (so `metadata`
/// alone would also match `metadata.creationTimestamp`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Rules {
    #[serde(default)]
    pub ignore: Vec<String>,
    #[serde(default)]
    pub critical: Vec<String>,
    #[serde(default)]
    pub warning: Vec<String>,
    /// Extra key-name substrings (not full paths) treated as secret, in addition
    /// to the built-in patterns in `secret.rs`.
    #[serde(default)]
    pub hidden: Vec<String>,
}

impl Rules {
    pub fn empty() -> Self {
        Rules::default()
    }

    pub fn from_yaml_str(s: &str) -> anyhow::Result<Self> {
        Ok(serde_yaml::from_str(s)?)
    }

    /// Looks for `.configlens.yml` directly inside `root` and loads it if present.
    /// Missing file is not an error — it just means "no rules".
    pub fn load_from_dir(root: &Path) -> anyhow::Result<Self> {
        let candidate = root.join(RULES_FILE_NAME);
        if candidate.is_file() {
            let content = std::fs::read_to_string(&candidate)?;
            Self::from_yaml_str(&content)
        } else {
            Ok(Self::empty())
        }
    }

    fn matches_any(path: &str, patterns: &[String]) -> bool {
        patterns
            .iter()
            .any(|p| path == p || path.starts_with(&format!("{p}.")) || path.starts_with(&format!("{p}[")))
    }

    pub fn is_ignored(&self, path: &str) -> bool {
        Self::matches_any(path, &self.ignore)
    }

    pub fn severity_for(&self, path: &str) -> Severity {
        if Self::matches_any(path, &self.critical) {
            Severity::Critical
        } else if Self::matches_any(path, &self.warning) {
            Severity::Warning
        } else {
            Severity::Info
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_example_from_spec() {
        let yaml = r#"
ignore:
  - metadata.creationTimestamp
  - metadata.uid

critical:
  - image.tag
  - namespace

warning:
  - replicas

hidden:
  - password
  - token
"#;
        let rules = Rules::from_yaml_str(yaml).unwrap();
        assert!(rules.is_ignored("metadata.creationTimestamp"));
        assert!(rules.is_ignored("metadata.uid"));
        assert!(!rules.is_ignored("metadata.name"));
        assert_eq!(rules.severity_for("image.tag"), Severity::Critical);
        assert_eq!(rules.severity_for("namespace"), Severity::Critical);
        assert_eq!(rules.severity_for("replicas"), Severity::Warning);
        assert_eq!(rules.severity_for("database.host"), Severity::Info);
        assert_eq!(rules.hidden, vec!["password".to_string(), "token".to_string()]);
    }

    #[test]
    fn ignore_matches_ancestor_paths() {
        let mut rules = Rules::empty();
        rules.ignore.push("metadata".to_string());
        assert!(rules.is_ignored("metadata.creationTimestamp"));
        assert!(rules.is_ignored("metadata"));
        assert!(!rules.is_ignored("metadatax.foo"));
    }
}
