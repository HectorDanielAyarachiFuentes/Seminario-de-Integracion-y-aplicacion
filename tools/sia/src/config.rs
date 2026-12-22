//! Configuración central de rutas, metadatos y targets académicos leída desde `sia.toml`.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errores de carga o resolución de configuración del proyecto.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("No se encontró `sia.toml` en el directorio actual ni en ancestros")]
    ConfigNotFound,
    #[error("No se pudo leer `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Error de sintaxis en `sia.toml`: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("Target desconocido `{0}` en `sia.toml`")]
    UnknownTarget(String),
}

/// Configuración raíz del repositorio SIA.
#[derive(Debug, Clone, Deserialize)]
pub struct SiaConfig {
    pub default_target: String,
    pub presentacion_dir: PathBuf,
    pub presentacion_data: PathBuf,
    pub diapositivas_qmd: PathBuf,
    pub targets: BTreeMap<String, TargetConfig>,
}

/// Metadatos de carátula e institucionales centralizados en `sia.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct TargetMeta {
    pub titulo: String,
    pub subtitulo: String,
    #[serde(default = "default_institucion")]
    pub institucion: String,
    #[serde(default = "default_sede")]
    pub sede: String,
    #[serde(default = "default_departamento")]
    pub departamento: String,
    #[serde(default = "default_carrera")]
    pub carrera: String,
    #[serde(default = "default_materia")]
    pub materia: String,
    #[serde(default)]
    pub profesores: Vec<String>,
    pub estudiante: String,
    pub dni_legajo: String,
    pub email: String,
    #[serde(default = "default_designar")]
    pub director: String,
    #[serde(default = "default_designar")]
    pub codirector: String,
    #[serde(default = "default_anio")]
    pub anio: String,
    #[serde(default = "default_logo")]
    pub logo: String,
}

fn default_institucion() -> String {
    "Universidad Nacional del Comahue".to_string()
}
fn default_sede() -> String {
    "Complejo Universitario Regional Zona Atlántica y Sur".to_string()
}
fn default_departamento() -> String {
    "Departamento de Administración Pública".to_string()
}
fn default_carrera() -> String {
    "Ciclo de Complementación Curricular de la Licenciatura en Gestión de Recursos Humanos".to_string()
}
fn default_materia() -> String {
    "Seminario de Integración y Aplicación".to_string()
}
fn default_designar() -> String {
    "(A designar)".to_string()
}
fn default_anio() -> String {
    "2026".to_string()
}
fn default_logo() -> String {
    "assets/img/curzas.png".to_string()
}

/// Definición de un entregable compilable (TFG unificado en Rust o TP heredado Quarto).
#[derive(Debug, Clone, Deserialize)]
pub struct TargetConfig {
    pub nombre: String,
    #[serde(default)]
    pub engine: Option<String>,
    pub base_dir: Option<PathBuf>,
    #[serde(default)]
    pub chapters: Vec<PathBuf>,
    pub qmd: Option<PathBuf>,
    pub sync_with: Option<PathBuf>,
    pub pdf_out: PathBuf,
    pub docx_out: PathBuf,
    pub bib: Option<PathBuf>,
    pub csl: Option<PathBuf>,
    pub estilos: Option<PathBuf>,
    #[serde(default)]
    pub watch_dirs: Vec<PathBuf>,
    pub meta: Option<TargetMeta>,
}

impl TargetConfig {
    /// Indica si este target usa el motor unificado en Rust (sin Quarto ni Python).
    pub fn uses_rust_engine(&self) -> bool {
        self.engine.as_deref() == Some("rust") || !self.chapters.is_empty()
    }

    /// Devuelve las rutas absolutas de los archivos fuente (capítulos Markdown o `.qmd`).
    pub fn source_files(&self, root: &Path) -> Vec<PathBuf> {
        if !self.chapters.is_empty() {
            let base = self
                .base_dir
                .as_ref()
                .map(|d| root.join(d))
                .unwrap_or_else(|| root.to_path_buf());
            return self.chapters.iter().map(|c| base.join(c)).collect();
        }
        let mut files = Vec::new();
        if let Some(qmd_rel) = &self.qmd {
            let qmd_abs = root.join(qmd_rel);
            if qmd_abs.is_file() {
                files.push(qmd_abs.clone());
            }
            if let Some(parent) = qmd_abs.parent() {
                let sec_dir = parent.join("secciones");
                if sec_dir.is_dir() {
                    if let Ok(entries) = fs::read_dir(&sec_dir) {
                        let mut sub = entries
                            .filter_map(Result::ok)
                            .map(|e| e.path())
                            .filter(|p| {
                                matches!(
                                    p.extension().and_then(|s| s.to_str()),
                                    Some("qmd") | Some("md")
                                )
                            })
                            .collect::<Vec<_>>();
                        sub.sort();
                        files.extend(sub);
                    }
                }
            }
        }
        files
    }
}

impl SiaConfig {
    /// Localiza `sia.toml` subiendo desde `start_dir` y devuelve `(root_dir, config)`.
    pub fn load_from(start_dir: &Path) -> Result<(PathBuf, Self), ConfigError> {
        let mut cursor = Some(start_dir);
        while let Some(dir) = cursor {
            let candidate = dir.join("sia.toml");
            if candidate.is_file() {
                let raw = fs::read_to_string(&candidate).map_err(|source| ConfigError::Io {
                    path: candidate.clone(),
                    source,
                })?;
                let parsed: Self = toml::from_str(&raw)?;
                return Ok((dir.to_path_buf(), parsed));
            }
            cursor = dir.parent();
        }
        Err(ConfigError::ConfigNotFound)
    }

    /// Resuelve un target por nombre o usa `default_target` si es `None`.
    pub fn resolve_target(&self, name: Option<&str>) -> Result<(&str, &TargetConfig), ConfigError> {
        let key = name.unwrap_or(&self.default_target);
        self.targets
            .get_key_value(key)
            .map(|(k, v)| (k.as_str(), v))
            .ok_or_else(|| ConfigError::UnknownTarget(key.to_string()))
    }
}
