import { useEffect, useState } from "react";
import { Check, Download, Minus, Plus, TriangleAlert } from "lucide-react";
import { StatCard } from "@/components/app/stat-card";
import { FileTree } from "@/components/app/file-tree";
import { DiffView } from "@/components/app/diff-view";
import { Badge } from "@/components/ui/badge";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Button } from "@/components/ui/button";
import { exportReport } from "@/lib/api";
import type { CompareResult, ReportFormat } from "@/lib/types";

interface ComparisonResultProps {
  result: CompareResult;
}

export function ComparisonResultView({ result }: ComparisonResultProps) {
  const firstModified = result.files.find((f) => f.status === "modified");
  const [selectedPath, setSelectedPath] = useState<string | null>(firstModified?.relPath ?? null);

  useEffect(() => {
    setSelectedPath(firstModified?.relPath ?? null);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [result]);

  const selectedFile = result.files.find((f) => f.relPath === selectedPath) ?? null;

  async function handleExport(format: ReportFormat) {
    const ext = format === "markdown" ? "md" : format;
    const suggested = `configlens-report-${result.labelA}-vs-${result.labelB}.${ext}`.replace(/\s+/g, "-");
    const { save } = await import("@tauri-apps/plugin-dialog");
    const destPath = await save({ defaultPath: suggested });
    if (!destPath) return;
    await exportReport(result, format, destPath);
  }

  return (
    <div className="flex h-full flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="grid flex-1 grid-cols-2 gap-3 sm:grid-cols-4">
          <StatCard icon={Check} label="File identici" value={result.summary.identical} tone="identical" />
          <StatCard icon={TriangleAlert} label="Modificati" value={result.summary.modified} tone="modified" />
          <StatCard icon={Plus} label="Aggiunti" value={result.summary.added} tone="added" />
          <StatCard icon={Minus} label="Eliminati" value={result.summary.removed} tone="removed" />
        </div>
        <div className="flex items-center gap-2">
          {result.helmMode && <Badge variant="outline">Helm chart rilevata</Badge>}
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="outline" size="sm">
                <Download className="size-3.5" />
                Esporta
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onClick={() => handleExport("html")}>HTML</DropdownMenuItem>
              <DropdownMenuItem onClick={() => handleExport("markdown")}>Markdown</DropdownMenuItem>
              <DropdownMenuItem onClick={() => handleExport("json")}>JSON</DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </div>

      <div className="grid min-h-0 flex-1 grid-cols-[280px_1fr] gap-4">
        <div className="min-h-0 overflow-y-auto rounded-xl border border-border bg-card shadow-sm">
          <FileTree files={result.files} selectedPath={selectedPath} onSelect={setSelectedPath} />
        </div>
        <div className="min-h-0 overflow-hidden rounded-xl border border-border bg-card shadow-sm">
          {selectedFile ? (
            <DiffView file={selectedFile} labelA={result.labelA} labelB={result.labelB} />
          ) : (
            <div className="flex h-full items-center justify-center text-sm text-muted-foreground">
              Seleziona un file modificato per vedere il confronto.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
