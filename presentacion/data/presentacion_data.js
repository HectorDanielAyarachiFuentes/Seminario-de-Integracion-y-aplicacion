/**
 * =============================================================================
 * METADATOS Y CONTENIDO DE LA PRESENTACIÓN FINAL — TFG / TESINA (20 FILMINAS)
 * Universidad Nacional del Comahue — CURZAS
 * Seminario de Integración y Aplicación (SIA 2025/2026)
 * Autor: Tec. Sup. en RRHH Héctor Daniel Ayarachi Fuentes
 * =============================================================================
 * Centraliza las 20 estaciones de la defensa, los enlaces a los diagramas SVG,
 * los guiones para el orador y las 7 pestañas de respaldo metodológico para el jurado.
 */

const PRESENTACION_DATA = {
  meta: {
    institucion: "Universidad Nacional del Comahue",
    sede: "Complejo Universitario Regional Zona Atlántica y Sur (CURZAS)",
    departamento: "Departamento de Administración Pública",
    carrera: "Ciclo de Complementación Curricular de la Licenciatura en Gestión de Recursos Humanos",
    materia: "Seminario de Integración y Aplicación (SIA)",
    titulo: "Evaluación del Desempeño Docente y Factibilidad de Implementación de un Modelo de Retroalimentación 360°",
    subtitulo: "Departamento de Administración Pública del CURZAS-UNCo (2027)",
    autor: "Tec. Sup. en RRHH Héctor Daniel Ayarachi Fuentes",
    legajo: "Legajo N° 8252 — DNI N° 35.492.138",
    docentes: [
      { nombre: "Dra. Deborah Noguera", rol: "Docente Responsable de Cátedra" },
      { nombre: "Esp. Federico Abeiro", rol: "Ayudante de Cátedra" },
      { nombre: "Esp. María Cecilia Aguirre", rol: "Ayudante de Cátedra" }
    ],
    normativaMarco: "Resolución CD-CURZA N° 266/23 (Reglamento de TFG)",
    ano: "2026",
    lugar: "Viedma, Río Negro — República Argentina"
  },

  timing: {
    totalMinutos: 30,
    alertaAmarillaMinutos: 20, // Minuto en que cambia a color de advertencia
    alertaRojaMinutos: 27,     // Minuto en que avisa cierre inminente
    promedioPorSlideMin: 1.5   // ~1.5 minutos por filmina para completar 30 minutos
  },

  // 7 Pestañas de Respaldo Metodológico para el Tribunal Evaluador (Atajo: Tecla 'M')
  fichasRespaldo: {
    autores: [
      {
        autor: "Francisco Longo (2004)",
        concepto: "Gestión estratégica de recursos humanos en el sector público: focaliza en el subsistema de gestión del rendimiento articulado con desarrollo, organización del trabajo, gestión del empleo y relaciones humanas y sociales."
      },
      {
        autor: "Carlos Matus (1993)",
        concepto: "Planificación Estratégica Situacional (PES): las organizaciones públicas operan en 'arenas de poder compartido'. La viabilidad de una innovación se construye concertando sobre variables de control compartido en cogobierno."
      },
      {
        autor: "Oscar Oszlak (2020)",
        concepto: "El Estado en la era exponencial: incorporación inteligente de plataformas digitales (SIU/Moodle) para expandir capacidades estatales sin vulnerar la privacidad ni caer en el tecno-autoritarismo."
      },
      {
        autor: "Horacio Cao & Gustavo Blutman (2021, 2023)",
        concepto: "Poligobernanza y Estado plataforma: redes horizontales y gestión de la complejidad situada que superan el modelo burocrático weberiano y el gerencialismo ciego en la administración pública argentina."
      },
      {
        autor: "Catalina Wainerman & Ruth Sautu (2011)",
        concepto: "Desnaturalización de las rutinas administrativas para formular un problema científico genuino, evitando confundir el problema de gestión empírico con el objeto de investigación teórica."
      },
      {
        autor: "Obando Freire et al. (2014) & Sifuentes Ocegueda et al. (2016)",
        concepto: "Estudios empíricos y propuestas 360° en educación superior: la triangulación multiactoral reduce sesgos de encuestas unilaterales cuando se garantizan confidencialidad y sentido estrictamente formativo."
      },
      {
        autor: "Idalberto Chiavenato (2020) & Lepsinger & Lucia (2009)",
        concepto: "Distinción entre lógica sumativa y formativa en la gestión del rendimiento; el modelo 360° triangula autoevaluación, pares (por área en cátedras unipersonales), estudiantes y dirección."
      }
    ],

    normativa: [
      {
        norma: "Resolución CD-CURZA N° 266/23",
        descripcion: "Reglamento de Trabajos Finales de Graduación del CURZAS-UNCo. Define la estructura canónica del Proyecto de TFG, plazos y designación de dirección (Arts. 5° a 7°)."
      },
      {
        norma: "Ordenanza CS N° 0988/2025 (Estatuto UNCo)",
        descripcion: "Texto Ordenado. Título X (Arts. 64 a 78): Art. 74 informes anuales, Art. 75 evaluaciones periódicas cuatrienales (dos negativas consecutivas determinan la vacancia) y Art. 76 Programa Anual de Capacitación Docente."
      },
      {
        norma: "Decreto PEN N° 1246/2015 (CCT Docente Universitario)",
        descripcion: "Convenio Colectivo de Trabajo para Docentes de Universidades Nacionales. Protege la estabilidad laboral, el régimen de concursos y las garantías frente a prácticas evaluativas punitivas."
      },
      {
        norma: "Resolución CD-CURZA N° 196/2022 (Docencia Híbrida)",
        descripcion: "Pautas institucionales sobre mediaciones tecnológicas, presencialidad sincrónica remota y tutorías virtuales en la Red Territorial de 10 Nodos del CURZAS."
      },
      {
        norma: "Ordenanza CS N° 0910/1997 y modif.",
        descripcion: "Reglamento General de Carrera Docente de la UNCo: fija las pautas operativas para informes anuales de cátedra y encuestas estudiantiles."
      },
      {
        norma: "Ley Nacional N° 25.326",
        descripcion: "Protección de los Datos Personales: sustenta el anonimato técnico en origen (tokens sin IP) para el sondeo digital y la seudonimización con atribución agregada en entrevistas."
      }
    ],

    objetivos: [
      {
        nivel: "Objetivo General",
        texto: "Analizar las condiciones de factibilidad organizacional, técnica, normativa, cultural y de gobernanza multinivel para la implementación de un modelo de retroalimentación multiactoral (360°) en la evaluación del desempeño docente en el Departamento de Administración Pública del CURZAS-UNCo (2027)."
      },
      {
        nivel: "Objetivo Específico 1 (Relevamiento Normativo-Operativo)",
        texto: "Relevar y caracterizar los instrumentos normativos, procedimientos y prácticas vigentes aplicadas a la evaluación del desempeño docente en el Departamento de Administración Pública del CURZAS-UNCo, distinguiendo las prescripciones estatutarias de su implementación efectiva."
      },
      {
        nivel: "Objetivo Específico 2 (Percepciones y Disposiciones)",
        texto: "Explorar las percepciones, disposiciones y representaciones de los actores institucionales involucrados (docentes y estudiantes) y de las autoridades departamentales respecto a la retroalimentación multiactoral (360°) y las condiciones de confianza institucional requeridas."
      },
      {
        nivel: "Objetivo Específico 3 (Condicionantes Técnico-Organizacionales y Poligobernanza)",
        texto: "Identificar los condicionantes técnico-organizacionales (incluyendo la resolución de la coevaluación en cátedras unipersonales mediante pares horizontales por área o tramo curricular), normativos y de gobernanza multinivel (acuerdos paritarios, carrera docente, confidencialidad y cogobierno) que inciden en la factibilidad del modelo en el marco de la poligobernanza institucional."
      },
      {
        nivel: "Objetivo Específico 4 (Lineamientos Orientativos)",
        texto: "Proponer lineamientos orientativos para una eventual implementación de un modelo de retroalimentación multiactoral (360°), en función de las condiciones y límites de factibilidad identificados en la investigación empírica."
      }
    ],

    dimensiones: [
      {
        dim: "1. Normativa y Estatutaria",
        detalle: "Compatibilidad jurídica con el Estatuto UNCo (Ord. CS N° 0988/2025), Ord. CS N° 0910/1997 y CCT Docente (Dec. N° 1246/2015), asegurando la no sumatividad y la preservación de la estabilidad laboral."
      },
      {
        dim: "2. Técnica e Instrumental",
        detalle: "Accesibilidad de plataformas institucionales (Moodle/SIU), límite estricto de hasta 15 ítems, anonimización en origen (tokens sin IP), custodia técnica neutral externa y umbral mínimo de reportes (n ≥ 5)."
      },
      {
        dim: "3. Organizacional y Procedimental",
        detalle: "Capacidad de gestión del Departamento para procesar diagnósticos y transferir insumos hacia el Programa Anual de Capacitación Docente (Art. 76 del Estatuto) sin sobrecargar circuitos administrativos."
      },
      {
        dim: "4. Cultural y Actitudinal",
        detalle: "Clima de confianza institucional, apertura a la autorreflexión docente, pertinencia del juicio estudiantil y resolución de la coevaluación en cátedras unipersonales mediante pares horizontales."
      },
      {
        dim: "5. Gobernanza Multinivel",
        detalle: "Deliberación y legitimación en órganos colegiados (Consejo Departamental y Directivo) y concertación paritaria con ADUNC sobre variables de control compartido (Matus, 1993; Cao & Blutman, 2023)."
      }
    ],

    territorio: [
      {
        sede: "Sede Central: Viedma (Adolfo Alsina)",
        detalle: "Sede académica y administrativa del CURZAS-UNCo (80.632 hab.), conurbada con Carmen de Patagones. Concentra el dictado presencial, la dirección del Departamento y los órganos de cogobierno."
      },
      {
        sede: "Nodos de la Línea Sur (RN 23)",
        detalle: "Valcheta, Ramos Mexía, Sierra Colorada, Los Menucos, Maquinchao e Ingeniero Jacobacci: 6 nodos en la estepa rionegrina vinculados por aulas híbridas y tutoría virtual bajo Res. CD-CURZA N° 196/2022."
      },
      {
        sede: "Nodos de la Costa Atlántica (RN 3)",
        detalle: "San Antonio Oeste / Las Grutas y Sierra Grande: localidades costeras atendidas mediante mediaciones tecnológicas, presencialidad distribuida y seguimiento docente en plataforma Moodle."
      },
      {
        sede: "Nodos del Valle Inferior y Este (RN 250 / RN 251)",
        detalle: "General Conesa y Río Colorado: completan la Red Territorial de 10 Nodos Universitarios del CURZAS-UNCo articulados desde Viedma, sin costos extraordinarios de traslado gracias a instrumentos digitales y videoconferencias."
      }
    ],

    faq: [
      {
        pregunta: "¿Por qué un modelo 360° y no la tradicional encuesta estudiantil?",
        respuesta: "La encuesta estudiantil unilateral es insuficiente y suele generar desconfianza docente (Hernández-Villafaña & Luna Serrano, 2023). El modelo 360° triangula 4 perspectivas (autoevaluación, pares de cátedra o pares horizontales por área, estudiantes y dirección departamental) con foco estrictamente formativo."
      },
      {
        pregunta: "¿Cómo se previene el riesgo de que el modelo sea percibido como persecutorio?",
        respuesta: "Mediante dos resguardos: 1) Deslinde normativo estricto respecto al Art. 75 del Estatuto (permanencia cuatrienal) y articulación con el Art. 76 (capacitación continua); 2) Anonimato técnico en origen (tokens sin IP), custodia técnica externa a la Dirección y umbral mínimo n ≥ 5 en reportes estudiantiles."
      },
      {
        pregunta: "¿Qué pasa con las cátedras unipersonales donde no hay equipo de cátedra?",
        respuesta: "Es frecuente en el Departamento de Administración Pública y el CCC-LGRH. El Objetivo Específico 3 indaga la viabilidad de instrumentar una coevaluación horizontal por área o tramo curricular entre docentes de asignaturas afines."
      },
      {
        pregunta: "¿Cómo incide la Red de 10 Nodos Territoriales en la evaluación?",
        respuesta: "Bajo la Res. CD-CURZA N° 196/2022, la docencia híbrida exige mediación en Moodle, tutoría virtual y acompañamiento en 10 localidades rionegrinas. Los formularios tradicionales de fin de curso no relevan estas competencias didáctico-digitales ni los obstáculos de conectividad."
      },
      {
        pregunta: "¿Por qué el trabajo de campo está planificado en 2027 (7 meses)?",
        respuesta: "El cursado y aprobación del Proyecto de TFG en el SIA se completa en 2026 junto con la designación de Dirección (Arts. 5° a 7°, Res. CD-CURZA N° 266/23). La ventana de mayo a noviembre de 2027 permite ejecutar las 6 fases con aval departamental, pruebas piloto y censado nominal real en SIU-Guaraní."
      }
    ]
  },

  // Las 20 Filminas de la Presentación Oral (30 minutos cronometrados)
  slides: [
    // ─── BLOQUE I: APERTURA Y ENCUADRE INSTITUCIONAL (Filminas 1 a 3) ────────
    {
      id: "slide_1",
      numero: 1,
      bloque: "BLOQUE I: APERTURA",
      esquema: "Carátula Oficial y Presentación",
      badge: "UNCo — CURZAS | SIA 2026",
      titulo: "Evaluación del Desempeño Docente y Factibilidad de un Modelo 360°",
      subtitulo: "Enfoque Formativo Situado en el Departamento de Administración Pública del CURZAS-UNCo",
      puntosClave: [
        "Tesina de Graduación: Licenciatura en Gestión de Recursos Humanos (Ciclo de Complementación Curricular).",
        "Autor: Tec. Sup. en RRHH Héctor Daniel Ayarachi Fuentes (Legajo N° 8252 — DNI N° 35.492.138).",
        "Tribunal Docente: Dra. Deborah Noguera, Esp. Federico Abeiro y Esp. María Cecilia Aguirre.",
        "Sede Académica: Viedma, Río Negro — República Argentina."
      ],
      metadatosFooter: "Exposición Oral de Proyecto de Tesina • Tiempo total: 30 minutos",
      escena3D: "anim_01",
      guionOrador: "Estimados miembros del tribunal evaluador, Dra. Deborah Noguera, Esp. Federico Abeiro y Esp. María Cecilia Aguirre. Inicio formalmente la defensa de mi Proyecto de Trabajo Final de Graduación titulado 'Evaluación del Desempeño Docente y Factibilidad de Implementación de un Modelo de Retroalimentación 360° en el Departamento de Administración Pública del CURZAS-UNCo'. Esta investigación se sitúa en la intersección estratégica entre la Administración Pública y la Gestión de Recursos Humanos en la universidad nacional cogobernada."
    },

    {
      id: "slide_2",
      numero: 2,
      bloque: "BLOQUE I: ENCUADRE",
      esquema: "Línea de Investigación y Relevancia",
      badge: "Pertinencia Disciplinar",
      titulo: "Gestión Estratégica de Personas y Valor Público",
      subtitulo: "Superación del Paradigma Burocrático Tradicional en la Universidad Pública",
      puntosClave: [
        "Línea Temática: Modelos de evaluación formativa de recursos humanos en organizaciones públicas complejas.",
        "Generación de Valor Público: La docencia universitaria como servicio esencial que requiere aprendizaje y mejora continua.",
        "Desafío de RRHH: Superar el ritualismo formalista que concibe a la evaluación como un mero trámite administrativo o punitivo.",
        "Propósito Central: Sentar bases empíricas para fortalecer las capacidades institucionales de la universidad pública patagónica."
      ],
      metadatosFooter: "Valor Público • Capacidades Estatales • Gestión de Personas",
      escena3D: "anim_02",
      guionOrador: "La relevancia de esta línea temática radica en que, históricamente, la administración pública ha gestionado a las personas bajo una mirada de control administrativo formal. Nuestro posicionamiento teórico postula que la evaluación debe ser una herramienta de desarrollo y aprendizaje reflexivo. Evaluar el desempeño docente no es auditar para sancionar; es generar las condiciones institucionales para que las cátedras mejoren continuamente la calidad pedagógica que brindan a la comunidad."
    },

    {
      id: "slide_3",
      numero: 3,
      bloque: "BLOQUE I: NORMATIVA",
      esquema: "Estructura Formal del TFG",
      badge: "Res. CD-CURZA N° 266/23",
      titulo: "Marco Normativo Oficial y Arquitectura Docs-as-Code",
      subtitulo: "Alineación Rigurosa con los Estándares de la Cátedra SIA y Normas APA 7",
      puntosClave: [
        "Resolución CD-CURZA N° 266/23: Cumplimiento de la estructura oficial del Proyecto de Trabajo Final de Graduación.",
        "Metodología Docs-as-Code: Fuente única en Markdown unificado con motor propio en Rust (`sia`) -> PDF (Typst) y Word (.docx) en paralelo.",
        "Normas APA 7ma Edición: Carátula institucional sin paginado, tabla triple línea horizontal y sangría francesa automatizadas.",
        "Progresión Académica: Integración acumulativa y validada de los TP1, TP2, TP3 y TP4 del Seminario."
      ],
      metadatosFooter: "Res. 266/23 • APA 7ma Edición • Motor Rust `sia`",
      escena3D: "anim_03",
      guionOrador: "El proyecto se ajusta estrictamente al reglamento de Trabajos Finales de Graduación aprobado por la Resolución CD-CURZA N° 266/23. Desde el plano técnico adoptamos el paradigma Docs-as-Code mediante fuentes Markdown compiladas por nuestro motor propio en Rust (`sia`) hacia Typst (PDF) y OpenXML (Word), garantizando rigor tipográfico APA 7 y trazabilidad completa."
    },

    // ─── BLOQUE II: ESQUEMA 1 — EL PROBLEMA Y EL TERRITORIO (Filminas 4 a 7) ─
    {
      id: "slide_4",
      numero: 4,
      bloque: "BLOQUE II: TERRITORIO",
      esquema: "Esquema 1: Contexto Situado",
      badge: "Esquema 1: Territorialidad",
      titulo: "El CURZAS en el Territorio: Sede Viedma y 10 Nodos",
      subtitulo: "Inserción Regional en la Línea Sur, el Valle Inferior y la Costa Atlántica",
      puntosClave: [
        "Sede Central Viedma: Coordinación de la LAP, el CCC-LGRH y trayectos formativos para el sector público rionegrino.",
        "Red Territorial de 10 Nodos Universitarios: Valcheta, Ramos Mexía, Sierra Colorada, Los Menucos, Maquinchao, Ing. Jacobacci, SAO/Las Grutas, Sierra Grande, Gral. Conesa y Río Colorado.",
        "Población Estudiantil Heterogénea: Jóvenes de la comarca y trabajadores estatales insertos en administraciones públicas.",
        "Desafío de Gestión de RRHH: Acompañar a una planta docente (N_doc ≈ 38) que articula presencialidad y aulas híbridas."
      ],
      metadatosFooter: "Territorialidad • 10 Nodos • Departamento de Administración Pública",
      escena3D: "anim_04",
      diagramaSVG: "assets/red_territorial.svg",
      guionOrador: "Pasando al Esquema 1, nuestro objeto de estudio no se sitúa en un campus tradicional aislado. El Departamento de Administración Pública del CURZAS-UNCo articula la sede central en Viedma con una Red Territorial de 10 Nodos Universitarios distribuidos en la Línea Sur, el Valle Inferior y la Costa Atlántica rionegrina. Comprender esta territorialidad es indispensable antes de analizar cualquier modelo de evaluación docente."
    },

    {
      id: "slide_5",
      numero: 5,
      bloque: "BLOQUE II: DOCENCIA HÍBRIDA",
      esquema: "Esquema 1: Mediaciones Tecnológicas",
      badge: "Res. CD-CURZA N° 196/2022",
      titulo: "Mapeo Territorial y Mediaciones Tecnológicas",
      subtitulo: "La Docencia Híbrida en los 10 Nodos Universitarios de Río Negro",
      puntosClave: [
        "Corredores Territoriales: RN 23 (Línea Sur), RN 3, RN 250 y RN 251 articulados desde Viedma.",
        "Marco Regulatorio: La Res. CD-CURZA N° 196/2022 valida mediaciones tecnológicas y presencialidad distribuida.",
        "Transformación del Trabajo Docente: Gestión de entornos Moodle, videoconferencias y tutorías asincrónicas en territorio.",
        "Brecha Instrumental: Las encuestas tradicionales no relevan las competencias específicas que exige la cursada híbrida."
      ],
      metadatosFooter: "Red de 10 Nodos • Aulas Híbridas • SIED UNCo",
      escena3D: "anim_05",
      diagramaSVG: "assets/red_territorial.svg",
      guionOrador: "Como podemos observar en el mapa de la Red Territorial que tienen en pantalla, la Resolución CD-CURZA 196/2022 respalda la docencia híbrida y las tutorías virtuales en los 10 Nodos rionegrinos. Esto reconfigura la labor cotidiana de cátedra: preparar entornos en Moodle, sostener clases sincrónicas y tutorizar estudiantes a distancia, exigiendo dispositivos formativos sensibles a esta realidad."
    },

    {
      id: "slide_6",
      numero: 6,
      bloque: "BLOQUE II: PROBLEMATIZACIÓN",
      esquema: "Esquema 1: Desnaturalización",
      badge: "Vigilancia Epistemológica",
      titulo: "Desnaturalización del Problema de Investigación",
      subtitulo: "De la Rutina Institucional al Objeto Científico (Wainerman & Sautu, 2011)",
      puntosClave: [
        "Desnaturalizar lo Cotidiano: Cuestionar la creencia de que 'evaluar' consiste en repartir una planilla de preguntas al finalizar el cuatrimestre.",
        "Distinción Fundamental: El problema de gestión (falta de información) se convierte en objeto teórico al indagar las condiciones de factibilidad de una innovación.",
        "Superación del Ritualismo: Evitar que la evaluación sea una pantomima burocrática archivada en cajones sin impacto formativo.",
        "Construcción Epistemológica: Articulación entre sociología del trabajo público, teoría organizacional y derecho universitario."
      ],
      metadatosFooter: "Wainerman & Sautu (2011) • Epistemología • Ciencias Sociales",
      escena3D: "anim_06",
      guionOrador: "Construir este problema exigió aplicar lo que Catalina Wainerman y Ruth Sautu denominan la desnaturalización de lo cotidiano. En la vida universitaria se asume con naturalidad que la evaluación docente es una encuesta en papel tomada a las apuradas en la última clase. Desnaturalizar esa rutina implicó preguntarnos: ¿qué evalúa realmente esa encuesta? ¿Sirve para mejorar la enseñanza o es un mero cumplimiento burocrático? Así transformamos un reclamo administrativo en un genuino problema de investigación científica."
    },

    {
      id: "slide_7",
      numero: 7,
      bloque: "BLOQUE II: TENSIÓN NORMATIVA",
      esquema: "Esquema 1: Tensión de Fondo",
      badge: "Estatuto UNCo (Ord. 0988/2025)",
      titulo: "La Tensión Estructural: Art. 75 vs. Art. 76",
      subtitulo: "El Dilema entre la Amenaza de Cesantía y la Formación Docente Continua",
      puntosClave: [
        "Art. 75 Estatuto UNCo (Carrera Docente Sumativa): Dispone que dos evaluaciones negativas consecutivas causan la vacancia del cargo.",
        "Efecto Colateral: Genera justificado temor, sospecha gremial y conductas defensivas ante cualquier intento de evaluación.",
        "Art. 76 Estatuto UNCo (Programa Anual de Capacitación): Mandato estatutario para el perfeccionamiento pedagógico continuo.",
        "La Solución Propuesta: Desacoplar el modelo 360° del Art. 75 y anclarlo de forma 100% confidencial y formativa en el Art. 76."
      ],
      metadatosFooter: "Art. 75 (Control) • Art. 76 (Capacitación) • Desacoplamiento Ético",
      escena3D: "anim_07",
      guionOrador: "Aquí llegamos al nudo crítico de la investigación. El Estatuto de la UNCo establece en su Artículo 75 que dos evaluaciones desfavorables consecutivas provocan la pérdida del cargo docente. Por lo tanto, cualquier dispositivo evaluativo genera inmediatamente recelo gremial si se sospecha que se usará para perseguir o despedir. Nuestra propuesta de tesis consiste en desacoplar radicalmente la retroalimentación 360° del Artículo 75 y anclarla de manera exclusiva y protegida en el Artículo 76, que regula la capacitación docente continua."
    },

    // ─── BLOQUE III: PREGUNTAS Y OBJETIVOS (Filminas 8 y 9) ──────────────────
    {
      id: "slide_8",
      numero: 8,
      bloque: "BLOQUE III: PREGUNTAS",
      esquema: "Problematización",
      badge: "Interrogantes de Investigación",
      titulo: "Pregunta Central y Dimensiones de Factibilidad",
      subtitulo: "Ejes Analíticos que Guían la Delimitación del Objeto de Estudio (2027)",
      puntosClave: [
        "Pregunta General: ¿Cuáles son las condiciones de factibilidad organizacional, técnica, normativa, cultural y de gobernanza multinivel para la implementación de un modelo de retroalimentación multiactoral (360°) en el Departamento de Administración Pública del CURZAS-UNCo durante el año 2027?",
        "Eje Normativo-Empírico: ¿Cómo conviven las prescripciones estatutarias (Ord. CS N° 0988/2025 y 0910/1997) con las prácticas reales?",
        "Eje Cultural-Actitudinal: ¿Qué disposiciones y condiciones de confianza manifiestan docentes, estudiantes y autoridades?",
        "Eje Técnico-Político: ¿Cómo resolver cátedras unipersonales (pares horizontales), confidencialidad y concertación paritaria con ADUNC?"
      ],
      metadatosFooter: "Pregunta General • 5 Dimensiones • Trabajo de Campo 2027",
      escena3D: "anim_08",
      guionOrador: "En función de esta tensión, formulamos nuestra pregunta general de investigación: ¿Cuáles son las condiciones de factibilidad organizacional, técnica, normativa, cultural y de gobernanza multinivel para la implementación de un modelo de retroalimentación multiactoral (360 grados) en la evaluación del desempeño docente en el Departamento de Administración Pública del CURZAS-UNCo durante el año 2027? De allí se desprenden los ejes sobre prácticas reales, clima de confianza, cátedras unipersonales y acuerdos paritarios."
    },

    {
      id: "slide_9",
      numero: 9,
      bloque: "BLOQUE III: OBJETIVOS",
      esquema: "Matriz de Objetivos",
      badge: "Coherencia Metodológica",
      titulo: "Matriz de Objetivos del Proyecto de Tesina",
      subtitulo: "Articulación entre el Objetivo General y los Cuatro Objetivos Específicos",
      puntosClave: [
        "Objetivo General: Analizar las condiciones de factibilidad organizacional, técnica, normativa, cultural y de gobernanza multinivel para la implementación de un modelo 360° en el Departamento de Administración Pública del CURZAS-UNCo (2027).",
        "Obj. Específico 1: Relevar y caracterizar instrumentos normativos, procedimientos y prácticas vigentes distinguiendo prescripción estatutaria de implementación efectiva.",
        "Obj. Específico 2: Explorar percepciones, disposiciones y representaciones de docentes, estudiantes y autoridades sobre la retroalimentación 360° y la confianza institucional.",
        "Obj. Específico 3: Identificar condicionantes técnico-organizacionales (pares horizontales en cátedras unipersonales), normativos y de poligobernanza multinivel.",
        "Obj. Específico 4: Proponer lineamientos orientativos en función de las condiciones y límites de factibilidad identificados empíricamente."
      ],
      metadatosFooter: "Objetivo General • 4 Objetivos Específicos • Res. CD-CURZA N° 266/23",
      escena3D: "anim_09",
      guionOrador: "Esta matriz de objetivos mantiene el hilo conductor exacto de la pregunta rectora. Nuestro Objetivo General busca analizar las cinco condiciones de factibilidad para el ciclo 2027. Los cuatro objetivos específicos desagregan el recorrido: primero, relevar normas y prácticas vigentes; segundo, explorar percepciones y condiciones de confianza; tercero, identificar condicionantes técnicos (como la coevaluación horizontal en cátedras unipersonales), normativos y paritarios; y cuarto, formular lineamientos orientativos situados."
    },

    // ─── BLOQUE IV: ESQUEMA 2 — MARCO TEÓRICO Y MODELOS (Filminas 10 a 14) ───
    {
      id: "slide_10",
      numero: 10,
      bloque: "BLOQUE IV: MARCO TEÓRICO",
      esquema: "Esquema 2: Francisco Longo (2004)",
      badge: "Marco Teórico Sustantivo",
      titulo: "El Enfoque Sistémico de Francisco Longo (2004)",
      subtitulo: "Marco Analítico de Gestión del Empleo Público en Organizaciones Complejas",
      puntosClave: [
        "Superación del Enfoque Mecanicista: La gestión de personas no es una suma de trámites aislados, sino un sistema integrado orientado al mérito, el valor público y la flexibilidad directiva.",
        "Eje Central del Modelo: Articulación entre Gestión del Rendimiento y Gestión del Desarrollo, junto a Organización del Trabajo, Empleo y Relaciones Humanas y Sociales.",
        "Postulado de Longo (2004): Evaluar sin ofrecer vías de perfeccionamiento pedagógico despoja al proceso de sentido formativo y lo reduce a un trámite estéril.",
        "Alineación Estratégica: El modelo 360° opera como puente entre la reflexión evaluativa y el Art. 76 del Estatuto UNCo."
      ],
      metadatosFooter: "Francisco Longo (2004) • Empleo Público • Gestión Sistémica",
      escena3D: "anim_10",
      guionOrador: "Ingresando al Esquema 2 de Marco Teórico, la columna analítica de esta investigación adopta el modelo de gestión del empleo público de Francisco Longo (2004). Longo advierte que evaluar el rendimiento sin conectarlo con vías reales de perfeccionamiento y desarrollo despoja al proceso de sentido formativo. Por eso articulamos el subsistema de rendimiento con el de desarrollo docente."
    },

    {
      id: "slide_11",
      numero: 11,
      bloque: "BLOQUE IV: DIAGRAMA LONGO",
      esquema: "Esquema 2: Diagrama Arquitectónico SVG",
      badge: "Visualización Conceptual SVG",
      titulo: "Arquitectura de Subsistemas de Recursos Humanos",
      subtitulo: "Diagrama Adaptado del Modelo de Francisco Longo (2004)",
      puntosClave: [
        "Eje Vertical Superior: La Estrategia Institucional orienta la Planificación global de recursos humanos.",
        "Núcleo Operativo: Organización del Trabajo y Gestión del Empleo fijan perfiles, estabilidad y condiciones laborales.",
        "Eje de Retroalimentación: Gestión del Rendimiento alimenta directamente a la Gestión del Desarrollo.",
        "Marco Protector Transversal: La Gestión de las Relaciones Humanas y Sociales asegura clima laboral, diálogo paritario y confianza."
      ],
      metadatosFooter: "Diagrama SVG • Longo (2004) • Modelo Sistémico",
      escena3D: "anim_11",
      diagramaSVG: "assets/Sistemas-longo.svg",
      guionOrador: "En el diagrama SVG proyectado se observa la arquitectura sistémica de Longo (2004): la Estrategia orienta la Planificación hacia los distintos subsistemas. El núcleo del proyecto reside en conectar la Gestión del Rendimiento con la Gestión del Desarrollo, resguardando la estabilidad del empleo y las relaciones humanas y sociales en clave paritaria."
    },

    {
      id: "slide_12",
      numero: 12,
      bloque: "BLOQUE IV: SUBSISTEMAS ARTICULADOS",
      esquema: "Esquema 2: Articulación Situada",
      badge: "Operacionalización en CURZAS",
      titulo: "Articulación de los Cinco Subsistemas Analizados",
      subtitulo: "Traducción Situada de Longo (2004) a la Universidad Pública",
      puntosClave: [
        "1. Gestión del Rendimiento (foco): Retroalimentación 360° orientada al aprendizaje reflexivo y no a la sanción.",
        "2. Organización del Trabajo: Perfiles y funciones académicas presenciales e híbridas en sede y 10 Nodos.",
        "3. Gestión del Desarrollo: Transferencia de insumos hacia el Programa Anual de Capacitación (Art. 76 del Estatuto).",
        "4. Gestión del Empleo: Resguardo pleno de estabilidad y concursos (Estatuto UNCo y Decreto N° 1246/2015).",
        "5. Relaciones Humanas y Sociales: Clima de confianza, diálogo paritario con ADUNC y confidencialidad."
      ],
      metadatosFooter: "Rendimiento • Desarrollo • Organización • Empleo • Relaciones Humanas",
      escena3D: "anim_12",
      guionOrador: "Operacionalizamos el modelo de Longo focalizando en la gestión del rendimiento en articulación con cuatro subsistemas complementarios: organización del trabajo (para reflejar la docencia híbrida), gestión del desarrollo (articulada al Art. 76), gestión del empleo (preservando la estabilidad laboral) y relaciones humanas y sociales (habilitando confianza y consenso paritario)."
    },

    {
      id: "slide_13",
      numero: 13,
      bloque: "BLOQUE IV: MODELO 360",
      esquema: "Esquema 2: Dispositivo Metodológico",
      badge: "Triangulación Multiactoral",
      titulo: "El Dispositivo de Retroalimentación 360 Grados",
      subtitulo: "Triangulación de Perspectivas y Mitigación de Sesgos Unilaterales",
      puntosClave: [
        "Definición: Proceso circular en el que el desempeño de una persona es apreciado por múltiples actores de su entorno de trabajo.",
        "Superación del Sesgo Unilateral: La encuesta estudiantil clásica suele castigar la exigencia pedagógica o premiar la simpatía; el 360° equilibra visiones.",
        "Evidencia Empírica Universitaria: Investigaciones de Obando Freire (2014) y Sifuentes (2016) demuestran su alta validez formativa.",
        "Condición Sine Qua Non: Resguardo absoluto del anonimato y compromiso explícito de no utilizar los informes en sumarios o despidos."
      ],
      metadatosFooter: "Evaluación Circular • Triangulación • Obando Freire & Sifuentes",
      escena3D: "anim_13",
      guionOrador: "El modelo de retroalimentación 360 grados, originado en la psicología organizacional y adaptado con éxito en universidades de América Latina, triangula cuatro miradas convergentes: la autoevaluación del propio docente, el juicio fundado de sus colegas de cátedra, la mirada de los estudiantes y la perspectiva estratégica de la Dirección Departamental. Esto neutraliza los sesgos de popularidad de las encuestas tradicionales."
    },

    {
      id: "slide_14",
      numero: 14,
      bloque: "BLOQUE IV: DIAGRAMA 360",
      esquema: "Esquema 2: Arquitectura Visual 360°",
      badge: "Diagrama Vectorial SVG",
      titulo: "Arquitectura Circular del Modelo 360° en CURZAS",
      subtitulo: "Triangulación Multiactoral Formativa y Resguardo Ético-Técnico",
      puntosClave: [
        "1. Autoevaluación: Reflexión del propio docente sobre prácticas didácticas y docencia híbrida.",
        "2. Pares de Cátedra: Coevaluación colegiada (o pares horizontales por área en cátedras unipersonales).",
        "3. Cuerpo Estudiantil: Apreciación situada sobre acompañamiento pedagógico y claridad didáctica.",
        "4. Gestión Departamental: Articulación estratégica con planes de estudio y prioridades del Departamento.",
        "Núcleo y Resguardos: Canalización hacia el Art. 76 con anonimato en origen (tokens sin IP), umbral n ≥ 5 y desacoplamiento del Art. 75."
      ],
      metadatosFooter: "Diagrama SVG Modelo 360° • 4 Perspectivas • Núcleo Formativo",
      escena3D: "anim_14",
      diagramaSVG: "assets/modelo_360.svg",
      guionOrador: "En el diagrama vectorial proyectado se observa la triangulación circular de las cuatro fuentes confluyendo hacia el Desarrollo Docente bajo el Artículo 76 del Estatuto. En la base figuran las dos salvaguardas centrales: el anonimato en origen mediante tokens sin registro de IP con umbral mínimo de cinco respuestas, y la desconexión total respecto a los expedientes de permanencia del Artículo 75."
    },

    // ─── BLOQUE V: GOBERNANZA, PODER Y TECNOLOGÍA (Filminas 15 y 16) ─────────
    {
      id: "slide_15",
      numero: 15,
      bloque: "BLOQUE V: MATUS PES",
      esquema: "Esquema 2: Planificación Estratégica Situacional",
      badge: "Carlos Matus (1993)",
      titulo: "Carlos Matus: La Universidad como Arena de Poder Compartido",
      subtitulo: "La Viabilidad Política como Construcción en el Cogobierno Universitario",
      puntosClave: [
        "Planificación Estratégica Situacional (PES): En las organizaciones públicas coexisten actores con poder y lógicas diferenciadas.",
        "Arenas de Poder Compartido: En el CURZAS, ninguna autoridad impone una evaluación formativa por decreto; debe legitimarse en cogobierno.",
        "Variables de Control Compartido: Concertación en Consejo Departamental, Consejo Directivo y con el gremio docente (ADUNC).",
        "Configuración Abierta (De la Garza Toledo, 2001): Determinar el espacio de posibilidades viables en lugar de asumir pronósticos cerrados."
      ],
      metadatosFooter: "Carlos Matus (1993) • De la Garza Toledo (2001) • Cogobierno",
      escena3D: "anim_15",
      guionOrador: "Para evitar la ingenuidad tecnocrática de creer que basta diseñar un formulario para que funcione, recurrimos a Carlos Matus (1993) y a la epistemología de configuración abierta de De la Garza Toledo (2001). El CURZAS es una arena de poder compartido con cogobierno colegiado y negociación paritaria. La viabilidad se construye acordando reglas claras de voluntariedad, confidencialidad y finalidad exclusivamente formativa."
    },

    {
      id: "slide_16",
      numero: 16,
      bloque: "BLOQUE V: ESTADO PLATAFORMA",
      esquema: "Esquema 2: Tecnología y Gobernanza",
      badge: "Oszlak (2020) & Cao/Blutman (2023)",
      titulo: "Estado Plataforma, Poligobernanza y Confidencialidad",
      subtitulo: "Capacidades Estatales Inteligentes en Cuatro Planos Decisionales",
      puntosClave: [
        "Oscar Oszlak (2020) - El Estado en la Era Exponencial: Poner Moodle y SIU-Guaraní al servicio de capacidades de gestión de personas sin tecno-burocracia.",
        "Resguardos de Confidencialidad: Custodia técnica neutral externa a la Dirección y umbral mínimo n ≥ 5 para reportes estudiantiles.",
        "Horacio Cao & Gustavo Blutman (2021, 2023) - Poligobernanza: Redes horizontales que articulan sede central Viedma y 10 Nodos.",
        "Cuatro Planos Decisionales: Macro (CS/Rectorado), Meso (CD CURZAS/Depto.), Micro (10 Nodos) y Transversal (ADUNC)."
      ],
      metadatosFooter: "Oszlak (2020) • Cao & Blutman (2023) • Poligobernanza",
      escena3D: "anim_16",
      guionOrador: "Con Oscar Oszlak (2020) fundamentamos el uso de las plataformas Moodle y SIU-Guaraní para fortalecer capacidades estatales sin fiscalización tecno-burocrática, proponiendo custodia técnica neutral y un umbral mínimo de cinco respuestas por cátedra. Y desde la poligobernanza de Cao y Blutman (2021, 2023) analizamos la articulación entre cuatro planos: nivel macro en Neuquén, nivel meso en Viedma, nivel micro en los 10 Nodos y la dimensión paritaria transversal."
    },

    // ─── BLOQUE VI: METODOLOGÍA, FACTIBILIDAD Y CIERRE (Filminas 17 a 20) ────
    {
      id: "slide_17",
      numero: 17,
      bloque: "BLOQUE VI: METODOLOGÍA",
      esquema: "Esquema 3: Estrategia Metodológica",
      badge: "Diseño de Investigación",
      titulo: "Estrategia Metodológica Mixta (CUAL → cuan) y Muestras",
      subtitulo: "Estudio de Caso Situado y Transversal en el Ciclo Lectivo 2027",
      puntosClave: [
        "Enfoque y Diseño: Mixto con predominio cualitativo (CUAL → cuan), alcance descriptivo-exploratorio-propositivo y caso único situado (2027).",
        "Población Preliminar (censo nominal en Mayo 2027): N_doc ≈ 38 docentes, N_est ≈ 130 estudiantes avanzados y N_inst = 5 actores institucionales.",
        "Muestras No Probabilísticas: Cualitativa n = 9 informantes clave (4 docentes, 2 autoridades, 1 paritario ADUNC, 2 estudiantes) y Cuantitativa n = 45 (15 docentes y 30 estudiantes), más piloto excluido (2 docentes y 5 estudiantes).",
        "Técnicas e Instrumentos: Análisis documental, entrevistas semiestructuradas (Anexo I), cuestionarios Likert (Anexo II: Form. A 15 ítems y Form. B 12 ítems) y triangulación (Denzin, 1978; Bardin, 2002)."
      ],
      metadatosFooter: "CUAL → cuan • N_doc ≈ 38 / N_est ≈ 130 • n = 9 y n = 45 • Mayo–Nov 2027",
      escena3D: "anim_17",
      guionOrador: "En el Esquema 3 metodológico, adoptamos un enfoque mixto con predominio cualitativo (CUAL → cuan) como estudio de caso situado en 2027. Partimos de una población preliminar de alrededor de 38 docentes, 130 estudiantes avanzados y 5 actores de gestión y representación, que se censará nominalmente en mayo de 2027. Trabajamos con una submuestra cualitativa de 9 informantes clave y un sondeo cuantitativo de 45 participantes (15 docentes y 30 estudiantes), articulando análisis documental, entrevistas, cuestionarios breves de hasta 15 ítems y triangulación metodológica."
    },

    {
      id: "slide_18",
      numero: 18,
      bloque: "BLOQUE VI: FACTIBILIDAD",
      esquema: "Esquema 3: Cinco Dimensiones y Cronograma",
      badge: "Operacionalización Analítica",
      titulo: "Dimensiones de Factibilidad, Cronograma 2027 y Viabilidad",
      subtitulo: "Matriz en Cinco Dimensiones, 6 Fases en 7 Meses y Presupuesto Propio",
      puntosClave: [
        "1. Normativa y Estatutaria: Deslinde del Art. 75, respeto al CCT (Dec. 1246/15) y Ley N° 25.326.",
        "2. Técnica e Instrumental: Plataformas Moodle/SIU, tokens sin IP, umbral n ≥ 5 y límite de 15 ítems.",
        "3. Organizacional y Procedimental: Circuitos internos, custodia neutral externa y articulación con Art. 76.",
        "4. Cultural y Actitudinal: Confianza institucional, autorreflexión y pares horizontales en cátedras unipersonales.",
        "5. Gobernanza Multinivel y Viabilidad: Consenso colegiado/ADUNC, 6 fases (Mayo–Nov 2027) y autofinanciamiento de $ 160.000 ARS."
      ],
      metadatosFooter: "5 Dimensiones • Mayo–Noviembre 2027 • Autofinanciamiento ($ 160.000 ARS)",
      escena3D: "anim_18",
      guionOrador: "La factibilidad se operacionaliza en cinco dimensiones: normativa, técnica, organizacional, cultural y de gobernanza multinivel. El plan de campo comprende seis fases secuenciales durante siete meses de 2027 (de mayo a noviembre), desde la solicitud de aval y prueba piloto hasta la presentación formal del TFG por mesa de entradas, con viabilidad económica asegurada mediante autofinanciamiento propio estimado en 160.000 pesos a noviembre de 2026."
    },

    {
      id: "slide_19",
      numero: 19,
      bloque: "BLOQUE VI: VACANCIA",
      esquema: "Esquema 3: Vacancia Disciplinar",
      badge: "Aporte al Conocimiento Científico",
      titulo: "Vacancia Preliminar y Aportes a la Gestión Pública",
      subtitulo: "Contribución Situada en la Universidad Pública Patagónica",
      puntosClave: [
        "Antecedentes Revisados: Sifuentes Ocegueda et al. (2016), Obando Freire et al. (2014), Hernández-Villafaña & Luna Serrano (2023), Vázquez Cid de León et al. (2021) y Marquina (2013).",
        "Vacancia Preliminar Identificada (Torraco, 2016; Jiménez Becerra, 2008): Ausencia de estudios empíricos sobre factibilidad integral 360° en unidades académicas públicas, patagónicas, cogobernadas y con docencia híbrida en territorio.",
        "Aporte al Departamento de Administración Pública: Diagnóstico empírico y lineamientos para articular la evaluación formativa con el Programa Anual de Capacitación (Art. 76).",
        "Vigilancia Epistemológica (Bourdieu, 2003; Guber, 2004): Reflexividad frente a la doble condición del tesista como alumno y egresado técnico."
      ],
      metadatosFooter: "Estado del Arte • Vacancia Situada • Reflexividad Metodológica",
      escena3D: "anim_19",
      guionOrador: "A partir del recorrido por los antecedentes internacionales, nacionales y locales y de la síntesis integradora siguiendo a Torraco (2016) y Jiménez Becerra (2008), identificamos preliminarmente una vacancia empírica concreta: no se registraron estudios integrales sobre la factibilidad de un modelo 360° formativo en una unidad académica pública patagónica, cogobernada y con red territorial de aulas híbridas como el CURZAS-UNCo."
    },

    {
      id: "slide_20",
      numero: 20,
      bloque: "BLOQUE VI: CONCLUSIONES",
      esquema: "Esquema 3: Cierre y Preguntas",
      badge: "Cierre de Exposición Oral",
      titulo: "Síntesis del Proyecto y Apertura de Preguntas",
      subtitulo: "Hacia Lineamientos Formativos y Situados para el CURZAS-UNCo (2027)",
      puntosClave: [
        "Propósito Investigativo: Indagar empíricamente en 2027 las condiciones reales de viabilidad antes de formular lineamientos orientativos.",
        "Resguardos Esenciales: Deslinde absoluto del régimen sumativo (Art. 75), confidencialidad/anonimato (Ley N° 25.326) y acuerdo paritario.",
        "Compromiso Institucional: Fortalecer el desarrollo docente tanto en sede central Viedma como en los 10 Nodos Territoriales.",
        "Agradecimiento al Equipo Docente: Dra. Deborah Noguera, Esp. Federico Abeiro y Esp. María Cecilia Aguirre — espacio abierto a consultas."
      ],
      metadatosFooter: "Fin de Exposición • Proyecto Integral TFG • CURZAS — UNCo",
      escena3D: "anim_20",
      guionOrador: "Concluyo la exposición reafirmando que el objetivo de este Proyecto de TFG no es imponer una receta cerrada, sino investigar con rigor empírico en 2027 qué condiciones organizacionales, técnicas, normativas, culturales y de gobernanza harían viable una retroalimentación formativa 360° en el Departamento de Administración Pública del CURZAS-UNCo. Agradezco el acompañamiento formativo de la Dra. Noguera, el Esp. Abeiro y la Esp. Aguirre, y quedo a disposición para sus devoluciones y preguntas."
    }
  ]
};

// Exportación compatible tanto con entorno navegador (window) como con módulos ES
if (typeof window !== "undefined") {
  window.PRESENTACION_DATA = PRESENTACION_DATA;
}
if (typeof module !== "undefined" && module.exports) {
  module.exports = PRESENTACION_DATA;
}
