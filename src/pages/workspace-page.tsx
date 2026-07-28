import { useEffect, useState } from "react";
import { ArrowLeft, Grid3x3, Loader2, Plus, Save, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { EnvironmentEditor } from "@/components/app/environment-editor";
import { MatrixGrid } from "@/components/app/matrix-grid";
import { ComparisonResultView } from "@/components/app/comparison-result";
import {
  compareFolders,
  computeMatrix,
  deleteWorkspace,
  listWorkspaces,
  saveWorkspace,
} from "@/lib/api";
import type { CompareResult, Matrix, Workspace } from "@/lib/types";

const EMPTY_WORKSPACE: Workspace = { id: "", name: "", environments: [] };

export function WorkspacePage() {
  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [current, setCurrent] = useState<Workspace | null>(null);
  const [matrix, setMatrix] = useState<Matrix | null>(null);
  const [matrixLoading, setMatrixLoading] = useState(false);
  const [pairResult, setPairResult] = useState<CompareResult | null>(null);

  function refresh() {
    listWorkspaces().then(setWorkspaces);
  }

  useEffect(refresh, []);

  async function handleSave() {
    if (!current) return;
    const saved = await saveWorkspace(current);
    setCurrent(saved);
    refresh();
  }

  async function handleDelete(id: string) {
    await deleteWorkspace(id);
    if (current?.id === id) setCurrent(null);
    refresh();
  }

  async function handleComputeMatrix() {
    if (!current || current.environments.length < 2) return;
    setMatrixLoading(true);
    setPairResult(null);
    try {
      setMatrix(await computeMatrix(current.environments));
    } finally {
      setMatrixLoading(false);
    }
  }

  async function handleSelectPair(envA: string, envB: string) {
    if (!current) return;
    const a = current.environments.find((e) => e.name === envA);
    const b = current.environments.find((e) => e.name === envB);
    if (!a || !b) return;
    setPairResult(await compareFolders(a.path, a.name, b.path, b.name));
  }

  if (pairResult) {
    return (
      <div className="flex h-full flex-col gap-3">
        <Button variant="ghost" size="sm" onClick={() => setPairResult(null)} className="self-start">
          <ArrowLeft className="size-3.5" />
          Torna alla matrice
        </Button>
        <div className="min-h-0 flex-1">
          <ComparisonResultView result={pairResult} />
        </div>
      </div>
    );
  }

  if (current) {
    return (
      <div className="flex h-full flex-col gap-4 overflow-y-auto">
        <div className="flex items-center gap-2">
          <Button variant="ghost" size="sm" onClick={() => setCurrent(null)}>
            <ArrowLeft className="size-3.5" />
            Workspace
          </Button>
        </div>

        <div className="flex flex-col gap-3 rounded-xl border border-border bg-card p-4 shadow-sm">
          <Label className="text-sm font-semibold">Nome workspace</Label>
          <div className="flex gap-2">
            <Input
              value={current.name}
              onChange={(e) => setCurrent({ ...current, name: e.target.value })}
              placeholder="es. Payments"
            />
            <Button onClick={handleSave} disabled={!current.name}>
              <Save className="size-4" />
              Salva
            </Button>
            {current.id && (
              <Button variant="ghost" onClick={() => handleDelete(current.id)}>
                <Trash2 className="size-4 text-status-removed-foreground" />
              </Button>
            )}
          </div>

          <Label className="mt-2 text-sm font-semibold">Ambienti</Label>
          <EnvironmentEditor
            environments={current.environments}
            onChange={(environments) => setCurrent({ ...current, environments })}
          />
        </div>

        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            disabled={current.environments.length < 2 || matrixLoading}
            onClick={handleComputeMatrix}
          >
            {matrixLoading ? <Loader2 className="size-4 animate-spin" /> : <Grid3x3 className="size-4" />}
            Calcola matrice di allineamento
          </Button>
          <p className="text-xs text-muted-foreground">
            Confronta ogni coppia di ambienti e mostra dove ci sono disallineamenti, senza lanciare confronti manuali
            uno per uno.
          </p>
        </div>

        {matrix && <MatrixGrid matrix={matrix} onSelectPair={handleSelectPair} />}
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col gap-4">
      <div className="flex items-center justify-between">
        <p className="text-sm text-muted-foreground">
          Raggruppa gli ambienti di un progetto (DEV, TEST, UAT, PREPROD, PROD) per confrontarli a coppie o vedere a
          colpo d'occhio dove sono disallineati.
        </p>
        <Button onClick={() => setCurrent({ ...EMPTY_WORKSPACE })}>
          <Plus className="size-4" />
          Nuovo workspace
        </Button>
      </div>

      <div className="grid grid-cols-2 gap-3 lg:grid-cols-3">
        {workspaces.map((ws) => (
          <button
            key={ws.id}
            type="button"
            onClick={() => setCurrent(ws)}
            className="flex flex-col items-start gap-1 rounded-xl border border-border bg-card p-4 text-left shadow-sm transition-colors hover:bg-muted"
          >
            <span className="font-semibold">{ws.name}</span>
            <span className="text-xs text-muted-foreground">{ws.environments.length} ambiente/i</span>
          </button>
        ))}
        {workspaces.length === 0 && (
          <div className="col-span-full flex h-32 items-center justify-center rounded-xl border border-dashed border-border text-sm text-muted-foreground">
            Nessun workspace ancora. Creane uno per iniziare.
          </div>
        )}
      </div>
    </div>
  );
}
