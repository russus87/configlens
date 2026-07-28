import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";
import type { DiffEntry, FileComparison } from "@/lib/types";

const KIND_LABEL: Record<DiffEntry["kind"], string> = {
  missing_in_b: "mancante",
  added_in_b: "aggiunta",
  value_changed: "valore diverso",
  type_changed: "tipo diverso",
};

const SEVERITY_VARIANT: Record<DiffEntry["severity"], string> = {
  info: "bg-muted text-muted-foreground",
  warning: "bg-status-modified text-status-modified-foreground",
  critical: "bg-status-critical text-white",
};

function ValueCell({ value, secret }: { value: DiffEntry["valueA"]; secret: boolean }) {
  if (!value) {
    return <span className="text-muted-foreground">— assente —</span>;
  }
  return (
    <div className="flex flex-col gap-0.5">
      <span className={cn("truncate font-mono text-sm", secret && "tracking-widest")}>{value.rendered}</span>
      <span className="text-[0.7rem] text-muted-foreground">{value.typeName}</span>
    </div>
  );
}

interface DiffViewProps {
  file: FileComparison;
  labelA: string;
  labelB: string;
}

export function DiffView({ file, labelA, labelB }: DiffViewProps) {
  if (file.status === "identical") {
    return (
      <div className="flex h-full items-center justify-center text-sm text-muted-foreground">
        Nessuna differenza semantica in {file.relPath}.
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="border-b border-border px-4 py-3">
        <div className="font-mono text-sm font-medium">{file.relPath}</div>
        <div className="text-xs text-muted-foreground">{file.diffs.length} differenza/e semantica/e</div>
      </div>
      <div className="flex-1 overflow-y-auto">
        <table className="w-full border-collapse text-sm">
          <thead className="sticky top-0 bg-card">
            <tr className="border-b border-border text-left text-xs text-muted-foreground">
              <th className="px-4 py-2 font-medium">Percorso YAML</th>
              <th className="px-4 py-2 font-medium">{labelA}</th>
              <th className="px-4 py-2 font-medium">{labelB}</th>
            </tr>
          </thead>
          <tbody>
            {file.diffs.map((d) => (
              <tr key={d.path} className="border-b border-border last:border-0">
                <td className="px-4 py-2.5 align-top">
                  <div className="font-mono text-sm">{d.path}</div>
                  <div className="mt-1 flex gap-1">
                    <Badge className={cn("text-[0.65rem]", SEVERITY_VARIANT[d.severity])}>{d.severity}</Badge>
                    <Badge variant="outline" className="text-[0.65rem]">
                      {KIND_LABEL[d.kind]}
                    </Badge>
                    {d.secret && (
                      <Badge variant="outline" className="text-[0.65rem]">
                        secret
                      </Badge>
                    )}
                  </div>
                </td>
                <td className="px-4 py-2.5 align-top">
                  <ValueCell value={d.valueA} secret={d.secret} />
                </td>
                <td className="px-4 py-2.5 align-top">
                  <ValueCell value={d.valueB} secret={d.secret} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
