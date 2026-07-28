import { useState } from "react";
import { GitCompare, Moon, ScanEye, Sun, Waypoints } from "lucide-react";
import { cn } from "@/lib/utils";
import { useTheme } from "@/lib/use-theme";
import { Button } from "@/components/ui/button";
import { TooltipProvider } from "@/components/ui/tooltip";
import { QuickComparePage } from "@/pages/quick-compare-page";
import { WorkspacePage } from "@/pages/workspace-page";
import { RulesPage } from "@/pages/rules-page";

type View = "workspace" | "compare" | "rules";

const NAV_ITEMS: { id: View; label: string; icon: typeof GitCompare }[] = [
  { id: "workspace", label: "Workspace", icon: Waypoints },
  { id: "compare", label: "Quick Compare", icon: GitCompare },
  { id: "rules", label: "Regole", icon: ScanEye },
];

function App() {
  const [view, setView] = useState<View>("workspace");
  const [theme, toggleTheme] = useTheme();

  return (
    <TooltipProvider delayDuration={200}>
      <div className="flex h-screen flex-col bg-background text-foreground">
        <header className="flex items-center gap-6 border-b border-border bg-sidebar px-5 py-2.5">
          <div className="flex items-center gap-2 font-semibold">
            <div className="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground">
              <ScanEye className="size-3.5" />
            </div>
            ConfigLens
          </div>
          <nav className="flex items-center gap-1">
            {NAV_ITEMS.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => setView(item.id)}
                className={cn(
                  "flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium transition-colors",
                  view === item.id
                    ? "bg-accent text-accent-foreground"
                    : "text-muted-foreground hover:bg-muted hover:text-foreground",
                )}
              >
                <item.icon className="size-3.5" />
                {item.label}
              </button>
            ))}
          </nav>
          <div className="ml-auto">
            <Button variant="ghost" size="icon" onClick={toggleTheme} title="Cambia tema">
              {theme === "dark" ? <Sun className="size-4" /> : <Moon className="size-4" />}
            </Button>
          </div>
        </header>

        <main className="min-h-0 flex-1 overflow-hidden p-5">
          {view === "workspace" && <WorkspacePage />}
          {view === "compare" && <QuickComparePage />}
          {view === "rules" && <RulesPage />}
        </main>
      </div>
    </TooltipProvider>
  );
}

export default App;
