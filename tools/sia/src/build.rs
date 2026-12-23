//! Motor unificado de compilación en Rust: Markdown único -> PDF (Typst) + Word (`.docx`) en paralelo.
//!
//! No requiere Quarto ni Python para los targets configurados con `engine = "rust"` (`chapters`):
//! 1. Ensambla un único documento Markdown en memoria a partir de `chapters` y `meta`.
//! 2. Pre-rasteriza imágenes `.svg` a PNG en caché usando `typst` (solo para la salida Word).
//! 3. Ejecuta en paralelo `pandoc -> typst -> PDF` y `pandoc -> DOCX`.
//! 4. Extrae títulos y páginas lógicas exactas vía `typst eval` e inyecta estilos APA 7 y TOC en el `.docx`.

use crate::config::{SiaConfig, TargetConfig, TargetMeta};
use crate::docx::{postprocess_docx, TocItem};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Instant;

/// Qué formatos generar en una invocación de `sia build`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildMode {
    Both,
    PdfOnly,
    WordOnly,
}

/// Resultado de compilación de un formato.
#[derive(Debug, Clone)]
pub struct BuildArtifact {
    pub label: &'static str,
    pub path: PathBuf,
    pub elapsed_secs: f64,
    pub size_kb: f64,
}

#[derive(Debug, Deserialize)]
struct TypstHeadingRaw {
    level: u8,
    title: String,
    page: u32,
}

struct TempFileGuard(PathBuf);
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

const DEFAULT_APA7_TYPST: &str = r##"// Estilo APA 7ma Edición integrado por `sia`
#set page(paper: "a4", margin: 2.54cm)
#set text(font: "Arial", size: 12pt, lang: "es", hyphenate: false)
#set par(justify: true, leading: 0.75em, first-line-indent: 1.27cm)

#show outline.entry.where(level: 1): set text(weight: "bold")

#show heading.where(level: 1): it => align(center)[
  #block(width: 100%, spacing: 14pt)[
    #text(weight: "bold", size: 12pt)[#it.body]
  ]
] + par[]

#show heading.where(level: 2): it => block(spacing: 12pt)[
  #set align(left)
  #text(weight: "bold", size: 12pt)[#it.body]
] + par[]

#show heading.where(level: 3): it => block(spacing: 10pt)[
  #set align(left)
  #text(weight: "bold", style: "italic", size: 12pt)[#it.body]
] + par[]

#show heading.where(level: 4): it => block(spacing: 8pt)[
  #set align(left)
  #text(weight: "bold", size: 11pt)[#it.body]
] + par[]

#show quote: it => block(inset: (left: 1.27cm), spacing: 10pt)[
  #set par(justify: true, first-line-indent: 0pt, leading: 0.75em)
  #it.body
]

#show table: it => {
  set text(size: 8.2pt)
  set par(first-line-indent: 0pt, leading: 0.48em, justify: false, spacing: 0.3em)
  block(
    width: 100%,
    breakable: true,
    above: 5pt,
    below: 5pt,
    stroke: (top: 1pt + black, bottom: 1pt + black),
  )[#it]
}
#set table(
  stroke: none,
  inset: (x: 5pt, y: 3.6pt)
)
#show table.cell: set par(first-line-indent: 0pt, leading: 0.48em, justify: false, spacing: 0.3em)
#show table.cell.where(y: 0): set text(weight: "bold")

#show figure: it => block(spacing: 10pt)[#it]
#show figure.caption: it => {
  set text(size: 9.5pt)
  set par(first-line-indent: 0pt, leading: 0.5em)
  it
}
"##;

/// Compila el target indicado según `mode`.
/// Si `raw_docx` es `true`, omite el post-procesamiento OpenXML APA 7 sobre el `.docx`.
pub fn build_target(
    root: &Path,
    cfg: &SiaConfig,
    target_name: Option<&str>,
    mode: BuildMode,
    raw_docx: bool,
) -> Result<Vec<BuildArtifact>, String> {
    let (target_id, target) = cfg
        .resolve_target(target_name)
        .map_err(|e| e.to_string())?;

    if target.uses_rust_engine() {
        return build_rust_native(root, target_id, target, mode, raw_docx);
    }

    build_legacy_quarto(root, target_id, target, mode, raw_docx)
}

