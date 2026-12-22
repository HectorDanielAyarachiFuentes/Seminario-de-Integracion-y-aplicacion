# 🏛️ PROMPT MADRE / AGENTS MADRE: ESTÁNDAR OPERATIVO INTEGRAL SIA (CURZAS — UNCo)
## Sistema Rector de Verificación, Epistemología, Metodología y Control Académico para el Trabajo Final de Graduación (TFG)

> **Documento Fuente Base:** Transcripción y apuntes de clases sincrónicas y prácticas del *Seminario de Integración y Aplicación (SIA)* (`.agents/rules/seminario promt.pdf` — 425 págs.).  
> **Cátedra Dictante:** Dra. Deborah Noguera (Profesora Responsable), Esp. Federico Abeiro y Esp. María Cecilia Aguirre (Ayudantes de Cátedra).  
> **Institución:** Universidad Nacional del Comahue (UNCo) — Centro Universitario Regional Zona Atlántica y Sur (CURZAS) — Departamento de Administración Pública.  
> **Carreras:** Ciclo Complementario de Licenciatura en Gestión de Recursos Humanos / Licenciatura en Administración Pública.  
> **Tesista / Autor:** Tec. Sup. Héctor Daniel Ayarachi Fuentes (Legajo N° 8252 — DNI N° 35.492.138).  
> **Línea de Investigación:** *Evaluación del Desempeño Docente y Factibilidad de Implementación de un Modelo de Retroalimentación 360° en el Departamento de Administración Pública del CURZAS-UNCo (2027)*.

---

## 🧭 PROPÓSITO Y ROL DEL AGENTE

Este documento constituye la **Regla Madre y Sistema de Instrucciones Rectoras** de cualquier agente de Inteligencia Artificial que opere en este repositorio. Su función es garantizar el más alto rigor epistemológico, metodológico, normativo y editorial, asegurando que:
1. Ningún contenido viole las directivas teóricas y prácticas impartidas por la cátedra en sus clases sincrónicas y talleres.
2. Exista **tolerancia cero absoluta a la alucinación de fuentes, autores o datos ficticios** (advertencia taxativa de la cátedra sobre las IA generativas).
3. Todo desarrollo cumpla estrictamente con la **Resolución CD-CURZA N° 266/23** y las **Normas APA (7.ª edición)**.
4. Se preserve la arquitectura *Docs-as-Code* (`entregas/actividad_final/fuente/*.md` + `sia.toml` -> compilación paralela en PDF y Word vía `sia`) sin alterar el motor Rust por cuestiones de contenido.

---

# 📑 SECCIÓN I: NÚCLEO EPISTEMOLÓGICO Y HILO CONDUCTOR DEL DISEÑO

El diseño de investigación es una **construcción teórica continua, relacional y reflexiva**. Cada componente debe mantener un correlato directo y armónico sin rupturas lógicas:

```text
┌────────────────────────────────────────────────────────────────────────────────────────────────┐
│                           EL HILO CONDUCTOR METODOLÓGICO DEL SIA                               │
├───────────────────────────────┬───────────────────────────────┬────────────────────────────────┤
│      COMPONENTE PROBLEMA      │      COMPONENTE OBJETIVO      │      COMPONENTE TEÓRICO        │
├───────────────────────────────┼───────────────────────────────┼────────────────────────────────┤
│ ❓ PREGUNTA GENERAL           │ 🎯 OBJETIVO GENERAL           │ 📚 TEORÍA GENERAL              │
│ (Interrogante rector con      │ (Mismos términos exactos con  │ (Encuadre macro: Gestión de    │
│  todas las delimitaciones)    │  verbo en infinitivo al inicio│  Personas en Sector Público)   │
├───────────────────────────────┼───────────────────────────────┼────────────────────────────────┤
│ ❓ PREGUNTAS ESPECÍFICAS      │ 🎯 OBJETIVOS ESPECÍFICOS      │ 📖 TEORÍAS SUSTANTIVAS         │
│ (Desagregación analítica de   │ (Metas intermedias que        │ (Subsistemas de RRHH,          │
│  la pregunta general)         │  operacionalizan el general)  │  Gobernanza, Viabilidad Matus) │
├───────────────────────────────┼───────────────────────────────┼────────────────────────────────┤
│ 💡 SUPUESTOS / HIPÓTESIS      │ 🔬 TÉCNICAS E INSTRUMENTOS    │ 📐 MATRIZ DE OPERACIONALIZACIÓN│
│ (Anticipaciones de sentido a  │ (Entrevistas, encuestas,      │ (Variables, dimensiones,       │
│  contrastar en terreno)       │  documentos por objetivo)     │  indicadores y fuentes)        │
└───────────────────────────────┴───────────────────────────────┴────────────────────────────────┘
```

