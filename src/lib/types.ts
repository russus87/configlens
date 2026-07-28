export type Severity = "info" | "warning" | "critical";

export type DiffKind = "missing_in_b" | "added_in_b" | "value_changed" | "type_changed";

export type FileStatus = "identical" | "modified" | "added" | "removed";

export interface DisplayValue {
  typeName: string;
  rendered: string;
}

export interface DiffEntry {
  path: string;
  kind: DiffKind;
  severity: Severity;
  secret: boolean;
  valueA: DisplayValue | null;
  valueB: DisplayValue | null;
}

export interface FileComparison {
  relPath: string;
  status: FileStatus;
  diffs: DiffEntry[];
}

export interface CompareSummary {
  identical: number;
  modified: number;
  added: number;
  removed: number;
}

export interface CompareResult {
  labelA: string;
  labelB: string;
  summary: CompareSummary;
  files: FileComparison[];
  helmMode: boolean;
}

export interface Rules {
  ignore: string[];
  critical: string[];
  warning: string[];
  hidden: string[];
}

export interface WorkspaceEnvironment {
  name: string;
  path: string;
}

export interface Workspace {
  id: string;
  name: string;
  environments: WorkspaceEnvironment[];
}

export type AlignmentStatus = "aligned" | "warning" | "critical";

export interface MatrixCell {
  envA: string;
  envB: string;
  summary: CompareSummary;
  status: AlignmentStatus;
}

export interface Matrix {
  environments: string[];
  cells: MatrixCell[];
}

export type ReportFormat = "html" | "markdown" | "json";