/// Compila todos los targets declarados en `sia.toml`.
pub fn build_all_targets(
    root: &Path,
    cfg: &SiaConfig,
    mode: BuildMode,
    raw_docx: bool,
) -> Result<Vec<(String, Result<Vec<BuildArtifact>, String>)>, String> {
    let mut results = Vec::new();
    for id in cfg.targets.keys() {
        let res = build_target(root, cfg, Some(id), mode, raw_docx);
        results.push((id.clone(), res));
    }
    Ok(results)
}

fn build_rust_native(
    root: &Path,
    target_id: &str,
    target: &TargetConfig,
    mode: BuildMode,
    raw_docx: bool,
) -> Result<Vec<BuildArtifact>, String> {
    let base_dir = target
        .base_dir
        .as_ref()
        .map(|d| root.join(d))
        .unwrap_or_else(|| root.to_path_buf());
    let pandoc = resolve_tool("pandoc")?;
    let typst = resolve_tool("typst")?;
    let filter_exe = resolve_filter_exe(root)?;
    let markdown = assemble_unified_markdown(root, target)?;

    let need_pdf = matches!(mode, BuildMode::Both | BuildMode::PdfOnly);
    let need_word = matches!(mode, BuildMode::Both | BuildMode::WordOnly);

    let svg_map = if need_word {
        prerender_svgs(&typst, &base_dir, &markdown)?
    } else {
        HashMap::new()
    };

    let tmp_typ_path = base_dir.join(format!(".sia_tmp_{target_id}.typ"));
    let _typ_guard = TempFileGuard(tmp_typ_path.clone());
    let tmp_docx_path = env::temp_dir().join(format!("sia_tmp_{target_id}.docx"));
    let _docx_guard = TempFileGuard(tmp_docx_path.clone());

    let bib_abs = target.bib.as_ref().map(|b| root.join(b));
    let csl_abs = target.csl.as_ref().map(|c| root.join(c));
    let pdf_out = root.join(&target.pdf_out);
    let docx_out = root.join(&target.docx_out);

    let styles_prefix = target
        .estilos
        .as_ref()
        .and_then(|e| fs::read_to_string(root.join(e)).ok())
        .map(|s| {
            format!(
                "#set page(paper: \"a4\", margin: 2.54cm)\n#set text(font: \"Arial\", size: 12pt, lang: \"es\", hyphenate: false)\n{s}\n"
            )
        })
        .unwrap_or_else(|| DEFAULT_APA7_TYPST.to_string());

    let need_typst_toc = need_word && !raw_docx;

    // Ejecución paralela: Pandoc->Typst->PDF (y extracción de TOC si hace falta Word APA 7) vs Pandoc->DOCX.
    let (pdf_res, docx_res) = thread::scope(|scope| {
        let h_pdf = if need_pdf || need_typst_toc {
            Some(scope.spawn(|| -> Result<(Option<BuildArtifact>, Vec<TocItem>), String> {
                let t0 = Instant::now();
                let typ_body = run_pandoc_to_stdout(
                    &pandoc,
                    &filter_exe,
                    &base_dir,
                    "typst",
                    &markdown,
                    bib_abs.as_deref(),
                    csl_abs.as_deref(),
                    None,
                )?;

                let full_typ = format!("{styles_prefix}\n{typ_body}");
                fs::write(&tmp_typ_path, full_typ)
                    .map_err(|e| format!("Error escribiendo Typst temporal: {e}"))?;

                let toc = if need_typst_toc {
                    query_typst_toc(&typst, &tmp_typ_path, &base_dir)?
                } else {
                    Vec::new()
                };
                let artifact = if need_pdf {
                    if let Some(p) = pdf_out.parent() {
                        fs::create_dir_all(p).map_err(|e| e.to_string())?;
                    }
                    let out = Command::new(&typst)
                        .arg("compile")
                        .arg(&tmp_typ_path)
                        .arg(&pdf_out)
                        .arg("--root")
                        .arg(&base_dir)
                        .output()
                        .map_err(|e| format!("No se pudo ejecutar `typst`: {e}"))?;
                    if !out.status.success() {
                        return Err(format!(
                            "Typst falló:\n{}",
                            String::from_utf8_lossy(&out.stderr)
                        ));
                    }
                    let size_kb = fs::metadata(&pdf_out)
                        .map(|m| m.len() as f64 / 1024.0)
                        .unwrap_or(0.0);
                    Some(BuildArtifact {
                        label: "PDF",
                        path: pdf_out.clone(),
                        elapsed_secs: t0.elapsed().as_secs_f64(),
                        size_kb,
                    })
                } else {
                    None
                };

                Ok((artifact, toc))
            }))
        } else {
            None
        };

        let h_docx = if need_word {
            Some(scope.spawn(|| -> Result<f64, String> {
                let t0 = Instant::now();
                run_pandoc_to_docx(
                    &pandoc,
                    &filter_exe,
                    &base_dir,
                    &markdown,
                    bib_abs.as_deref(),
                    csl_abs.as_deref(),
                    &svg_map,
                    &tmp_docx_path,
                )?;
                Ok(t0.elapsed().as_secs_f64())
            }))
        } else {
            None
        };

        let pdf_out_res = match h_pdf {
            Some(h) => h
                .join()
                .map_err(|_| "Fallo en hilo PDF".to_string())
                .and_then(|r| r),
            None => Ok((None, Vec::new())),
        };
        let docx_out_res = match h_docx {
            Some(h) => h
                .join()
                .map_err(|_| "Fallo en hilo DOCX".to_string())
                .and_then(|r| r),
            None => Ok(0.0),
        };
        (pdf_out_res, docx_out_res)
    });

    let (pdf_artifact, toc_items) = pdf_res?;
    let pandoc_docx_secs = docx_res?;

    let mut artifacts = Vec::new();
    if let Some(pdf_art) = pdf_artifact {
        artifacts.push(pdf_art);
    }

    if need_word {
        let t_post = Instant::now();
        if !raw_docx {
            postprocess_docx(&tmp_docx_path, &toc_items)?;
        }
        if let Some(p) = docx_out.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::copy(&tmp_docx_path, &docx_out).map_err(|e| {
            format!(
                "No se pudo copiar `{}` (¿está abierto en Word?): {e}",
                docx_out.display()
            )
        })?;
        let size_kb = fs::metadata(&docx_out)
            .map(|m| m.len() as f64 / 1024.0)
            .unwrap_or(0.0);
        artifacts.push(BuildArtifact {
            label: "WORD",
            path: docx_out,
            elapsed_secs: pandoc_docx_secs + t_post.elapsed().as_secs_f64(),
            size_kb,
        });
    }

    Ok(artifacts)
}