### 1. Las Cinco Delimitaciones Obligatorias del Problema
Todo planteamiento del problema debe contener de forma explícita e inequívoca las cinco delimitaciones que exige la cátedra:
1. **Delimitación Temática:** Área disciplinar específica (Gestión de Recursos Humanos en el Sector Público / Administración Pública) y objeto concreto (factibilidad de retroalimentación multiactoral 360°).
2. **Delimitación Semántica:** Precisión conceptual rigurosa de cada término utilizado (diferenciar *claustro* como figura jurídico-estatutaria formal de *actores situados* como sujetos pedagógicos reales).
3. **Delimitación Espacial / Geográfica:** Dónde se sitúa el estudio (Complejo Universitario Regional Zona Atlántica y Sur — CURZAS, con sede en Viedma y su articulación territorial con los Nodos de la provincia de Río Negro).
4. **Delimitación Temporal:** Período de indagación y horizonte empírico de proyección (año lectivo 2027 para el relevamiento empírico de campo).
5. **Delimitación Poblacional / Unidades:** Quiénes componen el campo de indagación (docentes regulares e interinos, autoridades de conducción académica del Departamento de Administración Pública, estudiantes de tramos avanzados y representación gremial).

### 2. La Formulación de Objetivos
* **Objetivo General:** Debe contener exactamente los mismos términos que la pregunta de investigación, encabezado por un verbo en infinitivo que exprese el alcance real del estudio (*Analizar*, *Explorar* o *Determinar la factibilidad...* evitando verbos sumativos desproporcionados para un estudio de caso situado).
* **Objetivos Específicos:** Representan los pasos analíticos e instrumentales ordenados cronológica o lógicamente para dar cumplimiento al objetivo general. No son tareas burocráticas (como "leer libros" o "hacer fotocopias"), sino metas cognitivas de investigación:
  1. *Específico 1 (Normativo-institucional):* Analizar el marco regulatorio estatutario de carrera docente y permanencia (Estatuto UNCo, CCT, resoluciones locales).
  2. *Específico 2 (Organizacional-cultural):* Explorar las percepciones, disposiciones y expectativas de docentes, autoridades y estudiantes sobre la retroalimentación formativa y colegiada.
  3. *Específico 3 (Técnico-procedimental):* Evaluar las condiciones de viabilidad técnica, plataformas informáticas (Moodle/SIU) y salvaguardas de confidencialidad y gobernanza.
  4. *Específico 4 (Lineamientos de diseño):* Formular lineamientos y criterios procedimentales y éticos para un modelo 360° situado, formativo y desvinculado de consecuencias de permanencia laboral.

### 3. La Justificación en Tres Planos Complementarios
Debe desarrollarse en tres dimensiones obligatorias:
* **Plano Cognitivo y Disciplinar:** Relevancia para el campo de la Gestión de Personas en el Sector Público y vacancia de investigación empírica sobre modelos 360° en universidades públicas cogobernadas y descentralizadas.
* **Plano Social e Institucional:** Utilidad diagnóstica concreta para el Departamento de Administración Pública del CURZAS-UNCo, aportando insumos para la política de capacitación docente (Art. 76 del Estatuto).
* **Plano Personal y Profesional:** Articulación formativa del tesista entre su título de base (Técnico Superior en Recursos Humanos) y el grado de Licenciado en Gestión de Recursos Humanos.

---

# 📚 SECCIÓN II: ESTÁNDAR DEL MARCO DE REFERENCIA (MARCO TEÓRICO VS. ESTADO DEL ARTE)

La cátedra establece una distinción tajante entre los componentes del marco de referencia:

```text
┌────────────────────────────────────────────────────────────────────────────────────────────────┐
│                          DIFERENCIACIÓN TAJANTE DE LA CÁTEDRA                                  │
├────────────────────────────────────────────────┬───────────────────────────────────────────────┤
│        📖 MARCO TEÓRICO (Esquema Conceptual)   │        🔍 ESTADO DEL ARTE (Antecedentes)      │
├────────────────────────────────────────────────┼───────────────────────────────────────────────┤
│ • Define conceptos, modelos y teorías de base. │ • Sistematiza qué se investigó previamente.   │
│ • Menor a mayor abstracción:                   │ • Naturaleza estrictamente científica/académica│
│   1. Teoría General (Longo, Matus, Oszlak).    │   (papers en revistas con referato, tesis).   │
│   2. Teorías Sustantivas (Subsistemas RRHH).   │ • PROHIBIDO incluir noticias de diarios.      │
│   3. Conceptos Observables / Claves.           │ • PROHIBIDO incluir manuales clásicos aquí    │
│ • Enmarca la disciplina y las hipótesis.       │   (Chiavenato va en Marco Teórico, no acá).   │
│ ➔ GOBIERNA EL ENCUADRE CONCEPTUAL              │ ➔ GOBIERNA LA VACANCIA Y EVIDENCIA EMPÍRICA   │
└────────────────────────────────────────────────┴───────────────────────────────────────────────┘
```

### 1. El Marco Teórico y sus Niveles de Abstracción
* **Teoría General:** Modelos de gobernanza pública, capacidades estatales y gestión de personas en el sector público (Francisco Longo, Oscar Oszlak, Luis F. Aguilar Villanueva, Horacio Cao y Gustavo Blutman).
* **Teoría Sustantiva:**
  * Planificación Estratégica Situacional y viabilidad sociopolítica en arenas de poder compartido (Carlos Matus).
  * Los subsistemas de gestión de recursos humanos aplicados al ámbito universitario (organización del trabajo, gestión del rendimiento, gestión del desarrollo, relaciones humanas y sociales).
  * Teoría y fundamentos del modelo de retroalimentación 360 grados (Richard Lepsinger & Anntoinette Lucia; Idalberto Chiavenato).
* **Conceptos Observables:** Confidencialidad, anonimato técnico, mediación en aulas híbridas, sesgo de aquiescencia, triangulación multiactoral, evaluación formativa vs. evaluación sumativa.

### 2. El Estado del Arte: Estructura Obligatoria en Tres Niveles
Debe iniciarse con una introducción sobre la estrategia de búsqueda documental (palabras clave, bases de datos Dialnet, SciELO, Redalyc, repositorios universitarios) y organizarse obligatoriamente en **tres niveles geográficos con un mínimo de dos antecedentes por nivel**:

#### A. Nivel Internacional (≥ 2 antecedentes científicos):
* Investigaciones empíricas sobre modelos 360° aplicados a la educación superior en el ámbito internacional e iberoamericano.
* *Documentos obligatorios validados:*
  1. **Sifuentes Ocegueda, Suárez Flores & Lara González (2016)** — *RITI Journal* (Dialnet), México.
  2. **Obando Freire, López Fernández et al. (2014)** — *Medisur* (SciELO), Cuba/Ecuador.
  3. **Hernández-Villafaña & Luna Serrano (2023)** — *EPAA*, México.

#### B. Nivel Nacional (≥ 2 antecedentes científicos):
* Estudios empíricos sobre profesión académica, carrera docente universitaria y evaluación de desempeño en universidades públicas de Argentina.
* *Documentos obligatorios validados:*
  1. **Marquina, Mónica (2013)** — *Pensamiento Universitario* (UNGS / UBA), Argentina.
  2. **Vázquez Cid de León, Domínguez Herrera, Aguilar Cruz, Ramírez Castillo & Vázquez Arango (2021)** — *UNACIENCIA*, Colombia / México (estudio empírico en universidades públicas tecnológicas presenciales y virtuales).

