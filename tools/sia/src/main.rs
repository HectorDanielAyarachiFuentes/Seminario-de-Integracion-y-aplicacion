//! Punto de entrada del binario `sia`.

use sia::audit::{run_audit, Severity};
use sia::build::{build_all_targets, build_target, BuildMode};
use sia::config::SiaConfig;
use sia::serve::serve_dir;
use sia::watch::run_watch;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return;
    }

    let cwd = env::current_dir().unwrap_or_else(|e| fatal(&format!("Error leyendo CWD: {e}")));
    let (root, cfg) = SiaConfig::load_from(&cwd).unwrap_or_else(|e| fatal(&e.to_string()));

    let cmd = args[0].as_str();
    let rest = &args[1..];

    match cmd {
        "audit" => cmd_audit(&root, &cfg, rest),
        "build" => cmd_build(&root, &cfg, rest),
        "watch" => cmd_watch(&root, &cfg, rest),
        "serve" => cmd_serve(&root, &cfg, rest),
        "targets" => {
            println!("Targets configurados en sia.toml:");
            for (id, t) in &cfg.targets {
                let mark = if id == &cfg.default_target { "*" } else { " " };
                let src_desc = if t.uses_rust_engine() {
                    format!("rust ({} capítulos)", t.chapters.len())
                } else {
                    t.qmd
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                };
                println!(" {mark} {id:<8} -> {} [{src_desc}]", t.nombre);
            }
        }
        other => {
            eprintln!("Subcomando desconocido: `{other}`\n");
            print_help();
            process::exit(2);
        }
    }
}

fn cmd_audit(root: &std::path::Path, cfg: &SiaConfig, args: &[String]) {
    let target = parse_target_flag(args);
    let report = run_audit(root, cfg, target.as_deref()).unwrap_or_else(|e| fatal(&e));

    println!("==================================================================");
    println!(" 🔍 SIA AUDIT (Rust) — Citas, APA 7 e Higiene del Repositorio");
    println!("==================================================================");
    println!(
        " Entradas .bib: {} | Claves citadas únicas: {}",
        report.bib_entries, report.cited_keys
    );

    if report.findings.is_empty() {
        println!(" [OK] Sin observaciones ni errores.");
    } else {
        println!();
        for f in &report.findings {
            let tag = match f.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "AVISO",
            };
            println!(" [{tag}] [{}] {} -> {}", f.category, f.file, f.message);
        }
    }
    println!(
        "\n Resumen: {} errores, {} avisos.",
        report.errors_count(),
        report.warnings_count()
    );

    if report.errors_count() > 0 {
        process::exit(1);
    }
}

fn cmd_build(root: &std::path::Path, cfg: &SiaConfig, args: &[String]) {
    let target = parse_target_flag(args);
    let mode = parse_build_mode(args);
    let raw_docx = args.iter().any(|a| a == "--raw-docx");

    if args.iter().any(|a| a == "--all") {
        let results = build_all_targets(root, cfg, mode, raw_docx).unwrap_or_else(|e| fatal(&e));
        for (id, res) in results {
            println!("\n>> [{id}]");
            match res {
                Ok(artifacts) => {
                    for art in artifacts {
                        let rel = art.path.strip_prefix(root).unwrap_or(&art.path);
                        println!(
                            " [OK] {:<4} -> {} ({:.1} KB) en {:.2}s",
                            art.label,
                            rel.display(),
                            art.size_kb,
                            art.elapsed_secs
                        );
                    }
                }
                Err(err) => eprintln!(" [ERROR] {err}"),
            }
        }
        return;
    }

    let artifacts = build_target(root, cfg, target.as_deref(), mode, raw_docx)
        .unwrap_or_else(|e| fatal(&e));

    for art in artifacts {
        let rel = art.path.strip_prefix(root).unwrap_or(&art.path);
        println!(
            " [OK] {:<4} -> {} ({:.1} KB) en {:.2}s",
            art.label,
            rel.display(),
            art.size_kb,
            art.elapsed_secs
        );
    }
}

fn cmd_watch(root: &std::path::Path, cfg: &SiaConfig, args: &[String]) {
    let target = parse_target_flag(args);
    let mode = parse_build_mode(args);
    let raw_docx = args.iter().any(|a| a == "--raw-docx");

    if let Err(e) = run_watch(root, cfg, target.as_deref(), mode, raw_docx) {
        fatal(&e);
    }
}

fn cmd_serve(root: &std::path::Path, cfg: &SiaConfig, args: &[String]) {
    let mut port: u16 = 4173;
    let mut i = 0;
    while i < args.len() {
        if (args[i] == "--port" || args[i] == "-p") && i + 1 < args.len() {
            port = args[i + 1].parse().unwrap_or(4173);
            i += 2;
        } else {
            i += 1;
        }
    }
    let dir = root.join(&cfg.presentacion_dir);
    if let Err(e) = serve_dir(&dir, port) {
        fatal(&e);
    }
}

fn parse_target_flag(args: &[String]) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if (args[i] == "--target" || args[i] == "-t") && i + 1 < args.len() {
            return Some(args[i + 1].clone());
        }
        if let Some(rest) = args[i].strip_prefix("--target=") {
            return Some(rest.to_string());
        }
        match args[i].as_str() {
            "--final" | "--tfg" => return Some("final".to_string()),
            "--tp4" => return Some("tp4".to_string()),
            "--tp3" => return Some("tp3".to_string()),
            "--tp2" => return Some("tp2".to_string()),
            "--tp1" => return Some("tp1".to_string()),
            _ => {}
        }
        i += 1;
    }
    None
}

fn parse_build_mode(args: &[String]) -> BuildMode {
    let pdf = args.iter().any(|a| a == "--pdf");
    let word = args.iter().any(|a| a == "--word");
    match (pdf, word) {
        (true, false) => BuildMode::PdfOnly,
        (false, true) => BuildMode::WordOnly,
        _ => BuildMode::Both,
    }
}

fn print_help() {
    println!(
        r#"sia — CLI Rust para el TFG SIA (CURZAS — UNCo)

Uso:
  sia audit   [--target final|tp4|tp3|tp2|tp1]
  sia build   [--target <id> | --final | --tp4..--tp1 | --all] [--pdf | --word] [--raw-docx]
  sia watch   [--target <id> | --final | --tp4..--tp1] [--pdf | --word] [--raw-docx]
  sia serve   [--port 4173]
  sia targets"#
    );
}

fn fatal(msg: &str) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}
