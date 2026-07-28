import { useState } from "react";
import { X } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

interface TagListEditorProps {
  title: string;
  description: string;
  values: string[];
  onChange: (values: string[]) => void;
  placeholder?: string;
}

export function TagListEditor({ title, description, values, onChange, placeholder }: TagListEditorProps) {
  const [draft, setDraft] = useState("");

  function commit() {
    const trimmed = draft.trim();
    if (trimmed && !values.includes(trimmed)) {
      onChange([...values, trimmed]);
    }
    setDraft("");
  }

  return (
    <div className="rounded-xl border border-border bg-card p-4 shadow-sm">
      <Label className="text-sm font-semibold">{title}</Label>
      <p className="mt-0.5 text-xs text-muted-foreground">{description}</p>
      <div className="mt-3 flex flex-wrap gap-1.5">
        {values.map((v) => (
          <Badge key={v} variant="secondary" className="gap-1 font-mono text-[0.7rem]">
            {v}
            <button type="button" onClick={() => onChange(values.filter((x) => x !== v))}>
              <X className="size-3" />
            </button>
          </Badge>
        ))}
      </div>
      <Input
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            commit();
          }
        }}
        onBlur={commit}
        placeholder={placeholder ?? "path.yaml, invio per aggiungere"}
        className="mt-3 font-mono text-xs"
      />
    </div>
  );
}
