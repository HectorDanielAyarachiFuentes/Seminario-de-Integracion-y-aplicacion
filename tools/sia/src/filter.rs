//! Filtro JSON nativo de Pandoc en Rust (Markdown -> `typst` / `docx`).
//!
//! - Convierte `<br>` HTML inline a `LineBreak`.
//! - Expande bloques semánticos `.tfg-caratula`, `.tfg-indice`, `.tfg-inicio-cuerpo`,
//!   `.tfg-pagebreak` y `.tfg-firma` usando los metadatos `tfg:` del documento.
//! - En `typst`, traduce `Div[align="center"]` a `#align(center)[...]` y envuelve `#refs`
//!   en un bloque `<refs>` con sangría francesa APA 7.
//! - En `docx`, sustituye imágenes `.svg` por sus versiones `.png` pre-rasterizadas vía `SIA_SVG_MAP`.

use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::env;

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
        Some("Quoted") | Some("Span") | Some("Link") => node
            .get("c")
            .and_then(Value::as_array)
            .and_then(|arr| arr.get(1))
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(inline_to_string).collect::<String>())
            .unwrap_or_default(),
        Some("Emph") | Some("Strong") | Some("Strikeout") | Some("Underline") | Some("SmallCaps") => {
            node.get("c")
                .and_then(Value::as_array)
                .map(|arr| arr.iter().map(inline_to_string).collect::<String>())
                .unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// Escapa caracteres especiales de Typst en texto plano.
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

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn is_html_br(raw_fmt: &str, raw_txt: &str) -> bool {
    if raw_fmt != "html" {
        return false;
    }
    let trimmed = raw_txt.trim().to_ascii_lowercase();
    trimmed == "<br>" || trimmed == "<br/>" || trimmed == "<br />"
}

fn load_svg_map_from_env() -> HashMap<String, String> {
    let Ok(raw) = env::var("SIA_SVG_MAP") else {
        return HashMap::new();
    };
    serde_json::from_str::<HashMap<String, String>>(&raw).unwrap_or_default()
}

/// Transforma el AST JSON completo de Pandoc para el formato destino (`typst` o `docx`).
pub fn transform_pandoc_ast(mut ast: Value, format: &str) -> Value {
    let tfg_meta = ast.get("meta").and_then(TfgMeta::from_pandoc_meta);
    let svg_map = if format.contains("docx") {
        load_svg_map_from_env()
    } else {
        HashMap::new()
    };

    if let Some(blocks) = ast.get_mut("blocks").and_then(Value::as_array_mut) {
        let transformed = transform_block_list(blocks, tfg_meta.as_ref(), format, &svg_map);
        *blocks = transformed;
    }
    ast
}

fn is_pagebreak_div(block: &Value) -> bool {
    if block.get("t").and_then(Value::as_str) != Some("Div") {
        return false;
    }
    block
        .get("c")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(Value::as_array)
        .and_then(|attr| attr.get(1))
        .and_then(Value::as_array)
        .is_some_and(|classes| classes.iter().any(|cl| cl.as_str() == Some("tfg-pagebreak")))
}

fn is_section_ending_div_in_docx(block: &Value, format: &str) -> bool {
    if !format.contains("docx") || block.get("t").and_then(Value::as_str) != Some("Div") {
        return false;
    }
    block
        .get("c")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(Value::as_array)
        .and_then(|attr| attr.get(1))
        .and_then(Value::as_array)
        .is_some_and(|classes| {
            classes
                .iter()
                .any(|cl| matches!(cl.as_str(), Some("tfg-caratula" | "tfg-indice")))
        })
}

fn expand_typst_apa_para(block: &Value, format: &str) -> Option<Vec<Value>> {
    if !format.contains("typst") || block.get("t").and_then(Value::as_str)? != "Para" {
        return None;
    }
    let inlines = block.get("c")?.as_array()?;
    let first = inlines.first()?;
    let first_tag = first.get("t").and_then(Value::as_str).unwrap_or("");
    let plain: String = inlines.iter().map(inline_to_string).collect();
    let trimmed = plain.trim();

    let is_caption = first_tag == "Strong"
        && (trimmed.starts_with("Tabla ") || trimmed.starts_with("Figura "))
        && trimmed.len() < 260
        && inlines.iter().any(|n| n.get("t").and_then(Value::as_str) == Some("LineBreak"));

    if is_caption {
        return Some(vec![
            raw_typst_block(
                "#block(breakable: false, sticky: true, above: 12pt, below: 5pt)[\n#set par(first-line-indent: 0pt, justify: false, leading: 0.65em)".to_string(),
            ),
            block.clone(),
            raw_typst_block("]".to_string()),
        ]);
    }

    let is_nota = first_tag == "Emph" && trimmed.starts_with("Nota.");
    if is_nota {
        return Some(vec![
            raw_typst_block(
                "#block(above: 5pt, below: 10pt)[\n#set par(first-line-indent: 0pt, leading: 0.65em)\n#set text(size: 10pt)".to_string(),
            ),
            block.clone(),
            raw_typst_block("]".to_string()),
        ]);
    }

    None
}

fn transform_block_list(
    blocks: &[Value],
    tfg: Option<&TfgMeta>,
    format: &str,
    svg_map: &HashMap<String, String>,
) -> Vec<Value> {
    let mut out = Vec::with_capacity(blocks.len());
    let mut skip_next_pagebreak = false;
    for block in blocks {
        if skip_next_pagebreak && is_pagebreak_div(block) {
            skip_next_pagebreak = false;
            continue;
        }
        skip_next_pagebreak = false;

        if let Some(expanded) = expand_special_div(block, tfg, format, svg_map) {
            if is_section_ending_div_in_docx(block, format) {
                skip_next_pagebreak = true;
            }
            out.extend(expanded);
            continue;
        }

        let transformed = transform_node(block.clone(), tfg, format, svg_map);
        if let Some(wrapped) = expand_typst_apa_para(&transformed, format) {
            out.extend(wrapped);
            continue;
        }
        out.push(transformed);
    }
    out
}

fn expand_special_div(
    block: &Value,
    tfg: Option<&TfgMeta>,
    format: &str,
    svg_map: &HashMap<String, String>,
) -> Option<Vec<Value>> {
    if block.get("t").and_then(Value::as_str)? != "Div" {
        return None;
    }
    let c = block.get("c")?.as_array()?;
    let attr = c.first()?.as_array()?;
    let id = attr.first()?.as_str().unwrap_or("");
    let classes = attr.get(1)?.as_array()?;
    let kvs = attr.get(2)?.as_array()?;
    let inner_blocks = c.get(1)?.as_array()?;

    let has_class = |name: &str| classes.iter().any(|cl| cl.as_str() == Some(name));
    let is_centered = kvs.iter().any(|pair| {
        pair.as_array()
            .is_some_and(|p| p.len() == 2 && p[0].as_str() == Some("align") && p[1].as_str() == Some("center"))
    });

    let is_typst = format.contains("typst");
    let is_docx = format.contains("docx");

    if has_class("tfg-pagebreak") {
        if is_typst {
            return Some(vec![raw_typst_block("#pagebreak()".to_string())]);
        }
        if is_docx {
            return Some(vec![raw_openxml_block(
                r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#,
            )]);
        }
    }

    if has_class("tfg-caratula") {
        let meta = tfg?;
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_caratula(meta))]);
        }
        if is_docx {
            return Some(render_docx_caratula(meta));
        }
    }

    if has_class("tfg-indice") {
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_indice())]);
        }
        if is_docx {
            return Some(render_docx_indice());
        }
    }

    if has_class("tfg-inicio-cuerpo") {
        let meta = tfg?;
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_inicio_cuerpo(meta))]);
        }
        if is_docx {
            return Some(render_docx_inicio_cuerpo(meta));
        }
    }

    if has_class("tfg-firma") {
        let meta = tfg?;
        if is_typst {
            return Some(vec![raw_typst_block(render_typst_firma(meta))]);
        }
        if is_docx {
            return Some(render_docx_firma(meta));
        }
    }

    if is_typst && id == "refs" {
        let mut out = vec![raw_typst_block(
            "#block[\n  #set par(first-line-indent: 0pt, hanging-indent: 1.27cm)".to_string(),
        )];
        out.extend(transform_block_list(inner_blocks, tfg, format, svg_map));
        out.push(raw_typst_block("] <refs>".to_string()));
        return Some(out);
    }

    if is_typst && is_centered {
        let mut out = vec![raw_typst_block("#align(center)[".to_string())];
        out.extend(transform_block_list(inner_blocks, tfg, format, svg_map));
        out.push(raw_typst_block("]".to_string()));
        return Some(out);
    }

    if is_docx && is_centered {
        let mut out = vec![raw_openxml_block("<!--__SIA_CENTER_BEGIN__-->")];
        out.extend(transform_block_list(inner_blocks, tfg, format, svg_map));
        out.push(raw_openxml_block("<!--__SIA_CENTER_END__-->"));
        return Some(out);
    }

    None
}

