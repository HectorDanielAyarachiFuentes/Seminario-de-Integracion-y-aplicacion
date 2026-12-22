# 🤖 Reglas de Comportamiento del Agente (Agent Rules)

Este archivo define la estructura, estándares y pautas operativas obligatorias para cualquier IA o asistente que trabaje en este repositorio de **Trabajo Final de Graduación (TFG) / Tesina**.

---

## 🏛️ 1. Contexto Académico e Institucional

* **Institución:** Universidad Nacional del Comahue (UNCo) — Centro Universitario Regional Zona Atlántica y Sur (CURZAS).
* **Departamento:** Departamento de Administración Pública.
* **Carreras:**
  * Ciclo Complementario de Licenciatura en Gestión de Recursos Humanos.
  * Licenciatura en Administración Pública.
* **Materia:** **Seminario de Integración y Aplicación (SIA)** (Año Académico 2025 / 2026).
* **Equipo Docente:**
  * **Profesora Responsable:** Dra. Deborah Noguera
  * **Ayudantes de Cátedra:** Esp. Federico Abeiro y Esp. María Cecilia Aguirre
* **Autor / Estudiante:** **Tec. Sup. Héctor Daniel Ayarachi Fuentes** (Legajo N° 8252 — DNI N° 35.492.138).
* **Línea de Investigación:** Inteligencia Artificial y Gestión Humana en las Organizaciones (*IA - Humano - TESINA*).
* **Marco Normativo:** Resolución CD-CURZAS N° 266/23 (Estructura formal del TFG) y Res. 26/23, 28/24.
* **Enfoque Técnico:** *Docs-as-Code* académico con motor único en Rust (`sia` + `sia.toml`) que compila Markdown unificado en `entregas/actividad_final/fuente/` hacia PDF (Typst) y Word (OpenXML) en paralelo, manteniendo soporte Quarto (`.qmd`) para TPs históricos.

---

## 📂 2. Arquitectura del Repositorio y Mapeo de Fases

```text
Seminario de Integración y Aplicación/
├── .agents/                                 # Reglas, filtros y skills del agente
│   └── rules/                               # AGENTS.md, AGENTS_MADRE.md, control_bibliografico.md, gitnexus.md, etc.
├── assets/img/curzas.png                    # Logotipo oficial CURZAS para carátulas
├── auditor/                                 # Suites de skills de revisión científica
├── bibliografia/                            # Repositorio documental y artículos base
├── entregas/                                # Entregables y fuentes por actividad
│   ├── actividad_1/
│   ├── actividad_2/
│   ├── actividad_3/
│   ├── actividad_4/
│   ├── actividad_final/                     # Proyecto Integral TFG (`fuente/` Markdown + `referencias.bib` + `apa.csl`)
│   └── comentarios/                         # Devoluciones de cátedra
├── herramientas_quarto/                     # Utilidades auxiliares (NotebookLM MCP)
├── presentacion/                            # App web interactiva 3D offline para defensa
├── seminario_integracion/                   # Módulos académicos 1–4, exposición final y recursos oficiales
│   ├── 1_introduccion/
│   ├── 2_el_problema/
│   ├── 3_estado_cuestion_marco_teorico/
│   ├── 4_metodologia/
│   ├── bases/
│   ├── exposicion_final/
│   ├── recursos_tfg/
│   └── redaccion_documento_final/
├── sia.toml                                 # Configuración única de targets y metadatos (`sia`)
└── tools/sia/                               # CLI, filtro Pandoc y postprocesador OpenXML en Rust
```

---

## 📋 3. Estructura Progresiva de los Trabajos Prácticos (TPs)

| Actividad | Ubicación de Trabajo | Contenido Requerido | Extensión |
| :--- | :--- | :--- | :--- |
| **TP N° 1** | `seminario_integracion/1_introduccion/` | Análisis crítico de 2 artículos científicos disciplinares. Cuadro comparativo con 11 variables metodológicas y carátula institucional. | 4 a 6 págs. |
| **TP N° 2** | `seminario_integracion/2_el_problema/` | **Parte 1 del TFG:** Carátula oficial, delimitación del tema (área, contexto, período, personas/organización), objeto problema, justificación y objetivos (general y específicos). | ~5 págs. |
| **TP N° 3** | `seminario_integracion/3_estado_cuestion_marco_teorico/` | **Parte 2 acumulativa:** Integra TP2 + Marco Teórico (posicionamiento teórico y conceptos centrales) + Antecedentes (estado del arte). | Hasta 15 págs. |
| **TP N° 4** | `seminario_integracion/4_metodologia/` | **Proyecto Integral (Res. 266/23):** Integra Partes 1 y 2 + Estrategia Metodológica + Cronograma + Viabilidad + Bibliografía completa APA 7. | ~25 págs. |

