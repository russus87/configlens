use std::path::Path;

use serde::{Deserialize, Serialize};

use configlens_core::{compare_folders, CompareSummary, Severity};

use crate::error::AppResult;
use crate::workspace::WorkspaceEnvironment;

/// The alignment status of one environment pair, driven by the highest severity
/// found among its differences — this is what colors a matrix cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlignmentStatus {
    Aligned,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixCell {
    pub env_a: String,
    pub env_b: String,
    pub summary: CompareSummary,
    pub status: AlignmentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Matrix {
    pub environments: Vec<String>,
    /// One entry per unordered pair (env_a, env_b), env_a always before env_b in
    /// the `environments` list order. The frontend mirrors this across the
    /// diagonal to render a full grid.
    pub cells: Vec<MatrixCell>,
}

fn status_for(summary: &CompareSummary, highest_severity: Option<Severity>) -> AlignmentStatus {
    if summary.modified == 0 && summary.added == 0 && summary.removed == 0 {
        return AlignmentStatus::Aligned;
    }
    match highest_severity {
        Some(Severity::Critical) => AlignmentStatus::Critical,
        _ if summary.added > 0 || summary.removed > 0 => AlignmentStatus::Warning,
        Some(Severity::Warning) => AlignmentStatus::Warning,
        _ => AlignmentStatus::Warning,
    }
}

/// Computes the full pairwise alignment matrix for a workspace's environments.
/// Each pair runs a full semantic folder comparison (itself Rayon-parallelized
/// across files), so this scales the same way Quick Compare does.
pub fn compute(environments: &[WorkspaceEnvironment]) -> AppResult<Matrix> {
    let mut cells = Vec::new();
    for i in 0..environments.len() {
        for j in (i + 1)..environments.len() {
            let a = &environments[i];
            let b = &environments[j];
            let result = compare_folders(Path::new(&a.path), Path::new(&b.path), &a.name, &b.name)?;
            let highest_severity = result
                .files
                .iter()
                .flat_map(|f| f.diffs.iter())
                .map(|d| d.severity)
                .max();
            cells.push(MatrixCell {
                env_a: a.name.clone(),
                env_b: b.name.clone(),
                status: status_for(&result.summary, highest_severity),
                summary: result.summary,
            });
        }
    }
    Ok(Matrix {
        environments: environments.iter().map(|e| e.name.clone()).collect(),
        cells,
    })
}