fn assemble_unified_markdown(root: &Path, target: &TargetConfig) -> Result<String, String> {
    let mut md = String::new();
    if let Some(meta) = &target.meta {
        md.push_str(&format_yaml_frontmatter(meta));
    } else {
        md.push_str("---\nlang: es\n---\n\n");
    }

    if target.meta.is_some() {
        md.push_str(
            "::: {.tfg-caratula}\n:::\n\n::: {.tfg-pagebreak}\n:::\n\n::: {.tfg-indice}\n:::\n\n::: {.tfg-pagebreak}\n:::\n\n::: {.tfg-inicio-cuerpo}\n:::\n\n",
        );
    }

    let pagebreak_re =
        Regex::new(r"(\{\{<\s*pagebreak\s*>\}\}|<!--\s*pagebreak\s*-->)").expect("regex válido");
    for chapter_path in target.source_files(root) {
        let raw = fs::read_to_string(&chapter_path)
            .map_err(|e| format!("No se pudo leer `{}`: {e}", chapter_path.display()))?;
        let stripped = strip_leading_yaml(&raw);
        let clean_body = pagebreak_re.replace_all(stripped, "::: {.tfg-pagebreak}\n:::");
        md.push_str(clean_body.trim());
        md.push_str("\n\n");
    }

    Ok(md)
}

