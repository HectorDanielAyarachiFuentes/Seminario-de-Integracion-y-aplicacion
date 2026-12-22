//! Configuración central de rutas y targets académicos leída desde `sia.toml`.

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

/// Definición de un entregable Quarto compilable (TP o TFG Final).
#[derive(Debug, Clone, Deserialize)]
pub struct TargetConfig {
    pub nombre: String,
    pub qmd: PathBuf,
    pub pdf_out: PathBuf,
    pub docx_out: PathBuf,
    pub bib: Option<PathBuf>,
    pub estilos: Option<PathBuf>,
    #[serde(default)]
    pub watch_dirs: Vec<PathBuf>,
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
