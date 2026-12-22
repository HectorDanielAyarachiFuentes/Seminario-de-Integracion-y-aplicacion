//! Post-procesador nativo OpenXML (`.docx`) en Rust puro para Normas APA 7ma Edición.
//!
//! Modifica directamente los archivos XML dentro del paquete ZIP `.docx` generado por Pandoc:
//! - `word/styles.xml`: tipografía Arial, interlineado 1.5, sangría 1.27 cm, encabezados 1–4 y sangría francesa.
//! - `word/header1.xml` + rels + content types: numeración APA 7 arriba a la derecha desde pág. 1 del cuerpo.
//! - `word/document.xml`: tablas APA 7 (triple línea horizontal, sin bordes verticales), TOC nativo y notas.
//! - `word/settings.xml`: habilita `<w:updateFields w:val="true"/>`.

use quick_xml::events::{BytesEnd, BytesStart, Event};
use quick_xml::{Reader, Writer};
use regex::Regex;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Entrada del índice de contenidos extraída desde Typst.
#[derive(Debug, Clone)]
pub struct TocItem {
    pub level: u8,
    pub title: String,
    pub page: u32,
}

const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R_ID_HEADER: &str = "rIdSiaHeader";

/// Aplica el formateo APA 7 completo sobre un archivo `.docx` ya generado por Pandoc.
pub fn postprocess_docx(docx_path: &Path, toc_items: &[TocItem]) -> Result<(), String> {
    let mut entries = read_zip_entries(docx_path)?;

    if let Some((_, styles_bytes)) = entries.get_mut("word/styles.xml") {
        let xml = String::from_utf8_lossy(styles_bytes).into_owned();
        *styles_bytes = patch_styles_xml(&xml).into_bytes();
    }

    if let Some((_, settings_bytes)) = entries.get_mut("word/settings.xml") {
        let xml = String::from_utf8_lossy(settings_bytes).into_owned();
        *settings_bytes = patch_settings_xml(&xml).into_bytes();
    }

    entries.insert(
        "word/header1.xml".to_string(),
        (CompressionMethod::Deflated, build_top_right_header_xml().into_bytes()),
    );

    if let Some((_, ct_bytes)) = entries.get_mut("[Content_Types].xml") {
        let xml = String::from_utf8_lossy(ct_bytes).into_owned();
        *ct_bytes = ensure_header_content_type(&xml).into_bytes();
    }

    if let Some((_, rels_bytes)) = entries.get_mut("word/_rels/document.xml.rels") {
        let xml = String::from_utf8_lossy(rels_bytes).into_owned();
        *rels_bytes = ensure_header_relationship(&xml).into_bytes();
    }

    if let Some((_, doc_bytes)) = entries.get_mut("word/document.xml") {
        let xml = String::from_utf8_lossy(doc_bytes).into_owned();
        *doc_bytes = patch_document_xml(&xml, toc_items)?.into_bytes();
    }

    write_zip_entries(docx_path, &entries)
}

fn read_zip_entries(path: &Path) -> Result<BTreeMap<String, (CompressionMethod, Vec<u8>)>, String> {
    let file = File::open(path).map_err(|e| format!("No se pudo abrir `{}`: {e}", path.display()))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("ZIP DOCX inválido: {e}"))?;
    let mut map = BTreeMap::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Error leyendo ZIP: {e}"))?;
        let name = entry.name().to_string();
        let method = entry.compression();
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf).map_err(|e| format!("Error leyendo `{name}`: {e}"))?;
        map.insert(name, (method, buf));
    }
    Ok(map)
}

fn write_zip_entries(
    path: &Path,
    entries: &BTreeMap<String, (CompressionMethod, Vec<u8>)>,
) -> Result<(), String> {
    let tmp_path = path.with_extension("docx.tmp");
    {
        let out_file =
            File::create(&tmp_path).map_err(|e| format!("Error creando `{}`: {e}", tmp_path.display()))?;
        let mut writer = ZipWriter::new(out_file);
        for (name, (method, data)) in entries {
            let opts = SimpleFileOptions::default().compression_method(*method);
            writer
                .start_file(name, opts)
                .map_err(|e| format!("Error iniciando `{name}` en ZIP: {e}"))?;
            writer
                .write_all(data)
                .map_err(|e| format!("Error escribiendo `{name}` en ZIP: {e}"))?;
        }
        writer
            .finish()
            .map_err(|e| format!("Error cerrando ZIP DOCX: {e}"))?;
    }
    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("No se pudo actualizar `{}` (¿está abierto en Word?): {e}", path.display())
    })
}

