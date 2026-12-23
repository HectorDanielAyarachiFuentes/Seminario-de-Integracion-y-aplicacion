//! Modo vigilante para recompilar automáticamente al editar `.qmd`, `secciones/*.qmd`, `.typ` o `.bib`.

use crate::build::{build_target, BuildMode};
use crate::config::SiaConfig;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

const WATCHED_EXTENSIONS: &[&str] = &[
    "md", "qmd", "typ", "bib", "csl", "yml", "yaml", "svg", "png", "jpg", "jpeg",
];

/// Inicia el bucle de vigilancia sobre los archivos fuente del target elegido.
pub fn run_watch(
    root: &Path,
    cfg: &SiaConfig,
    target_name: Option<&str>,
    mode: BuildMode,
    raw_docx: bool,
) -> Result<(), String> {
    let (target_id, target) = cfg
        .resolve_target(target_name)
        .map_err(|e| e.to_string())?;

    let mut roots_to_watch: Vec<PathBuf> = target.watch_dirs.iter().map(|d| root.join(d)).collect();
    if roots_to_watch.is_empty() {
        if let Some(base) = &target.base_dir {
            roots_to_watch.push(root.join(base));
        } else if let Some(qmd) = &target.qmd {
            if let Some(p) = root.join(qmd).parent() {
                roots_to_watch.push(p.to_path_buf());
            }
        }
    }

    let mut snapshots = scan_snapshots(root, &roots_to_watch);
    println!(
        "👁️  Vigilante Rust `sia` activo para [{target_id}] ({} archivos monitoreados). Ctrl+C para salir.",
        snapshots.len()
    );

    compile_and_print(root, cfg, Some(target_id), mode, raw_docx);
    let mut last_build = Instant::now();
    let debounce = Duration::from_millis(600);

    loop {
        thread::sleep(Duration::from_millis(400));
        let current = scan_snapshots(root, &roots_to_watch);
        let changed = diff_snapshots(&snapshots, &current);

        if !changed.is_empty() && last_build.elapsed() >= debounce {
            println!("\n[CAMBIO DETECTADO]");
            for path in &changed {
                let rel = path.strip_prefix(root).unwrap_or(path);
                println!("  • {}", rel.display());
            }
            snapshots = current;
            compile_and_print(root, cfg, Some(target_id), mode, raw_docx);
            last_build = Instant::now();
        }
    }
}

fn compile_and_print(
    root: &Path,
    cfg: &SiaConfig,
    target_id: Option<&str>,
    mode: BuildMode,
    raw_docx: bool,
) {
    match build_target(root, cfg, target_id, mode, raw_docx) {
        Ok(artifacts) => {
            for art in artifacts {
                let rel = art.path.strip_prefix(root).unwrap_or(&art.path);
                println!(
                    "  [OK] {:<4} -> {} ({:.1} KB) en {:.2}s",
                    art.label,
                    rel.display(),
                    art.size_kb,
                    art.elapsed_secs
                );
            }
        }
        Err(err) => {
            eprintln!("  [ERROR] {err}");
        }
    }
}

fn scan_snapshots(root: &Path, dirs: &[PathBuf]) -> BTreeMap<PathBuf, u64> {
    let mut map = BTreeMap::new();
    let cfg_path = root.join("sia.toml");
    if let Some(h) = file_fnv1a(&cfg_path) {
        map.insert(cfg_path, h);
    }

    for dir in dirs {
        scan_dir_recursive(dir, &mut map);
    }
    map
}

fn scan_dir_recursive(dir: &Path, map: &mut BTreeMap<PathBuf, u64>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let p = entry.path();
        if p.is_dir() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if !name_str.starts_with('.') && name_str != "target" && name_str != "node_modules" {
                scan_dir_recursive(&p, map);
            }
            continue;
        }
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if WATCHED_EXTENSIONS.contains(&ext.as_str()) {
            if let Some(h) = file_fnv1a(&p) {
                map.insert(p, h);
            }
        }
    }
}

fn diff_snapshots(prev: &BTreeMap<PathBuf, u64>, curr: &BTreeMap<PathBuf, u64>) -> Vec<PathBuf> {
    let mut changed = Vec::new();
    for (path, hash) in curr {
        if prev.get(path) != Some(hash) {
            changed.push(path.clone());
        }
    }
    for path in prev.keys() {
        if !curr.contains_key(path) {
            changed.push(path.clone());
        }
    }
    changed
}

fn file_fnv1a(path: &Path) -> Option<u64> {
    let bytes = fs::read(path).ok()?;
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Some(hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn scans_nested_svg_assets_recursively_and_detects_diffs() {
        let base = env::temp_dir().join("sia_watch_recursive_test");
        let _ = fs::remove_dir_all(&base);
        let assets = base.join("fuente").join("assets");
        fs::create_dir_all(&assets).unwrap();

        let md_path = base.join("fuente").join("01_cap.md");
        let svg_path = assets.join("diagrama.svg");
        fs::write(&md_path, "# Cap 1\n").unwrap();
        fs::write(&svg_path, "<svg>v1</svg>").unwrap();

        let snap1 = scan_snapshots(&base, &[base.join("fuente")]);
        assert!(snap1.contains_key(&md_path));
        assert!(snap1.contains_key(&svg_path));

        fs::write(&svg_path, "<svg>v2</svg>").unwrap();
        let snap2 = scan_snapshots(&base, &[base.join("fuente")]);
        let diffs = diff_snapshots(&snap1, &snap2);
        assert_eq!(diffs, vec![svg_path]);

        let _ = fs::remove_dir_all(&base);
    }
}
