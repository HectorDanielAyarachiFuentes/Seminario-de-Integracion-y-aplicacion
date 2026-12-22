# 🏛️ Seminario de Integración y Aplicación (SIA) — CURZAS (UNCo)
### Proyecto de Trabajo Final de Graduación (TFG) / Tesina

Repositorio académico e institucional para el desarrollo progresivo del **Trabajo Final de Graduación (TFG)** en el marco del **Seminario de Integración y Aplicación (SIA)** del **Complejo Universitario Regional Zona Atlántica y Sur (CURZAS)** — **Universidad Nacional del Comahue (UNCo)**.

---

## 👤 Información Académica del Proyecto

* **Institución:** Universidad Nacional del Comahue (UNCo) — CURZAS
* **Departamento:** Departamento de Administración Pública
* **Carreras:**
  * Ciclo Complementario de Licenciatura en Gestión de Recursos Humanos
  * Licenciatura en Administración Pública
* **Asignatura:** Seminario de Integración y Aplicación (SIA) — Ciclo Lectivo 2025 / 2026
* **Cátedra:**
  * **Profesora Responsable:** Dra. Deborah Noguera
  * **Ayudantes de Cátedra:** Esp. Federico Abeiro y Esp. María Cecilia Aguirre
* **Autor / Estudiante:** **Héctor Daniel Ayarachi Fuentes**
* **Línea de Investigación:** *Inteligencia Artificial y Gestión Humana en las Organizaciones*
* **Normativa Aplicable:** Resolución CD-CURZAS N° 266/23 (Estructura de Proyecto de TFG de hasta 25 páginas)
* **Estándar de Citación:** **Normas APA 7ma Edición** (American Psychological Association)
* **Metodología Técnica:** *Docs-as-Code* académico con motor único en Rust (`sia` + `sia.toml`) hacia **PDF (Typst)** y **Word (`.docx`)** en paralelo, y soporte **Quarto (`.qmd`)** para TPs históricos.

---

## 📂 Arquitectura General del Repositorio

El proyecto se encuentra modularizado en consonancia directa con las etapas pedagógicas de la cátedra:

```text
Seminario de Integración y Aplicación/
├── .agents/                                 # Reglas, filtros y skills del agente
│   └── rules/                               # AGENTS.md, AGENTS_MADRE.md, control_bibliografico.md, gitnexus.md, etc.
├── assets/                                  # Recursos gráficos e identidad visual
│   └── img/                                 # Logotipo oficial (curzas.png)
├── auditor/                                 # Suites de skills de investigación científica y revisión
├── bibliografia/                            # Repositorio documental y artículos base
├── entregas/                                # Entregables compilados (.pdf, .docx y fuentes)
│   ├── actividad_1/
│   ├── actividad_2/
│   ├── actividad_3/
│   ├── actividad_4/
│   ├── actividad_final/                     # Proyecto Integral TFG (`fuente/` en Markdown + `.bib` + `apa.csl`)
│   └── comentarios/                         # Devoluciones de cátedra y análisis
├── herramientas_quarto/                     # Utilidades auxiliares (NotebookLM MCP, etc.)
├── presentacion/                            # App web interactiva 3D offline (Three.js + SVGs + datos)
├── seminario_integracion/                   # Módulos académicos 1–4, exposición final y recursos oficiales
├── sia.toml                                 # Configuración única de targets, metadatos y rutas del motor `sia`
└── tools/sia/                               # CLI y filtro Pandoc escritos en Rust (`bin/sia.exe`, `src/`)
```

---

## 📋 Mapa de Trabajos Prácticos (SIA 2025/2026)

| Módulo / TP | Carpeta | Consigna Central | Salidas / Entregables |
| :--- | :--- | :--- | :--- |
| **TP N° 1** | `Seminario de Integración y Aplicación/1 - Introducción/Trabajo Práctico 1/` | Análisis crítico de dos (2) artículos científicos disciplinares y completado de matriz comparativa (Tipo de estudio, Problema, Objetivos, Metodología, Muestra, Resultados) con carátula oficial. | `tp1_analisis_articulos.typ` / `.qmd` |
| **TP N° 2** | `Seminario de Integración y Aplicación/2 - El problema/Trabajo Práctico n° 2/` | **Primera parte del TFG**: Carátula oficial, delimitación del Tema, formulación y justificación del Problema de investigación, y Objetivos (General y Específicos). Extensión: ~5 páginas. | `tp2_diseno_problema.typ` / `.qmd` |
| **TP N° 3** | `Seminario de Integración y Aplicación/3 - Estado de la cuestión y marco teórico/Trabajo Práctico n° 3/` | **Segunda parte acumulativa**: Integra TP N° 2 + Marco Teórico (posicionamiento y conceptos clave) + Antecedentes (Estado del arte). Extensión: hasta 15 páginas. | `tp3_marco_teorico_antecedentes.typ` / `.qmd` |
| **TP N° 4** | `Seminario de Integración y Aplicación/4 - Metodología/Trabajo Práctico n° 4/` | **Proyecto de TFG Integral (Res. 266/23)**: Proyecto completo de hasta 25 páginas incorporando Metodología, Cronograma, Viabilidad y Referencias APA 7. | `tp4_proyecto_tfg_integral.typ` / `.qmd` |

---

## 🚀 Flujo de Compilación y Auditoría con Rust (`sia`)

El proyecto utiliza **fuentes Markdown unificadas** en `entregas/actividad_final/fuente/` (target `final`, configurado en `sia.toml`) como fuente única de verdad, generando simultáneamente **PDF (Typst)** y **Word (`.docx` OpenXML APA 7)** sin depender de Python ni Quarto para el TFG final; los targets heredados (`tp1`–`tp4`) siguen soportados vía `sia build --target tpX`:

```powershell
# 1. Compilar el target por defecto (`final`) a PDF y Word (.docx) en paralelo
.\tools\sia\bin\sia.exe build

# 2. Compilar SOLO versión PDF o SOLO versión Word (.docx)
.\tools\sia\bin\sia.exe build --pdf
.\tools\sia\bin\sia.exe build --word

# 3. Auditar citas `.bib`, reglas APA 7, higiene y consistencia con presentación/diapositivas
.\tools\sia\bin\sia.exe audit

# 4. Modo Vigilante (recompila automáticamente al guardar)
.\tools\sia\bin\sia.exe watch

# 5. Servir presentación interactiva 3D offline en http://127.0.0.1:4173/
.\tools\sia\bin\sia.exe serve
```

### Compilación Manual de Diapositivas/Dossier con Quarto CLI:

```powershell
quarto render "seminario_integracion/exposicion_final/diapositivas_defensa_tfg.qmd" --to typst
quarto render "seminario_integracion/exposicion_final/dossier_defensa_oral_tfg.qmd" --to typst
```

---

## 🎓 Pautas de Estilo y Normas APA 7ma Edición

* **Márgenes:** 2,54 cm en todos los márgenes.
* **Carátula Institucional:** Respetando la estructura de `seminario_integracion/recursos_tfg/modelo_de_caratula_sia_2025.docx` con el logotipo oficial de CURZAS (`assets/img/curzas.png`).
* **Citas en el texto:**
  * Menos de 40 palabras: Entrecomillado dentro del flujo del texto.
  * Más de 40 palabras: Bloque sangrado independiente a 1,27 cm (0,5 pulg), sin comillas.
* **Bibliografía:** Con sangría francesa (*hanging indent*) de 1,27 cm, ordenada alfabéticamente y con enlaces directos a DOI/URL.