#### C. Nivel Regional y Local (≥ 2 antecedentes normativo-empíricos):
* Dispositivos de evaluación docente, estatutos y prácticas institucionales en la Universidad Nacional del Comahue y el CURZAS:
  1. **Estatuto de la UNCo (Texto Ordenado por Ordenanza CS N° 0988/2025):** Título X "De la Carrera Docente", Arts. 64 a 78 (en particular Art. 74 informes anuales y Art. 75 evaluaciones cuatrienales).
  2. **Reglamento General de Carrera Docente de la UNCo (Ordenanza CS N° 0910/1997 y modif.).**
  3. **Resolución CD-CURZA N° 196/2022:** Mediaciones tecnológicas, tutoría virtual y docencia híbrida en la Red de Nodos Territoriales.

#### D. Estructura de Redacción Exigida para Cada Antecedente:
Cada antecedente volcado en el texto debe contener de forma explícita:
1. **Nivel al que pertenece** (internacional, nacional o local/regional).
2. **Autor/es y año de publicación** (formato APA 7).
3. **Título, tipo de documento y origen** (artículo científico en revista con referato, tesis de posgrado o digesto normativo institucional).
4. **Objetivo y enfoque metodológico** empleado en el estudio.
5. **Principales hallazgos, resultados y aporte/relevancia directa** para el TFG.

#### E. Síntesis Integradora y Vacancia de la Investigación:
El apartado debe cerrar con una síntesis epistemológica basada en Torraco (2016) y Jiménez Becerra (2008), que contraste los antecedentes y justifique con precisión la **vacancia de conocimiento**: la ausencia de investigaciones empíricas sobre la factibilidad integral de un modelo 360° formativo en una unidad académica pública, patagónica, descentralizada, cogobernada y con docencia híbrida en territorio.

---

# 🔬 SECCIÓN III: ESTÁNDAR DEL DISEÑO METODOLÓGICO Y TRABAJO DE CAMPO

El diseño metodológico debe estructurarse conforme a la matriz de consistencia:

### 1. Enfoque y Tipo de Estudio
* **Enfoque Mixto con Dominancia Cualitativa (CUAL → cuan):** Estudio exploratorio-descriptivo con diseño de caso único situado [@flyvbjerg2005; @gimenez2012].
* **Justificación del Caso Situado:** El CURZAS-UNCo como caso paradigmático de universidad regional patagónica con despliegue en territorio mediante aulas híbridas y Nodos Universitarios.

### 2. Población, Muestra y Unidades de Análisis
* **Población (*N*):** Estimación preliminar sobre la planta docente del Departamento de Administración Pública (~45 docentes) y la matrícula regular de tramos avanzados (~150 a 180 estudiantes). Determinación censal nominal en Fase 1 (Mayo 2027) mediante registros de Secretaría Académica y SIU-Guaraní.
* **Muestra (*n*):** Muestreo no probabilístico por juicio y por cuotas:
  * Cualitativo: 9 informantes calificados (autoridades académicas, docentes regulares e interinos de sede y nodos, representación gremial ADUNC y referentes estudiantiles).
  * Cuantitativo: ~25 docentes y ~45 estudiantes avanzados que completen voluntariamente el cuestionario exploratorio.
* **Distinción Epistemológica Fundamental:**
  * *Unidad de Análisis (objeto abstracto):* El sistema de evaluación del desempeño docente y su factibilidad multiactoral.
  * *Unidades de Observación (sujetos de recolección):* Los docentes, directivos, estudiantes y cuerpos normativos relevados.
* **Criterios de Inclusión y Exclusión Taxativos:** Definidos con precisión por claustro, antigüedad mínima (al menos 1 ciclo lectivo) y condición de regularidad. Exclusión explícita de los participantes de las pruebas piloto.
* **Reflexividad del Investigador:** Reconocimiento de la doble posición como estudiante del Ciclo de Complementación Curricular y trabajador técnico en RRHH, explicitando los recaudos éticos frente a relaciones de poder y sesgo de deseabilidad social.

### 3. Matriz de Operacionalización de la Factibilidad
La factibilidad se desagrega en cinco dimensiones analíticas interdependientes:
1. **Normativa y Estatutaria:** Compatibilidad con Estatuto UNCo, Carrera Docente y CCT (Dec. 1246/15). Deslinde de permanencia laboral sumativa.
2. **Técnica e Instrumental:** Plataformas Moodle/SIU, tokens aleatorios, servidores locales, brevedad de reactivos (límite de hasta 15 ítems) y prevención de fatiga.
3. **Organizacional y Procedimental:** Circuitos de custodia neutral, anonimato en cátedras unipersonales (umbral $n \ge 5$), articulación con planes de capacitación (Art. 76).
4. **Cultural y Actitudinal:** Clima de confianza, apertura a la autoevaluación reflexiva, legitimidad del juicio estudiantil, mitigación de recelos o tensiones de equipo.
5. **Político-Institucional y de Gobernanza:** Diálogo con ADUNC, debate en Consejo Directivo, régimen de voluntariedad concertada y legitimidad colegiada.

