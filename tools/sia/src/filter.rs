//! Filtro JSON nativo de Pandoc para Quarto (`.qmd` -> `typst` / `docx`).
//!
//! 1. Convierte `<br>` / `<br/>` HTML inline a `LineBreak` nativo de Pandoc.
//! 2. Expande bloques semánticos `.tfg-caratula`, `.tfg-indice` y `.tfg-inicio-cuerpo`
//!    usando los metadatos centralizados bajo `tfg:` en el YAML del documento.

use serde_json::{json, Map, Value};

/// Información académica extraída del bloque YAML `meta.tfg`.
#[derive(Debug, Clone)]
pub struct TfgMeta {
    pub titulo: String,
    pub subtitulo: String,
    pub institucion: String,
    pub sede: String,
    pub departamento: String,
    pub carrera: String,
    pub materia: String,
    pub profesores: Vec<String>,
    pub estudiante: String,
    pub dni_legajo: String,
    pub email: String,
    pub director: String,
    pub codirector: String,
    pub anio: String,
    pub logo: String,
}

impl TfgMeta {
    /// Extrae `TfgMeta` desde `ast["meta"]["tfg"]` si está presente.
    pub fn from_pandoc_meta(meta: &Value) -> Option<Self> {
        let tfg = meta.get("tfg")?;
        let map = tfg.get("c")?.as_object()?;

        let get_str = |key: &str, default: &str| -> String {
            map.get(key)
                .map(meta_value_to_string)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| default.to_string())
        };

        let profesores = map
            .get("profesores")
            .and_then(|v| v.get("c"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(meta_value_to_string)
                    .filter(|s| !s.trim().is_empty())
                    .collect::<Vec<_>>()
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| {
                vec![
                    "Dra. Deborah Noguera".to_string(),
                    "Esp. Federico Abeiro".to_string(),
                    "Esp. María Cecilia Aguirre".to_string(),
                ]
            });

        Some(Self {
            titulo: get_str("titulo", ""),
            subtitulo: get_str("subtitulo", ""),
            institucion: get_str("institucion", "Universidad Nacional del Comahue"),
            sede: get_str("sede", "Complejo Universitario Regional Zona Atlántica y Sur"),
            departamento: get_str("departamento", "Departamento de Administración Pública"),
            carrera: get_str(
                "carrera",
                "Ciclo de Complementación Curricular de la Licenciatura en Gestión de Recursos Humanos",
            ),
            materia: get_str("materia", "Seminario de Integración y Aplicación"),
            profesores,
            estudiante: get_str("estudiante", ""),
            dni_legajo: get_str("dni_legajo", ""),
            email: get_str("email", ""),
            director: get_str("director", "(A designar)"),
            codirector: get_str("codirector", "(A designar)"),
            anio: get_str("anio", "2026"),
            logo: get_str("logo", "assets/img/curzas.png"),
        })
    }
}

