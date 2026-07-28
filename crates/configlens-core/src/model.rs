use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A normalized, order-independent representation of a parsed config document.
///
/// Maps use `BTreeMap` so key order never affects equality or hashing — this is
/// what makes the diff engine semantic rather than textual. Numbers and strings
/// are kept as distinct variants (never coerced into one another) so that e.g.
/// `replicas: 2` and `replicas: "2"` are detected as a type mismatch, not treated
/// as equal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Sequence(Vec<Value>),
    Mapping(BTreeMap<String, Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Int(_) => "number",
            Value::Float(_) => "number",
            Value::String(_) => "string",
            Value::Sequence(_) => "list",
            Value::Mapping(_) => "map",
        }
    }

    /// Compact single-line rendering used in diff views and reports.
    pub fn render(&self) -> String {
        match self {
            Value::Null => "null".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::String(s) => s.clone(),
            Value::Sequence(items) => format!("[{} item(s)]", items.len()),
            Value::Mapping(map) => format!("{{{} key(s)}}", map.len()),
        }
    }

    pub fn as_mapping(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Mapping(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_sequence(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Sequence(s) => Some(s),
            _ => None,
        }
    }
}

impl From<serde_yaml::Value> for Value {
    fn from(v: serde_yaml::Value) -> Self {
        match v {
            serde_yaml::Value::Null => Value::Null,
            serde_yaml::Value::Bool(b) => Value::Bool(b),
            serde_yaml::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Value::Int(i)
                } else if let Some(f) = n.as_f64() {
                    Value::Float(f)
                } else {
                    Value::String(n.to_string())
                }
            }
            serde_yaml::Value::String(s) => Value::String(s),
            serde_yaml::Value::Sequence(seq) => {
                Value::Sequence(seq.into_iter().map(Value::from).collect())
            }
            serde_yaml::Value::Mapping(map) => {
                let mut out = BTreeMap::new();
                for (k, v) in map {
                    let key = match k {
                        serde_yaml::Value::String(s) => s,
                        other => serde_yaml::to_string(&other)
                            .unwrap_or_default()
                            .trim()
                            .to_string(),
                    };
                    out.insert(key, Value::from(v));
                }
                Value::Mapping(out)
            }
            // Tagged values (rare in plain config YAML) are flattened to their inner value.
            serde_yaml::Value::Tagged(tagged) => Value::from(tagged.value),
        }
    }
}

/// Status of a single file when comparing two folder trees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    Identical,
    Modified,
    Added,
    Removed,
}

/// Severity assigned to a diff entry, driven by the Rules Engine (`.configlens.yml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

/// The nature of a single semantic difference at a given YAML path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffKind {
    /// Key present on the left side (A) only.
    MissingInB,
    /// Key present on the right side (B) only.
    AddedInB,
    /// Same key, same type, different value.
    ValueChanged,
    /// Same key, different type (e.g. number vs string).
    TypeChanged,
}

/// A value as it should be displayed to the user — already secret-masked if applicable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayValue {
    pub type_name: String,
    pub rendered: String,
}

impl DisplayValue {
    pub fn from_value(value: &Value, masked: bool) -> Self {
        DisplayValue {
            type_name: value.type_name().to_string(),
            rendered: if masked {
                "********".to_string()
            } else {
                value.render()
            },
        }
    }
}

/// A single semantic difference at a specific dot-path within a file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffEntry {
    /// Dot-notation YAML path, e.g. `database.host` or `containers[0].image`.
    pub path: String,
    pub kind: DiffKind,
    pub severity: Severity,
    pub secret: bool,
    pub value_a: Option<DisplayValue>,
    pub value_b: Option<DisplayValue>,
}

/// The comparison outcome for a single relative file path.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileComparison {
    pub rel_path: String,
    pub status: FileStatus,
    pub diffs: Vec<DiffEntry>,
}

/// Aggregate counters shown in the summary row of the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompareSummary {
    pub identical: usize,
    pub modified: usize,
    pub added: usize,
    pub removed: usize,
}

/// Full result of comparing two folder trees (or two single files).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompareResult {
    pub label_a: String,
    pub label_b: String,
    pub summary: CompareSummary,
    pub files: Vec<FileComparison>,
    pub helm_mode: bool,
}
