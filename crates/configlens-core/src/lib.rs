//! Semantic configuration diff engine for ConfigLens.
//!
//! This crate has no dependency on Tauri or any UI toolkit — it is the "headless"
//! core that parses YAML into an order-independent [`model::Value`] tree, computes
//! structural diffs (never textual ones), applies the `.configlens.yml` rules
//! engine and secret masking, and renders reports. The Tauri app in `src-tauri`
//! is a thin command layer over this crate.

pub mod diff;
pub mod model;
pub mod parse;
pub mod report;
pub mod rules;
pub mod secret;

pub use diff::{compare_folders, diff_documents};
pub use model::{CompareResult, CompareSummary, DiffEntry, DiffKind, FileComparison, FileStatus, Severity, Value};
pub use parse::{detect_helm_mode, list_yaml_files, parse_yaml_file, parse_yaml_str};
pub use report::{render_report, ReportFormat};
pub use rules::Rules;
