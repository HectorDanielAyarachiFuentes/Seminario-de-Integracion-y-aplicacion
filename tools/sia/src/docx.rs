//! Post-procesador nativo OpenXML (`.docx`) en Rust puro para Normas APA 7ma Edición.
//!
//! Modifica directamente los archivos XML dentro del paquete ZIP `.docx` generado por Pandoc:
//! - `word/styles.xml`: tipografía Arial, interlineado 1.5, sangría 1.27 cm, encabezados 1–4 y sangría francesa.
//! - `word/header1.xml` + rels + content types: numeración APA 7 arriba a la derecha desde pág. 1 del cuerpo.
//! - `word/document.xml`: tablas APA 7 (triple línea horizontal, sin bordes verticales), TOC nativo y notas.
//! - `word/settings.xml`: habilita `<w:updateFields w:val="true"/>`.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, Writer};
use regex::Regex;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::sync::LazyLock;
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
const R_ID_EMPTY_HEADER: &str = "rIdSiaEmptyHeader";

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
    entries.insert(
        "word/header2.xml".to_string(),
        (CompressionMethod::Deflated, build_empty_header_xml().into_bytes()),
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

fn build_empty_header_xml() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:hdr xmlns:w="{W_NS}">
  <w:p>
    <w:pPr>
      <w:spacing w:before="0" w:after="0"/>
    </w:pPr>
  </w:p>
</w:hdr>"#
    )
}

fn ensure_header_content_type(xml: &str) -> String {
    let mut out = xml.to_string();
    for part in ["/word/header1.xml", "/word/header2.xml"] {
        if !out.contains(part) {
            let override_tag = format!(
                r#"<Override PartName="{part}" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"/></Types>"#
            );
            out = out.replacen("</Types>", &override_tag, 1);
        }
    }
    out
}

fn ensure_header_relationship(xml: &str) -> String {
    let mut out = xml.to_string();
    for (rid, target) in [(R_ID_HEADER, "header1.xml"), (R_ID_EMPTY_HEADER, "header2.xml")] {
        if !out.contains(rid) {
            let rel_tag = format!(
                r#"<Relationship Id="{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="{target}"/></Relationships>"#
            );
            out = out.replacen("</Relationships>", &rel_tag, 1);
        }
    }
    out
}

