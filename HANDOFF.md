# ConfigLens — Handoff

> File di continuità tra sessioni. Leggere questo file all'inizio di ogni nuova conversazione su ConfigLens per ricordare a che punto siamo.

## Stato del progetto

**Fase attuale: MVP implementato, verificato a livello di build/test e con smoke test visivo superato.** Esiste codice funzionante per tutte le funzionalità core dello spec (motore di diff semantico, Quick Compare, Workspace multi-ambiente con matrice, Rules Engine, Secret Mode, export report), con test automatici verdi e l'app che si avvia e renderizza correttamente su una sessione desktop reale — vedi "Cosa È stato verificato visivamente". Manca ancora un giro interattivo completo del golden path (creare workspace, confrontare cartelle vere, esportare un report).

**Repository**: https://github.com/russus87/configlens (pubblico, branch `main`). Primo commit già pushato.

## Struttura del repository

```
ConfigLens/
├── HANDOFF.md                    # questo file
├── FUNCTIONAL_SPEC.md            # documentazione funzionale di prodotto
├── README.md                     # istruzioni di sviluppo/build
├── Cargo.toml                    # workspace Rust: crates/configlens-core + src-tauri
├── crates/configlens-core/       # motore di diff semantico, Rust puro, NESSUNA dipendenza Tauri
│   └── src/
│       ├── model.rs              # Value (albero YAML normalizzato), DiffEntry, CompareResult, ecc.
│       ├── parse.rs              # scan cartelle + parsing YAML + detect Chart.yaml (Helm mode)
│       ├── diff.rs                # algoritmo di diff ricorsivo order/type-aware + compare_folders (Rayon)
│       ├── rules.rs               # parsing .configlens.yml (ignore/critical/warning/hidden)
│       ├── secret.rs              # pattern di default per Secret Mode + mascheramento
│       ├── report.rs               # export HTML / Markdown / JSON
│       └── lib.rs
├── src-tauri/                    # app Tauri 2 (package Cargo "configlens", lib "configlens_lib")
│   └── src/
│       ├── commands.rs            # comandi esposti al frontend (vedi sotto)
│       ├── workspace.rs           # persistenza Workspace (JSON in app_data_dir/workspaces/*.json)
│       ├── matrix.rs               # calcolo matrice di allineamento a coppie
│       ├── error.rs                # AppError: wrapping anyhow -> errore serializzabile per il frontend
│       └── lib.rs                 # registrazione plugin (opener, dialog) e comandi
└── src/                           # frontend React + TypeScript + Tailwind v4 + shadcn/ui
    ├── lib/
    │   ├── types.ts               # tipi TS speculari ai modelli Rust (camelCase)
    │   ├── api.ts                  # wrapper invoke() per tutti i comandi Tauri
    │   └── use-theme.ts            # hook dark/light mode (classe "dark" su <html>, persistito)
    ├── components/
    │   ├── ui/                     # componenti shadcn/ui generati (button, card, badge, dialog, ecc.)
    │   └── app/                    # componenti di dominio: stat-card, file-tree, diff-view,
    │                                # comparison-result, folder-picker, environment-editor,
    │                                # matrix-grid, tag-list-editor
    ├── pages/
    │   ├── quick-compare-page.tsx
    │   ├── workspace-page.tsx
    │   └── rules-page.tsx
    └── App.tsx                     # shell app: topbar, nav, dark mode toggle
```

## Cosa è implementato e funzionante