fn build_top_right_header_xml() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:hdr xmlns:w="{W_NS}">
  <w:p>
    <w:pPr>
      <w:jc w:val="right"/>
      <w:spacing w:before="0" w:after="0"/>
    </w:pPr>
    <w:r>
      <w:rPr>
        <w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>
        <w:sz w:val="24"/>
        <w:szCs w:val="24"/>
      </w:rPr>
      <w:fldChar w:fldCharType="begin"/>
    </w:r>
    <w:r>
      <w:rPr>
        <w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>
        <w:sz w:val="24"/>
        <w:szCs w:val="24"/>
      </w:rPr>
      <w:instrText xml:space="preserve"> PAGE </w:instrText>
    </w:r>
    <w:r>
      <w:fldChar w:fldCharType="separate"/>
    </w:r>
    <w:r>
      <w:rPr>
        <w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>
        <w:sz w:val="24"/>
        <w:szCs w:val="24"/>
      </w:rPr>
      <w:t>1</w:t>
    </w:r>
    <w:r>
      <w:fldChar w:fldCharType="end"/>
    </w:r>
  </w:p>
</w:hdr>"#
    )
}

fn ensure_header_content_type(xml: &str) -> String {
    if xml.contains("/word/header1.xml") {
        return xml.to_string();
    }
    let override_tag = r#"<Override PartName="/word/header1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"/></Types>"#;
    xml.replacen("</Types>", override_tag, 1)
}

fn ensure_header_relationship(xml: &str) -> String {
    if xml.contains(R_ID_HEADER) {
        return xml.to_string();
    }
    let rel_tag = format!(
        r#"<Relationship Id="{R_ID_HEADER}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/></Relationships>"#
    );
    xml.replacen("</Relationships>", &rel_tag, 1)
}

fn patch_settings_xml(xml: &str) -> String {
    if xml.contains("w:updateFields") {
        return xml.to_string();
    }
    xml.replacen("</w:settings>", r#"<w:updateFields w:val="true"/></w:settings>"#, 1)
}

fn patch_styles_xml(xml: &str) -> String {
    let replacements: &[(&str, &str)] = &[
        (
            "Normal",
            r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="720"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "BodyText",
            r#"<w:style w:type="paragraph" w:styleId="BodyText"><w:name w:val="Body Text"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="720"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "FirstParagraph",
            r#"<w:style w:type="paragraph" w:styleId="FirstParagraph"><w:name w:val="First Paragraph"/><w:basedOn w:val="BodyText"/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="720"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "Compact",
            r#"<w:style w:type="paragraph" w:styleId="Compact"><w:name w:val="Compact"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="0" w:after="60" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "Heading1",
            r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="280" w:after="140" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="center"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "Heading2",
            r#"<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="240" w:after="100" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "Heading3",
            r#"<w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="200" w:after="80" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/><w:outlineLvl w:val="2"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:i/><w:iCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
        (
            "Heading4",
            r#"<w:style w:type="paragraph" w:styleId="Heading4"><w:name w:val="heading 4"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="160" w:after="60" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/><w:outlineLvl w:val="3"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:style>"#,
        ),
        (
            "Bibliography",
            r#"<w:style w:type="paragraph" w:styleId="Bibliography"><w:name w:val="Bibliography"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:left="720" w:hanging="720"/><w:jc w:val="left"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
        ),
    ];

    let mut out = xml.to_string();
    for (style_id, def_xml) in replacements {
        let pat = format!(
            r#"(?s)<w:style\b[^>]*w:styleId="{style_id}"[^>]*>.*?</w:style>"#,
            style_id = regex::escape(style_id)
        );
        let re = Regex::new(&pat).expect("regex estilo válido");
        if re.is_match(&out) {
            out = re.replace(&out, *def_xml).into_owned();
        } else {
            out = out.replacen("</w:styles>", &format!("{def_xml}</w:styles>"), 1);
        }
    }
    out
}

fn patch_document_xml(xml: &str, toc_items: &[TocItem]) -> Result<String, String> {
    let fallback_toc;
    let effective_toc = if toc_items.is_empty() {
        fallback_toc = extract_toc_from_docx_xml(xml);
        fallback_toc.as_slice()
    } else {
        toc_items
    };
    let mut out = patch_tables_and_paragraphs(xml, effective_toc)?;
    out = patch_body_final_sectpr(&out);
    Ok(out)
}

fn extract_toc_from_docx_xml(xml: &str) -> Vec<TocItem> {
    let p_re = Regex::new(r"(?s)<w:p\b[^>]*>.*?</w:p>").unwrap();
    let style_re = Regex::new(r#"w:pStyle w:val="(Heading[12])""#).unwrap();
    let mut items = Vec::new();
    for cap in p_re.captures_iter(xml) {
        let p_xml = &cap[0];
        if let Some(sc) = style_re.captures(p_xml) {
            let level = if &sc[1] == "Heading1" { 1 } else { 2 };
            let title = extract_plain_text(p_xml).trim().to_string();
            if !title.is_empty() && title != "Índice de Contenidos" {
                items.push(TocItem {
                    level,
                    title,
                    page: 1,
                });
            }
        }
    }
    items
}

fn patch_tables_and_paragraphs(xml: &str, toc_items: &[TocItem]) -> Result<String, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    let mut buf = Vec::new();

    // Capturamos cada `<w:tbl>...</w:tbl>` o `<w:p>...</w:p>` de nivel superior del `<w:body>`
    // para transformarlos de forma atómica sin corromper otros nodos.
    let mut in_body = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                if name == "w:body" {
                    in_body = true;
                    writer.write_event(Event::Start(e.clone())).map_err(|err| err.to_string())?;
                } else if in_body && name == "w:tbl" {
                    let raw_tbl = read_raw_element(&mut reader, e)?;
                    let patched = format_apa7_table(&raw_tbl);
                    writer
                        .get_mut()
                        .write_all(patched.as_bytes())
                        .map_err(|err| err.to_string())?;
                } else if in_body && name == "w:p" {
                    let raw_p = read_raw_element(&mut reader, e)?;
                    let patched = format_body_paragraph(&raw_p, toc_items);
                    writer
                        .get_mut()
                        .write_all(patched.as_bytes())
                        .map_err(|err| err.to_string())?;
                } else {
                    writer.write_event(Event::Start(e.clone())).map_err(|err| err.to_string())?;
                }
            }
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == b"w:body" {
                    in_body = false;
                }
                writer.write_event(Event::End(e.clone())).map_err(|err| err.to_string())?;
            }
            Ok(Event::Eof) => break,
            Ok(ev) => writer.write_event(ev).map_err(|err| err.to_string())?,
            Err(e) => return Err(format!("Error parseando document.xml: {e}")),
        }
        buf.clear();
    }

    let bytes = writer.into_inner().into_inner();
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 inválido en document.xml: {e}"))
}

