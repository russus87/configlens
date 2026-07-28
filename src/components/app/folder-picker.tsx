import { FolderOpen } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { pickFolder } from "@/lib/api";

interface FolderPickerProps {
  label: string;
  path: string;
  onPathChange: (path: string) => void;
}

export function FolderPicker({ label, path, onPathChange }: FolderPickerProps) {
  async function browse() {
    const picked = await pickFolder();
    if (picked) onPathChange(picked);
  }

  return (
    <div className="flex flex-1 flex-col gap-2 rounded-xl border border-border bg-card p-4 shadow-sm">
      <Label className="text-sm font-semibold">{label}</Label>
      <div className="flex gap-2">
        <Input
          value={path}
          onChange={(e) => onPathChange(e.target.value)}
          placeholder="Nessuna cartella selezionata"
          className="font-mono text-xs"
        />
        <Button type="button" variant="outline" size="icon" onClick={browse} title="Browse...">
          <FolderOpen className="size-4" />
        </Button>
      </div>
    </div>
  );
}
