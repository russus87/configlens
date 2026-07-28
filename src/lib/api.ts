import { invoke } from "@tauri-apps/api/core";
import type { CompareResult, Matrix, ReportFormat, Rules, Workspace, WorkspaceEnvironment } from "./types";

export function pickFolder(): Promise<string | null> {
  return invoke("pick_folder");
}

export function detectHelm(path: string): Promise<boolean> {
  return invoke("detect_helm", { path });
}

export function compareFolders(
  pathA: string,
  labelA: string,
  pathB: string,
  labelB: string,
): Promise<CompareResult> {
  return invoke("compare_folders", { pathA, labelA, pathB, labelB });
}

export function exportReport(result: CompareResult, format: ReportFormat, destPath: string): Promise<void> {
  return invoke("export_report", { result, format, destPath });
}

export function loadRules(path: string): Promise<Rules> {
  return invoke("load_rules", { path });
}

export function saveRules(path: string, rules: Rules): Promise<void> {
  return invoke("save_rules", { path, rules });
}

export function listWorkspaces(): Promise<Workspace[]> {
  return invoke("list_workspaces");
}

export function getWorkspace(id: string): Promise<Workspace> {
  return invoke("get_workspace", { id });
}

export function saveWorkspace(workspace: Workspace): Promise<Workspace> {
  return invoke("save_workspace", { workspace });
}

export function deleteWorkspace(id: string): Promise<void> {
  return invoke("delete_workspace", { id });
}

export function computeMatrix(environments: WorkspaceEnvironment[]): Promise<Matrix> {
  return invoke("compute_matrix", { environments });
}