fn format_yaml_frontmatter(meta: &TargetMeta) -> String {
    let mut y = String::from("---\nlang: es\ntfg:\n");
    let push_kv = |buf: &mut String, k: &str, v: &str| {
        let esc = v.replace('"', "\\\"");
        buf.push_str(&format!("  {k}: \"{esc}\"\n"));
    };
    push_kv(&mut y, "titulo", &meta.titulo);
    push_kv(&mut y, "subtitulo", &meta.subtitulo);
    push_kv(&mut y, "institucion", &meta.institucion);
    push_kv(&mut y, "sede", &meta.sede);
    push_kv(&mut y, "departamento", &meta.departamento);
    push_kv(&mut y, "carrera", &meta.carrera);
    push_kv(&mut y, "materia", &meta.materia);
    y.push_str("  profesores:\n");
    for p in &meta.profesores {
        let esc = p.replace('"', "\\\"");
        y.push_str(&format!("    - \"{esc}\"\n"));
    }
    push_kv(&mut y, "estudiante", &meta.estudiante);
    push_kv(&mut y, "dni_legajo", &meta.dni_legajo);
    push_kv(&mut y, "email", &meta.email);
    push_kv(&mut y, "director", &meta.director);
    push_kv(&mut y, "codirector", &meta.codirector);
    push_kv(&mut y, "anio", &meta.anio);
    push_kv(&mut y, "logo", &meta.logo);
    y.push_str("---\n\n");
    y
}

fn strip_leading_yaml(raw: &str) -> &str {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if let Some(rest) = trimmed.strip_prefix("---\r\n").or_else(|| trimmed.strip_prefix("---\n")) {
        if let Some(end) = rest.find("\n---") {
            let after = &rest[end + 4..];
            return after.trim_start_matches(&['\r', '\n'][..]);
        }
    }
    trimmed
}

fn prerender_svgs(
    typst: &Path,
    base_dir: &Path,
    markdown: &str,
) -> Result<HashMap<String, String>, String> {
    let img_re = Regex::new(r"!\[[^\]]*\]\(([^)]+\.svg)\)").expect("regex válido");
    let cache_dir = env::temp_dir().join("sia-svg-cache");
    fs::create_dir_all(&cache_dir).map_err(|e| format!("Error creando caché SVG: {e}"))?;

    let mut map = HashMap::new();
    for cap in img_re.captures_iter(markdown) {
        let rel = cap[1].trim().replace('\\', "/");
        if map.contains_key(&rel) {
            continue;
        }
        let abs = base_dir.join(&rel);
        if !abs.is_file() {
            continue;
        }
        let bytes = fs::read(&abs).map_err(|e| e.to_string())?;
        let hash = fnv1a_bytes(&bytes);
        let png_path = cache_dir.join(format!("{hash:016x}.png"));

        if !png_path.is_file() {
            let snippet = format!(
                "#set page(width: auto, height: auto, margin: 0pt, fill: white)\n#image(\"{rel}\")\n"
            );
            let mut child = Command::new(typst)
                .arg("compile")
                .arg("-")
                .arg(&png_path)
                .arg("--root")
                .arg(base_dir)
                .arg("--format")
                .arg("png")
                .arg("--ppi")
                .arg("220")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("Error lanzando `typst` para SVG->PNG: {e}"))?;
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(snippet.as_bytes()).map_err(|e| e.to_string())?;
            }
            let out = child.wait_with_output().map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!(
                    "Error rasterizando SVG `{rel}`:\n{}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
        }
        map.insert(rel, png_path.to_string_lossy().into_owned());
    }
    Ok(map)
}