---

## 🛠️ 4. Ecosistema Tecnológico: Motor Rust `sia` y Pipeline de Compilación

El proyecto utiliza fuentes **Markdown unificadas** en `entregas/actividad_final/fuente/` (configuradas en `sia.toml`) como fuente única de verdad, y mantiene soporte heredado Quarto (`.qmd`) para `tp1`–`tp4`. Desde un único comando, `.\tools\sia\bin\sia.exe` genera en paralelo ambas salidas:
1. **Versión PDF (`.pdf` vía Pandoc + Typst):** Para presentación formal e impresión institucional APA 7.
2. **Versión Word (`.docx` vía Pandoc + post-procesador OpenXML en Rust):** Para revisiones de cátedra, sugerencias y control de cambios.

### Comandos Principales (`sia`):
* **Compilar entrega activa (`final`) a Word y PDF:** `.\tools\sia\bin\sia.exe build`
* **Compilar únicamente PDF:** `.\tools\sia\bin\sia.exe build --pdf`
* **Compilar únicamente Word:** `.\tools\sia\bin\sia.exe build --word`
* **Compilar un target específico (`tp1`–`tp4`) o todos:** `.\tools\sia\bin\sia.exe build --target tp4` / `--all`
* **Modo Vigilante (compilación en vivo al guardar):** `.\tools\sia\bin\sia.exe watch`
* **Auditoría APA 7, citas `.bib` y consistencia cruzada:** `.\tools\sia\bin\sia.exe audit`
* **Servir presentación 3D offline:** `.\tools\sia\bin\sia.exe serve`

---

## 📐 5. Estándar de Formato, Carátula y Normas APA 7ma Edición

Todos los documentos deben cumplir estrictamente el estándar (ampliado en [.agents/rules/supreme_guidelines.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/supreme_guidelines.md)):

1. **Márgenes y Tipografía:** 2,54 cm (1 pulgada) en los 4 bordes. Fuente: *Segoe UI*, *Times New Roman* o *Arial* (10-11 pt), interlineado 1.5 a 2.0. Sangría de primera línea: 1,27 cm.
2. **Tablas APA 7:** Sin líneas verticales ni cuadrícula enrejada. Solo 3 líneas horizontales: borde superior (1pt), divisor de encabezado (0.5-0.75pt) y borde inferior (1pt).
3. **Referencias Bibliográficas:** Orden alfabético, sangría francesa (*hanging indent*) de 1,27 cm y enlaces DOI/URL activos.
4. **Reglas de Oro de Portada y Paginación:**
   * La carátula ocupa **exactamente 1 página** con el logotipo de CURZAS (`assets/img/curzas.png`) centrado (sin rótulo de figura).
   * **La portada jamás muestra número de página visible.**
   * **El cuerpo del trabajo (página siguiente) inicia visiblemente en el número 1.**
   * El Índice de Contenidos se ubica en su propia hoja tras la portada y antes de la introducción.
   * No anteponer números manuales a encabezados (usar `# Título` en vez de `# 1. Título`) para evitar duplicación con `number-sections: true`.

---

## 🧠 6. Lecciones Técnicas Aprendidas (Memoria Operativa)

1. **Logo Centrado en Quarto:** Usar bloque limpio `::: {align="center"}` con `![](assets/img/curzas.png){width=135px}` para evitar rótulos de figura automáticos de Pandoc.
2. **Paginación Word vs PDF:** En Word, `tools/sia/src/docx.rs` configura `w:titlePg` junto con `word/header1.xml` (arriba a la derecha) y `word/header2.xml` (vacío en carátula/índice) y `w:pgNumType w:start="1"` en el cuerpo. En PDF, Typst oculta el encabezado en carátula/índice y arranca en `1` desde `.tfg-inicio-cuerpo`.
3. **Tablas OpenXML en Word:** `tools/sia/src/docx.rs` aplica automáticamente la triple línea horizontal APA 7 (`w:top`, divisor de cabecera y `w:bottom`) eliminando bordes verticales e internos.
4. **Desacoplamiento Estricto (Contenido vs. Motor):** El contenido y la configuración institucional se editan en los capítulos Markdown, `sia.toml`, `referencias.bib` o `.qmd`/`estilos.typ`; no modificar la lógica de compilación de `tools/sia/src/` para resolver redacción o estilo local de un documento sin análisis previo.
5. **Silabación APA 7 (Sin guiones al final de línea):** En Typst, se desactiva explícitamente con `#set text(hyphenate: false)` en `estilos.typ` para cumplir con la prohibición de división silábica de APA 7.
6. **Paginación APA 7 (Superior Derecha):** El número de página debe posicionarse en la esquina superior derecha (`number-align: top + right`), sin número en carátula ni índice, arrancando visiblemente en 1 desde la primera página del cuerpo.
7. **Formato Metodológico de Anexos (Sin puntos ASCII):** En instrumentos de recolección de datos y cuestionarios, jamás usar líneas de puntos artesanales (`....`). Utilizar etiquetas metodológicas formales: `[Espacio para respuesta abierta]`.
8. **Citas de Normativa en BibTeX (APA 7):** Para que las leyes y decretos se rendericen en cursiva según el CSL de APA 7, deben tiparse como `@misc` con `author = {{Organismo}}` y `title = {Ley N° ...}`.