/// Convierte un nodo `MetaValue` de Pandoc JSON en texto plano.
pub fn meta_value_to_string(val: &Value) -> String {
    match val.get("t").and_then(Value::as_str) {
        Some("MetaString") => val.get("c").and_then(Value::as_str).unwrap_or("").to_string(),
        Some("MetaInlines") | Some("MetaBlocks") => val
            .get("c")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(inline_to_string).collect::<String>())
            .unwrap_or_default(),
        Some("MetaBool") => val
            .get("c")
            .and_then(Value::as_bool)
            .map(|b| b.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn inline_to_string(node: &Value) -> String {
    match node.get("t").and_then(Value::as_str) {
        Some("Str") => node.get("c").and_then(Value::as_str).unwrap_or("").to_string(),
        Some("Space") | Some("SoftBreak") | Some("LineBreak") => " ".to_string(),
        Some("Code") => node
            .get("c")
            .and_then(Value::as_array)
            .and_then(|arr| arr.get(1))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        Some("Quoted") => node
            .get("c")
            .and_then(Value::as_array)
            .and_then(|arr| arr.get(1))
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(inline_to_string).collect::<String>())
            .unwrap_or_default(),
        Some("Emph") | Some("Strong") | Some("Strikeout") | Some("Underline") | Some("SmallCaps") => node
            .get("c")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(inline_to_string).collect::<String>())
            .unwrap_or_default(),
        Some("Span") | Some("Link") => node
            .get("c")
            .and_then(Value::as_array)
            .and_then(|arr| arr.get(1))
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(inline_to_string).collect::<String>())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Escapa caracteres especiales de Typst en contenido de texto plano.
pub fn escape_typst(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '@' | '#' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn is_html_br(raw_fmt: &str, raw_txt: &str) -> bool {
    if raw_fmt != "html" {
        return false;
    }
    let trimmed = raw_txt.trim().to_ascii_lowercase();
    trimmed == "<br>" || trimmed == "<br/>" || trimmed == "<br />"
}

/// Transforma el AST JSON completo de Pandoc para el formato destino (`typst` o `docx`).
pub fn transform_pandoc_ast(mut ast: Value, format: &str) -> Value {
    let tfg_meta = ast.get("meta").and_then(TfgMeta::from_pandoc_meta);
    if let Some(blocks) = ast.get_mut("blocks").and_then(Value::as_array_mut) {
        let transformed = transform_block_list(blocks, tfg_meta.as_ref(), format);
        *blocks = transformed;
    }
    ast
}

fn transform_block_list(blocks: &[Value], tfg: Option<&TfgMeta>, format: &str) -> Vec<Value> {
    let mut out = Vec::with_capacity(blocks.len());
    for block in blocks {
        if let Some(expanded) = expand_tfg_div(block, tfg, format) {
            out.extend(expanded);
            continue;
        }
        out.push(transform_node(block.clone(), tfg, format));
    }
    out
}

fn expand_tfg_div(block: &Value, tfg: Option<&TfgMeta>, format: &str) -> Option<Vec<Value>> {
    if block.get("t").and_then(Value::as_str)? != "Div" {
        return None;
    }
    let meta = tfg?;
    let c = block.get("c")?.as_array()?;
    let attr = c.first()?.as_array()?;
    let classes = attr.get(1)?.as_array()?;
    let has_class = |name: &str| classes.iter().any(|cl| cl.as_str() == Some(name));

    let is_typst = format.contains("typst");
    let is_docx = format.contains("docx");

    if has_class("tfg-caratula") {
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_caratula(meta))]);
        }
        if is_docx {
            return Some(render_docx_caratula(meta));
        }
    } else if has_class("tfg-indice") {
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_indice())]);
        }
        if is_docx {
            return Some(render_docx_indice());
        }
    } else if has_class("tfg-inicio-cuerpo") {
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_inicio_cuerpo(meta))]);
        }
        if is_docx {
            return Some(render_docx_inicio_cuerpo(meta));
        }
    }
    None
}

fn transform_node(node: Value, tfg: Option<&TfgMeta>, format: &str) -> Value {
    match node {
        Value::Object(mut obj) => {
            if obj.get("t").and_then(Value::as_str) == Some("RawInline") {
                if let Some(arr) = obj.get("c").and_then(Value::as_array) {
                    if arr.len() == 2 {
                        let fmt = arr[0].as_str().unwrap_or("");
                        let txt = arr[1].as_str().unwrap_or("");
                        if is_html_br(fmt, txt) {
                            return json!({"t": "LineBreak"});
                        }
                    }
                }
            }
            if obj.get("t").and_then(Value::as_str) == Some("Div") {
                if let Some(Value::Array(c_arr)) = obj.get_mut("c") {
                    if c_arr.len() == 2 {
                        if let Some(inner) = c_arr[1].as_array() {
                            c_arr[1] = Value::Array(transform_block_list(inner, tfg, format));
                        }
                        return Value::Object(obj);
                    }
                }
            }
            let mut next = Map::with_capacity(obj.len());
            for (k, v) in obj {
                next.insert(k, transform_node(v, tfg, format));
            }
            Value::Object(next)
        }
        Value::Array(arr) => {
            Value::Array(arr.into_iter().map(|item| transform_node(item, tfg, format)).collect())
        }
        other => other,
    }
}

fn raw_typst_block(code: String) -> Value {
    json!({"t": "RawBlock", "c": ["typst", code]})
}

fn raw_openxml_block(xml: &str) -> Value {
    json!({"t": "RawBlock", "c": ["openxml", xml]})
}