fn patch_settings_xml(xml: &str) -> String {
    if xml.contains("w:updateFields") {
        return xml.to_string();
    }
    xml.replacen("</w:settings>", r#"<w:updateFields w:val="true"/></w:settings>"#, 1)
}

const STYLE_REPLACEMENTS: &[(&str, &str)] = &[
    (
        "Normal",
        r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="720"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "BodyText",
        r#"<w:style w:type="paragraph" w:styleId="BodyText"><w:name w:val="Body Text"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="720"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "FirstParagraph",
        r#"<w:style w:type="paragraph" w:styleId="FirstParagraph"><w:name w:val="First Paragraph"/><w:basedOn w:val="BodyText"/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="720"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Compact",
        r#"<w:style w:type="paragraph" w:styleId="Compact"><w:name w:val="Compact"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="0" w:after="60" w:line="360" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "BlockText",
        r#"<w:style w:type="paragraph" w:styleId="BlockText"><w:name w:val="Block Text"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="80" w:after="140" w:line="360" w:lineRule="auto"/><w:ind w:left="720" w:right="0" w:firstLine="0"/><w:jc w:val="both"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "FootnoteText",
        r#"<w:style w:type="paragraph" w:styleId="FootnoteText"><w:name w:val="footnote text"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="0" w:after="60" w:line="276" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="20"/><w:szCs w:val="20"/></w:rPr></w:style>"#,
    ),
    (
        "Heading1",
        r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="280" w:after="140" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="center"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Heading2",
        r#"<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="240" w:after="100" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Heading3",
        r#"<w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="200" w:after="80" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/><w:outlineLvl w:val="2"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:i/><w:iCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Heading4",
        r#"<w:style w:type="paragraph" w:styleId="Heading4"><w:name w:val="heading 4"/><w:basedOn w:val="Normal"/><w:next w:val="FirstParagraph"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="160" w:after="60" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0"/><w:jc w:val="left"/><w:outlineLvl w:val="3"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:style>"#,
    ),
    (
        "Heading1Char",
        r#"<w:style w:type="character" w:styleId="Heading1Char"><w:name w:val="Heading 1 Char"/><w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Heading2Char",
        r#"<w:style w:type="character" w:styleId="Heading2Char"><w:name w:val="Heading 2 Char"/><w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Heading3Char",
        r#"<w:style w:type="character" w:styleId="Heading3Char"><w:name w:val="Heading 3 Char"/><w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:i/><w:iCs/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
    (
        "Heading4Char",
        r#"<w:style w:type="character" w:styleId="Heading4Char"><w:name w:val="Heading 4 Char"/><w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:style>"#,
    ),
    (
        "TOC1",
        r#"<w:style w:type="paragraph" w:styleId="TOC1"><w:name w:val="toc 1"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="40" w:after="60" w:line="276" w:lineRule="auto"/><w:ind w:left="0" w:firstLine="0"/><w:jc w:val="left"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:b/><w:bCs/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:style>"#,
    ),
    (
        "TOC2",
        r#"<w:style w:type="paragraph" w:styleId="TOC2"><w:name w:val="toc 2"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="0" w:after="60" w:line="276" w:lineRule="auto"/><w:ind w:left="320" w:firstLine="0"/><w:jc w:val="left"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:style>"#,
    ),
    (
        "Bibliography",
        r#"<w:style w:type="paragraph" w:styleId="Bibliography"><w:name w:val="Bibliography"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/><w:ind w:left="720" w:hanging="720"/><w:jc w:val="left"/></w:pPr><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style>"#,
    ),
];

static RE_DOC_DEFAULTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:docDefaults\b[^>]*>.*?</w:docDefaults>").unwrap());
static RE_STYLES: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    STYLE_REPLACEMENTS
        .iter()
        .map(|(style_id, def_xml)| {
            let pat = format!(
                r#"(?s)<w:style\b[^>]*w:styleId="{style_id}"[^>]*>.*?</w:style>"#,
                style_id = regex::escape(style_id)
            );
            (Regex::new(&pat).unwrap(), *def_xml)
        })
        .collect()
});
static RE_P_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:p(?:\s[^/>]*)?>.*?</w:p>").unwrap());
static RE_OPEN_P: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:p(?:\s[^/>]*)?>").unwrap());
static RE_HEADING_STYLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"w:pStyle w:val="(Heading[12])""#).unwrap());
static RE_PPR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:pPr(?:\s[^/>]*)?>.*?</w:pPr>|<w:pPr(?:\s[^/>]*)?/>").unwrap()
});
static RE_OPEN_PPR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:pPr(?:\s[^/>]*)?>").unwrap());
static RE_TBL_BORDERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:tblBorders\b[^>]*>.*?</w:tblBorders>|<w:tblBorders\s*/>").unwrap()
});
static RE_TBL_CELLMAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:tblCellMar\b[^>]*>.*?</w:tblCellMar>|<w:tblCellMar\s*/>").unwrap()
});
static RE_TR_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:tr(?:\s[^/>]*)?>.*?</w:tr>").unwrap());
static RE_OPEN_TR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:tr(?:\s[^/>]*)?>").unwrap());
static RE_SELF_CLOSING_TRPR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:trPr(?:\s[^/>]*)?/>").unwrap());
static RE_TC_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:tc(?:\s[^/>]*)?>.*?</w:tc>").unwrap());
static RE_OPEN_TC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:tc(?:\s[^/>]*)?>").unwrap());
static RE_TCPR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:tcPr(?:\s[^/>]*)?>.*?</w:tcPr>|<w:tcPr(?:\s[^/>]*)?/>").unwrap()
});
static RE_TCBORDERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:tcBorders\b[^>]*>.*?</w:tcBorders>|<w:tcBorders\s*/>").unwrap()
});
static RE_TBL_GRID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:tblGrid\b[^>]*>.*?</w:tblGrid>").unwrap());
static RE_GRID_COL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<w:gridCol\b[^>]*w:w="(\d+)"[^>]*/>"#).unwrap());
static RE_CLEAN_CELL_PPR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:spacing\b[^>]*/>|<w:ind\b[^>]*/>|<w:pStyle\b[^>]*/>").unwrap()
});
static RE_CLEAN_CENTER_PPR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:ind\b[^>]*/>|<w:jc\b[^>]*/>").unwrap());
static RE_CLEAN_BODY_PPR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:spacing\b[^>]*/>|<w:ind\b[^>]*/>|<w:jc\b[^>]*/>|<w:pStyle\b[^>]*/>|<w:keepNext\s*/>").unwrap()
});
static RE_IND_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:ind\b[^>]*/>").unwrap());
static RE_R_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:r(?:\s[^/>]*)?>.*?</w:r>").unwrap());
static RE_OPEN_R: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:r(?:\s[^/>]*)?>").unwrap());
static RE_RPR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<w:rPr(?:\s[^/>]*)?>.*?</w:rPr>|<w:rPr(?:\s[^/>]*)?/>").unwrap()
});
static RE_OPEN_RPR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<w:rPr(?:\s[^/>]*)?>").unwrap());
static RE_CLEAN_RPR_SZ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<w:sz\b[^>]*/>|<w:szCs\b[^>]*/>|<w:rFonts\b[^>]*/>").unwrap()
});

