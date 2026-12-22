# 🧠 Memoria Técnica y Soluciones Docs-as-Code (SIA — CURZAS)

Este documento reúne las soluciones de ingeniería de documentos, trucos de maquetación y configuraciones de bajo nivel implementadas en el motor dual en Rust (`tools/sia/src/`, tras la migración desde `compilar_todos.py`), asegurando que todos los Trabajos Prácticos y el TFG cumplan con el estándar institucional y APA 7ma Edición.

---

## 1. Centrado del Logotipo Institucional en Quarto

* **Sintaxis limpia en Quarto puro:**
  Para evitar que Pandoc interprete la imagen como figura y le inserte automáticamente leyendas no deseadas (como *"Figura 1"*), se emplea un bloque de alineación limpio:
  ```markdown
  ::: {align="center"}
  ![](../../assets/img/curzas.png){width=135px}
  :::
  ```
* **Post-procesamiento en Word (`.docx`):**
  Pandoc no centra por defecto los objetos de dibujo (`w:drawing`). El módulo `tools/sia/src/docx.rs` centra automáticamente el bloque de logotipo de carátula y `tools/sia/src/filter.rs` sustituye los `.svg` por PNG pre-rasterizados con `typst` vía `SIA_SVG_MAP`.
* **Renderizado en PDF (`.pdf`):**
  `tools/sia/src/filter.rs` traduce `Div[align="center"]` y `.tfg-caratula` a bloques Typst centrados nativos (`#align(center)[...]`), sin necesitar retoques posteriores sobre el PDF.

---

## 2. Paginación Normativa APA 7 (Carátula limpia, inicio en 1)

* **Regla Académica:**
  1. La carátula (página de título) jamás debe mostrar número de página visible.
  2. La página de desarrollo del trabajo (a partir de la Introducción) debe comenzar su numeración visible desde el número **1**.
* **Implementación en Word (`.docx`):**
  `tools/sia/src/docx.rs` genera `word/header1.xml` (número de página alineado arriba a la derecha) y `word/header2.xml` (vacío para portada e índice), configura secciones con `<w:titlePg/>` y establece `<w:pgNumType w:start="1"/>` al iniciar el cuerpo en `.tfg-inicio-cuerpo`.
* **Implementación en PDF (`.pdf`):**
  `tools/sia/src/filter.rs` oculta el encabezado en carátula e índice y reinicia el contador visible en `1` al detectar `.tfg-inicio-cuerpo` (`number-align: top + right`).

---

## 3. Tablas Estilo APA 7ma Edición

* **Regla Normativa:** Prohibición estricta de líneas verticales y cuadrículas enrejadas. Únicamente 3 líneas horizontales principales:
  * Borde superior de la tabla: 1 pt.
  * Borde divisor del encabezado (fila 0): 0.5 pt a 0.75 pt.
  * Borde inferior de la tabla: 1 pt.
* **Implementación en Word (`.docx`):**
  `tools/sia/src/docx.rs` parchea directamente `word/document.xml` inyectando bordes APA 7 (`w:insideH="none"`, `w:insideV="none"`, `w:top`, `w:bottom` y borde inferior en la fila de cabecera).
* **Implementación en Typst (`.typ`):**
  `tools/sia/src/build.rs` (`DEFAULT_APA7_TYPST`) y `estilos.typ` definen `#show table` con `stroke: none` y líneas horizontales selectivas.

---

## 4. Referencias Bibliográficas con Sangría Francesa (*Hanging Indent*)

* **Regla Normativa:** Sangría francesa obligatoria de 1,27 cm (0,5 pulg / 36 pt) en todas las líneas siguientes a la primera en cada entrada bibliográfica.
* **Implementación en Word (`.docx`):**
  `tools/sia/src/docx.rs` configura en `word/styles.xml` y párrafos de bibliografía la sangría izquierda `0.5 in` (`720` twips) y primera línea `-0.5 in` (`hanging="720"`).
* **Implementación en Typst (`.typ`):**
  `tools/sia/src/filter.rs` envuelve automáticamente `#refs` en un bloque con `#set par(hanging-indent: 1.27cm, justify: false)`.

---

## 5. Índice de Contenidos Dinámico y Sin Duplicaciones

* **Regla de Redacción:** En el archivo `.qmd` no se deben anteponer números manuales a los encabezados (escribir `# Introducción` en lugar de `# 1. Introducción`) para evitar que `number-sections: true` duplique la numeración en Word o PDF (ej. *"1. 1. Introducción"*).
* **OpenXML Nativo:** `tools/sia/src/build.rs` extrae títulos y páginas lógicas exactas vía `typst eval` (`query_typst_toc`), y `tools/sia/src/docx.rs` genera el TOC con tabulación dot leader y activa `<w:updateFields w:val="true"/>` en `word/settings.xml`.
