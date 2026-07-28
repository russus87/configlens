# ConfigLens — Documentazione Funzionale

## 1. Visione

ConfigLens è un'applicazione desktop multipiattaforma (Windows, Linux, macOS) per confrontare configurazioni infrastrutturali e applicative in modo **semantico**, non testuale.

L'obiettivo non è mostrare un diff riga-per-riga, ma capire se due configurazioni significano la stessa cosa, indipendentemente da formattazione, ordine delle chiavi o rappresentazione del valore.

Utenti target: sviluppatori, DevOps, sistemisti che lavorano quotidianamente con Helm Chart, Kubernetes, Spring Boot, YAML, ConfigMap, Secret, Docker Compose e file di configurazione in generale.

Requisiti non funzionali chiave:
- Completamente offline (nessuna chiamata di rete per il funzionamento core).
- Veloce e leggera in RAM.
- Capace di confrontare 500+ file YAML e 100+ MB di dati in pochi secondi, tramite elaborazione parallela (Rayon).

## 2. Stack tecnologico

**Backend**: Rust, Tokio, Serde, serde_yaml, serde_json, walkdir, rayon, anyhow, thiserror.

**Frontend**: Tauri 2, React, TypeScript, TailwindCSS, shadcn/ui.

## 3. Principio fondante: confronto semantico

Tutti i file YAML vengono parsati in strutture dati (alberi chiave→valore tipizzati), mai confrontati come testo grezzo. Il confronto ignora l'ordine delle chiavi e opera esclusivamente sul contenuto semantico.

Esempio: questi due documenti sono considerati **identici**:

```yaml
database:
  host: oracle
  port: 1521
```

```yaml
database:
  port: 1521
  host: oracle
```

Il motore di confronto segnala tre categorie di differenza:
- **Chiave mancante** — presente in un ambiente, assente nell'altro.
- **Valore differente** — stessa chiave, valore diverso.
- **Tipo differente** — stessa chiave, stesso valore "apparente" ma tipo diverso (es. `replicas: 2` vs `replicas: "2"` → numero vs stringa, va segnalato anche se il valore sembra uguale).

## 4. Modalità d'uso

### 4.1 Quick Compare (confronto singolo A/B)

Modalità base, corrispondente alla schermata principale a tre colonne:

- **Colonna sinistra**: selezione Cartella A (es. "DEV"), pulsante `Browse...`.
- **Colonna centrale**: selezione Cartella B (es. "UAT"), pulsante `Browse...`.
- **Colonna destra**: pulsante grande `Compare`.

Sotto le tre colonne, dopo l'esecuzione, appare un **riepilogo numerico**:
- N file identici
- N file modificati
- N file aggiunti
- N file eliminati

Sotto il riepilogo, una **Tree View** dei file coinvolti, con icona di stato per ciascuno:
- ✔ identico
- ⚠ modificato
- ➕ aggiunto (presente solo in B)
- ➖ eliminato (presente solo in A)

**Click su un file** apre una vista a confronto affiancato (sinistra = A, destra = B). In questa vista:
- Non si mostra il testo grezzo del file.
- Si mostra il **percorso YAML** (dot-path) della differenza, con i due valori a confronto.

Esempio di riga di diff:

```
database.host
  DEV: oracle-dev
  UAT: oracle-prod
```

### 4.2 Workspace multi-ambiente (feature distintiva)

Oltre al confronto puntuale A/B, ConfigLens permette di definire un **Workspace**: un raggruppamento nominato (es. "Payments") di N ambienti, ciascuno associato a una cartella locale.

Esempio:

```
📁 Payments
├── DEV
├── TEST
├── UAT
├── PREPROD
└── PROD
```

All'interno di un workspace l'utente può:
- Lanciare un confronto tra una qualsiasi coppia di ambienti (DEV↔UAT, UAT↔PROD, DEV↔PROD, ecc.) riusando la stessa vista di Quick Compare.
- Visualizzare una **vista a matrice**: una griglia N×N (ambienti × ambienti) dove ogni cella rappresenta lo stato di allineamento tra la coppia corrispondente (es. colore verde = allineati, giallo = differenze minori/warning, rosso = differenze critiche), per individuare a colpo d'occhio quali ambienti sono disallineati senza dover lanciare confronti manuali uno per uno.