fn patch_styles_xml(xml: &str) -> String {
    let doc_defaults = r#"<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/><w:sz w:val="24"/><w:szCs w:val="24"/><w:lang w:val="es-AR" w:eastAsia="es-AR" w:bidi="ar-SA"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>"#;
    let mut out = if RE_DOC_DEFAULTS.is_match(xml) {
        RE_DOC_DEFAULTS
            .replace(xml, regex::NoExpand(doc_defaults))
            .into_owned()
    } else {
        xml.to_string()
    };

    for (re, def_xml) in RE_STYLES.iter() {
        if re.is_match(&out) {
            out = re.replace(&out, regex::NoExpand(def_xml)).into_owned();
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
    let mut items = Vec::new();
    for cap in RE_P_ELEMENT.captures_iter(xml) {
        let p_xml = &cap[0];
        if let Some(sc) = RE_HEADING_STYLE.captures(p_xml) {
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
    let mut in_center_block = false;
    let mut last_was_break = false;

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
                    last_was_break = false;
                    writer
                        .get_mut()
                        .write_all(patched.as_bytes())
                        .map_err(|err| err.to_string())?;
                } else if in_body && name == "w:p" {
                    let raw_p = read_raw_element(&mut reader, e)?;
                    let pure_pagebreak = is_pure_page_break_paragraph(&raw_p);
                    if pure_pagebreak && last_was_break {
                        buf.clear();
                        continue;
                    }
                    last_was_break = pure_pagebreak || raw_p.contains("<w:sectPr");
                    let patched = format_body_paragraph(&raw_p, toc_items, in_center_block);
                    writer
                        .get_mut()
                        .write_all(patched.as_bytes())
                        .map_err(|err| err.to_string())?;
                } else {
                    writer.write_event(Event::Start(e.clone())).map_err(|err| err.to_string())?;
                }
            }
            Ok(Event::Comment(ref c)) => {
                let text = String::from_utf8_lossy(c.as_ref());
                let trimmed = text.trim();
                if trimmed == "__SIA_CENTER_BEGIN__" {
                    in_center_block = true;
                } else if trimmed == "__SIA_CENTER_END__" {
                    in_center_block = false;
                } else {
                    writer.write_event(Event::Comment(c.clone())).map_err(|err| err.to_string())?;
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

fn is_pure_page_break_paragraph(raw_p: &str) -> bool {
    raw_p.contains(r#"w:type="page""#)
        && !raw_p.contains("<w:drawing>")
        && !raw_p.contains("<w:sectPr")
        && extract_plain_text(raw_p).trim().is_empty()
}

fn format_body_paragraph(raw_p: &str, toc_items: &[TocItem], in_center: bool) -> String {
    if raw_p.contains("__SIA_TOC_PLACEHOLDER__") {
        return build_native_toc_xml(toc_items);
    }

    let plain = extract_plain_text(raw_p);
    let trimmed = plain.trim();

    // Bloques centrados explícitos o figuras independientes: centrar y quitar sangría de primera línea.
    if in_center || (raw_p.contains("<w:drawing>") && trimmed.is_empty()) {
        return center_paragraph(raw_p);
    }

    // Rótulos APA 7 de Tablas y Figuras ("Tabla N\nTítulo", "Figura N\nTítulo"): sin sangría y pegados al elemento siguiente.
    if (trimmed.starts_with("Tabla ") || trimmed.starts_with("Figura "))
        && raw_p.contains("<w:b")
        && raw_p.contains("<w:br")
        && trimmed.len() < 260
    {
        return set_paragraph_props(
            raw_p,
            r#"<w:keepNext/><w:spacing w:before="140" w:after="60" w:line="288" w:lineRule="auto"/><w:ind w:firstLine="0" w:left="0"/><w:jc w:val="left"/>"#,
        );
    }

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

    // Párrafos ya centrados manualmente (portada, firma): sin sangría de primera línea.
    if raw_p.contains(r#"w:jc w:val="center""#) {
        return set_paragraph_indent_zero(raw_p);
    }

    raw_p.to_string()
}

fn format_apa7_table(raw_tbl: &str) -> String {
    let borders = r#"<w:tblBorders><w:top w:val="single" w:sz="8" w:space="0" w:color="000000"/><w:left w:val="none"/><w:bottom w:val="single" w:sz="8" w:space="0" w:color="000000"/><w:right w:val="none"/><w:insideH w:val="none"/><w:insideV w:val="none"/></w:tblBorders>"#;
    let cell_mar = r#"<w:tblCellMar><w:top w:w="90" w:type="dxa"/><w:left w:w="115" w:type="dxa"/><w:bottom w:w="90" w:type="dxa"/><w:right w:w="115" w:type="dxa"/></w:tblCellMar>"#;

    let mut out = if RE_TBL_BORDERS.is_match(raw_tbl) {
        RE_TBL_BORDERS
            .replace(raw_tbl, regex::NoExpand(borders))
            .into_owned()
    } else {
        raw_tbl.replacen("</w:tblPr>", &format!("{borders}</w:tblPr>"), 1)
    };

    out = if RE_TBL_CELLMAR.is_match(&out) {
        RE_TBL_CELLMAR
            .replace(&out, regex::NoExpand(cell_mar))
            .into_owned()
    } else {
        out.replacen("</w:tblPr>", &format!("{cell_mar}</w:tblPr>"), 1)
    };

    out = scale_table_grid_to_a4(&out, 9026);

    // Procesar filas `<w:tr>`: la primera fila recibe borde inferior de encabezado y negrita; todas Arial 9pt y cantSplit.
    let mut row_idx = 0usize;
    out = RE_TR_ELEMENT
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            let row_xml = ensure_row_cant_split(&caps[0]);
            let is_header = row_idx == 0;
            row_idx += 1;

            let mut patched_row = if is_header {
                add_header_bottom_border_to_cells(&row_xml)
            } else {
                row_xml
            };

            patched_row = RE_P_ELEMENT
                .replace_all(&patched_row, |pcaps: &regex::Captures<'_>| {
                    let p0 = set_table_cell_props(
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

fn set_table_cell_props(raw_p: &str, inner_props: &str) -> String {
    if RE_PPR.is_match(raw_p) {
        RE_PPR
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                let existing = &caps[0];
                if existing.ends_with("/>") {
                    return format!("<w:pPr>{inner_props}</w:pPr>");
                }
                let stripped = RE_CLEAN_CELL_PPR.replace_all(existing, "");
                RE_OPEN_PPR
                    .replace(&stripped, |oc: &regex::Captures<'_>| {
                        format!("{}{inner_props}", &oc[0])
                    })
                    .into_owned()
            })
            .into_owned()
    } else {
        RE_OPEN_P
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                format!("{}<w:pPr>{inner_props}</w:pPr>", &caps[0])
            })
            .into_owned()
    }
}

fn scale_table_grid_to_a4(raw_tbl: &str, target_width: u32) -> String {
    RE_TBL_GRID
        .replace(raw_tbl, |caps: &regex::Captures<'_>| {
            let grid_xml = &caps[0];
            let widths: Vec<u32> = RE_GRID_COL
                .captures_iter(grid_xml)
                .filter_map(|c| c[1].parse::<u32>().ok())
                .collect();
            let total: u32 = widths.iter().sum();
            if widths.is_empty() || total == 0 || total == target_width {
                return grid_xml.to_string();
            }
            let mut scaled_cols = String::new();
            let mut acc = 0u32;
            for (idx, w) in widths.iter().enumerate() {
                let new_w = if idx + 1 == widths.len() {
                    target_width.saturating_sub(acc)
                } else {
                    ((*w as u64 * target_width as u64) / total as u64) as u32
                };
                acc += new_w;
                scaled_cols.push_str(&format!(r#"<w:gridCol w:w="{new_w}"/>"#));
            }
            format!("<w:tblGrid>{scaled_cols}</w:tblGrid>")
        })
        .into_owned()
}

fn ensure_row_cant_split(row_xml: &str) -> String {
    if row_xml.contains("<w:cantSplit") {
        return row_xml.to_string();
    }
    if row_xml.contains("</w:trPr>") {
        row_xml.replacen("</w:trPr>", "<w:cantSplit/></w:trPr>", 1)
    } else if RE_SELF_CLOSING_TRPR.is_match(row_xml) {
        RE_SELF_CLOSING_TRPR
            .replace(row_xml, regex::NoExpand("<w:trPr><w:cantSplit/></w:trPr>"))
            .into_owned()
    } else {
        RE_OPEN_TR
            .replace(row_xml, |caps: &regex::Captures<'_>| {
                format!("{}<w:trPr><w:cantSplit/></w:trPr>", &caps[0])
            })
            .into_owned()
    }
}

fn add_header_bottom_border_to_cells(row_xml: &str) -> String {
    let tc_borders = r#"<w:tcBorders><w:top w:val="none"/><w:left w:val="none"/><w:bottom w:val="single" w:sz="6" w:space="0" w:color="000000"/><w:right w:val="none"/></w:tcBorders>"#;

    RE_TC_ELEMENT
        .replace_all(row_xml, |cell_caps: &regex::Captures<'_>| {
            let cell_xml = &cell_caps[0];
            if RE_TCPR.is_match(cell_xml) {
                RE_TCPR
                    .replace(cell_xml, |caps: &regex::Captures<'_>| {
                        let pr = &caps[0];
                        if pr.ends_with("/>") {
                            format!("<w:tcPr>{tc_borders}</w:tcPr>")
                        } else if RE_TCBORDERS.is_match(pr) {
                            RE_TCBORDERS
                                .replace(pr, regex::NoExpand(tc_borders))
                                .into_owned()
                        } else {
                            pr.replacen("</w:tcPr>", &format!("{tc_borders}</w:tcPr>"), 1)
                        }
                    })
                    .into_owned()
            } else {
                RE_OPEN_TC
                    .replace(cell_xml, |caps: &regex::Captures<'_>| {
                        format!("{}<w:tcPr>{tc_borders}</w:tcPr>", &caps[0])
                    })
                    .into_owned()
            }
        })
        .into_owned()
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
    let prefix = &xml[..body_pos];
    let body_level_sect = prefix
        .rfind("<w:sectPr")
        .filter(|&pos| !prefix[pos..].contains("</w:p>"));
    let has_prior_sections = match body_level_sect {
        Some(pos) => prefix[..pos].contains("<w:sectPr"),
        None => prefix.contains("<w:sectPr"),
    };

    let body_sect = if has_prior_sections {
        format!(
            r#"<w:sectPr><w:headerReference w:type="default" r:id="{R_ID_HEADER}"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/><w:pgNumType w:start="1"/></w:sectPr>"#
        )
    } else {
        format!(
            r#"<w:sectPr><w:headerReference w:type="first" r:id="{R_ID_EMPTY_HEADER}"/><w:headerReference w:type="default" r:id="{R_ID_HEADER}"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/><w:pgNumType w:start="0"/><w:titlePg/></w:sectPr>"#
        )
    };

    if let Some(last_pos) = body_level_sect {
        let before = &xml[..last_pos];
        let after = &xml[body_pos..];
        format!("{before}{body_sect}{after}")
    } else {
        format!("{prefix}{body_sect}{}", &xml[body_pos..])
    }
}

fn center_paragraph(raw_p: &str) -> String {
    let need_spacing = raw_p.contains("<w:drawing>") && !raw_p.contains("<w:spacing");
    let spacing_xml = if need_spacing {
        r#"<w:spacing w:before="60" w:after="140"/>"#
    } else {
        ""
    };
    let tail_props = format!(r#"{spacing_xml}<w:ind w:firstLine="0" w:left="0"/><w:jc w:val="center"/>"#);

    if RE_PPR.is_match(raw_p) {
        RE_PPR
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                let pr = &caps[0];
                if pr.ends_with("/>") {
                    format!("<w:pPr>{tail_props}</w:pPr>")
                } else {
                    let stripped = RE_CLEAN_CENTER_PPR.replace_all(pr, "");
                    stripped.replacen("</w:pPr>", &format!("{tail_props}</w:pPr>"), 1)
                }
            })
            .into_owned()
    } else {
        RE_OPEN_P
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                format!("{}<w:pPr>{tail_props}</w:pPr>", &caps[0])
            })
            .into_owned()
    }
}

