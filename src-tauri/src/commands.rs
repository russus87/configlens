use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use configlens_core::{compare_folders as core_compare_folders, render_report, CompareResult, ReportFormat, Rules};

use crate::error::{AppError, AppResult};
use crate::matrix::{self, Matrix};
use crate::workspace::{self, Workspace, WorkspaceEnvironment};

fn app_data_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::from(anyhow::anyhow!(e)))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Opens the native folder picker and returns the chosen path, or `None` if the
/// user cancelled. Used by the "Browse..." buttons in Quick Compare and Workspace.
#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> AppResult<Option<String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let picked = rx
        .recv()
        .map_err(|e| AppError::from(anyhow::anyhow!(e)))?;
    Ok(picked.map(|p| p.to_string()))
}

#[tauri::command]
pub fn detect_helm(path: String) -> bool {
    configlens_core::detect_helm_mode(Path::new(&path))
}

/// Runs a full semantic comparison between two folders (Quick Compare, or a
/// single pair drilled into from the Workspace matrix).
#[tauri::command]
pub fn compare_folders(
    path_a: String,
    label_a: String,
    path_b: String,
    label_b: String,
) -> AppResult<CompareResult> {
    Ok(core_compare_folders(
        Path::new(&path_a),
        Path::new(&path_b),
        &label_a,
        &label_b,
    )?)
}

/// Exports an already-computed comparison result (exactly what the user is
/// looking at, including active Secret Mode masking) to disk.
#[tauri::command]
pub fn export_report(result: CompareResult, format: String, dest_path: String) -> AppResult<()> {
    let fmt = match format.as_str() {
        "html" => ReportFormat::Html,
        "markdown" | "md" => ReportFormat::Markdown,
        "json" => ReportFormat::Json,
        other => return Err(AppError::from(anyhow::anyhow!("formato report sconosciuto: {other}"))),
    };
    let content = render_report(&result, fmt)?;
    std::fs::write(dest_path, content)?;
    Ok(())
}

#[tauri::command]
pub fn load_rules(path: String) -> AppResult<Rules> {
    Ok(Rules::load_from_dir(Path::new(&path))?)
}

#[tauri::command]
pub fn save_rules(path: String, rules: Rules) -> AppResult<()> {
    let yaml = serde_yaml::to_string(&rules).map_err(|e| AppError::from(anyhow::anyhow!(e)))?;
    std::fs::write(Path::new(&path).join(".configlens.yml"), yaml)?;
    Ok(())
}

#[tauri::command]
pub fn list_workspaces(app: AppHandle) -> AppResult<Vec<Workspace>> {
    workspace::list(&app_data_dir(&app)?)
}

#[tauri::command]
pub fn get_workspace(app: AppHandle, id: String) -> AppResult<Workspace> {
    workspace::get(&app_data_dir(&app)?, &id)
}

#[tauri::command]
pub fn save_workspace(app: AppHandle, workspace: Workspace) -> AppResult<Workspace> {
    workspace::save(&app_data_dir(&app)?, workspace)
}

#[tauri::command]
pub fn delete_workspace(app: AppHandle, id: String) -> AppResult<()> {
    workspace::delete(&app_data_dir(&app)?, &id)
}

/// Computes the pairwise alignment matrix for every environment in a workspace.
#[tauri::command]
pub fn compute_matrix(environments: Vec<WorkspaceEnvironment>) -> AppResult<Matrix> {
    matrix::compute(&environments)
}