fn run_pandoc_to_stdout(
    pandoc: &Path,
    filter_exe: &Path,
    base_dir: &Path,
    to_fmt: &str,
    markdown: &str,
    bib: Option<&Path>,
    csl: Option<&Path>,
    svg_map: Option<&HashMap<String, String>>,
) -> Result<String, String> {
    let mut cmd = build_pandoc_cmd(pandoc, filter_exe, base_dir, to_fmt, bib, csl, svg_map);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("Error lanzando `pandoc`: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(markdown.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "Pandoc ({to_fmt}) falló:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[allow(clippy::too_many_arguments)]
fn run_pandoc_to_docx(
    pandoc: &Path,
    filter_exe: &Path,
    base_dir: &Path,
    markdown: &str,
    bib: Option<&Path>,
    csl: Option<&Path>,
    svg_map: &HashMap<String, String>,
    out_path: &Path,
) -> Result<(), String> {
    let mut cmd = build_pandoc_cmd(
        pandoc,
        filter_exe,
        base_dir,
        "docx",
        bib,
        csl,
        Some(svg_map),
    );
    cmd.arg("-o").arg(out_path);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("Error lanzando `pandoc`: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(markdown.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "Pandoc (docx) falló:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

fn build_pandoc_cmd(
    pandoc: &Path,
    filter_exe: &Path,
    base_dir: &Path,
    to_fmt: &str,
    bib: Option<&Path>,
    csl: Option<&Path>,
    svg_map: Option<&HashMap<String, String>>,
) -> Command {
    let mut cmd = Command::new(pandoc);
    cmd.arg("-f")
        .arg("markdown-implicit_figures")
        .arg("-t")
        .arg(to_fmt)
        .arg("-M")
        .arg("lang=es")
        .arg("--resource-path")
        .arg(base_dir);

    if let Some(b) = bib {
        if b.is_file() {
            cmd.arg("--citeproc").arg("--bibliography").arg(b);
            if let Some(c) = csl {
                if c.is_file() {
                    cmd.arg("--csl").arg(c);
                }
            }
        }
    }
    cmd.arg("--filter").arg(filter_exe);

    if let Some(map) = svg_map {
        if let Ok(json_str) = serde_json::to_string(map) {
            cmd.env("SIA_SVG_MAP", json_str);
        }
    }
    cmd
}

fn query_typst_toc(typst: &Path, typ_file: &Path, base_dir: &Path) -> Result<Vec<TocItem>, String> {
    let expr = r#"let sp = [ ].func(); let plain(el) = if type(el) == str { el } else if el.func() == sp { " " } else if el.has("text") { el.text } else if el.has("children") { el.children.map(plain).join() } else if el.has("body") { plain(el.body) } else { "" }; query(heading.where(outlined: true)).map(h => (level: h.level, title: plain(h.body), page: counter(page).at(h.location()).first()))"#;
    let out = Command::new(typst)
        .arg("eval")
        .arg(expr)
        .arg("--in")
        .arg(typ_file)
        .arg("--root")
        .arg(base_dir)
        .output()
        .map_err(|e| format!("Error ejecutando `typst eval`: {e}"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let first_line = stderr.lines().next().unwrap_or("fallo sin detalle");
        eprintln!(
            " [AVISO] `typst eval` no pudo extraer el TOC dinámico (usando respaldo XML): {first_line}"
        );
        return Ok(Vec::new());
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    match serde_json::from_str::<Vec<TypstHeadingRaw>>(&raw) {
        Ok(parsed) => Ok(parsed
            .into_iter()
            .map(|h| TocItem {
                level: h.level,
                title: h.title.trim().to_string(),
                page: h.page,
            })
            .collect()),
        Err(e) => {
            eprintln!(
                " [AVISO] Salida JSON inesperada de `typst eval` para TOC (usando respaldo XML): {e}"
            );
            Ok(Vec::new())
        }
    }
}

fn resolve_filter_exe(root: &Path) -> Result<PathBuf, String> {
    let local_bin = root.join("tools").join("sia").join("bin").join("sia-filter.exe");
    if local_bin.is_file() {
        return Ok(local_bin);
    }
    if let Ok(cur_exe) = env::current_exe() {
        if let Some(dir) = cur_exe.parent() {
            let sibling = dir.join(if cfg!(windows) { "sia-filter.exe" } else { "sia-filter" });
            if sibling.is_file() {
                return Ok(sibling);
            }
        }
    }
    Err("No se encontró `sia-filter.exe`. Compilá con `cargo build --release`.".to_string())
}

fn resolve_tool(name: &str) -> Result<PathBuf, String> {
    let exe_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };

    if Command::new(&exe_name)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
    {
        return Ok(PathBuf::from(exe_name));
    }

    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        let q_tools = PathBuf::from(local_app)
            .join("Programs")
            .join("Quarto")
            .join("bin")
            .join("tools");
        let direct = q_tools.join(&exe_name);
        if direct.is_file() {
            return Ok(direct);
        }
        let x64 = q_tools.join("x86_64").join(&exe_name);
        if x64.is_file() {
            return Ok(x64);
        }
    }

    Err(format!(
        "No se encontró `{name}` en PATH ni en la instalación estándar."
    ))
}

fn fnv1a_bytes(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn build_legacy_quarto(
    root: &Path,
    target_id: &str,
    target: &TargetConfig,
    mode: BuildMode,
    raw_docx: bool,
) -> Result<Vec<BuildArtifact>, String> {
    let qmd_rel = target
        .qmd
        .as_ref()
        .ok_or_else(|| format!("Target `{target_id}` no tiene `qmd` ni `chapters`."))?;
    let qmd_abs = root.join(qmd_rel);
    if !qmd_abs.is_file() {
        return Err(format!("No existe `{}` para `{target_id}`.", qmd_abs.display()));
    }

    if let Some(sync_rel) = &target.sync_with {
        sync_bidirectional(&qmd_abs, &root.join(sync_rel));
    }

    let mut artifacts = Vec::new();
    if matches!(mode, BuildMode::Both | BuildMode::PdfOnly) {
        let start = Instant::now();
        let out = Command::new("quarto")
            .arg("render")
            .arg(&qmd_abs)
            .arg("--to")
            .arg("typst")
            .current_dir(root)
            .output()
            .map_err(|e| format!("No se pudo ejecutar `quarto`: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        let tmp_pdf = qmd_abs.with_extension("pdf");
        let pdf_out = root.join(&target.pdf_out);
        if let Some(p) = pdf_out.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::copy(&tmp_pdf, &pdf_out).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp_pdf);
        artifacts.push(BuildArtifact {
            label: "PDF",
            path: pdf_out.clone(),
            elapsed_secs: start.elapsed().as_secs_f64(),
            size_kb: fs::metadata(&pdf_out).map(|m| m.len() as f64 / 1024.0).unwrap_or(0.0),
        });
    }

    if matches!(mode, BuildMode::Both | BuildMode::WordOnly) {
        let start = Instant::now();
        let out = Command::new("quarto")
            .arg("render")
            .arg(&qmd_abs)
            .arg("--to")
            .arg("docx")
            .current_dir(root)
            .output()
            .map_err(|e| format!("No se pudo ejecutar `quarto`: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        let tmp_docx = qmd_abs.with_extension("docx");
        if !raw_docx {
            postprocess_docx(&tmp_docx, &[])?;
        }
        let docx_out = root.join(&target.docx_out);
        if let Some(p) = docx_out.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::copy(&tmp_docx, &docx_out).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp_docx);
        artifacts.push(BuildArtifact {
            label: "WORD",
            path: docx_out.clone(),
            elapsed_secs: start.elapsed().as_secs_f64(),
            size_kb: fs::metadata(&docx_out).map(|m| m.len() as f64 / 1024.0).unwrap_or(0.0),
        });
    }

    Ok(artifacts)
}

fn sync_bidirectional(orig: &Path, entrega: &Path) {
    if orig == entrega {
        return;
    }
    match (orig.is_file(), entrega.is_file()) {
        (true, true) => {
            let m_orig = fs::metadata(orig).and_then(|m| m.modified()).ok();
            let m_entr = fs::metadata(entrega).and_then(|m| m.modified()).ok();
            if let (Some(to), Some(te)) = (m_orig, m_entr) {
                if te > to {
                    let _ = fs::copy(entrega, orig);
                } else if to > te {
                    let _ = fs::copy(orig, entrega);
                }
            }
        }
        (true, false) => {
            if let Some(p) = entrega.parent() {
                let _ = fs::create_dir_all(p);
            }
            let _ = fs::copy(orig, entrega);
        }
        (false, true) => {
            if let Some(p) = orig.parent() {
                let _ = fs::create_dir_all(p);
            }
            let _ = fs::copy(entrega, orig);
        }
        (false, false) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_leading_yaml_cleanly() {
        let raw = "---\ntitle: X\n---\n\n# Intro\nHola";
        assert_eq!(strip_leading_yaml(raw), "# Intro\nHola");
    }
}