fn set_paragraph_props(raw_p: &str, inner_props: &str) -> String {
    if RE_PPR.is_match(raw_p) {
        RE_PPR
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                let existing = &caps[0];
                if existing.ends_with("/>") {
                    return format!("<w:pPr>{inner_props}</w:pPr>");
                }
                let stripped = RE_CLEAN_BODY_PPR.replace_all(existing, "");
                RE_OPEN_PPR
                    .replace(&stripped, |oc: &regex::Captures<'_>| {
                        format!("{}{inner_props}", &oc[0])
                    })
                    .into_owned()
            })
            .into_owned()
    } else {
        RE_OPEN_P
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                format!("{}<w:pPr>{inner_props}</w:pPr>", &caps[0])
            })
            .into_owned()
    }
}

fn set_paragraph_indent_zero(raw_p: &str) -> String {
    if RE_PPR.is_match(raw_p) {
        RE_PPR
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                let existing = &caps[0];
                if existing.ends_with("/>") {
                    return r#"<w:pPr><w:ind w:firstLine="0" w:left="0"/></w:pPr>"#.to_string();
                }
                let stripped = RE_IND_TAG.replace_all(existing, "");
                RE_OPEN_PPR
                    .replace(&stripped, |oc: &regex::Captures<'_>| {
                        format!(r#"{}<w:ind w:firstLine="0" w:left="0"/>"#, &oc[0])
                    })
                    .into_owned()
            })
            .into_owned()
    } else {
        RE_OPEN_P
            .replace(raw_p, |caps: &regex::Captures<'_>| {
                format!(r#"{}<w:pPr><w:ind w:firstLine="0" w:left="0"/></w:pPr>"#, &caps[0])
            })
            .into_owned()
    }
}

