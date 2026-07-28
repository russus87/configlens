use std::path::Path;

use rayon::prelude::*;

use crate::model::{
    CompareResult, CompareSummary, DiffEntry, DiffKind, DisplayValue, FileComparison, FileStatus,
    Severity, Value,
};
use crate::parse::{detect_helm_mode, list_yaml_files, parse_yaml_file, resolve};
use crate::rules::Rules;
use crate::secret::is_secret_key;

/// Extracts the leaf key name from a dot-path, for secret-pattern matching.
/// `"database.password"` -> `"password"`, `"credentials[0].token"` -> `"token"`,
/// `"items[2]"` -> `"items"`.
fn path_leaf_key(path: &str) -> &str {
    let after_dot = path.rsplit('.').next().unwrap_or(path);
    after_dot.split('[').next().unwrap_or(after_dot)
}

fn join_path(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_string()
    } else {
        format!("{prefix}.{key}")
    }
}

fn index_path(prefix: &str, index: usize) -> String {
    format!("{prefix}[{index}]")
}

/// Recursively compares two normalized values under `path`, appending semantic
/// differences to `out`. Key order never matters — maps are compared by key set,
/// not by iteration order. A subtree present on only one side is reported once,
/// at the highest path where the divergence starts, rather than flattened leaf
/// by leaf.
fn diff_values(path: &str, a: Option<&Value>, b: Option<&Value>, rules: &Rules, out: &mut Vec<DiffEntry>) {
    if rules.is_ignored(path) {
        return;
    }

    match (a, b) {
        (None, None) => {}
        (Some(av), None) => out.push(make_entry(path, DiffKind::MissingInB, rules, Some(av), None)),
        (None, Some(bv)) => out.push(make_entry(path, DiffKind::AddedInB, rules, None, Some(bv))),
        (Some(av), Some(bv)) => match (av, bv) {
            (Value::Mapping(ma), Value::Mapping(mb)) => {
                let mut keys: Vec<&String> = ma.keys().chain(mb.keys()).collect();
                keys.sort();
                keys.dedup();
                for key in keys {
                    diff_values(&join_path(path, key), ma.get(key), mb.get(key), rules, out);
                }
            }
            (Value::Sequence(sa), Value::Sequence(sb)) => {
                let max_len = sa.len().max(sb.len());
                for i in 0..max_len {
                    diff_values(&index_path(path, i), sa.get(i), sb.get(i), rules, out);
                }
            }
            (x, y) if x.type_name() != y.type_name() => {
                out.push(make_entry(path, DiffKind::TypeChanged, rules, Some(x), Some(y)))
            }
            (x, y) if x == y => {}
            (x, y) => out.push(make_entry(path, DiffKind::ValueChanged, rules, Some(x), Some(y))),
        },
    }
}

fn make_entry(
    path: &str,
    kind: DiffKind,
    rules: &Rules,
    a: Option<&Value>,
    b: Option<&Value>,
) -> DiffEntry {
    let secret = is_secret_key(path_leaf_key(path), &rules.hidden);
    DiffEntry {
        path: path.to_string(),
        kind,
        severity: rules.severity_for(path),
        secret,
        value_a: a.map(|v| DisplayValue::from_value(v, secret)),
        value_b: b.map(|v| DisplayValue::from_value(v, secret)),
    }
}

/// Computes the semantic diff between two already-parsed documents.
pub fn diff_documents(a: &Value, b: &Value, rules: &Rules) -> Vec<DiffEntry> {
    let mut out = Vec::new();
    diff_values("", Some(a), Some(b), rules, &mut out);
    out
}

fn compare_single_file(
    root_a: &Path,
    root_b: &Path,
    rel_path: &str,
    in_a: bool,
    in_b: bool,
    rules: &Rules,
) -> FileComparison {
    match (in_a, in_b) {
        (true, false) => FileComparison {
            rel_path: rel_path.to_string(),
            status: FileStatus::Removed,
            diffs: Vec::new(),
        },
        (false, true) => FileComparison {
            rel_path: rel_path.to_string(),
            status: FileStatus::Added,
            diffs: Vec::new(),
        },
        (false, false) => unreachable!("rel_path must exist on at least one side"),
        (true, true) => {
            let parsed_a = parse_yaml_file(&resolve(root_a, rel_path));
            let parsed_b = parse_yaml_file(&resolve(root_b, rel_path));
            match (parsed_a, parsed_b) {
                (Ok(va), Ok(vb)) => {
                    let diffs = diff_documents(&va, &vb, rules);
                    let status = if diffs.is_empty() {
                        FileStatus::Identical
                    } else {
                        FileStatus::Modified
                    };
                    FileComparison { rel_path: rel_path.to_string(), status, diffs }
                }
                (a_res, b_res) => {
                    let mut diffs = Vec::new();
                    if let Err(e) = a_res {
                        diffs.push(parse_error_entry("A", &e));
                    }
                    if let Err(e) = b_res {
                        diffs.push(parse_error_entry("B", &e));
                    }
                    FileComparison { rel_path: rel_path.to_string(), status: FileStatus::Modified, diffs }
                }
            }
        }
    }
}

