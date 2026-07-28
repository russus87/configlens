import { useState } from "react";
import { GitCompare, Loader2 } from "lucide-react";
import { FolderPicker } from "@/components/app/folder-picker";
import { ComparisonResultView } from "@/components/app/comparison-result";
import { Button } from "@/components/ui/button";
import { compareFolders } from "@/lib/api";
import type { CompareResult } from "@/lib/types";

export function QuickComparePage() {
  const [pathA, setPathA] = useState("");
  const [pathB, setPathB] = useState("");
  const [result, setResult] = useState<CompareResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function runCompare() {
    if (!pathA || !pathB) return;
    setLoading(true);
    setError(null);
    try {
      const labelA = pathA.split(/[\\/]/).filter(Boolean).pop() ?? "A";
      const labelB = pathB.split(/[\\/]/).filter(Boolean).pop() ?? "B";
      const r = await compareFolders(pathA, labelA, pathB, labelB);
      setResult(r);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="flex h-full flex-col gap-4">
      <div className="flex items-stretch gap-3">
        <FolderPicker label="Cartella A" path={pathA} onPathChange={setPathA} />
        <FolderPicker label="Cartella B" path={pathB} onPathChange={setPathB} />
        <div className="flex flex-col justify-center">
          <Button size="lg" disabled={!pathA || !pathB || loading} onClick={runCompare} className="h-full px-8">
            {loading ? <Loader2 className="size-4 animate-spin" /> : <GitCompare className="size-4" />}
            Compare
          </Button>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-status-removed bg-status-removed/40 px-3 py-2 text-sm text-status-removed-foreground">
          {error}
        </div>
      )}

      <div className="min-h-0 flex-1">
        {result ? (
          <ComparisonResultView result={result} />
        ) : (
          <div className="flex h-full items-center justify-center rounded-xl border border-dashed border-border text-sm text-muted-foreground">
            Seleziona due cartelle e premi Compare per iniziare.
          </div>
        )}
      </div>
    </div>
  );
}
