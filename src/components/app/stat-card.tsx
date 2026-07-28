import type { LucideIcon } from "lucide-react";
import { cn } from "@/lib/utils";

interface StatCardProps {
  icon: LucideIcon;
  label: string;
  value: number;
  tone: "identical" | "modified" | "added" | "removed" | "neutral";
}

const toneClasses: Record<StatCardProps["tone"], string> = {
  identical: "bg-status-identical text-status-identical-foreground",
  modified: "bg-status-modified text-status-modified-foreground",
  added: "bg-status-added text-status-added-foreground",
  removed: "bg-status-removed text-status-removed-foreground",
  neutral: "bg-muted text-muted-foreground",
};

export function StatCard({ icon: Icon, label, value, tone }: StatCardProps) {
  return (
    <div className="flex items-center gap-3 rounded-xl border border-border bg-card px-4 py-3 shadow-sm">
      <div className={cn("flex size-9 shrink-0 items-center justify-center rounded-lg", toneClasses[tone])}>
        <Icon className="size-4.5" />
      </div>
      <div className="min-w-0">
        <div className="text-2xl leading-none font-semibold tabular-nums">{value}</div>
        <div className="truncate text-xs text-muted-foreground">{label}</div>
      </div>
    </div>
  );
}
