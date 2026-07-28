import { Check, Minus, Plus, TriangleAlert } from "lucide-react";
import { cn } from "@/lib/utils";
import type { FileComparison, FileStatus } from "@/lib/types";

const STATUS_ICON: Record<FileStatus, typeof Check> = {
  identical: Check,
  modified: TriangleAlert,
  added: Plus,
  removed: Minus,
};

const STATUS_CLASSES: Record<FileStatus, string> = {
  identical: "text-status-identical-foreground",
  modified: "text-status-modified-foreground",
  added: "text-status-added-foreground",
  removed: "text-status-removed-foreground",
};

interface FileTreeProps {
  files: FileComparison[];
  selectedPath: string | null;
  onSelect: (relPath: string) => void;
}

export function FileTree({ files, selectedPath, onSelect }: FileTreeProps) {
  return (
    <ul className="flex flex-col gap-0.5 p-2 text-sm">
      {files.map((file) => {
        const Icon = STATUS_ICON[file.status];
        const disabled = file.status === "added" || file.status === "removed";
        const active = file.relPath === selectedPath;
        return (
          <li key={file.relPath}>
            <button
              type="button"
              disabled={disabled}
              onClick={() => onSelect(file.relPath)}
              title={disabled ? "File presente solo in uno dei due ambienti" : undefined}
              className={cn(
                "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left transition-colors",
                active ? "bg-accent text-accent-foreground" : "hover:bg-muted",
                disabled && "cursor-default opacity-70",
              )}
            >
              <Icon className={cn("size-3.5 shrink-0", STATUS_CLASSES[file.status])} />
              <span className="truncate font-mono text-[0.8rem]">{file.relPath}</span>
              {file.status === "modified" && file.diffs.length > 0 && (
                <span className="ml-auto shrink-0 rounded-full bg-status-modified px-1.5 text-[0.7rem] text-status-modified-foreground">
                  {file.diffs.length}
                </span>
              )}
            </button>
          </li>
        );
      })}
    </ul>
  );
}