fn read_raw_element(reader: &mut Reader<&[u8]>, start: &BytesStart<'_>) -> Result<String, String> {
    let mut inner_writer = Writer::new(Cursor::new(Vec::new()));
    inner_writer
        .write_event(Event::Start(start.clone()))
        .map_err(|e| e.to_string())?;

    let target_name = start.name().as_ref().to_vec();
    let mut depth = 1usize;
    let mut buf = Vec::new();

    while depth > 0 {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                if e.name().as_ref() == target_name.as_slice() {
                    depth += 1;
                }
                inner_writer
                    .write_event(Event::Start(e.clone()))
                    .map_err(|e| e.to_string())?;
            }
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == target_name.as_slice() {
                    depth -= 1;
                }
                inner_writer
                    .write_event(Event::End(e.clone()))
                    .map_err(|e| e.to_string())?;
            }
            Ok(Event::Eof) => return Err("EOF inesperado leyendo elemento XML".to_string()),
            Ok(ev) => inner_writer.write_event(ev).map_err(|e| e.to_string())?,
            Err(e) => return Err(format!("Error leyendo elemento XML: {e}")),
        }
        buf.clear();
    }

    let bytes = inner_writer.into_inner().into_inner();
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

fn format_body_paragraph(raw_p: &str, toc_items: &[TocItem]) -> String {
    if raw_p.contains("__SIA_TOC_PLACEHOLDER__") {
        return build_native_toc_xml(toc_items);
    }

    let plain = extract_plain_text(raw_p);
    let trimmed = plain.trim();

    // Párrafos "Nota." bajo tablas/figuras en formato APA 7 compacto (10pt, sin sangría).
    if trimmed.starts_with("Nota.") {
        let mut updated = set_paragraph_props(
            raw_p,
            r#"<w:spacing w:before="40" w:after="120" w:line="276" w:lineRule="auto"/><w:ind w:firstLine="0" w:left="0"/><w:jc w:val="left"/>"#,
        );
        updated = set_runs_font_size(&updated, "20", false);
        return updated;
    }

    // Referencias bibliográficas: asegurar sangría francesa explícita y alineación izquierda.
    if raw_p.contains(r#"w:pStyle w:val="Bibliography""#) {
        return set_paragraph_props(
            raw_p,
            r#"<w:pStyle w:val="Bibliography"/><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:left="720" w:hanging="720"/><w:jc w:val="left"/>"#,
        );
    }

    // Párrafos centrados o con imágenes (portada, figuras, firma): sin sangría de primera línea.
    if raw_p.contains(r#"w:jc w:val="center""#) || raw_p.contains("<w:drawing>") {
        return set_paragraph_indent_zero(raw_p);
    }

    raw_p.to_string()
}

