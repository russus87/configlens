import { useEffect, useState } from "react";
import { Save } from "lucide-react";
import { FolderPicker } from "@/components/app/folder-picker";
import { TagListEditor } from "@/components/app/tag-list-editor";
import { Button } from "@/components/ui/button";
import { loadRules, saveRules } from "@/lib/api";
import type { Rules } from "@/lib/types";

const EMPTY_RULES: Rules = { ignore: [], critical: [], warning: [], hidden: [] };

export function RulesPage() {
  const [path, setPath] = useState("");
  const [rules, setRules] = useState<Rules>(EMPTY_RULES);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    if (!path) return;
    loadRules(path)
      .then(setRules)
      .catch(() => setRules(EMPTY_RULES));
    setSaved(false);
  }, [path]);

  async function handleSave() {
    if (!path) return;
    await saveRules(path, rules);
    setSaved(true);
  }

  return (
    <div className="flex h-full flex-col gap-4">
      <p className="text-sm text-muted-foreground">
        Modifica il file <code className="font-mono">.configlens.yml</code> della cartella selezionata: chiavi da
        ignorare, da segnalare come critiche o come warning, e pattern aggiuntivi da mascherare come segreti.
      </p>
      <div className="flex items-stretch gap-3">
        <FolderPicker label="Cartella del progetto" path={path} onPathChange={setPath} />
        <div className="flex flex-col justify-center">
          <Button size="lg" disabled={!path} onClick={handleSave} className="h-full px-8">
            <Save className="size-4" />
            Salva regole
          </Button>
        </div>
      </div>

      {saved && (
        <div className="rounded-lg border border-status-identical bg-status-identical/40 px-3 py-2 text-sm text-status-identical-foreground">
          Regole salvate in .configlens.yml
        </div>
      )}

      {path && (
        <div className="grid flex-1 grid-cols-2 gap-4 overflow-y-auto">
          <TagListEditor
            title="ignore"
            description="Path esclusi completamente dal confronto."
            values={rules.ignore}
            onChange={(v) => setRules((r) => ({ ...r, ignore: v }))}
            placeholder="es. metadata.creationTimestamp"
          />
          <TagListEditor
            title="critical"
            description="Differenze su questi path hanno severità massima."
            values={rules.critical}
            onChange={(v) => setRules((r) => ({ ...r, critical: v }))}
            placeholder="es. image.tag"
          />
          <TagListEditor
            title="warning"
            description="Differenze su questi path hanno severità intermedia."
            values={rules.warning}
            onChange={(v) => setRules((r) => ({ ...r, warning: v }))}
            placeholder="es. replicas"
          />
          <TagListEditor
            title="hidden"
            description="Sostantivi di chiave aggiuntivi da mascherare come segreti, oltre ai pattern di default."
            values={rules.hidden}
            onChange={(v) => setRules((r) => ({ ...r, hidden: v }))}
            placeholder="es. ssn"
          />
        </div>
      )}
    </div>
  );
}
