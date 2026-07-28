import { cn } from "@/lib/utils";
import type { AlignmentStatus, Matrix } from "@/lib/types";

const STATUS_CLASSES: Record<AlignmentStatus, string> = {
  aligned: "bg-status-identical text-status-identical-foreground",
  warning: "bg-status-modified text-status-modified-foreground",
  critical: "bg-status-critical text-white",
};

interface MatrixGridProps {
  matrix: Matrix;
  onSelectPair: (envA: string, envB: string) => void;
}

export function MatrixGrid({ matrix, onSelectPair }: MatrixGridProps) {
  const { environments, cells } = matrix;

  function cellFor(a: string, b: string) {
    return cells.find(
      (c) => (c.envA === a && c.envB === b) || (c.envA === b && c.envB === a),
    );
  }

  return (
    <div className="overflow-auto rounded-xl border border-border bg-card p-3 shadow-sm">
      <table className="border-collapse text-sm">
        <thead>
          <tr>
            <th className="w-28" />
            {environments.map((env) => (
              <th key={env} className="px-2 pb-2 text-center text-xs font-medium text-muted-foreground">
                {env}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {environments.map((rowEnv) => (
            <tr key={rowEnv}>
              <th className="pr-2 text-right text-xs font-medium whitespace-nowrap text-muted-foreground">
                {rowEnv}
              </th>
              {environments.map((colEnv) => {
                if (rowEnv === colEnv) {
                  return <td key={colEnv} className="p-1"><div className="size-14 rounded-lg bg-muted/40" /></td>;
                }
                const cell = cellFor(rowEnv, colEnv);
                if (!cell) {
                  return <td key={colEnv} className="p-1"><div className="size-14 rounded-lg bg-muted" /></td>;
                }
                const diffCount = cell.summary.modified + cell.summary.added + cell.summary.removed;
                return (
                  <td key={colEnv} className="p-1">
                    <button
                      type="button"
                      onClick={() => onSelectPair(rowEnv, colEnv)}
                      title={`${rowEnv} vs ${colEnv}: ${diffCount} differenza/e`}
                      className={cn(
                        "flex size-14 flex-col items-center justify-center rounded-lg transition-transform hover:scale-105",
                        STATUS_CLASSES[cell.status],
                      )}
                    >
                      <span className="text-base font-semibold tabular-nums">{diffCount}</span>
                      <span className="text-[0.6rem] opacity-80">diff</span>
                    </button>
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