fn transform_node(
    node: Value,
    tfg: Option<&TfgMeta>,
    format: &str,
    svg_map: &HashMap<String, String>,
) -> Value {
    match node {
        Value::Object(mut obj) => {
            let tag = obj.get("t").and_then(Value::as_str).unwrap_or("");
            if tag == "RawInline" {
                if let Some(arr) = obj.get("c").and_then(Value::as_array) {
                    if arr.len() == 2 {
                        let fmt = arr[0].as_str().unwrap_or("");
                        let txt = arr[1].as_str().unwrap_or("");
                        if is_html_br(fmt, txt) {
                            return json!({"t": "LineBreak"});
                        }
                    }
                }
            } else if tag == "Image" && !svg_map.is_empty() {
                if let Some(Value::Array(c_arr)) = obj.get_mut("c") {
                    if c_arr.len() == 3 {
                        if let Some(Value::Array(target)) = c_arr.get_mut(2) {
                            if let Some(src) = target.first().and_then(Value::as_str) {
                                let norm = src.replace('\\', "/");
                                if let Some(png_path) = svg_map.get(&norm) {
                                    target[0] = Value::String(png_path.clone());
                                }
                            }
                        }
                    }
                }
            } else if tag == "Div" {
                if let Some(Value::Array(c_arr)) = obj.get_mut("c") {
                    if c_arr.len() == 2 {
                        if let Some(inner) = c_arr[1].as_array() {
                            c_arr[1] = Value::Array(transform_block_list(inner, tfg, format, svg_map));
                        }
                        return Value::Object(obj);
                    }
                }
            }

            let mut next = Map::with_capacity(obj.len());
            for (k, v) in obj {
                next.insert(k, transform_node(v, tfg, format, svg_map));
            }
            Value::Object(next)
        }
        Value::Array(arr) => Value::Array(
            arr.into_iter()
                .map(|item| transform_node(item, tfg, format, svg_map))
                .collect(),
        ),
        other => other,
    }
}

