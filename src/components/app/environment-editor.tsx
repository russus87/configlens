import { FolderOpen, Plus, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { pickFolder } from "@/lib/api";
import type { WorkspaceEnvironment } from "@/lib/types";

interface EnvironmentEditorProps {
  environments: WorkspaceEnvironment[];
  onChange: (environments: WorkspaceEnvironment[]) => void;
}

export function EnvironmentEditor({ environments, onChange }: EnvironmentEditorProps) {
  function update(index: number, patch: Partial<WorkspaceEnvironment>) {
    onChange(environments.map((e, i) => (i === index ? { ...e, ...patch } : e)));
  }

  function remove(index: number) {
    onChange(environments.filter((_, i) => i !== index));
  }

  function add() {
    onChange([...environments, { name: "", path: "" }]);
  }

  async function browse(index: number) {
    const picked = await pickFolder();
    if (picked) update(index, { path: picked });
  }

  return (
    <div className="flex flex-col gap-2">
      {environments.map((env, i) => (
        <div key={i} className="flex items-center gap-2">
          <Input
            value={env.name}
            onChange={(e) => update(i, { name: e.target.value })}
            placeholder="es. DEV"
            className="w-32 shrink-0"
          />
          <Input
            value={env.path}
            onChange={(e) => update(i, { path: e.target.value })}
            placeholder="Percorso cartella"
            className="flex-1 font-mono text-xs"
          />
          <Button type="button" variant="outline" size="icon" onClick={() => browse(i)} title="Browse...">
            <FolderOpen className="size-4" />
          </Button>
          <Button type="button" variant="ghost" size="icon" onClick={() => remove(i)} title="Rimuovi ambiente">
            <Trash2 className="size-4 text-status-removed-foreground" />
          </Button>
        </div>
      ))}
      <Button type="button" variant="outline" size="sm" onClick={add} className="self-start">
        <Plus className="size-3.5" />
        Aggiungi ambiente
      </Button>
    </div>
  );
}
