//! Auditoría académica y estructural del repositorio SIA (citas `.bib`, reglas APA 7 e higiene).

use crate::config::SiaConfig;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const QUARTO_XREF_PREFIXES: &[&str] = &[
    "fig-", "tbl-", "sec-", "eq-", "lst-", "thm-", "lem-", "cor-", "prp-", "cnj-", "def-", "exm-",
    "exr-", "apx-",
];

static RE_BIB_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^@\w+\{([^,\s]+)\s*,").unwrap());
static RE_BIB_ENTRY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)@\w+\{([^,\s]+),.*?\n\}").unwrap());
static RE_BIB_YEAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"year\s*=\s*[\{\"](\d{4})[\}\"]"#).unwrap());
static RE_KEY_YEAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[^0-9])((?:19|20)\d{2})$").unwrap());
static RE_CITE_KEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[^A-Za-z0-9_.\-\\])@([a-zA-Z][a-zA-Z0-9_:\-]*[a-zA-Z0-9])").unwrap()
});
static RE_ASCII_DOTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.{4,}").unwrap());
static RE_NDOC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:N~doc~|N_doc|N_\{\\text\{doc\}\})\s*(?:≈|\\approx|=)\s*(\d+)").unwrap()
});
static RE_NEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:N~est~|N_est|N_\{\\text\{est\}\})\s*(?:≈|\\approx|=)\s*(\d+)").unwrap()
});
static RE_CUAL_N: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)cualitativa[^\n]{0,40}?\bn\s*=\s*(\d+)\s+informantes").unwrap()
});
static RE_CUAN_N: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)cuantitativa[^\n]{0,50}?\bn\s*=\s*(\d+)").unwrap()
});
static RE_PRESUPUESTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\?\$\s*([0-9]{2,3}\.[0-9]{3})(?:\s*ARS|\*\*)").unwrap()
});

/// Nivel de severidad de un hallazgo de auditoría.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// Hallazgo individual reportado por `sia audit`.
#[derive(Debug, Clone)]
pub struct Finding {
    pub severity: Severity,
    pub category: &'static str,
    pub file: String,
    pub message: String,
}

/// Resumen completo de una corrida de auditoría.
#[derive(Debug, Default)]
pub struct AuditReport {
    pub bib_entries: usize,
    pub cited_keys: usize,
    pub findings: Vec<Finding>,
}

impl AuditReport {
    pub fn errors_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count()
    }

    pub fn warnings_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == Severity::Warning)
            .count()
    }
}

/// Ejecuta la auditoría integral sobre el target seleccionado y los recursos transversales.
pub fn run_audit(root: &Path, cfg: &SiaConfig, target_name: Option<&str>) -> Result<AuditReport, String> {
    let (target_id, target) = cfg
        .resolve_target(target_name)
        .map_err(|e| e.to_string())?;

    let mut report = AuditReport::default();

    // 1. Recolectar archivos fuente (`.md` / `.qmd`) del target.
    let qmd_files = target.source_files(root);
    if qmd_files.is_empty() {
        report.findings.push(Finding {
            severity: Severity::Error,
            category: "Archivos",
            file: target_id.to_string(),
            message: format!("No se encontraron archivos fuente para el target `{target_id}`."),
        });
        return Ok(report);
    }

    // 2. Auditar referencias `.bib` vs citas `@clave` en `.qmd`.
    if let Some(bib_rel) = &target.bib {
        let bib_abs = root.join(bib_rel);
        audit_bibliography(root, &bib_abs, &qmd_files, &mut report);
    }

    // 3. Auditar reglas de formato APA 7 / CURZAS en `.qmd` y `estilos.typ`.
    for qmd in &qmd_files {
        audit_qmd_style(root, qmd, &mut report);
    }
    if let Some(estilos_rel) = &target.estilos {
        audit_typst_style(root, &root.join(estilos_rel), &mut report);
    }

    // 4. Higiene de raíz (no dejar borradores `.pdf`/`.docx`/`.tmp` sueltos en la raíz).
    audit_root_hygiene(root, &mut report);

    // 5. Consistencia entre documento final y `presentacion/` + `diapositivas_defensa_tfg.qmd`.
    audit_presentation_consistency(root, cfg, &qmd_files, &mut report);

    Ok(report)
}