- **Motore di diff semantico** (`configlens-core`): YAML → albero `Value` order-independent (BTreeMap), confronto ricorsivo che segnala `MissingInB` / `AddedInB` / `ValueChanged` / `TypeChanged`. Verificato con test dedicati: chiavi riordinate = identiche; `replicas: 2` vs `replicas: "2"` = tipo diverso (esattamente l'esempio dello spec). **17/17 test passano** (`cargo test -p configlens-core`).
- **Modalità Helm**: `detect_helm_mode` rileva `Chart.yaml` in una delle due cartelle confrontate; il flag `helmMode` arriva fino alla UI (badge "Helm chart rilevata").
- **Secret Mode**: pattern di default (`password`, `secret`, `token`, `apikey`, `privateKey`, `certificate`) case-insensitive sul nome dell'ultima chiave del path; valore mascherato `********` ovunque (tree, diff view, report esportati) ma il cambiamento resta segnalato. Estendibile via `.configlens.yml` → `hidden`.
- **Rules Engine**: `.configlens.yml` con `ignore` / `critical` / `warning` / `hidden`, path in dot-notation con match esatto o su ancestor. Editabile da UI (pagina "Regole").
- **Report export**: HTML (styled, GitHub-like), Markdown, JSON — tutti e tre rispettano il mascheramento Secret Mode (verificato da test).
- **Quick Compare** (UI): due `FolderPicker` con dialog nativo di sistema, pulsante Compare, riepilogo a stat-card (identici/modificati/aggiunti/eliminati), tree view file con icone di stato, vista diff affiancata per path YAML con badge di severità.
- **Workspace multi-ambiente + Matrice** (UI): CRUD workspace persistiti localmente (`app_data_dir/workspaces/*.json`), editor ambienti (nome + path, con Browse), calcolo della matrice N×N di allineamento (colore = stato peggiore trovato: aligned/warning/critical), click su una cella → drill-down nella stessa vista di confronto usata da Quick Compare.
- **Dark mode**: toggle in topbar, tema CSS-variable-based (Tailwind v4 `@theme`), palette scelta per somigliare a GitHub Desktop (blu come accento) con colori semantici dedicati per gli stati di diff (`--status-identical/modified/added/removed/critical`), definiti sia per light che per dark.
- **Persistenza dati**: nessun database — workspace come JSON su filesystem locale via `tauri::path().app_data_dir()`. Coerente col principio "offline-first" dello spec.

## Cosa È stato verificato visivamente

- **Smoke test visivo superato** (2026-07-28): `npm run tauri dev` lanciato sulla sessione desktop reale della macchina di sviluppo (compositor Wayland `niri`), non più sotto Xvfb headless. Build incrementale pulita, **0 errori/warning** in console. Screenshot confermato: topbar con logo/nav (Workspace, Quick Compare, Regole) e toggle dark mode, vista Workspace di default con empty state ("Nessun workspace ancora") e pulsante "Nuovo workspace" — tutto renderizzato correttamente e coerente con lo stile previsto.
- Il primo tentativo di smoke test era stato fatto sotto Xvfb (nessun display reale disponibile in quel momento) e aveva prodotto solo schermate nere — non un bug del codice, ma limite del rendering software di WebKitGTK in quell'ambiente headless. Con un vero compositor il rendering funziona al primo colpo.
- **Non ancora testato interattivamente** (click/creazione workspace/Quick Compare/matrice): in questa sessione non erano disponibili tool di input-simulation per Wayland (`wtype`/`ydotool`), quindi il golden path completo va ancora provato a mano dall'utente sull'istanza già aperta, oppure in una sessione futura dopo aver installato uno di quei tool.

## Cosa NON è stato ancora verificato

- Il golden path completo (creare un workspace, confrontare due cartelle YAML reali, esportare un report, usare la matrice multi-ambiente) — vedi sopra.
- Icone dell'app: sono ancora i placeholder di default generati da `create-tauri-app` (`src-tauri/icons/`) — da sostituire con un logo reale prima di qualunque build di release.
- Nessuna build di release/bundle (`.deb`/`.AppImage`/`.msi`/`.dmg`) è stata tentata: solo compilazione in modalità `dev`/`test`.

## Decisioni prese durante l'implementazione (rispetto allo scoping iniziale)

- **Quick Compare e Workspace coesistono**, come ipotizzato nello scoping: Quick Compare resta la modalità "due cartelle sciolte", il Workspace aggiunge persistenza multi-ambiente e la matrice. Non è stato necessario chiedere conferma esplicita perché entrambi i flussi condividono lo stesso componente di risultato (`ComparisonResultView`), quindi il costo di mantenerli entrambi è basso.
- **Export report opera sul `CompareResult` già calcolato e mostrato in UI**, non ricalcola al momento dell'export. Questo garantisce che l'export rifletta esattamente ciò che l'utente sta vedendo (incluso mascheramento secret), invece di rischiare disallineamenti se le regole cambiano tra la visualizzazione e l'export.
- **La matrice colora la cella in base alla severità più alta trovata** tra i diff di quella coppia (critical > warning > aligned), più un fallback a "warning" se ci sono file aggiunti/rimossi anche senza differenze di severità esplicita — scelta pragmatica per dare comunque segnale visivo di divergenza strutturale.
- **Diff sugli array è posizionale** (indice per indice, path tipo `containers[0].image`), non per chiave logica. È una semplificazione nota: per liste dove l'ordine non ha significato semantico (es. container Kubernetes riordinati) potrebbe generare falsi positivi. Non risolto in questo MVP — da tenere presente se emergono casi reali di questo tipo.
- **Tutti i campi JSON scambiati tra Rust e frontend usano `camelCase`** (via `#[serde(rename_all = "camelCase")]` sui modelli condivisi) per restare idiomatici lato TypeScript, mentre i campi interni al motore di diff (Rust-only, mai serializzati verso il frontend) restano `snake_case` normali.
- **Repo pubblico su GitHub creato su richiesta esplicita dell'utente**: `git init`, primo commit e `gh repo create configlens --public --source=. --push` eseguiti solo dopo che l'utente ha chiesto esplicitamente di pubblicare il progetto (fino a quel momento, coerentemente con "solo commit quando esplicitamente richiesto", la cartella non era un repository). Repo: https://github.com/russus87/configlens. Prima del commit è stato ripulito uno scarto di build (`crates/configlens-core/target/`) finito per errore tra i file da trackare — non è mai stato committato.

## Prossimi passi suggeriti

1. **Smoke test reale**: `npm install && npm run tauri dev` su una macchina con display grafico, con due cartelle YAML di prova (idealmente riprendere l'esempio `database.host/port` dello spec).
2. Sostituire le icone placeholder con un logo ConfigLens reale.
3. Aggiungere test lato `src-tauri/src/commands.rs` (al momento zero — la logica pesante è tutta in `configlens-core` che è ben coperta, ma i comandi stessi come `pick_folder`/persistenza workspace non hanno test automatici).
4. Valutare se l'export del report da Workspace/Matrice (oggi disponibile solo dal drill-down sulla singola coppia) debba avere anche un export aggregato "matrice intera" in un unico file.
5. Roadmap v1.1+ (Docker Compose, `application.yml`/`.properties`, Terraform, Ansible, `helm template`, integrazione Git) resta come da `FUNCTIONAL_SPEC.md`, non iniziata.

## Note di processo

- L'utente scrive in italiano; mantenere la documentazione di prodotto in italiano salvo richiesta contraria.
- L'utente ha chiesto esplicitamente "implementa anche il progetto" dopo la fase di solo scoping/documentazione: nessuna richiesta di chiarimento è stata posta prima di procedere, coerente con la modalità auto — le decisioni aperte nello scoping (Quick Compare + Workspace coesistenti) sono state risolte con la scelta meno costosa da mantenere/reversibile, documentata sopra.