fn str_inlines(text: &str) -> Vec<Value> {
    let mut inlines = Vec::new();
    let mut first = true;
    for part in text.split(' ') {
        if !first {
            inlines.push(json!({"t": "Space"}));
        }
        first = false;
        inlines.push(json!({"t": "Str", "c": part}));
    }
    inlines
}

fn render_typst_caratula(meta: &TfgMeta) -> String {
    let prof_lines = meta
        .profesores
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            if idx == 0 {
                format!("  Profesores: {} \\", escape_typst(p))
            } else {
                format!("  #h(5.8em) {} \\", escape_typst(p))
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"#set page(numbering: none)
#align(center)[
  #image("{}", width: 95pt)

  #v(0.8em)

  {} \
  {} \
  {}

  #v(1em)

  {} \

  #v(1.2em)

  #text(weight: "bold", size: 12pt)[{}] \
  #v(0.4em)
  #text(style: "italic", size: 10.5pt)[{}]
]

#v(1.2em)

#block(inset: (left: 0cm))[
  #set par(justify: false, first-line-indent: 0pt, leading: 0.75em)
  Materia: {} \
{}
  \
  Estudiante: {} \
  DNI y LEGAJO: {} \
  Email: {} \
  \
  Director/a: {} \
  Codirector/a: {}
]

#v(1.2em)

#align(center)[
  Año {}
]"#,
        meta.logo,
        escape_typst(&meta.institucion),
        escape_typst(&meta.sede),
        escape_typst(&meta.departamento),
        escape_typst(&meta.carrera),
        escape_typst(&meta.titulo),
        escape_typst(&meta.subtitulo),
        escape_typst(&meta.materia),
        prof_lines,
        escape_typst(&meta.estudiante),
        escape_typst(&meta.dni_legajo),
        escape_typst(&meta.email),
        escape_typst(&meta.director),
        escape_typst(&meta.codirector),
        escape_typst(&meta.anio),
    )
}

fn render_typst_indice() -> String {
    r#"#set page(numbering: none)
#show outline.entry: set text(size: 11pt)
#show outline.entry: set block(spacing: 0.75em)
#show outline.entry.where(level: 1): set text(weight: "bold")
#outline(title: [Índice de Contenidos], indent: 1.5em, depth: 2)"#
        .to_string()
}

fn render_typst_inicio_cuerpo(meta: &TfgMeta) -> String {
    format!(
        r#"#counter(page).update(1)
#set page(numbering: "1", number-align: top + right)
#set par(first-line-indent: 1.27cm)

#align(center)[
  #set par(first-line-indent: 0pt)
  #text(weight: "bold", size: 12pt)[{}] \
  #v(0.4em)
  #text(style: "italic", size: 11pt)[{}]
]
#v(0.3em)"#,
        escape_typst(&meta.titulo),
        escape_typst(&meta.subtitulo),
    )
}