Questo indirizza un caso d'uso enterprise molto comune: verificare periodicamente che gli ambienti a valle (UAT, PREPROD, PROD) non abbiano derive di configurazione rispetto a DEV o tra loro, oggi tipicamente fatto con confronti manuali ripetuti.

### 4.3 Modalità Helm

L'app rileva automaticamente la presenza di una chart Helm cercando `Chart.yaml` nella cartella confrontata. Se trovato, abilita la "modalità Helm", in cui l'app è consapevole della struttura tipica di una chart:
- `values.yaml`, `values-dev.yaml`, `values-prod.yaml` (e varianti simili)
- `templates/`
- `helpers.tpl`

Questo permette confronti mirati tra file di values di ambienti diversi all'interno della stessa chart.

## 5. Secret Mode

Se una chiave YAML contiene (case-insensitive, come sottostringa del nome chiave) uno dei pattern:
- `password`
- `secret`
- `token`
- `apikey`
- `privateKey`
- `certificate`

il valore **non viene mai mostrato in chiaro**, in nessuna vista (tree, diff affiancato, report esportato). Al suo posto viene mostrato `********`.

Il sistema indica comunque **se il valore è cambiato o meno** tra i due ambienti (es. tramite hash di confronto), senza mai rivelare il contenuto.

## 6. Rules Engine

L'utente può creare un file `.configlens.yml` nella cartella confrontata (o nel workspace) per personalizzare il comportamento del confronto, tramite path YAML in dot-notation:

```yaml
ignore:
  - metadata.creationTimestamp
  - metadata.uid

critical:
  - image.tag
  - namespace

warning:
  - replicas

hidden:
  - password
  - token
```

- **`ignore`**: path esclusi completamente dal confronto (non generano differenze segnalate).
- **`critical`**: path la cui differenza va evidenziata con priorità/severità massima.
- **`warning`**: path la cui differenza va segnalata con severità intermedia.
- **`hidden`**: path aggiuntivi da trattare come Secret Mode (mascherati), oltre ai pattern di default.

## 7. Report

I risultati di un confronto (Quick Compare o singola coppia di un Workspace) sono esportabili in:
- **HTML** — report navigabile, adatto a condivisione/allegato.
- **Markdown** — adatto a PR, wiki, documentazione.
- **JSON** — adatto a integrazione con altri strumenti/pipeline.

Il report rispetta Secret Mode (nessun valore mascherato viene esposto in chiaro nell'export) e riflette le regole del Rules Engine (ignore/critical/warning applicati).

## 8. Interfaccia utente

Stile: moderno, ispirato a JetBrains e GitHub Desktop. Nessuna finestra modale non necessaria. Supporto Dark Mode nativo (non solo inversione di colori).

Riferimento di layout (fornito dall'utente come ispirazione strutturale, non da clonare 1:1, dominio diverso — dashboard di network monitoring):
- Topbar/header con logo, navigazione orizzontale primaria, area notifiche/utente a destra.
- Riga di stat card in alto (icona + numero grande + variazione), da mappare sui numeri di riepilogo del confronto (identici/modificati/aggiunti/eliminati).
- Card con angoli arrotondati e ombra leggera su griglia pulita per le viste di dettaglio (tree view, matrice ambienti).
- La vista a matrice degli ambienti è il punto naturale in cui adottare uno stile "dashboard" con celle colorate per stato, in luogo di grafici a torta/barre non pertinenti al dominio.

Navigazione primaria ipotizzata (da validare in fase di design): Workspace · Quick Compare · Report · Regole (.configlens.yml).

## 9. Roadmap

**v1.1**
- Docker Compose
- `application.yml` / `application.properties` (Spring Boot)

**v1.2**
- Terraform

**v1.3**
- Ansible

**v2**
- Rendering Helm (`helm template`) per confrontare il manifest finale renderizzato anziché i soli template sorgente.
- Confronto tra release Helm esportate.
- Integrazione con Git per confrontare branch o commit.
- Plugin system.

## 10. Fuori scope (per ora, esplicito)

- Confronto testuale/diff a livello di riga: mai, per design.
- Editing dei file di configurazione dall'interno dell'app: non richiesto, ConfigLens è uno strumento di sola lettura/confronto.
- Sincronizzazione cloud dei workspace: l'app è offline-first; eventuale sync è da valutare solo come estensione futura, non prevista in roadmap attuale.
