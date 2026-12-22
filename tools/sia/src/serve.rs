//! Servidor HTTP estático minimalista en Rust para servir `presentacion/` offline.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::thread;

/// Inicia el servidor HTTP estático sobre `127.0.0.1:<port>` sirviendo `base_dir`.
pub fn serve_dir(base_dir: &Path, port: u16) -> Result<(), String> {
    if !base_dir.is_dir() {
        return Err(format!("No existe el directorio `{}`.", base_dir.display()));
    }
    let root = Arc::new(
        fs::canonicalize(base_dir).map_err(|e| format!("Error resolviendo ruta: {e}"))?,
    );
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr)
        .map_err(|e| format!("No se pudo abrir puerto {addr}: {e}"))?;

    println!("🌐 Presentación servida en http://{addr}/ (Ctrl+C para detener)");

    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let root_clone = Arc::clone(&root);
        thread::spawn(move || handle_connection(stream, &root_clone));
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream, root: &Path) {
    let mut buf = [0_u8; 4096];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let raw_path = req
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    let clean_path = raw_path.split('?').next().unwrap_or("/");
    let rel = if clean_path == "/" {
        "index.html"
    } else {
        clean_path.trim_start_matches('/')
    };

    let Some(target) = safe_join(root, rel) else {
        let _ = write_response(&mut stream, "403 Forbidden", "text/plain; charset=utf-8", b"Forbidden");
        return;
    };

    let final_path = if target.is_dir() {
        target.join("index.html")
    } else {
        target
    };

    match fs::read(&final_path) {
        Ok(bytes) => {
            let mime = mime_for_path(&final_path);
            let _ = write_response(&mut stream, "200 OK", mime, &bytes);
        }
        Err(_) => {
            let _ = write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"Not Found");
        }
    }
}

fn safe_join(root: &Path, rel: &str) -> Option<PathBuf> {
    let mut out = root.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "pdf" => "application/pdf",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        let root = Path::new("/tmp/site");
        assert!(safe_join(root, "../secret.txt").is_none());
        assert!(safe_join(root, "assets/curzas.png").is_some());
    }
}