fn parse_error_entry(side: &str, err: &anyhow::Error) -> DiffEntry {
    DiffEntry {
        path: "(document)".to_string(),
        kind: DiffKind::ValueChanged,
        severity: Severity::Critical,
        secret: false,
        value_a: if side == "A" {
            Some(DisplayValue { type_name: "error".to_string(), rendered: format!("YAML non valido: {err}") })
        } else {
            None
        },
        value_b: if side == "B" {
            Some(DisplayValue { type_name: "error".to_string(), rendered: format!("YAML non valido: {err}") })
        } else {
            None
        },
    }
}

/// Compares every YAML file under two folder trees, in parallel via Rayon.
/// `label_a` / `label_b` are display labels only (e.g. "DEV" / "UAT").
pub fn compare_folders(
    root_a: &Path,
    root_b: &Path,
    label_a: &str,
    label_b: &str,
) -> anyhow::Result<CompareResult> {
    let rules = Rules::load_from_dir(root_a)
        .ok()
        .filter(|r| !r.ignore.is_empty() || !r.critical.is_empty() || !r.warning.is_empty() || !r.hidden.is_empty())
        .or_else(|| Rules::load_from_dir(root_b).ok())
        .unwrap_or_else(Rules::empty);

    let files_a = list_yaml_files(root_a)?;
    let files_b = list_yaml_files(root_b)?;

    let mut all_paths: Vec<String> = files_a.union(&files_b).cloned().collect();
    all_paths.sort();

    let mut files: Vec<FileComparison> = all_paths
        .par_iter()
        .map(|rel| {
            compare_single_file(
                root_a,
                root_b,
                rel,
                files_a.contains(rel),
                files_b.contains(rel),
                &rules,
            )
        })
        .collect();
    files.sort_by(|x, y| x.rel_path.cmp(&y.rel_path));

    let mut summary = CompareSummary::default();
    for f in &files {
        match f.status {
            FileStatus::Identical => summary.identical += 1,
            FileStatus::Modified => summary.modified += 1,
            FileStatus::Added => summary.added += 1,
            FileStatus::Removed => summary.removed += 1,
        }
    }

    Ok(CompareResult {
        label_a: label_a.to_string(),
        label_b: label_b.to_string(),
        summary,
        files,
        helm_mode: detect_helm_mode(root_a) || detect_helm_mode(root_b),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_yaml_str;
    use std::fs;
    use tempfile::tempdir;

    fn v(yaml: &str) -> Value {
        parse_yaml_str(yaml).unwrap()
    }

    #[test]
    fn reordered_keys_are_identical() {
        let a = v("database:\n  host: oracle\n  port: 1521\n");
        let b = v("database:\n  port: 1521\n  host: oracle\n");
        let diffs = diff_documents(&a, &b, &Rules::empty());
        assert!(diffs.is_empty(), "expected no diffs, got {diffs:?}");
    }

    #[test]
    fn type_mismatch_is_flagged_even_when_value_looks_equal() {
        let a = v("replicas: 2\n");
        let b = v("replicas: \"2\"\n");
        let diffs = diff_documents(&a, &b, &Rules::empty());
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].path, "replicas");
        assert_eq!(diffs[0].kind, DiffKind::TypeChanged);
    }

    #[test]
    fn missing_and_added_keys_are_reported() {
        let a = v("a: 1\nb: 2\n");
        let b = v("a: 1\nc: 3\n");
        let mut diffs = diff_documents(&a, &b, &Rules::empty());
        diffs.sort_by(|x, y| x.path.cmp(&y.path));
        assert_eq!(diffs.len(), 2);
        assert_eq!(diffs[0].path, "b");
        assert_eq!(diffs[0].kind, DiffKind::MissingInB);
        assert_eq!(diffs[1].path, "c");
        assert_eq!(diffs[1].kind, DiffKind::AddedInB);
    }

    #[test]
    fn value_changed_is_reported_with_both_values() {
        let a = v("database:\n  host: oracle-dev\n");
        let b = v("database:\n  host: oracle-prod\n");
        let diffs = diff_documents(&a, &b, &Rules::empty());
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].path, "database.host");
        assert_eq!(diffs[0].kind, DiffKind::ValueChanged);
        assert_eq!(diffs[0].value_a.as_ref().unwrap().rendered, "oracle-dev");
        assert_eq!(diffs[0].value_b.as_ref().unwrap().rendered, "oracle-prod");
    }

    #[test]
    fn ignored_path_produces_no_diff() {
        let a = v("metadata:\n  creationTimestamp: '2024-01-01'\n  name: demo\n");
        let b = v("metadata:\n  creationTimestamp: '2024-02-02'\n  name: demo\n");
        let mut rules = Rules::empty();
        rules.ignore.push("metadata.creationTimestamp".to_string());
        let diffs = diff_documents(&a, &b, &rules);
        assert!(diffs.is_empty(), "expected ignored path to produce no diff, got {diffs:?}");
    }

    #[test]
    fn secret_values_are_masked_but_change_is_still_reported() {
        let a = v("db:\n  password: hunter2\n");
        let b = v("db:\n  password: hunter3\n");
        let diffs = diff_documents(&a, &b, &Rules::empty());
        assert_eq!(diffs.len(), 1);
        assert!(diffs[0].secret);
        assert_eq!(diffs[0].value_a.as_ref().unwrap().rendered, "********");
        assert_eq!(diffs[0].value_b.as_ref().unwrap().rendered, "********");
        assert_eq!(diffs[0].kind, DiffKind::ValueChanged);
    }

    #[test]
    fn severity_from_rules_is_applied() {
        let a = v("replicas: 2\nimage:\n  tag: v1\n");
        let b = v("replicas: 3\nimage:\n  tag: v2\n");
        let mut rules = Rules::empty();
        rules.warning.push("replicas".to_string());
        rules.critical.push("image.tag".to_string());
        let mut diffs = diff_documents(&a, &b, &rules);
        diffs.sort_by(|x, y| x.path.cmp(&y.path));
        assert_eq!(diffs[0].path, "image.tag");
        assert_eq!(diffs[0].severity, Severity::Critical);
        assert_eq!(diffs[1].path, "replicas");
        assert_eq!(diffs[1].severity, Severity::Warning);
    }

    #[test]
    fn folder_level_status_classifies_added_removed_modified_identical() {
        let dir_a = tempdir().unwrap();
        let dir_b = tempdir().unwrap();

        fs::write(dir_a.path().join("same.yaml"), "a: 1\n").unwrap();
        fs::write(dir_b.path().join("same.yaml"), "a: 1\n").unwrap();

        fs::write(dir_a.path().join("changed.yaml"), "a: 1\n").unwrap();
        fs::write(dir_b.path().join("changed.yaml"), "a: 2\n").unwrap();

        fs::write(dir_b.path().join("new.yaml"), "a: 1\n").unwrap();
        fs::write(dir_a.path().join("gone.yaml"), "a: 1\n").unwrap();

        let result = compare_folders(dir_a.path(), dir_b.path(), "DEV", "UAT").unwrap();
        assert_eq!(result.summary.identical, 1);
        assert_eq!(result.summary.modified, 1);
        assert_eq!(result.summary.added, 1);
        assert_eq!(result.summary.removed, 1);
        assert!(!result.helm_mode);
    }

    #[test]
    fn helm_chart_is_detected_from_either_side() {
        let dir_a = tempdir().unwrap();
        let dir_b = tempdir().unwrap();
        fs::write(dir_a.path().join("Chart.yaml"), "name: demo\n").unwrap();
        fs::write(dir_a.path().join("values.yaml"), "a: 1\n").unwrap();
        fs::write(dir_b.path().join("values.yaml"), "a: 1\n").unwrap();

        let result = compare_folders(dir_a.path(), dir_b.path(), "DEV", "UAT").unwrap();
        assert!(result.helm_mode);
    }
}