// (La recolección de archivos fuente ahora vive en `TargetConfig::source_files`)

fn rel_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn audit_bibliography(root: &Path, bib_path: &Path, qmds: &[PathBuf], report: &mut AuditReport) {
    let Ok(bib_raw) = fs::read_to_string(bib_path) else {
        report.findings.push(Finding {
            severity: Severity::Error,
            category: "Bibliografía",
            file: rel_display(root, bib_path),
            message: "No se pudo leer el archivo `.bib` configurado.".to_string(),
        });
        return;
    };

    let mut bib_keys = BTreeSet::new();
    let mut duplicates = Vec::new();
    for cap in RE_BIB_KEY.captures_iter(&bib_raw) {
        let key = cap[1].to_string();
        if !bib_keys.insert(key.clone()) {
            duplicates.push(key);
        }
    }
    report.bib_entries = bib_keys.len();

    for dup in duplicates {
        report.findings.push(Finding {
            severity: Severity::Error,
            category: "Bibliografía",
            file: rel_display(root, bib_path),
            message: format!("Clave BibTeX duplicada: `{dup}`."),
        });
    }

    // Detectar anomalía frecuente: clave con año en el nombre distinto al campo `year` (ej. longo2006 con year={2004}).
    for cap in RE_BIB_ENTRY.captures_iter(&bib_raw) {
        let full = &cap[0];
        let key = &cap[1];
        if let (Some(ky), Some(yf)) = (RE_KEY_YEAR.captures(key), RE_BIB_YEAR.captures(full)) {
            if ky[1] != yf[1] {
                report.findings.push(Finding {
                    severity: Severity::Warning,
                    category: "Bibliografía",
                    file: rel_display(root, bib_path),
                    message: format!(
                        "La clave `{key}` indica año {}, pero su campo `year` declara {}.",
                        &ky[1], &yf[1]
                    ),
                });
            }
        }
    }

    // Extraer citas `@clave` (con o sin año al final) ignorando YAML, bloques de código, emails y referencias cruzadas Quarto (`@fig-`, `@tbl-`, etc.).
    let mut cited: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for qmd in qmds {
        let Ok(raw) = fs::read_to_string(qmd) else {
            continue;
        };
        let cleaned = strip_yaml_and_code_blocks(&raw);
        let rel = rel_display(root, qmd);
        for cap in RE_CITE_KEY.captures_iter(&cleaned) {
            let key = &cap[1];
            let lower = key.to_ascii_lowercase();
            if !bib_keys.contains(key)
                && QUARTO_XREF_PREFIXES.iter().any(|p| lower.starts_with(p))
            {
                continue;
            }
            cited.entry(key.to_string()).or_default().push(rel.clone());
        }
    }
    report.cited_keys = cited.len();

    for (key, files) in &cited {
        if !bib_keys.contains(key) {
            report.findings.push(Finding {
                severity: Severity::Error,
                category: "Citas",
                file: files[0].clone(),
                message: format!("Cita huérfana `@{key}`: no existe en `{}`.", rel_display(root, bib_path)),
            });
        }
    }

    for key in &bib_keys {
        if !cited.contains_key(key) {
            report.findings.push(Finding {
                severity: Severity::Warning,
                category: "Bibliografía",
                file: rel_display(root, bib_path),
                message: format!("Entrada `.bib` no citada en el texto: `{key}`."),
            });
        }
    }
}

