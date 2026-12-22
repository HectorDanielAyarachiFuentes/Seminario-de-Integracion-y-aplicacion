# 🏛️ Directrices Supremas de Estilo y Composición Académica (SIA - APA 7)

Todos los agentes y procesos que generen documentos, plantillas o código en este repositorio deben acatar estas pautas como la **norma rectora** de diseño, estética y rigor académico.

---

## 📐 1. Rigor Académico y Normas APA 7ma Edición
* **Márgenes Uniformes:** 2,54 cm (1 pulgada) en los cuatro bordes para todas las páginas de contenido.
* **Tipografía Académica:**
  * Para documentos formales: *Segoe UI*, *Times New Roman* o *Arial* (cuerpo 10pt a 11pt).
  * Interlineado: 1.5 a doble espacio, con espaciado entre párrafos limpio.
  * **Sin división silábica (Hyphenation):** APA 7 prohíbe cortar palabras con guiones al final de línea (`#set text(hyphenate: false)` en Typst).
* **Paginación APA 7:**
  * Número de página ubicado en la **esquina superior derecha** (*top-right*).
  * La portada y el índice no muestran número visible. El cuerpo arranca visiblemente numerado con el **1**.
* **Jerarquía Visual de Títulos (APA 7):**
  * **Nivel 1:** Encabezado centrado, en negrita (sin punto final).
  * **Nivel 2:** Alineado a la izquierda, en negrita (sin punto final).
  * **Nivel 3:** Alineado a la izquierda, en negrita y cursiva (sin punto final).
* **Citación y Citas Textuales:**
  * Citas de <40 palabras: Entre comillas, integradas en el texto.
  * Citas de >40 palabras: Bloque independiente con sangría de 1,27 cm (0,5 pulg), sin comillas.
  * Referencias finales con sangría francesa (*hanging indent*) y orden alfabético estricto.
  * Normativa legal (leyes y decretos): En `.bib` usar `@misc` para que el título se renderice en cursiva según APA 7.
* **Instrumentos de Recolección y Anexos:**
  * Prohibido usar líneas de puntos ASCII artesanales (`....`). Emplear etiquetas metodológicas formales: `[Espacio para respuesta abierta]`.

---

## 🎨 2. Identidad Visual Institucional CURZAS — UNCo
* **Paleta de Colores Institucionales:**
  * **Azul Institucional UNCo/CURZAS:** `#0f2d59` / `#0b3b60`
  * **Dorado / Acento Académico:** `#c89632` / `#b38226`
  * **Gris Texto Principal:** `#1f2937`
  * **Gris Neutro / Fondos de Cajas:** `#f8fafc`
  * **Bordes y Separadores:** `#e2e8f0`
* **Carátula Oficial y Portada APA 7:**
  * Logotipo oficial de CURZAS (`assets/img/curzas.png`) centrado en portada (sin leyendas de figura).
  * Sin encabezados ni numeración visible en la carátula.
  * El cuerpo del documento (página siguiente) comienza a numerarse visiblemente desde el número **1**.

---

## ⚙️ 3. Ecosistema Tecnológico Unificado: Motor Rust `sia` y Desacoplamiento
* Se utilizan fuentes **Markdown unificadas** en `entregas/actividad_final/fuente/` (`sia.toml`) para el TFG final y **Quarto (`.qmd`)** para los TPs heredados y el kit de exposición.
* Desde una única fuente se generan automáticamente en paralelo las versiones de entrega en `entregas/` (PDF institucional `.pdf` vía Typst y Word editable `.docx` OpenXML).
* **Regla de Desacoplamiento Estricto:** Los estilos, tipografías, encabezados, paginación y diseño visual se gobiernan desde la configuración institucional (`sia.toml`, `referencias.bib`, `estilos.typ` y módulos de estilo de `tools/sia/src/`), manteniendo separado el contenido académico de los capítulos fuente.