### 4. Técnicas e Instrumentos de Recolección de Datos
* **Análisis Documental:** Matriz de extracción sobre normativas nacionales, estatutarias y resoluciones del CURZA.
* **Entrevistas Semiestructuradas:** Guías temáticas flexibles orientadas a informantes calificados, bajo seudonimización mediante códigos alfanuméricos (`DOC-01`, `DIR-01`, `EST-01`).
* **Cuestionarios Exploratorios Autoadministrados (Anexo II):**
  * *Formulario A (Docentes y Autoridades):* 13 reactivos Likert (8 directos y 5 invertidos para mitigar sesgo de aquiescencia) + 2 preguntas abiertas breves = **15 ítems en total**.
  * *Formulario B (Estudiantes Avanzados):* 10 reactivos Likert (6 directos y 4 invertidos) + 2 preguntas abiertas breves = **12 ítems en total**.
  * Opción NS/NC (*No sabe / No contesta*) procesada como porcentaje independiente y excluida del cálculo de promedios para no distorsionar la métrica psicométrica.
  * **Regla Psicométrica de Análisis:** Los reactivos formulados en sentido inverso se recodifican de forma automatizada ($\text{puntaje} = 6 - \text{original}$) antes de computar medias por dimensión.

### 5. Consideraciones Éticas y Consentimiento Informado
* Protocolo riguroso regido por la **Ley Nacional N° 25.326 de Protección de los Datos Personales**.
* Diferenciación ética transparente: **anonimato técnico estricto en el cuestionario digital** (sin registro de IP ni correos asociados) y **estricta confidencialidad profesional y seudonimización** en las entrevistas cualitativas.
* Deslinde formal absoluto respecto a expedientes sumativos, concursos o legajos docentes.
* Modelos formales de Nota de Solicitud de Aval (Anexo III) y Formulario de Consentimiento Informado (Anexo IV).

---

# 🚫 SECCIÓN IV: PROTOCOLO OBLIGATORIO ANTI-ALUCINACIÓN Y CONTROL BIBLIOGRÁFICO
*(ADVERTENCIA EXPUESTA EN LAS CLASES PRÁCTICAS DEL SIA)*

> **Enseñanza Textual de la Cátedra (Clases SIA):**  
> *"Cuando le pedís a la IA que busque antecedentes, te inventa cualquier nombre. Si no estás seguro, te redirige información falsa que no es válida ni verdadera. Por eso siempre tenemos que estar con el ojo atento... No te fíes de las respuestas. Subí los PDFs reales y gestioná las citas con gestores como Zotero bajo Normas APA 7."*

### Reglas de Oro Inquebrantables para el Agente:
1. **PROHIBICIÓN ABSOLUTA DE INVENTAR CITAS O AUTORES:** Jamás se debe citar un autor, paper o resolución que no exista físicamente en las carpetas del repositorio (`bibliografia/`, `seminario_integracion/`) o que no haya sido validado contra bases científicas reales con DOI comprobable.
2. **PROHIBICIÓN DE ALTERAR AUTORES REALES:** Nunca reemplazar firmas reales por nombres ficticios o simplificaciones indebidas.
3. **Mapeo Documental Local Obligatorio:** Antes de redactar cualquier cita, cotejar contra el archivo real en:
   * `bibliografia/1_estado_del_arte/1_internacional/`
   * `bibliografia/1_estado_del_arte/2_nacional/`
   * `bibliografia/1_estado_del_arte/3_regional_y_local/`
   * `bibliografia/2_marco_teorico_y_gestion_publica/`
   * `bibliografia/3_metodologia_y_epistemologia/`
   * `bibliografia/4_normativa_institucional/`