fn strip_yaml_and_code_blocks(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut lines = raw.lines().peekable();
    let mut in_yaml = false;
    let mut in_fence = false;

    if lines.peek().is_some_and(|l| l.trim() == "---") {
        in_yaml = true;
        lines.next();
    }

    for line in lines {
        let trimmed = line.trim();
        if in_yaml {
            if trimmed == "---" {
                in_yaml = false;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn audit_qmd_style(root: &Path, qmd: &Path, report: &mut AuditReport) {
    let Ok(raw) = fs::read_to_string(qmd) else {
        return;
    };
    let rel = rel_display(root, qmd);
    let cleaned = strip_yaml_and_code_blocks(&raw);

    for (idx, line) in cleaned.lines().enumerate() {
        let line_no = idx + 1;
        if RE_ASCII_DOTS.is_match(line) && !line.trim_start().starts_with(":::") {
            report.findings.push(Finding {
                severity: Severity::Error,
                category: "Formato APA 7",
                file: format!("{rel}:{line_no}"),
                message: "Uso de puntos ASCII consecutivos (`....`); reemplazar por `[Espacio para respuesta abierta]` o línea formal.".to_string(),
            });
        }
        if line.contains("&nbsp;&nbsp;") {
            report.findings.push(Finding {
                severity: Severity::Warning,
                category: "Edición",
                file: format!("{rel}:{line_no}"),
                message: "Espaciado manual con múltiples `&nbsp;`; usar texto limpio o tabla.".to_string(),
            });
        }
        if qmd.extension().and_then(|s| s.to_str()) == Some("md")
            && (line.contains("when-format=") || line.contains("=typst") || line.contains("=openxml"))
        {
            report.findings.push(Finding {
                severity: Severity::Warning,
                category: "Fuente única",
                file: format!("{rel}:{line_no}"),
                message: "Bloque específico de formato en Markdown puro; usar marcadores semánticos o `sia.toml`.".to_string(),
            });
        }
    }
}

fn audit_typst_style(root: &Path, estilos: &Path, report: &mut AuditReport) {
    let Ok(raw) = fs::read_to_string(estilos) else {
        report.findings.push(Finding {
            severity: Severity::Warning,
            category: "Typst",
            file: rel_display(root, estilos),
            message: "No se encontró el archivo `estilos.typ` configurado.".to_string(),
        });
        return;
    };
    let rel = rel_display(root, estilos);
    if !raw.contains("hyphenate: false") {
        report.findings.push(Finding {
            severity: Severity::Error,
            category: "Typst APA 7",
            file: rel.clone(),
            message: "Falta `#set text(hyphenate: false)` exigido por normas APA 7.".to_string(),
        });
    }
    if !raw.contains("1.27cm") {
        report.findings.push(Finding {
            severity: Severity::Warning,
            category: "Typst APA 7",
            file: rel,
            message: "No se detectó sangría reglamentaria `1.27cm` en `estilos.typ`.".to_string(),
        });
    }
}

fn audit_root_hygiene(root: &Path, report: &mut AuditReport) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "pdf" | "docx" | "tmp") {
            report.findings.push(Finding {
                severity: Severity::Warning,
                category: "Higiene raíz",
                file: rel_display(root, &p),
                message: "Archivo temporal/entregable en raíz; mover a `pruebas/` o `entregas/`.".to_string(),
            });
        }
    }
}

fn audit_presentation_consistency(
    root: &Path,
    cfg: &SiaConfig,
    qmds: &[PathBuf],
    report: &mut AuditReport,
) {
    let combined_tfg = qmds
        .iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .collect::<Vec<_>>()
        .join("\n");

    let index_html = root.join(&cfg.presentacion_dir).join("index.html");
    if let Ok(html) = fs::read_to_string(&index_html) {
        if html.contains("cdnjs.cloudflare.com") && !html.contains("vendor/three.min.js") {
            report.findings.push(Finding {
                severity: Severity::Warning,
                category: "Presentación",
                file: rel_display(root, &index_html),
                message: "Three.js depende solo de CDN externo; usar copia local `vendor/three.min.js` para modo offline.".to_string(),
            });
        }
    }

    let pres_data = root.join(&cfg.presentacion_data);
    if let Ok(js) = fs::read_to_string(&pres_data) {
        let rel_js = rel_display(root, &pres_data);
        check_text_drift(&combined_tfg, &js, &rel_js, "Consistencia TFG↔Web", report);
    }

    let slides_qmd = root.join(&cfg.diapositivas_qmd);
    if let Ok(slides) = fs::read_to_string(&slides_qmd) {
        let rel_slides = rel_display(root, &slides_qmd);
        check_text_drift(
            &combined_tfg,
            &slides,
            &rel_slides,
            "Consistencia TFG↔Diapositivas",
            report,
        );
    }
}

fn first_capture<'a>(re: &Regex, text: &'a str) -> Option<&'a str> {
    re.captures(text).and_then(|c| c.get(1)).map(|m| m.as_str())
}