fn format_apa7_table(raw_tbl: &str) -> String {
    let borders = r#"<w:tblBorders><w:top w:val="single" w:sz="8" w:space="0" w:color="000000"/><w:left w:val="none"/><w:bottom w:val="single" w:sz="8" w:space="0" w:color="000000"/><w:right w:val="none"/><w:insideH w:val="none"/><w:insideV w:val="none"/></w:tblBorders>"#;

    let borders_re = Regex::new(r"(?s)<w:tblBorders\b[^>]*>.*?</w:tblBorders>|<w:tblBorders\s*/>").unwrap();
    let mut out = if borders_re.is_match(raw_tbl) {
        borders_re.replace(raw_tbl, borders).into_owned()
    } else {
        raw_tbl.replacen("</w:tblPr>", &format!("{borders}</w:tblPr>"), 1)
    };

    // Procesar filas `<w:tr>`: la primera fila recibe borde inferior de encabezado y negrita; todas Arial 9pt.
    let tr_re = Regex::new(r"(?s)<w:tr\b[^>]*>.*?</w:tr>").unwrap();
    let mut row_idx = 0usize;
    out = tr_re
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            let row_xml = &caps[0];
            let is_header = row_idx == 0;
            row_idx += 1;

            let mut patched_row = if is_header {
                add_header_bottom_border_to_cells(row_xml)
            } else {
                row_xml.to_string()
            };

            let p_re = Regex::new(r"(?s)<w:p\b[^>]*>.*?</w:p>").unwrap();
            patched_row = p_re
                .replace_all(&patched_row, |pcaps: &regex::Captures<'_>| {
                    let p0 = set_paragraph_props(
                        &pcaps[0],
                        r#"<w:spacing w:before="20" w:after="20" w:line="276" w:lineRule="auto"/><w:ind w:firstLine="0" w:left="0"/>"#,
                    );
                    set_runs_font_size(&p0, "18", is_header)
                })
                .into_owned();
            patched_row
        })
        .into_owned();

    out
}

fn add_header_bottom_border_to_cells(row_xml: &str) -> String {
    let tc_borders = r#"<w:tcBorders><w:top w:val="none"/><w:left w:val="none"/><w:bottom w:val="single" w:sz="6" w:space="0" w:color="000000"/><w:right w:val="none"/></w:tcBorders>"#;
    let tc_re = Regex::new(r"(?s)<w:tcPr\b[^>]*>.*?</w:tcPr>").unwrap();
    let tcb_re = Regex::new(r"(?s)<w:tcBorders\b[^>]*>.*?</w:tcBorders>|<w:tcBorders\s*/>").unwrap();

    if tc_re.is_match(row_xml) {
        tc_re
            .replace_all(row_xml, |caps: &regex::Captures<'_>| {
                let pr = &caps[0];
                if tcb_re.is_match(pr) {
                    tcb_re.replace(pr, tc_borders).into_owned()
                } else {
                    pr.replacen("</w:tcPr>", &format!("{tc_borders}</w:tcPr>"), 1)
                }
            })
            .into_owned()
    } else {
        row_xml.replace("<w:tc>", &format!("<w:tc><w:tcPr>{tc_borders}</w:tcPr>"))
    }
}

