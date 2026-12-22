//! Orquestador de compilación Quarto -> PDF (Typst) y Word (.docx).

use crate::config::{SiaConfig, TargetConfig};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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

/// Compila el target indicado según `mode`.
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

    let qmd_abs = root.join(&target.qmd);
    if !qmd_abs.is_file() {
        return Err(format!(
            "No existe el archivo fuente `{}` para `{target_id}`.",
            qmd_abs.display()
        ));
    }

    let mut artifacts = Vec::new();

    if matches!(mode, BuildMode::Both | BuildMode::PdfOnly) {
        artifacts.push(render_pdf_typst(root, target)?);
    }

    if matches!(mode, BuildMode::Both | BuildMode::WordOnly) {
        if raw_docx {
            artifacts.push(render_docx_direct(root, target)?);
        } else {
            artifacts.push(render_docx_via_pipeline(root, target_id, target)?);
        }
    }

    Ok(artifacts)
}

fn render_pdf_typst(root: &Path, target: &TargetConfig) -> Result<BuildArtifact, String> {
    let qmd_abs = root.join(&target.qmd);
    let pdf_out = root.join(&target.pdf_out);
    let tmp_pdf = qmd_abs.with_extension("pdf");

    let start = Instant::now();
    let output = Command::new("quarto")
        .arg("render")
        .arg(&qmd_abs)
        .arg("--to")
        .arg("typst")
        .current_dir(root)
        .output()
        .map_err(|e| format!("No se pudo ejecutar `quarto`: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        return Err(format!("Quarto (Typst) falló:\n{err}\n{out}"));
    }

    if !tmp_pdf.is_file() {
        return Err(format!(
            "Quarto finalizó pero no produjo `{}`.",
            tmp_pdf.display()
        ));
    }

    if let Some(parent) = pdf_out.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Error creando carpeta salida: {e}"))?;
    }
    fs::copy(&tmp_pdf, &pdf_out).map_err(|e| format!("Error copiando PDF final: {e}"))?;
    let _ = fs::remove_file(&tmp_pdf);

    let size_kb = fs::metadata(&pdf_out)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);

    Ok(BuildArtifact {
        label: "PDF",
        path: pdf_out,
        elapsed_secs: start.elapsed().as_secs_f64(),
        size_kb,
    })
}

fn render_docx_direct(root: &Path, target: &TargetConfig) -> Result<BuildArtifact, String> {
    let qmd_abs = root.join(&target.qmd);
    let docx_out = root.join(&target.docx_out);
    let tmp_docx = qmd_abs.with_extension("docx");

    let start = Instant::now();
    let output = Command::new("quarto")
        .arg("render")
        .arg(&qmd_abs)
        .arg("--to")
        .arg("docx")
        .current_dir(root)
        .output()
        .map_err(|e| format!("No se pudo ejecutar `quarto`: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Quarto (DOCX) falló:\n{err}"));
    }

    if let Some(parent) = docx_out.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Error creando carpeta salida: {e}"))?;
    }
    fs::copy(&tmp_docx, &docx_out).map_err(|e| format!("Error copiando DOCX final: {e}"))?;
    let _ = fs::remove_file(&tmp_docx);

    let size_kb = fs::metadata(&docx_out)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);

    Ok(BuildArtifact {
        label: "WORD",
        path: docx_out,
        elapsed_secs: start.elapsed_secs_f64(),
        size_kb,
    })
}

fn render_docx_via_pipeline(
    root: &Path,
    target_id: &str,
    target: &TargetConfig,
) -> Result<BuildArtifact, String> {
    let py_script = root.join("compilar_todos.py");
    if !py_script.is_file() {
        return render_docx_direct(root, target);
    }

    let flag = match target_id {
        "final" => "--final",
        "tp4" => "--tp4",
        "tp3" => "--tp3",
        "tp2" => "--tp2",
        "tp1" => "--tp1",
        other => other,
    };

    let start = Instant::now();
    let output = Command::new("python")
        .arg(&py_script)
        .arg("--word")
        .arg(flag)
        .current_dir(root)
        .output()
        .map_err(|e| format!("No se pudo ejecutar `python compilar_todos.py`: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        return Err(format!("Pipeline Word falló:\n{err}\n{out}"));
    }

    let docx_out = root.join(&target.docx_out);
    let size_kb = fs::metadata(&docx_out)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);

    Ok(BuildArtifact {
        label: "WORD",
        path: docx_out,
        elapsed_secs: start.elapsed().as_secs_f64(),
        size_kb,
    })
}

trait ElapsedExt {
    fn elapsed_secs_f64(&self) -> f64;
}

impl ElapsedExt for Instant {
    fn elapsed_secs_f64(&self) -> f64 {
        self.elapsed().as_secs_f64()
    }
}
