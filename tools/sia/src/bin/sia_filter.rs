//! Binario `sia-filter`: filtro JSON de Pandoc escrito en Rust.

use sia::filter::transform_pandoc_ast;
use std::env;
use std::io::{self, Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let format = env::args().nth(1).unwrap_or_else(|| "typst".to_string());
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    if input.trim().is_empty() {
        return Ok(());
    }
    let ast: serde_json::Value = serde_json::from_str(&input)?;
    let out = transform_pandoc_ast(ast, &format);
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &out)?;
    stdout.flush()?;
    Ok(())
}
