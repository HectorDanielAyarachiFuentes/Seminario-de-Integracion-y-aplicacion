//! Servidor HTTP estático minimalista en Rust para servir `presentacion/` offline.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Inicia el servidor HTTP estático sobre `127.0.0.1:<port>` sirviendo `base_dir`.
/// Si el puerto solicitado está ocupado, prueba automáticamente hasta `port + 10`.
pub fn serve_dir(base_dir: &Path, port: u16) -> Result<(), String> {
    if !base_dir.is_dir() {
        return Err(format!("No existe el directorio `{}`.", base_dir.display()));
    }
    let root = Arc::new(
        fs::canonicalize(base_dir).map_err(|e| format!("Error resolviendo ruta: {e}"))?,
    );

    let (listener, actual_port) = bind_with_fallback(port)?;
    if actual_port != port {
        println!("⚠️  Puerto {port} en uso; usando puerto libre {actual_port}.");
    }
    println!("🌐 Presentación servida en http://127.0.0.1:{actual_port}/ (Ctrl+C para detener)");

    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let root_clone = Arc::clone(&root);
        thread::spawn(move || handle_connection(stream, &root_clone));
    }
    Ok(())
}

fn bind_with_fallback(preferred_port: u16) -> Result<(TcpListener, u16), String> {
    let max_port = preferred_port.saturating_add(10);
    let mut last_err = None;
    for candidate in preferred_port..=max_port {
        let addr = format!("127.0.0.1:{candidate}");
        match TcpListener::bind(&addr) {
            Ok(listener) => return Ok((listener, candidate)),
            Err(e) if e.kind() == ErrorKind::AddrInUse && candidate < max_port => {
                last_err = Some(e);
            }
            Err(e) => {
                return Err(format!("No se pudo abrir puerto {addr}: {e}"));
            }
        }
    }
    Err(format!(
        "No se encontraron puertos libres entre {preferred_port} y {max_port}: {}",
        last_err
            .map(|e| e.to_string())
            .unwrap_or_else(|| "puerto en uso".to_string())
    ))
}

fn handle_connection(mut stream: TcpStream, root: &Path) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut buf = [0_u8; 8192];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 {
        return;
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut first_line = req.lines().next().unwrap_or("").split_whitespace();
    let method = first_line.next().unwrap_or("GET");
    let raw_path = first_line.next().unwrap_or("/");

    if !matches!(method, "GET" | "HEAD") {
        let _ = write_response(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            b"Method Not Allowed",
            false,
        );
        return;
    }
    let head_only = method == "HEAD";

    let clean_path = raw_path.split('?').next().unwrap_or("/");
    let rel = if clean_path == "/" {
        "index.html"
    } else {
        clean_path.trim_start_matches('/')
    };

    let Some(target) = safe_join(root, rel) else {
        let _ = write_response(
            &mut stream,
            "403 Forbidden",
            "text/plain; charset=utf-8",
            b"Forbidden",
            head_only,
        );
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
            let _ = write_response(&mut stream, "200 OK", mime, &bytes, head_only);
        }
        Err(_) => {
            let _ = write_response(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Not Found",
                head_only,
            );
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

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !head_only {
        stream.write_all(body)?;
    }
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

    #[test]
    fn falls_back_when_preferred_port_is_occupied() {
        let occupied = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = occupied.local_addr().unwrap().port();
        let (_fallback_listener, chosen) = bind_with_fallback(port).unwrap();
        assert!(chosen > port && chosen <= port + 10);
    }
}
