# ConfigLens

Confronto **semantico** e offline di configurazioni infrastrutturali (Helm, Kubernetes, YAML, Docker Compose). Vedi `FUNCTIONAL_SPEC.md` per la visione di prodotto e `HANDOFF.md` per lo stato del progetto.

## Struttura

- `crates/configlens-core` — motore di diff semantico, in Rust puro (nessuna dipendenza da Tauri). Parsing YAML, confronto strutturale order/type-aware, Rules Engine (`.configlens.yml`), Secret Mode, export report (HTML/Markdown/JSON). Testabile in isolamento.
- `src-tauri` — app Tauri 2, layer sottile di comandi sopra `configlens-core` (compare, workspace, matrice, regole, export, dialog di scelta cartella).
- `src` — frontend React + TypeScript + TailwindCSS + shadcn/ui (Quick Compare, Workspace + matrice multi-ambiente, editor regole, dark mode).

## Sviluppo

```bash
# motore di diff (headless, nessuna dipendenza Tauri)
cargo test -p configlens-core

# intero workspace Rust (core + app Tauri)
cargo test --workspace

# frontend: type-check + build
npm install
npm run build

# app desktop in modalità sviluppo (richiede un display grafico)
npm run tauri dev
```

## Requisiti di sistema (Linux)

Per compilare/eseguire la parte Tauri servono le librerie di sistema WebKitGTK/GTK3 (`webkit2gtk-4.1`, `gtk3`, `libsoup-3.0`, `javascriptcoregtk-4.1`). Su Windows/macOS non serve nulla di aggiuntivo oltre ai prerequisiti standard Tauri.