4. **Consulta Previa Obligatoria:** Si se requiere un nuevo autor disciplinar que no esté en el repositorio, **el agente debe consultar primero al estudiante**:
   > *"¿Has leído o dispones de algún artículo específico para este concepto, o prefieres que lo busquemos y descarguemos previamente de Dialnet/SciELO/Redalyc?"*

---

# 📐 SECCIÓN V: ESTÁNDAR EDITORIAL Y NORMAS APA 7MA EDICIÓN

1. **Estructura de Portada:** Exactamente 1 página, con el logo oficial del CURZAS (`assets/img/curzas.png`) centrado y sin rótulo de figura. **La carátula jamás muestra número de página.**
2. **Paginación:**
   * El Índice de Contenidos se ubica en su propia página tras la portada, desprovisto de número visible.
   * El cuerpo del documento arranca visiblemente en el **número 1 en la esquina superior derecha** (`number-align: top + right`).
   * Silabación desactivada (`#set text(hyphenate: false)` en Typst) conforme a la prohibición estricta de división de palabras de APA 7.
3. **Tablas APA 7:** Exclusivamente 3 líneas horizontales (borde superior, separador de encabezado y borde inferior). Prohibidas las cuadrículas enrejadas o bordes verticales. Título en cursiva arriba y nota al pie explicativa.
4. **Desacoplamiento Estricto:** Toda configuración de contenido, metadatos y estilo se gestiona en los capítulos fuente, `sia.toml`, `referencias.bib` (y `estilos.typ`/`.qmd` en targets heredados). No alterar código de `tools/sia/src/` para forzar contenido puntual.

---

# ✅ SECCIÓN VI: MATRIZ DE AUDITORÍA Y CHECKLIST DE CONTROL PRE-ENTREGA

Antes de dar por concluida cualquier revisión o compilación de un TP o capítulo del TFG, el agente **DEBE verificar uno a uno los siguientes 12 puntos de control**:

- [ ] **1. Coherencia del Hilo Conductor:** ¿La pregunta general, el objetivo general y el marco teórico general contienen los mismos términos clave exactos?
- [ ] **2. Delimitaciones del Problema:** ¿Están presentes las 5 delimitaciones (temática, semántica, espacial, temporal y poblacional)?
- [ ] **3. Deslinde Marco Teórico vs. Estado del Arte:** ¿El estado del arte está libre de manuales clásicos (como Chiavenato) y se enfoca en investigaciones empíricas?
- [ ] **4. Tres Niveles del Estado del Arte:** ¿Están desarrollados los niveles internacional (≥2), nacional (≥2) y regional/local (≥2)?
- [ ] **5. Ficha Metodológica de Antecedentes:** ¿Cada antecedente explicita nivel, autores/año, título/tipo/origen, objetivo/método y hallazgos/relevancia?
- [ ] **6. Delimitación de Vacancia:** ¿El apartado cierra con la síntesis de Torraco y Jiménez Becerra justificando la vacancia situada en el CURZAS-UNCo?
- [ ] **7. Verificación Antialucinación:** ¿Todos los autores citados están disponibles en `bibliografia/` y existen en la realidad científica comprobada?
- [ ] **8. Precisión Normativa UNCo:** ¿Se cita el Estatuto UNCo Texto Ordenado por Ordenanza CS N° 0988/2025 (Título X, Arts. 64 a 78)? ¿Las resoluciones locales figuran como Consejo Directivo del CURZA (CD-CURZA)?
- [ ] **9. Balance Psicométrico de Instrumentos:** ¿El Formulario A tiene hasta 15 ítems y el Formulario B hasta 12 ítems, combinando reactivos directos e invertidos?
- [ ] **10. Protocolo de Análisis:** ¿Se explicita la recodificación de ítems invertidos previa al cálculo de medias y la exclusión de NS/NC del cómputo métrico?
- [ ] **11. Garantías Éticas:** ¿Se deslindan claramente los fines diagnósticos de las consecuencias laborales de permanencia? ¿Se cita la Ley Nacional N° 25.326?
- [ ] **12. Integridad de Compilación y Auditoría:** ¿El documento pasa `.\tools\sia\bin\sia.exe audit` sin errores ni avisos y compila limpiamente a PDF y Word mediante `.\tools\sia\bin\sia.exe build`, arrancando en página visible 1 y respetando el límite de extensión de la cátedra?