fn set_runs_font_size(raw_p: &str, sz_half_pts: &str, force_bold: bool) -> String {
    let bold_xml = if force_bold { "<w:b/><w:bCs/>" } else { "" };
    let rpr_insert = format!(
        r#"<w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/>{bold_xml}<w:sz w:val="{sz_half_pts}"/><w:szCs w:val="{sz_half_pts}"/>"#
    );

    RE_R_ELEMENT
        .replace_all(raw_p, |caps: &regex::Captures<'_>| {
            let run = &caps[0];
            if RE_RPR.is_match(run) {
                RE_RPR
                    .replace(run, |rcaps: &regex::Captures<'_>| {
                        let existing = &rcaps[0];
                        if existing.ends_with("/>") {
                            return format!("<w:rPr>{rpr_insert}</w:rPr>");
                        }
                        let cleaned = RE_CLEAN_RPR_SZ.replace_all(existing, "");
                        RE_OPEN_RPR
                            .replace(&cleaned, |oc: &regex::Captures<'_>| {
                                format!("{}{rpr_insert}", &oc[0])
                            })
                            .into_owned()
                    })
                    .into_owned()
            } else {
                RE_OPEN_R
                    .replace(run, |oc: &regex::Captures<'_>| {
                        format!("{}<w:rPr>{rpr_insert}</w:rPr>", &oc[0])
                    })
                    .into_owned()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_attributes_on_paragraphs_runs_rows_and_mixed_header_cells() {
        let doc = r#"<w:document><w:body><w:p w:rsidR="00A1"><w:r w:rsidRPr="00B2"><w:t>Nota. Fuente propia.</w:t></w:r></w:p><w:tbl><w:tblPr/><w:tr w:rsidTr="00C3"><w:tc><w:tcPr/><w:p w:rsidR="00D4"><w:r w:rsidR="00E5"><w:rPr/><w:t>Col 1</w:t></w:r></w:p></w:tc><w:tc w:id="2"><w:p w:rsidR="00F6"><w:r w:rsidR="00G7"><w:t>Col 2</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>"#;
        let out = patch_document_xml(doc, &[]).unwrap();
        assert!(out.contains(r#"<w:p w:rsidR="00A1"><w:pPr>"#));
        assert!(out.contains(r#"<w:r w:rsidRPr="00B2"><w:rPr>"#));
        assert!(out.contains(r#"<w:tr w:rsidTr="00C3"><w:trPr><w:cantSplit/></w:trPr>"#));
        assert_eq!(out.matches("<w:tcBorders>").count(), 2);
        assert!(out.contains(r#"w:sz w:val="20""#));
        assert!(out.contains(r#"w:sz w:val="18""#));
    }

    #[test]
    fn skips_redundant_pagebreak_after_section_break() {
        let doc = r#"<w:document><w:body><w:p><w:pPr><w:sectPr><w:type w:val="nextPage"/></w:sectPr></w:pPr></w:p><w:p><w:r><w:br w:type="page"/></w:r></w:p><w:p><w:r><w:t>Hola</w:t></w:r></w:p></w:body></w:document>"#;
        let out = patch_document_xml(doc, &[]).unwrap();
        assert!(!out.contains(r#"w:type="page""#));
        assert!(out.contains("Hola"));
    }

    #[test]
    fn centers_drawings_and_strip_center_sentinels() {
        let doc = r#"<w:document><w:body><!--__SIA_CENTER_BEGIN__--><w:p><w:pPr><w:pStyle w:val="BodyText" /></w:pPr><w:r><w:drawing><wp:inline/></w:drawing></w:r></w:p><!--__SIA_CENTER_END__--></w:body></w:document>"#;
        let out = patch_document_xml(doc, &[]).unwrap();
        assert!(!out.contains("__SIA_CENTER_"));
        assert!(out.contains(r#"<w:jc w:val="center"/>"#));
        assert!(out.contains(r#"<w:ind w:firstLine="0" w:left="0"/>"#));
    }

    #[test]
    fn header_cells_handle_self_closing_tcpr_without_duplicates() {
        let row = r#"<w:tr><w:tc><w:tcPr /><w:p><w:r><w:t>Col</w:t></w:r></w:p></w:tc></w:tr>"#;
        let patched = add_header_bottom_border_to_cells(row);
        assert_eq!(patched.matches("<w:tcPr").count(), 1);
        assert!(patched.contains(r#"<w:bottom w:val="single""#));
    }

    #[test]
    fn scales_table_grid_to_a4_and_sets_keepnext_on_captions() {
        let doc = r#"<w:document><w:body><w:p><w:pPr><w:pStyle w:val="BodyText" /></w:pPr><w:r><w:rPr><w:b /></w:rPr><w:t>Tabla 1</w:t></w:r><w:r><w:br /></w:r><w:r><w:t>Matriz</w:t></w:r></w:p><w:tbl><w:tblPr><w:tblW w:type="pct" w:w="5000"/></w:tblPr><w:tblGrid><w:gridCol w:w="1980"/><w:gridCol w:w="1980"/></w:tblGrid><w:tr><w:tc><w:tcPr /><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:tcPr /><w:p><w:r><w:t>B</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>"#;
        let out = patch_document_xml(doc, &[]).unwrap();
        assert!(out.contains("<w:keepNext/>"));
        assert!(out.contains(r#"<w:gridCol w:w="4513"/><w:gridCol w:w="4513"/>"#));
        assert!(out.contains("<w:cantSplit/>"));
        assert!(out.contains("<w:tblCellMar>"));
    }

    #[test]
    fn final_sectpr_respects_multisection_vs_single_section() {
        let multi = r#"<w:document><w:body><w:p><w:pPr><w:sectPr/></w:pPr></w:p><w:sectPr/></w:body></w:document>"#;
        let out_multi = patch_body_final_sectpr(multi);
        assert!(out_multi.contains(r#"w:start="1""#));
        assert!(!out_multi.contains("<w:titlePg/>"));

        let single = r#"<w:document><w:body><w:p><w:r><w:t>x</w:t></w:r></w:p><w:sectPr/></w:body></w:document>"#;
        let out_single = patch_body_final_sectpr(single);
        assert!(out_single.contains(r#"w:start="0""#));
        assert!(out_single.contains("<w:titlePg/>"));
    }
}
