use crate::model::{CompareResult, DiffKind, FileStatus, Severity};

pub enum ReportFormat {
    Html,
    Markdown,
    Json,
}

pub fn render_report(result: &CompareResult, format: ReportFormat) -> anyhow::Result<String> {
    Ok(match format {
        ReportFormat::Json => serde_json::to_string_pretty(result)?,
        ReportFormat::Markdown => render_markdown(result),
        ReportFormat::Html => render_html(result),
    })
}

fn kind_label(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::MissingInB => "mancante",
        DiffKind::AddedInB => "aggiunta",
        DiffKind::ValueChanged => "valore diverso",
        DiffKind::TypeChanged => "tipo diverso",
    }
}

fn severity_label(sev: Severity) -> &'static str {
    match sev {
        Severity::Info => "info",
        Severity::Warning => "warning",
        Severity::Critical => "critical",
    }
}

fn status_label(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Identical => "identico",
        FileStatus::Modified => "modificato",
        FileStatus::Added => "aggiunto",
        FileStatus::Removed => "eliminato",
    }
}

fn render_markdown(result: &CompareResult) -> String {
    let mut out = String::new();
    out.push_str(&format!("# ConfigLens — {} vs {}\n\n", result.label_a, result.label_b));
    out.push_str(&format!(
        "**{}** identici · **{}** modificati · **{}** aggiunti · **{}** eliminati{}\n\n",
        result.summary.identical,
        result.summary.modified,
        result.summary.added,
        result.summary.removed,
        if result.helm_mode { " · modalità Helm attiva" } else { "" },
    ));

    for file in &result.files {
        if file.status == FileStatus::Identical {
            continue;
        }
        out.push_str(&format!("## {} ({})\n\n", file.rel_path, status_label(file.status)));
        if !file.diffs.is_empty() {
            out.push_str("| Path | Tipo differenza | Severità | ");
            out.push_str(&format!("{} | {} |\n", result.label_a, result.label_b));
            out.push_str("|---|---|---|---|---|\n");
            for d in &file.diffs {
                let va = d.value_a.as_ref().map(|v| v.rendered.as_str()).unwrap_or("—");
                let vb = d.value_b.as_ref().map(|v| v.rendered.as_str()).unwrap_or("—");
                out.push_str(&format!(
                    "| `{}` | {} | {} | {} | {} |\n",
                    d.path,
                    kind_label(d.kind),
                    severity_label(d.severity),
                    va,
                    vb
                ));
            }
            out.push('\n');
        }
    }
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_html(result: &CompareResult) -> String {
    let mut rows = String::new();
    for file in &result.files {
        let badge_class = match file.status {
            FileStatus::Identical => "identical",
            FileStatus::Modified => "modified",
            FileStatus::Added => "added",
            FileStatus::Removed => "removed",
        };
        rows.push_str(&format!(
            "<tr class=\"file-row {badge_class}\"><td colspan=\"5\"><strong>{}</strong> <span class=\"badge {badge_class}\">{}</span></td></tr>\n",
            html_escape(&file.rel_path),
            status_label(file.status)
        ));
        for d in &file.diffs {
            let va = d.value_a.as_ref().map(|v| html_escape(&v.rendered)).unwrap_or_else(|| "—".to_string());
            let vb = d.value_b.as_ref().map(|v| html_escape(&v.rendered)).unwrap_or_else(|| "—".to_string());
            rows.push_str(&format!(
                "<tr><td class=\"path\">{}</td><td>{}</td><td class=\"sev {}\">{}</td><td>{}</td><td>{}</td></tr>\n",
                html_escape(&d.path),
                kind_label(d.kind),
                severity_label(d.severity),
                severity_label(d.severity),
                va,
                vb
            ));
        }
    }

    format!(
        r#"<!doctype html>
<html lang="it">
<head>
<meta charset="utf-8">
<title>ConfigLens report — {label_a} vs {label_b}</title>
<style>
  body {{ font-family: -apple-system, "Segoe UI", sans-serif; margin: 2rem; color: #1f2328; background: #fff; }}
  h1 {{ font-size: 1.4rem; }}
  .summary {{ margin-bottom: 1.5rem; color: #57606a; }}
  table {{ border-collapse: collapse; width: 100%; }}
  td {{ padding: 0.4rem 0.6rem; border-bottom: 1px solid #e6e8eb; font-size: 0.9rem; }}
  .path {{ font-family: ui-monospace, Menlo, monospace; }}
  .badge {{ font-size: 0.75rem; padding: 0.1rem 0.5rem; border-radius: 999px; }}
  .badge.identical {{ background: #dafbe1; color: #1a7f37; }}
  .badge.modified {{ background: #fff8c5; color: #9a6700; }}
  .badge.added {{ background: #ddf4ff; color: #0969da; }}
  .badge.removed {{ background: #ffebe9; color: #cf222e; }}
  .file-row td {{ background: #f6f8fa; padding-top: 0.8rem; }}
  .sev.critical {{ color: #cf222e; font-weight: 600; }}
  .sev.warning {{ color: #9a6700; font-weight: 600; }}
</style>
</head>
<body>
<h1>ConfigLens — {label_a} vs {label_b}</h1>
<p class="summary">{identical} identici &middot; {modified} modificati &middot; {added} aggiunti &middot; {removed} eliminati{helm}</p>
<table>
<thead><tr><th>Path</th><th>Tipo</th><th>Severità</th><th>{label_a}</th><th>{label_b}</th></tr></thead>
<tbody>
{rows}
</tbody>
</table>
</body>
</html>
"#,
        label_a = html_escape(&result.label_a),
        label_b = html_escape(&result.label_b),
        identical = result.summary.identical,
        modified = result.summary.modified,
        added = result.summary.added,
        removed = result.summary.removed,
        helm = if result.helm_mode { " &middot; modalità Helm attiva" } else { "" },
        rows = rows,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::compare_folders;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn json_report_round_trips_through_serde() {
        let dir_a = tempdir().unwrap();
        let dir_b = tempdir().unwrap();
        fs::write(dir_a.path().join("a.yaml"), "x: 1\n").unwrap();
        fs::write(dir_b.path().join("a.yaml"), "x: 2\n").unwrap();
        let result = compare_folders(dir_a.path(), dir_b.path(), "DEV", "UAT").unwrap();
        let json = render_report(&result, ReportFormat::Json).unwrap();
        let parsed: CompareResult = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.summary.modified, 1);
    }

    #[test]
    fn markdown_and_html_do_not_leak_secret_values() {
        let dir_a = tempdir().unwrap();
        let dir_b = tempdir().unwrap();
        fs::write(dir_a.path().join("a.yaml"), "password: hunter2\n").unwrap();
        fs::write(dir_b.path().join("a.yaml"), "password: hunter3\n").unwrap();
        let result = compare_folders(dir_a.path(), dir_b.path(), "DEV", "UAT").unwrap();

        let md = render_report(&result, ReportFormat::Markdown).unwrap();
        assert!(!md.contains("hunter2") && !md.contains("hunter3"));
        assert!(md.contains("********"));

        let html = render_report(&result, ReportFormat::Html).unwrap();
        assert!(!html.contains("hunter2") && !html.contains("hunter3"));
        assert!(html.contains("********"));
    }
}