/// Compara dinámicamente parámetros metodológicos, presupuestarios y citas clave entre el TFG y un artefacto derivado.
fn check_text_drift(
    tfg_text: &str,
    derived_text: &str,
    derived_file: &str,
    category: &'static str,
    report: &mut AuditReport,
) {
    if tfg_text.contains("2027") && derived_text.contains("2025–2026") && !derived_text.contains("2027") {
        report.findings.push(Finding {
            severity: Severity::Warning,
            category,
            file: derived_file.to_string(),
            message: "Menciona período `2025–2026` sin `2027`, mientras el TFG proyecta el campo en `2027`.".to_string(),
        });
    }

    if tfg_text.contains("@longo2004") && derived_text.contains("Longo (2006)") {
        report.findings.push(Finding {
            severity: Severity::Warning,
            category,
            file: derived_file.to_string(),
            message: "Cita `Longo (2006)` mientras el TFG cita `@longo2004` (año 2004 en `.bib`).".to_string(),
        });
    }

    let checks: &[(&Regex, &str)] = &[
        (&RE_NDOC, "Población docente (N_doc)"),
        (&RE_NEST, "Población estudiantil (N_est)"),
        (&RE_CUAL_N, "Submuestra cualitativa (n informantes)"),
        (&RE_CUAN_N, "Submuestra cuantitativa (n participantes)"),
        (&RE_PRESUPUESTO, "Presupuesto total estimado ($ ARS)"),
    ];

    for (re, label) in checks {
        if let (Some(tfg_val), Some(der_val)) =
            (first_capture(re, tfg_text), first_capture(re, derived_text))
        {
            if tfg_val != der_val {
                report.findings.push(Finding {
                    severity: Severity::Warning,
                    category,
                    file: derived_file.to_string(),
                    message: format!(
                        "Desfase en {label}: `{der_val}` frente a `{tfg_val}` en el TFG."
                    ),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_citations_inside_yaml_and_code_blocks() {
        let md = "---\ntitle: \"test @fake2020\"\n---\n\n```typst\n#cite(@fake2021)\n```\n\nTexto real [@longo2004].\n";
        let cleaned = strip_yaml_and_code_blocks(md);
        assert!(!cleaned.contains("fake2020"));
        assert!(!cleaned.contains("fake2021"));
        assert!(cleaned.contains("@longo2004"));
    }

    #[test]
    fn detects_yearless_citations_and_ignores_emails_and_quarto_xrefs() {
        let text = "Ver @fig-mapa, escribir a user@gmail.com o user\\@gmail.com y citar [@estatuto_unco; @longo2004].";
        let mut keys = Vec::new();
        for cap in RE_CITE_KEY.captures_iter(text) {
            let k = &cap[1];
            if !QUARTO_XREF_PREFIXES
                .iter()
                .any(|p| k.to_ascii_lowercase().starts_with(p))
            {
                keys.push(k.to_string());
            }
        }
        assert_eq!(keys, vec!["estatuto_unco".to_string(), "longo2004".to_string()]);
    }

    #[test]
    fn detects_dynamic_sample_and_budget_drift() {
        let tfg = "Población Docente (N~doc~ ≈ 38 docentes) y Submuestra Cualitativa (n = 9 informantes clave), Submuestra Cuantitativa Diagnóstica (n = 45 participantes), **$ 160.000**";
        let slides = "N_{\\text{doc}} \\approx 42 docentes · Muestra Cualitativa: n = 9 informantes clave · Muestra Cuantitativa: n = 50 · \\$ 180.000 ARS";
        let mut report = AuditReport::default();
        check_text_drift(tfg, slides, "slides.qmd", "Consistencia TFG↔Diapositivas", &mut report);
        assert_eq!(report.warnings_count(), 3);
    }
}