fn raw_typst_block(code: String) -> Value {
    json!({"t": "RawBlock", "c": ["typst", code]})
}

fn raw_openxml_block(xml: &str) -> Value {
    json!({"t": "RawBlock", "c": ["openxml", xml]})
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

fn render_typst_firma(meta: &TfgMeta) -> String {
    format!(
        r#"#v(0.4cm)
#align(center)[
  #set par(first-line-indent: 0pt)
  #line(length: 65%, stroke: 0.5pt + black)
  #v(0.2em)
  #text(weight: "bold")[{}] \
  {} \
  Estudiante del CCC de la Licenciatura en Gestión de Recursos Humanos \
  {} — CURZAS-UNCo
]"#,
        escape_typst(&meta.estudiante.replace("Tec. Sup. en RRHH ", "Tec. Sup. ")),
        escape_typst(&meta.dni_legajo),
        escape_typst(&meta.departamento),
    )
}

fn oxml_centered_lines(lines: &[(&str, bool, bool, &str)], space_after: &str) -> String {
    let mut runs = String::new();
    for (idx, (txt, bold, italic, sz)) in lines.iter().enumerate() {
        if idx > 0 {
            runs.push_str("<w:r><w:br/></w:r>");
        }
        let b = if *bold { "<w:b/><w:bCs/>" } else { "" };
        let i = if *italic { "<w:i/><w:iCs/>" } else { "" };
        runs.push_str(&format!(
            r#"<w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>{b}{i}<w:sz w:val="{sz}"/><w:szCs w:val="{sz}"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r>"#,
            escape_xml(txt)
        ));
    }
    format!(
        r#"<w:p><w:pPr><w:jc w:val="center"/><w:ind w:firstLine="0" w:left="0"/><w:spacing w:before="0" w:after="{space_after}" w:line="288" w:lineRule="auto"/></w:pPr>{runs}</w:p>"#
    )
}

