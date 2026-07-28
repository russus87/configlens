use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

/// A single named environment inside a Workspace, pointing at a local folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceEnvironment {
    pub name: String,
    pub path: String,
}

/// A named group of environments (e.g. "Payments": DEV, TEST, UAT, PREPROD, PROD)
/// that can be compared pairwise, ad hoc or via the alignment matrix.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub environments: Vec<WorkspaceEnvironment>,
}

fn workspaces_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("workspaces")
}

fn workspace_file(app_data_dir: &Path, id: &str) -> PathBuf {
    workspaces_dir(app_data_dir).join(format!("{id}.json"))
}

pub fn list(app_data_dir: &Path) -> AppResult<Vec<Workspace>> {
    let dir = workspaces_dir(app_data_dir);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let content = std::fs::read_to_string(&path)?;
        if let Ok(workspace) = serde_json::from_str::<Workspace>(&content) {
            out.push(workspace);
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

pub fn get(app_data_dir: &Path, id: &str) -> AppResult<Workspace> {
    let content = std::fs::read_to_string(workspace_file(app_data_dir, id))?;
    Ok(serde_json::from_str(&content).map_err(|e| anyhow::anyhow!(e))?)
}

pub fn save(app_data_dir: &Path, mut workspace: Workspace) -> AppResult<Workspace> {
    if workspace.id.trim().is_empty() {
        workspace.id = uuid::Uuid::new_v4().to_string();
    }
    let dir = workspaces_dir(app_data_dir);
    std::fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(&workspace).map_err(|e| anyhow::anyhow!(e))?;
    std::fs::write(workspace_file(app_data_dir, &workspace.id), json)?;
    Ok(workspace)
}

pub fn delete(app_data_dir: &Path, id: &str) -> AppResult<()> {
    let path = workspace_file(app_data_dir, id);
    if path.is_file() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}