---

## 🧭 7. Ecosistema de Inteligencia Dual: GitNexus + NotebookLM

El proyecto opera bajo un modelo de colaboración simbiótica:

```text
┌───────────────────────────────────────┬─────────────────────────────────────────┐
│    🧠 NOTEBOOKLM (Cerebro Académico)  │     🕸️ GITNEXUS (Cerebro Técnico)       │
├───────────────────────────────────────┼─────────────────────────────────────────┤
│ • Rigor conceptual y epistemológico   │ • Integridad de código y arquitectura   │
│ • Bibliografía de cátedra (SIA 1-4)   │ • Motor Docs-as-Code en Rust (`sia`)   │
│ • Resoluciones UNCo (Res. 266/23)     │ • Grafo de dependencias y llamadas      │
│ • Consignas de TPs y devoluciones     │ • Análisis de impacto (blast radius)    │
│ ➔ GOBIERNA EL CONTENIDO Y EL FONDO    │ ➔ GOBIERNA LA FORMA Y LA INFRAESTRUCTURA│
└───────────────────────────────────────┴─────────────────────────────────────────┘
```

### Protocolo Operativo y Guardarraíles:
* **Antes de editar código (`tools/sia/src/`, JS o scripts):** Ejecutar análisis de impacto con `node .gitnexus/run.cjs impact "<simbolo>" --direction upstream --repo .`. Nunca editar a ciegas ni omitir riesgos HIGH/CRITICAL.
* **Antes de hacer commit:** Validar con `node .gitnexus/run.cjs detect-changes --scope all --repo .`.
* **Consultas Académicas y Control Bibliográfico:** Validar siempre marcos conceptuales y citas con fuentes reales. **ESTRICTAMENTE PROHIBIDO inventar autores, títulos, metodologías o fuentes.** Antes de incorporar cualquier autor, verificar en `bibliografia/` y `seminario_integracion/` o preguntar primero al usuario. Ver [.agents/rules/control_bibliografico.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/control_bibliografico.md).

---

## 🧹 8. Higiene del Repositorio y Commits

1. **Higiene de Raíz:** No dejar borradores en la raíz. Toda prueba va en `pruebas/`.
2. **Entregables:** Cada actividad debe compilarse en `entregas/actividad_X/` con sus 3 archivos (`.qmd`, `.docx`, `.pdf`).
3. **Commits en Español:** Seguir *Conventional Commits* en español (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`). Ver [.agents/rules/git_commits.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/git_commits.md).

---

## 📚 9. Mapeo de Reglas Específicas del Proyecto

Para consultar las reglas especializadas cargadas en el entorno:
* **Prompt Madre y Sistema Rector Integral (SIA):** [.agents/rules/AGENTS_MADRE.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/AGENTS_MADRE.md)
* **Control Bibliográfico y Antialucinación:** [.agents/rules/control_bibliografico.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/control_bibliografico.md)
* **Código y Arquitectura:** [.agents/rules/gitnexus.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/gitnexus.md)
* **Investigación y MCP:** [.agents/rules/notebooklm.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/notebooklm.md)
* **Estilo Visual y APA 7:** [.agents/rules/supreme_guidelines.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/supreme_guidelines.md)
* **Convención de Commits:** [.agents/rules/git_commits.md](file:///c:/Users/Ramoncito/.antigravity-ide/Seminario%20de%20Integraci%C3%B3n%20y%20Aplicaci%C3%B3n/.agents/rules/git_commits.md)