fn render_docx_caratula(meta: &TfgMeta) -> Vec<Value> {
    let mut prof_inlines = Vec::new();
    prof_inlines.extend(str_inlines("Profesores: "));
    for (idx, p) in meta.profesores.iter().enumerate() {
        if idx > 0 {
            prof_inlines.push(json!({"t": "LineBreak"}));
            prof_inlines.push(json!({"t": "Str", "c": "\u{00A0}".repeat(19)}));
        }
        prof_inlines.extend(str_inlines(p));
    }

    let mut materia_block = str_inlines(&format!("Materia: {}", meta.materia));
    materia_block.push(json!({"t": "LineBreak"}));
    materia_block.extend(prof_inlines);

    let mut estudiante_block = str_inlines(&format!("Estudiante: {}", meta.estudiante));
    estudiante_block.push(json!({"t": "LineBreak"}));
    estudiante_block.extend(str_inlines(&format!("DNI y LEGAJO: {}", meta.dni_legajo)));
    estudiante_block.push(json!({"t": "LineBreak"}));
    estudiante_block.extend(str_inlines(&format!("Email: {}", meta.email)));

    let mut dir_block = str_inlines(&format!("Director/a: {}", meta.director));
    dir_block.push(json!({"t": "LineBreak"}));
    dir_block.extend(str_inlines(&format!("Codirector/a: {}", meta.codirector)));

    let mut inst_block = str_inlines(&meta.institucion);
    inst_block.push(json!({"t": "LineBreak"}));
    inst_block.extend(str_inlines(&meta.sede));
    inst_block.push(json!({"t": "LineBreak"}));
    inst_block.extend(str_inlines(&meta.departamento));

    let mut title_block = vec![json!({"t": "Strong", "c": str_inlines(&meta.titulo)})];
    title_block.push(json!({"t": "LineBreak"}));
    title_block.push(json!({"t": "Emph", "c": str_inlines(&format!("({})", meta.subtitulo))}));

    let centered_top = json!({
        "t": "Div",
        "c": [
            ["", [], [["align", "center"]]],
            [
                {"t": "Para", "c": [{"t": "Image", "c": [["", [], [["width", "115px"]]], [], [&meta.logo, ""]]}]},
                {"t": "Para", "c": [{"t": "LineBreak"}]},
                {"t": "Para", "c": inst_block},
                {"t": "Para", "c": [{"t": "LineBreak"}]},
                {"t": "Para", "c": str_inlines(&meta.carrera)},
                {"t": "Para", "c": [{"t": "LineBreak"}]},
                {"t": "Para", "c": title_block},
            ]
        ]
    });

    let centered_bottom = json!({
        "t": "Div",
        "c": [
            ["", [], [["align", "center"]]],
            [{"t": "Para", "c": str_inlines(&format!("Año {}", meta.anio))}]
        ]
    });

    vec![
        centered_top,
        json!({"t": "Para", "c": [{"t": "LineBreak"}]}),
        json!({"t": "Para", "c": materia_block}),
        json!({"t": "Para", "c": estudiante_block}),
        json!({"t": "Para", "c": dir_block}),
        json!({"t": "Para", "c": [{"t": "LineBreak"}]}),
        centered_bottom,
    ]
}

fn render_docx_indice() -> Vec<Value> {
    let header = json!({
        "t": "Header",
        "c": [1, ["indice-de-contenidos", ["unnumbered"], []], str_inlines("Índice de Contenidos")]
    });
    let toc_xml = r#"<w:p>
  <w:r>
    <w:fldChar w:fldCharType="begin"/>
    <w:instrText xml:space="preserve"> TOC \o "1-3" \h \z \u </w:instrText>
    <w:fldChar w:fldCharType="separate"/>
    <w:fldChar w:fldCharType="end"/>
  </w:r>
</w:p>"#;
    vec![header, raw_openxml_block(toc_xml)]
}

fn render_docx_inicio_cuerpo(meta: &TfgMeta) -> Vec<Value> {
    let mut inlines = vec![json!({"t": "Strong", "c": str_inlines(&meta.titulo)})];
    inlines.push(json!({"t": "LineBreak"}));
    inlines.push(json!({"t": "Emph", "c": str_inlines(&format!("({})", meta.subtitulo))}));

    vec![
        json!({
            "t": "Div",
            "c": [
                ["", [], [["align", "center"]]],
                [{"t": "Para", "c": inlines}]
            ]
        }),
        json!({"t": "Para", "c": [{"t": "LineBreak"}]}),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_br_raw_inline_to_linebreak() {
        let ast = json!({
            "pandoc-api-version": [1, 23, 1, 2],
            "meta": {},
            "blocks": [{"t": "Para", "c": [{"t": "RawInline", "c": ["html", "<br/>"]}]}]
        });
        let out = transform_pandoc_ast(ast, "docx");
        assert_eq!(out["blocks"][0]["c"][0]["t"], "LineBreak");
    }

    #[test]
    fn expands_caratula_for_typst_and_escapes_at_sign() {
        let ast = json!({
            "pandoc-api-version": [1, 23, 1, 2],
            "meta": {
                "tfg": {
                    "t": "MetaMap",
                    "c": {
                        "titulo": {"t": "MetaString", "c": "Mi TFG"},
                        "subtitulo": {"t": "MetaString", "c": "Res. 266/23"},
                        "email": {"t": "MetaString", "c": "user@gmail.com"}
                    }
                }
            },
            "blocks": [{"t": "Div", "c": [["", ["tfg-caratula"], []], []]}]
        });
        let out = transform_pandoc_ast(ast, "typst");
        assert_eq!(out["blocks"][0]["t"], "RawBlock");
        let code = out["blocks"][0]["c"][1].as_str().unwrap();
        assert!(code.contains("Mi TFG"));
        assert!(code.contains(r"user\@gmail.com"));
    }
}