fn oxml_left_lines(lines: &[String], space_after: &str) -> String {
    let mut runs = String::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            runs.push_str("<w:r><w:br/></w:r>");
        }
        runs.push_str(&format!(
            r#"<w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r>"#,
            escape_xml(line)
        ));
    }
    format!(
        r#"<w:p><w:pPr><w:jc w:val="left"/><w:ind w:firstLine="0" w:left="0"/><w:spacing w:before="0" w:after="{space_after}" w:line="288" w:lineRule="auto"/></w:pPr>{runs}</w:p>"#
    )
}

/// Genera el bloque de asignatura y docentes con tabulador fijo (`1320` twips) para alinear los nombres.
fn oxml_materia_profesores(materia: &str, profesores: &[String], space_after: &str) -> String {
    let rpr = r#"<w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/>"#;
    let mut runs = format!(
        r#"<w:r><w:rPr>{rpr}</w:rPr><w:t xml:space="preserve">Materia: {}</w:t></w:r>"#,
        escape_xml(materia)
    );
    for (idx, prof) in profesores.iter().enumerate() {
        runs.push_str("<w:r><w:br/></w:r>");
        if idx == 0 {
            runs.push_str(&format!(r#"<w:r><w:rPr>{rpr}</w:rPr><w:t xml:space="preserve">Profesores:</w:t></w:r>"#));
        }
        runs.push_str(&format!(
            r#"<w:r><w:rPr>{rpr}</w:rPr><w:tab/><w:t xml:space="preserve">{}</w:t></w:r>"#,
            escape_xml(prof)
        ));
    }
    format!(
        r#"<w:p><w:pPr><w:tabs><w:tab w:val="left" w:pos="1320"/></w:tabs><w:jc w:val="left"/><w:ind w:firstLine="0" w:left="0"/><w:spacing w:before="0" w:after="{space_after}" w:line="288" w:lineRule="auto"/></w:pPr>{runs}</w:p>"#
    )
}

fn oxml_section_break() -> Value {
    raw_openxml_block(
        r#"<w:p><w:pPr><w:sectPr><w:headerReference w:type="default" r:id="rIdSiaEmptyHeader"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/><w:type w:val="nextPage"/></w:sectPr></w:pPr></w:p>"#,
    )
}

fn render_docx_caratula(meta: &TfgMeta) -> Vec<Value> {
    let logo_para = json!({
        "t": "Para",
        "c": [{"t": "Image", "c": [["", [], [["width", "95pt"]]], [], [&meta.logo, ""]]}]
    });

    let inst_xml = oxml_centered_lines(
        &[
            (&meta.institucion, false, false, "24"),
            (&meta.sede, false, false, "24"),
            (&meta.departamento, false, false, "24"),
        ],
        "240",
    );
    let carrera_xml = oxml_centered_lines(&[(&meta.carrera, false, false, "24")], "260");
    let titulo_xml = oxml_centered_lines(
        &[
            (&meta.titulo, true, false, "24"),
            (&meta.subtitulo, false, true, "21"),
        ],
        "320",
    );

    let meta1_xml = oxml_materia_profesores(&meta.materia, &meta.profesores, "200");
    let meta2_xml = oxml_left_lines(
        &[
            format!("Estudiante: {}", meta.estudiante),
            format!("DNI y LEGAJO: {}", meta.dni_legajo),
            format!("Email: {}", meta.email),
        ],
        "200",
    );
    let meta3_xml = oxml_left_lines(
        &[
            format!("Director/a: {}", meta.director),
            format!("Codirector/a: {}", meta.codirector),
        ],
        "360",
    );
    let anio_txt = format!("Año {}", meta.anio);
    let anio_xml = oxml_centered_lines(&[(&anio_txt, false, false, "24")], "0");

    vec![
        raw_openxml_block("<!--__SIA_CENTER_BEGIN__-->"),
        logo_para,
        raw_openxml_block("<!--__SIA_CENTER_END__-->"),
        raw_openxml_block(&format!(
            "{inst_xml}{carrera_xml}{titulo_xml}{meta1_xml}{meta2_xml}{meta3_xml}{anio_xml}"
        )),
        oxml_section_break(),
    ]
}

fn render_docx_indice() -> Vec<Value> {
    let toc_title = oxml_centered_lines(&[("Índice de Contenidos", true, false, "24")], "200");
    let placeholder = raw_openxml_block(
        r#"<w:p><w:r><w:t>__SIA_TOC_PLACEHOLDER__</w:t></w:r></w:p>"#,
    );
    vec![raw_openxml_block(&toc_title), placeholder, oxml_section_break()]
}

fn render_docx_inicio_cuerpo(meta: &TfgMeta) -> Vec<Value> {
    let body_title = oxml_centered_lines(
        &[
            (&meta.titulo, true, false, "24"),
            (&meta.subtitulo, false, true, "22"),
        ],
        "220",
    );
    vec![raw_openxml_block(&body_title)]
}

fn render_docx_firma(meta: &TfgMeta) -> Vec<Value> {
    let est = meta.estudiante.replace("Tec. Sup. en RRHH ", "Tec. Sup. ");
    let dept = format!("{} — CURZAS-UNCo", meta.departamento);
    let xml = oxml_centered_lines(
        &[
            ("__________________________________________________", false, false, "24"),
            (&est, true, false, "24"),
            (&meta.dni_legajo, false, false, "24"),
            ("Estudiante del CCC de la Licenciatura en Gestión de Recursos Humanos", false, false, "24"),
            (&dept, false, false, "24"),
        ],
        "120",
    );
    vec![raw_openxml_block(&xml)]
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

    #[test]
    fn expands_pagebreak_and_refs_for_typst() {
        let ast = json!({
            "pandoc-api-version": [1, 23, 1, 2],
            "meta": {},
            "blocks": [
                {"t": "Div", "c": [["", ["tfg-pagebreak"], []], []]},
                {"t": "Div", "c": [["refs", [], []], [{"t": "Para", "c": [{"t": "Str", "c": "Ref"}]}]]}
            ]
        });
        let out = transform_pandoc_ast(ast, "typst");
        assert_eq!(out["blocks"][0]["c"][1], "#pagebreak()");
        assert_eq!(out["blocks"][3]["c"][1], "] <refs>");
    }

    #[test]
    fn skips_duplicate_pagebreak_after_caratula_and_wraps_center_in_docx() {
        let ast = json!({
            "pandoc-api-version": [1, 23, 1, 2],
            "meta": {
                "tfg": {
                    "t": "MetaMap",
                    "c": {
                        "titulo": {"t": "MetaString", "c": "Mi TFG"},
                        "subtitulo": {"t": "MetaString", "c": "Res. 266/23"}
                    }
                }
            },
            "blocks": [
                {"t": "Div", "c": [["", ["tfg-caratula"], []], []]},
                {"t": "Div", "c": [["", ["tfg-pagebreak"], []], []]},
                {"t": "Div", "c": [["", [], [["align", "center"]]], [{"t": "Para", "c": [{"t": "Str", "c": "Fig"}]}]]}
            ]
        });
        let out = transform_pandoc_ast(ast, "docx");
        let blocks = out["blocks"].as_array().unwrap();
        let has_raw_pagebreak = blocks.iter().any(|b| {
            b["c"][1]
                .as_str()
                .is_some_and(|s| s.contains(r#"w:type="page""#))
        });
        assert!(!has_raw_pagebreak);
        assert!(blocks
            .iter()
            .any(|b| b["c"][1] == "<!--__SIA_CENTER_BEGIN__-->"));
    }

    #[test]
    fn wraps_apa_captions_and_notas_for_typst() {
        let ast = json!({
            "pandoc-api-version": [1, 23, 1, 2],
            "meta": {},
            "blocks": [
                {"t": "Para", "c": [
                    {"t": "Strong", "c": [{"t": "Str", "c": "Tabla 1"}]},
                    {"t": "LineBreak"},
                    {"t": "Emph", "c": [{"t": "Str", "c": "Título"}]}
                ]},
                {"t": "Para", "c": [
                    {"t": "Emph", "c": [{"t": "Str", "c": "Nota."}]},
                    {"t": "Space"},
                    {"t": "Str", "c": "Fuente propia."}
                ]}
            ]
        });
        let out = transform_pandoc_ast(ast, "typst");
        let blocks = out["blocks"].as_array().unwrap();
        assert!(blocks[0]["c"][1].as_str().unwrap().contains("sticky: true"));
        assert!(blocks[3]["c"][1].as_str().unwrap().contains("size: 10pt"));
    }
}