fn build_native_toc_xml(toc_items: &[TocItem]) -> String {
    let mut xml = String::new();
    xml.push_str(
        r#"<w:p><w:pPr><w:spacing w:after="120"/></w:pPr><w:r><w:fldChar w:fldCharType="begin"/><w:instrText xml:space="preserve"> TOC \o "1-2" \h \z \u </w:instrText><w:fldChar w:fldCharType="separate"/></w:r></w:p>"#,
    );

    for item in toc_items {
        if item.level > 2 {
            continue;
        }
        let style_id = if item.level <= 1 { "TOC1" } else { "TOC2" };
        let left_indent = if item.level <= 1 { "0" } else { "320" };
        let bold_xml = if item.level <= 1 { "<w:b/><w:bCs/>" } else { "" };
        let title_esc = escape_xml_text(&item.title);
        let page_str = item.page.to_string();

        xml.push_str(&format!(
            r#"<w:p><w:pPr><w:pStyle w:val="{style_id}"/><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="9026"/></w:tabs><w:ind w:left="{left_indent}" w:firstLine="0"/><w:spacing w:before="0" w:after="60"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>{bold_xml}<w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr><w:t>{title_esc}</w:t></w:r><w:r><w:tab/></w:r><w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>{bold_xml}<w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr><w:t>{page_str}</w:t></w:r></w:p>"#
        ));
    }

    xml.push_str(r#"<w:p><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#);
    xml
}

fn patch_body_final_sectpr(xml: &str) -> String {
    let body_end = "</w:body>";
    let Some(body_pos) = xml.rfind(body_end) else {
        return xml.to_string();
    };
    let body_sect = format!(
        r#"<w:sectPr><w:headerReference w:type="default" r:id="{R_ID_HEADER}"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/><w:pgNumType w:start="1"/></w:sectPr>"#
    );

    let prefix = &xml[..body_pos];
    if let Some(last_sect) = prefix.rfind("<w:sectPr") {
        let before = &xml[..last_sect];
        let after = &xml[body_pos..];
        format!("{before}{body_sect}{after}")
    } else {
        format!("{prefix}{body_sect}{}", &xml[body_pos..])
    }
}

fn set_paragraph_props(raw_p: &str, inner_props: &str) -> String {
    let ppr_re = Regex::new(r"(?s)<w:pPr\b[^>]*>.*?</w:pPr>").unwrap();
    if ppr_re.is_match(raw_p) {
        ppr_re
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                let existing = &caps[0];
                let clean_re = Regex::new(
                    r"(?s)<w:spacing\b[^>]*/>|<w:ind\b[^>]*/>|<w:jc\b[^>]*/>|<w:pStyle\b[^>]*/>",
                )
                .unwrap();
                let stripped = clean_re.replace_all(existing, "");
                stripped.replacen("<w:pPr>", &format!("<w:pPr>{inner_props}"), 1)
            })
            .into_owned()
    } else {
        raw_p.replacen("<w:p>", &format!("<w:p><w:pPr>{inner_props}</w:pPr>"), 1)
    }
}

fn set_paragraph_indent_zero(raw_p: &str) -> String {
    let ind_re = Regex::new(r"<w:ind\b[^>]*/>").unwrap();
    if raw_p.contains("<w:pPr>") {
        let stripped = ind_re.replace_all(raw_p, "");
        stripped.replacen("<w:pPr>", r#"<w:pPr><w:ind w:firstLine="0" w:left="0"/>"#, 1)
    } else {
        raw_p.replacen("<w:p>", r#"<w:p><w:pPr><w:ind w:firstLine="0" w:left="0"/></w:pPr>"#, 1)
    }
}

fn set_runs_font_size(raw_p: &str, sz_half_pts: &str, force_bold: bool) -> String {
    let bold_xml = if force_bold { "<w:b/><w:bCs/>" } else { "" };
    let rpr_insert = format!(
        r#"<w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>{bold_xml}<w:sz w:val="{sz_half_pts}"/><w:szCs w:val="{sz_half_pts}"/>"#
    );

    let r_re = Regex::new(r"(?s)<w:r\b[^>]*>.*?</w:r>").unwrap();
    let rpr_re = Regex::new(r"(?s)<w:rPr\b[^>]*>.*?</w:rPr>").unwrap();
    let sz_re = Regex::new(r"<w:sz\b[^>]*/>|<w:szCs\b[^>]*/>|<w:rFonts\b[^>]*/>").unwrap();

    r_re
        .replace_all(raw_p, |caps: &regex::Captures<'_>| {
            let run = &caps[0];
            if rpr_re.is_match(run) {
                rpr_re
                    .replace(run, |rcaps: &regex::Captures<'_>| {
                        let cleaned = sz_re.replace_all(&rcaps[0], "");
                        cleaned.replacen("<w:rPr>", &format!("<w:rPr>{rpr_insert}"), 1)
                    })
                    .into_owned()
            } else {
                run.replacen("<w:r>", &format!("<w:r><w:rPr>{rpr_insert}</w:rPr>"), 1)
            }
        })
        .into_owned()
}

fn extract_plain_text(raw_xml: &str) -> String {
    let mut reader = Reader::from_str(raw_xml);
    let mut buf = Vec::new();
    let mut out = String::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(e)) => {
                if let Ok(t) = e.unescape() {
                    out.push_str(&t);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

fn escape_xml_text(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[allow(dead_code)]
fn _unused_marker(_: BytesEnd<'_>) {}
