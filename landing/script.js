(() => {
  'use strict';

  // 0. Multilingual i18n dictionary (ES / EN / CA)
  const LANG_KEY = 'ferrislicer-lang';
  const I18N = {
    es: {
      'meta.title': 'FerriSlicer — Laminador 3D ultrarrápido en Rust',
      'meta.desc': 'FerriSlicer es un laminador 3D de escritorio escrito 100% en Rust seguro en memoria: laminado paralelo multi-hilo, soportes árbol orgánicos, 114 impresoras, 155 materiales y vista 3D fluida.',
      'nav.features': 'Características',
      'nav.screenshots': 'Capturas',
      'nav.performance': 'Rendimiento',
      'nav.ecosystem': 'Impresoras y Materiales',
      'nav.start': 'Empezar',
      'nav.try': 'Descargar',
      'theme.auto': 'Auto',
      'theme.dark': 'Oscuro',
      'theme.light': 'Claro',
      'hero.badge': '100% Rust nativo • Seguro en memoria • Multi-hilo con Rayon',
      'hero.title': 'Lamina tus modelos 3D en <span class="gradient-text">milisegundos</span>, sin bloqueos.',
      'hero.lead': '<strong>FerriSlicer</strong> combina un motor paralelo en Rust, renderizado híbrido GPU + Z-buffer exacto, soportes árbol orgánicos sin colisiones y una interfaz limpia de ingeniería lista para imprimir a la primera.',
      'hero.ctaDownload': 'Descargar última versión',
      'hero.ctaGithub': 'Ver en GitHub',
      'hero.ctaShots': 'Ver capturas reales',
      'hero.ctaCli': 'Comandos y CLI',
      'hero.zoomHint': 'Clic para ampliar',
      'metrics.slice': 'Laminado 243 capas',
      'metrics.printers': 'Impresoras 3D',
      'metrics.filaments': 'Filamentos',
      'metrics.params': 'Parámetros',
      'tabs.preview': 'Preview 3D',
      'tabs.prepare': 'Prepare + Reglas',
      'tabs.start': 'Inicio',
      'tabs.light': 'Tema Claro',
      'feat.tag': 'Arquitectura moderna',
      'feat.title': 'Todo lo que necesitas para laminar con precisión',
      'feat.sub': 'Diseñado desde cero en Rust para eliminar cierres inesperados, congelaciones de interfaz y configuraciones confusas.',
      'feat.f1.title': 'Laminado paralelo asíncrono sin congelaciones',
      'feat.f1.desc': 'Cada capa se procesa en paralelo en todos los núcleos de tu CPU mediante <strong>Rayon</strong> en un hilo secundario. Mientras lamina, la interfaz sigue fluida con barra de progreso en tiempo real y botón de cancelación instantánea.',
      'feat.f1.p1': 'Progreso capa a capa',
      'feat.f1.p2': 'Cancelación inmediata',
      'feat.f1.p3': 'Fórmulas reales de extrusión redondeada',
      'feat.f2.title': 'Soportes Árbol Orgánicos inteligentes',
      'feat.f2.desc': 'Detecta voladizos reales triángulo a triángulo, rodea la pieza sin atravesar paredes y crea techos de interfaz densos para retirarlos limpiamente.',
      'feat.f3.title': 'Auto-Orient y recolocación en un clic',
      'feat.f3.desc': 'Evalúa automáticamente la estabilidad física y las caras de apoyo de tu pieza para maximizar la adhesión en cama, minimizar soportes y centrarla en el plato.',
      'feat.f4.title': 'Motor 3D híbrido GPU + Z-Buffer exacto',
      'feat.f4.desc': 'Al rotar o hacer zoom renderiza directamente en GPU a máxima fluidez; al soltar el ratón fija una vista Z-buffer exacta sin agujeros en STLs complejos.',
      'feat.f5.title': 'Suite de calibración, proyectos .3MF y 140+ parámetros',
      'feat.f5.desc': 'Genera torres de temperatura, flujo, Pressure Advance, retracción y velocidad volumétrica. Guarda proyectos <strong>.3MF</strong> completos, importa perfiles de <strong>OrcaSlicer / PrusaSlicer / Bambu Studio</strong> con selección por parámetro y exporta G-code con <strong>miniaturas PNG / ColPic v3</strong> y estimación lookahead.',
      'feat.f5.p4': 'Reglas laterales en mm',
      'gal.tag': 'Capturas reales de la aplicación',
      'gal.title': 'Un espacio de trabajo limpio, técnico y sin distracciones',
      'gal.sub': 'Haz clic en cualquier captura para inspeccionar cada detalle a pantalla completa.',
      'gal.g0.title': 'Pantalla de inicio inteligente',
      'gal.g0.desc': 'Acceso rápido a abrir archivos STL/3MF/OBJ, historial reciente y 6 piezas de calibración listas para probar.',
      'gal.g1.title': 'Prepare con reglas, favoritos y Auto-Orient',
      'gal.g1.desc': 'Cartel frontal con tu impresora y nombre de plato, reglas milimétricas activables, ajustes de máquina y auditoría de malla.',
      'gal.g2.title': 'Preview con soportes árbol y G-code',
      'gal.g2.desc': 'Desglose por tipo de línea, flujo volumétrico y velocidad, cabezal animado e inspector de G-code en vivo.',
      'gal.g3.title': 'Temas Forge Dark, Solid Dark y Claro desacoplados',
      'gal.g3.desc': 'Alterna entre Forge Dark, Solid Dark y Drafting Light o personaliza el fondo del visor 3D independientemente de la interfaz.',
      'perf.tag': 'Velocidad y seguridad',
      'perf.title': 'Diseñado en Rust para ser rápido y predecible',
      'perf.desc': 'Sin recolección de basura, sin corrupciones de memoria al abrir archivos STL/3MF dañados y con paralelismo real por capa. FerriSlicer incluye además un modo CLI headless para automatizar laminados desde scripts.',
      'perf.c1': '✓ Carga segura de STL (binario y ASCII), 3MF y OBJ con comprobación de límites',
      'perf.c2': '✓ Reparación automática de normales y apoyo a cama Z = 0',
      'perf.c3': '✓ Física de extrusión con sección redondeada <code>(w + (π/4 − 1)·h)·h</code>',
      'perf.c4': '✓ Binario nativo ligero para Linux, Windows y macOS (Apple Silicon)',
      'perf.m1.label': 'Laminado paralelo (243 capas, barco benchmark)',
      'perf.m1.note': '16 hilos con Rayon • Cálculo simultáneo de paredes, relleno Gyroid y soportes árbol',
      'perf.m2.label': 'Vista 3D en reposo (caché Z-buffer)',
      'perf.m2.note': 'Reutiliza textura exacta sin recalcular hasta que mueves cámara o capas',
      'perf.m3.label': 'Seguridad de memoria en carga de mallas',
      'perf.m3.note': 'Sin desbordamientos de búfer ni punteros nulos en archivos corruptos',
      'eco.tag': 'Bases de datos integradas',
      'eco.title': '114 impresoras y 155 materiales listos para usar',
      'eco.sub': 'Explora una muestra interactiva del catálogo integrado en FerriSlicer (con gestor Maestro-Detalle en Ajustes, favoritos persistentes, duplicado/reset e importación selectiva desde OrcaSlicer, Bambu Studio y PrusaSlicer).',
      'eco.tabPrinters': 'Impresoras (114)',
      'eco.tabFilaments': 'Materiales (155)',
      'eco.searchLabel': 'Buscar impresora o material',
      'eco.searchPlaceholder': 'Filtra por marca, modelo o polímero (ej. Bambu, Voron, PETG, TPU)...',
      'eco.empty': 'Sin coincidencias en la muestra. FerriSlicer incluye 114 impresoras y 155 materiales completos.',
      'start.tag': 'Linux (AppImage, DEB, RPM, Arch) • Windows • macOS (Apple Silicon)',
      'start.title': 'Empieza a laminar con FerriSlicer hoy',
      'start.desc': 'Descarga el paquete para tu sistema desde GitHub Releases o compílalo directamente desde el código fuente.',
      'start.ctaReleases': 'Descargar en GitHub Releases',
      'start.ctaRepo': 'Repositorio GitHub',
      'common.copy': 'Copiar',
      'common.copied': 'Copiado ✓',
      'footer.copy': 'Motor de laminado 3D en Rust puro • Licencia MIT • Rápido, seguro en memoria y diseñado para creadores.',
      'footer.releases': 'Descargas',
      'footer.issues': 'Incidencias',
      'footer.license': 'Licencia MIT',
      'shots': [
        { title: 'Pantalla de inicio', caption: 'Pantalla de inicio limpia con historial reciente y 6 modelos de calibración renderizados en 3D en vivo.' },
        { title: 'Prepare + Reglas + Auto-Orient', caption: 'Vista Prepare con reglas milimétricas laterales, cartel frontal de impresora, Auto-Orient y auditoría de malla.' },
        { title: 'Preview 3D + Soportes Árbol', caption: 'Vista Preview con soportes árbol orgánicos, oclusión Z-buffer real, deslizador de capas e inspector de G-code.' },
        { title: 'Tema Claro CAD', caption: 'Tema Claro de ingeniería CAD con alto contraste y barra de ventana unificada.' }
      ]
    },
    en: {
      'meta.title': 'FerriSlicer — Ultra-Fast 3D Slicer Built in Rust',
      'meta.desc': 'FerriSlicer is a desktop 3D printing slicer written 100% in memory-safe Rust: parallel multi-threaded slicing, organic tree supports, 114 printers, 155 filaments, and a fluid 3D viewport.',
      'nav.features': 'Features',
      'nav.screenshots': 'Screenshots',
      'nav.performance': 'Performance',
      'nav.ecosystem': 'Printers & Materials',
      'nav.start': 'Get Started',
      'nav.try': 'Download',
      'theme.auto': 'Auto',
      'theme.dark': 'Dark',
      'theme.light': 'Light',
      'hero.badge': '100% Native Rust • Memory-Safe • Multi-Threaded with Rayon',
      'hero.title': 'Slice your 3D models in <span class="gradient-text">milliseconds</span>, without freezes.',
      'hero.lead': '<strong>FerriSlicer</strong> combines a parallel Rust slicing engine, hybrid GPU + pixel-exact Z-buffer rendering, collision-free organic tree supports, and a clean engineering UI ready to print on the first try.',
      'hero.ctaDownload': 'Download latest release',
      'hero.ctaGithub': 'View on GitHub',
      'hero.ctaShots': 'View real screenshots',
      'hero.ctaCli': 'Commands & CLI',
      'hero.zoomHint': 'Click to zoom',
      'metrics.slice': '243-layer slice',
      'metrics.printers': '3D Printers',
      'metrics.filaments': 'Filaments',
      'metrics.params': 'Parameters',
      'tabs.preview': '3D Preview',
      'tabs.prepare': 'Prepare + Rulers',
      'tabs.start': 'Start Screen',
      'tabs.light': 'Light Theme',
      'feat.tag': 'Modern architecture',
      'feat.title': 'Everything you need to slice with precision',
      'feat.sub': 'Built from the ground up in Rust to eliminate crashes, UI freezes, and cluttered menus.',
      'feat.f1.title': 'Async parallel slicing with zero UI freezes',
      'feat.f1.desc': 'Every layer is sliced in parallel across all CPU cores via <strong>Rayon</strong> on a background thread. The UI stays responsive with a live progress bar and instant cancellation.',
      'feat.f1.p1': 'Layer-by-layer progress',
      'feat.f1.p2': 'Instant cancel',
      'feat.f1.p3': 'True rounded-rectangle extrusion math',
      'feat.f2.title': 'Smart Organic Tree Supports',
      'feat.f2.desc': 'Detects real overhangs per triangle, curves trunks around walls with XY keepout clearance, and generates dense interface roofs for effortless removal.',
      'feat.f3.title': 'One-click Auto-Orient & Bed Fit',
      'feat.f3.desc': 'Evaluates physical stability and support area across orientations to maximize bed adhesion, minimize supports, and center parts inside the build plate.',
      'feat.f4.title': 'Hybrid GPU + Pixel-Exact Z-Buffer 3D Engine',
      'feat.f4.desc': 'Renders directly on the GPU for silky-smooth orbiting and zooming, then locks into a cached pixel-exact Z-buffer with zero missing triangles.',
      'feat.f5.title': 'Calibration suite, .3MF projects & 140+ process settings',
      'feat.f5.desc': 'Generate temperature towers, flow passes, Pressure Advance, retraction, and max volumetric speed tests. Save full <strong>.3MF</strong> projects, import presets from <strong>OrcaSlicer / PrusaSlicer / Bambu Studio</strong> with per-parameter selection, and export G-code with <strong>PNG / ColPic v3 thumbnails</strong> and lookahead time estimation.',
      'feat.f5.p4': 'Millimeter side rulers',
      'gal.tag': 'Real application screenshots',
      'gal.title': 'A clean, technical workspace free of distractions',
      'gal.sub': 'Click any screenshot to inspect every detail full-screen.',
      'gal.g0.title': 'Smart Start Screen',
      'gal.g0.desc': 'Quick access to STL/3MF/OBJ import, persistent recent history, and 6 live 3D-rendered calibration models.',
      'gal.g1.title': 'Prepare with Rulers, Favorites & Auto-Orient',
      'gal.g1.desc': 'Front build-plate printer nameplate, toggleable millimeter rulers, Printer Settings dialog, and real-time mesh audit.',
      'gal.g2.title': 'Preview with Tree Supports & G-code Inspector',
      'gal.g2.desc': 'Breakdown by line type, speed, and volumetric flow, animated printhead, and live G-code inspector.',
      'gal.g3.title': 'Decoupled Forge Dark, Solid Dark & Light Themes',
      'gal.g3.desc': 'Switch between Forge Dark, Solid Dark, and Drafting Light or customize the 3D viewport theme independently of the UI.',
      'perf.tag': 'Speed & safety',
      'perf.title': 'Engineered in Rust to be fast and predictable',
      'perf.desc': 'No garbage collector pauses, no memory corruption when opening malformed STL/3MF files, and true per-layer parallelism. Includes a headless CLI mode for automated pipelines.',
      'perf.c1': '✓ Bounds-checked STL (binary & ASCII), 3MF, and OBJ loaders',
      'perf.c2': '✓ Automatic winding repair and Z = 0 bed drop',
      'perf.c3': '✓ Verified rounded-rectangle extrusion physics <code>(w + (π/4 − 1)·h)·h</code>',
      'perf.c4': '✓ Lightweight native binary for Linux, Windows, and macOS (Apple Silicon)',
      'perf.m1.label': 'Parallel slicing (243 layers, benchmark boat)',
      'perf.m1.note': '16 Rayon threads • Simultaneous walls, Gyroid infill, and Tree supports',
      'perf.m2.label': 'Idle 3D viewport (cached Z-buffer)',
      'perf.m2.note': 'Reuses exact texture with zero recompute until camera or layers change',
      'perf.m3.label': 'Mesh parser memory safety',
      'perf.m3.note': 'No buffer overflows or null dereferences on corrupted geometry',
      'eco.tag': 'Built-in databases',
      'eco.title': '114 printers and 155 materials ready out of the box',
      'eco.sub': 'Browse an interactive sample of FerriSlicer’s built-in catalog (with Master-Detail DB management in Settings, pinned favorites, duplicate/reset, and selective import from OrcaSlicer, Bambu Studio, and PrusaSlicer).',
      'eco.tabPrinters': 'Printers (114)',
      'eco.tabFilaments': 'Materials (155)',
      'eco.searchLabel': 'Search printer or material',
      'eco.searchPlaceholder': 'Filter by brand, model, or polymer (e.g. Bambu, Voron, PETG, TPU)...',
      'eco.empty': 'No matches in this preview. FerriSlicer ships with 114 printers and 155 materials built in.',
      'start.tag': 'Linux (AppImage, DEB, RPM, Arch) • Windows • macOS (Apple Silicon)',
      'start.title': 'Start slicing with FerriSlicer today',
      'start.desc': 'Download the package for your OS from GitHub Releases or build directly from source.',
      'start.ctaReleases': 'Download on GitHub Releases',
      'start.ctaRepo': 'GitHub Repository',
      'common.copy': 'Copy',
      'common.copied': 'Copied ✓',
      'footer.copy': 'Pure Rust 3D slicing engine • MIT License • Fast, memory-safe, and crafted for makers.',
      'footer.releases': 'Releases',
      'footer.issues': 'Issues',
      'footer.license': 'MIT License',
      'shots': [
        { title: 'Start Screen', caption: 'Clean Start screen with persistent recent files and 6 live 3D-rendered calibration samples.' },
        { title: 'Prepare + Rulers + Auto-Orient', caption: 'Prepare view with side millimeter rulers, front printer nameplate, Auto-Orient, and mesh audit.' },
        { title: '3D Preview + Tree Supports', caption: 'Preview view with organic tree supports, real Z-buffer occlusion, layer scrubber, and G-code inspector.' },
        { title: 'CAD Light Theme', caption: 'High-contrast CAD Light theme with unified borderless title bar.' }
      ]
    },
    ca: {
      'meta.title': 'FerriSlicer — Laminador 3D ultraràpid en Rust',
      'meta.desc': 'FerriSlicer és un laminador 3D d’escriptori escrit 100% en Rust segur en memòria: laminat paral·lel multifil, suports arbre orgànics, 114 impressores, 155 materials i vista 3D fluida.',
      'nav.features': 'Característiques',
      'nav.screenshots': 'Captures',
      'nav.performance': 'Rendiment',
      'nav.ecosystem': 'Impressores i Materials',
      'nav.start': 'Començar',
      'nav.try': 'Descarregar',
      'theme.auto': 'Auto',
      'theme.dark': 'Fosc',
      'theme.light': 'Clar',
      'hero.badge': '100% Rust natiu • Segur en memòria • Multifil amb Rayon',
      'hero.title': 'Lamina els teus models 3D en <span class="gradient-text">mil·lisegons</span>, sense bloquejos.',
      'hero.lead': '<strong>FerriSlicer</strong> combina un motor paral·lel en Rust, renderitzat híbrid GPU + Z-buffer exacte, suports arbre orgànics sense col·lisions i una interfície neta d’enginyeria llesta per imprimir a la primera.',
      'hero.ctaDownload': 'Descarregar última versió',
      'hero.ctaGithub': 'Veure a GitHub',
      'hero.ctaShots': 'Veure captures reals',
      'hero.ctaCli': 'Ordres i CLI',
      'hero.zoomHint': 'Clic per ampliar',
      'metrics.slice': 'Laminat 243 capes',
      'metrics.printers': 'Impressores 3D',
      'metrics.filaments': 'Filaments',
      'metrics.params': 'Paràmetres',
      'tabs.preview': 'Preview 3D',
      'tabs.prepare': 'Prepare + Regles',
      'tabs.start': 'Inici',
      'tabs.light': 'Tema Clar',
      'feat.tag': 'Arquitectura moderna',
      'feat.title': 'Tot el que necessites per laminar amb precisió',
      'feat.sub': 'Dissenyat des de zero en Rust per eliminar tancaments inesperats, congelacions d’interfície i menús confusos.',
      'feat.f1.title': 'Laminat paral·lel asíncron sense congelacions',
      'feat.f1.desc': 'Cada capa es processa en paral·lel a tots els nuclis de la CPU mitjançant <strong>Rayon</strong> en un fil secundari. Mentre lamina, la interfície continua fluida amb barra de progrés en temps real i cancel·lació immediata.',
      'feat.f1.p1': 'Progrés capa a capa',
      'feat.f1.p2': 'Cancel·lació immediata',
      'feat.f1.p3': 'Fórmules reals d’extrusió arrodonida',
      'feat.f2.title': 'Suports Arbre Orgànics intel·ligents',
      'feat.f2.desc': 'Detecta voladissos reals triangle a triangle, envolta la peça sense travessar parets i crea sostres d’interfície densos per retirar-los netament.',
      'feat.f3.title': 'Auto-Orient i recol·locació en un clic',
      'feat.f3.desc': 'Avalua automàticament l’estabilitat física i les cares de suport de la peça per maximitzar l’adhesió al llit, minimitzar suports i centrar-la al plat.',
      'feat.f4.title': 'Motor 3D híbrid GPU + Z-Buffer exacte',
      'feat.f4.desc': 'En rotar o fer zoom renderitza directament a la GPU amb màxima fluïdesa; en deixar anar el ratolí fixa una vista Z-buffer exacta sense forats en STLs complexos.',
      'feat.f5.title': 'Suite de calibratge, projectes .3MF i 140+ paràmetres',
      'feat.f5.desc': 'Genera torres de temperatura, flux, Pressure Advance, retracció i velocitat volumètrica. Desa projectes <strong>.3MF</strong> complets, importa perfils d’<strong>OrcaSlicer / PrusaSlicer / Bambu Studio</strong> amb selecció per paràmetre i exporta G-code amb <strong>miniatures PNG / ColPic v3</strong> i estimació lookahead.',
      'feat.f5.p4': 'Regles laterals en mm',
      'gal.tag': 'Captures reals de l’aplicació',
      'gal.title': 'Un espai de treball net, tècnic i sense distraccions',
      'gal.sub': 'Fes clic a qualsevol captura per inspeccionar cada detall a pantalla completa.',
      'gal.g0.title': 'Pantalla d’inici intel·ligent',
      'gal.g0.desc': 'Accés ràpid per obrir arxius STL/3MF/OBJ, historial recent i 6 peces de calibratge llestes per provar.',
      'gal.g1.title': 'Prepare amb regles, favorits i Auto-Orient',
      'gal.g1.desc': 'Cartell frontal amb la teva impressora i nom del plat, regles mil·limètriques activables, ajustos de màquina i auditoria de malla.',
      'gal.g2.title': 'Preview amb suports arbre i G-code',
      'gal.g2.desc': 'Desglossament per tipus de línia, flux volumètric i velocitat, capçal animat i inspector de G-code en viu.',
      'gal.g3.title': 'Temes Forge Dark, Solid Dark i Clar desacoblats',
      'gal.g3.desc': 'Alterna entre Forge Dark, Solid Dark i Drafting Light o personalitza el fons del visor 3D independentment de la interfície.',
      'perf.tag': 'Velocitat i seguretat',
      'perf.title': 'Dissenyat en Rust per ser ràpid i predictible',
      'perf.desc': 'Sense pauses de recol·lector d’escombraries, sense corrupcions de memòria en obrir arxius STL/3MF danyats i amb paral·lelisme real per capa. Inclou mode CLI headless per automatitzar laminats.',
      'perf.c1': '✓ Càrrega segura d’STL (binari i ASCII), 3MF i OBJ amb comprovació de límits',
      'perf.c2': '✓ Reparació automàtica de normals i suport al llit Z = 0',
      'perf.c3': '✓ Física d’extrusió amb secció arrodonida <code>(w + (π/4 − 1)·h)·h</code>',
      'perf.c4': '✓ Binari natiu lleuger per a Linux, Windows i macOS (Apple Silicon)',
      'perf.m1.label': 'Laminat paral·lel (243 capes, vaixell benchmark)',
      'perf.m1.note': '16 fils amb Rayon • Càlcul simultani de parets, farcit Gyroid i suports arbre',
      'perf.m2.label': 'Vista 3D en repòs (memòria cau Z-buffer)',
      'perf.m2.note': 'Reutilitza la textura exacta sense recalcular fins que mous la càmera o les capes',
      'perf.m3.label': 'Seguretat de memòria en càrrega de malles',
      'perf.m3.note': 'Sense desbordaments de memòria ni punters nuls en arxius corruptes',
      'eco.tag': 'Bases de dades integrades',
      'eco.title': '114 impressores i 155 materials llestos per fer servir',
      'eco.sub': 'Explora una mostra interactiva del catàleg integrat a FerriSlicer (amb gestor Mestre-Detall a Configuració, favorits persistents, duplicat/reset i importació selectiva des d’OrcaSlicer, Bambu Studio i PrusaSlicer).',
      'eco.tabPrinters': 'Impressores (114)',
      'eco.tabFilaments': 'Materials (155)',
      'eco.searchLabel': 'Cercar impressora o material',
      'eco.searchPlaceholder': 'Filtra per marca, model o polímer (ex. Bambu, Voron, PETG, TPU)...',
      'eco.empty': 'Cap coincidència a la mostra. FerriSlicer inclou 114 impressores i 155 materials complets.',
      'start.tag': 'Linux (AppImage, DEB, RPM, Arch) • Windows • macOS (Apple Silicon)',
      'start.title': 'Comença a laminar amb FerriSlicer avui',
      'start.desc': 'Descarrega el paquet per al teu sistema des de GitHub Releases o compila’l directament des del codi font.',
      'start.ctaReleases': 'Descarregar a GitHub Releases',
      'start.ctaRepo': 'Repositori GitHub',
      'common.copy': 'Copiar',
      'common.copied': 'Copiat ✓',
      'footer.copy': 'Motor de laminat 3D en Rust pur • Llicència MIT • Ràpid, segur en memòria i pensat per a creadors.',
      'footer.releases': 'Descàrregues',
      'footer.issues': 'Incidències',
      'footer.license': 'Llicència MIT',
      'shots': [
        { title: 'Pantalla d’inici', caption: 'Pantalla d’inici neta amb historial recent i 6 models de calibratge renderitzats en 3D en viu.' },
        { title: 'Prepare + Regles + Auto-Orient', caption: 'Vista Prepare amb regles mil·limètriques laterals, cartell frontal d’impressora, Auto-Orient i auditoria de malla.' },
        { title: 'Preview 3D + Suports Arbre', caption: 'Vista Preview amb suports arbre orgànics, oclusió Z-buffer real, lliscador de capes i inspector de G-code.' },
        { title: 'Tema Clar CAD', caption: 'Tema Clar d’enginyeria CAD amb alt contrast i barra de finestra unificada.' }
      ]
    }
  };

  const shotFiles = [
    'assets/shot-start.png',
    'assets/shot-prepare.png',
    'assets/shot-preview.png',
    'assets/shot-light.png'
  ];

  function detectInitialLang() {
    const saved = localStorage.getItem(LANG_KEY);
    if (saved && I18N[saved]) return saved;
    const nav = (navigator.language || 'es').toLowerCase();
    if (nav.startsWith('ca')) return 'ca';
    if (nav.startsWith('en')) return 'en';
    return 'es';
  }

  let currentLang = detectInitialLang();
  const t = (key) => (I18N[currentLang] && I18N[currentLang][key]) || I18N.es[key] || key;

  // 1. 3-state color-scheme toggle (Auto / Dark / Light) synced with <meta name="color-scheme">
  const metaScheme = document.querySelector('meta[name="color-scheme"]');
  const themeBtn = document.getElementById('theme-toggle');
  const themeIcon = document.getElementById('theme-icon');
  const themeLabel = document.getElementById('theme-label');
  const THEME_KEY = 'ferrislicer-theme';
  const states = ['dark', 'light', 'auto'];
  let currentTheme = localStorage.getItem(THEME_KEY) || 'dark';
  if (!states.includes(currentTheme)) currentTheme = 'dark';

  function applyTheme(state) {
    if (state === 'dark' || state === 'light') {
      metaScheme.setAttribute('content', state);
      localStorage.setItem(THEME_KEY, state);
    } else {
      metaScheme.setAttribute('content', 'light dark');
      localStorage.removeItem(THEME_KEY);
    }
    const icons = { auto: '◐', dark: '☾', light: '☀' };
    if (themeIcon) themeIcon.textContent = icons[state] || '◐';
    if (themeLabel) themeLabel.textContent = t(`theme.${state}`);
  }

  themeBtn?.addEventListener('click', () => {
    currentTheme = states[(states.indexOf(currentTheme) + 1) % states.length];
    applyTheme(currentTheme);
  });

  // 2. Hero interactive screenshot tabs + Lightbox (<dialog>)
  const heroImg = document.getElementById('hero-shot-img');
  const heroCaption = document.getElementById('hero-shot-caption');
  const heroZoomBtn = document.getElementById('hero-zoom-btn');
  let activeHeroShotIndex = 2;

  function updateHeroShot(idx) {
    activeHeroShotIndex = idx;
    const meta = I18N[currentLang].shots[idx];
    if (heroImg) {
      heroImg.src = shotFiles[idx];
      heroImg.alt = `FerriSlicer — ${meta.title}`;
    }
    if (heroCaption) heroCaption.textContent = meta.caption;
  }

  document.querySelectorAll('.tab-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('.tab-btn').forEach((b) => {
        b.classList.remove('active');
        b.setAttribute('aria-selected', 'false');
      });
      btn.classList.add('active');
      btn.setAttribute('aria-selected', 'true');
      updateHeroShot(Number(btn.dataset.shotIndex));
    });
  });

  const lightbox = document.getElementById('lightbox');
  const lbImg = document.getElementById('lightbox-img');
  const lbTitle = document.getElementById('lightbox-title');
  const lbCaption = document.getElementById('lightbox-caption');
  let lbIndex = 0;

  function openLightbox(index) {
    lbIndex = (index + shotFiles.length) % shotFiles.length;
    const item = I18N[currentLang].shots[lbIndex];
    if (lbImg) {
      lbImg.src = shotFiles[lbIndex];
      lbImg.alt = item.title;
    }
    if (lbTitle) lbTitle.textContent = `FerriSlicer — ${item.title}`;
    if (lbCaption) lbCaption.textContent = item.caption;
    if (lightbox && !lightbox.open) lightbox.showModal();
  }

  heroZoomBtn?.addEventListener('click', () => openLightbox(activeHeroShotIndex));
  document.querySelectorAll('[data-lightbox-index]').forEach((btn) => {
    btn.addEventListener('click', () => openLightbox(Number(btn.dataset.lightboxIndex)));
  });

  document.getElementById('lb-prev')?.addEventListener('click', () => openLightbox(lbIndex - 1));
  document.getElementById('lb-next')?.addEventListener('click', () => openLightbox(lbIndex + 1));
  document.getElementById('lb-close')?.addEventListener('click', () => lightbox?.close());

  lightbox?.addEventListener('click', (e) => {
    if (e.target === lightbox) lightbox.close();
  });

  document.addEventListener('keydown', (e) => {
    if (!lightbox?.open) return;
    if (e.key === 'ArrowLeft') openLightbox(lbIndex - 1);
    if (e.key === 'ArrowRight') openLightbox(lbIndex + 1);
  });

  // 3. Interactive Printer & Filament Explorer
  const samplePrinters = [
    { name: 'Bambu Lab X1-Carbon', meta: '256×256×256 • CoreXY • Bambu' },
    { name: 'Bambu Lab P1S', meta: '256×256×256 • CoreXY • Bambu' },
    { name: 'Bambu Lab A1 Mini', meta: '180×180×180 • Bed Slinger • Bambu' },
    { name: 'Bambu Lab H2D', meta: '350×320×325 • CoreXY • Bambu' },
    { name: 'Prusa CORE One', meta: '250×220×270 • CoreXY • Marlin' },
    { name: 'Prusa MK4S', meta: '250×210×220 • Bed Slinger • Marlin' },
    { name: 'Voron 2.4 R2 350', meta: '350×350×330 • CoreXY • Klipper' },
    { name: 'Voron Trident 300', meta: '300×300×250 • CoreXY • Klipper' },
    { name: 'Creality K2 Plus', meta: '350×350×350 • CoreXY • Klipper' },
    { name: 'Creality K1C', meta: '220×220×250 • CoreXY • Klipper' },
    { name: 'Elegoo Centauri Carbon', meta: '256×256×256 • CoreXY • Klipper' },
    { name: 'QIDI Plus4', meta: '305×305×280 • CoreXY • Klipper' },
    { name: 'Anycubic Kobra S1', meta: '250×250×250 • CoreXY • Klipper' },
    { name: 'Sovol SV08', meta: '350×350×345 • CoreXY • Klipper' },
    { name: 'Flsun S1', meta: '320×320×430 • Delta • Klipper' },
    { name: 'RatRig V-Core 4 400', meta: '400×400×400 • CoreXY • Klipper' }
  ];

  const sampleFilaments = [
    { name: 'Bambu PLA Basic', meta: 'PLA • 220°C / 55°C • 21 mm³/s', color: '#38bdf8' },
    { name: 'Bambu PETG HF', meta: 'PETG • 240°C / 70°C • 21 mm³/s', color: '#10b981' },
    { name: 'Bambu PAHT-CF', meta: 'PA-CF • 290°C / 100°C • 11 mm³/s', color: '#475569' },
    { name: 'Bambu PPS-CF', meta: 'PPS-CF • 325°C / 115°C • 8 mm³/s', color: '#334155' },
    { name: 'Polymaker PolyTerra PLA', meta: 'PLA • 210°C / 55°C • 16 mm³/s', color: '#34d399' },
    { name: 'Polymaker PolyLite ASA', meta: 'ASA • 260°C / 100°C • 17 mm³/s', color: '#f43f5e' },
    { name: 'Polymaker PA12-CF', meta: 'PA-CF • 280°C / 90°C • 11 mm³/s', color: '#64748b' },
    { name: 'Prusament PETG', meta: 'PETG • 245°C / 80°C • 13 mm³/s', color: '#ea580c' },
    { name: 'eSUN PLA+ High Speed', meta: 'PLA • 220°C / 60°C • 24 mm³/s', color: '#60a5fa' },
    { name: 'eSUN ABS+', meta: 'ABS • 255°C / 100°C • 16 mm³/s', color: '#f59e0b' },
    { name: 'Sunlu Rapid PETG', meta: 'PETG • 240°C / 75°C • 18 mm³/s', color: '#2dd4bf' },
    { name: 'NinjaTek NinjaFlex 85A', meta: 'TPU • 230°C / 45°C • 2.5 mm³/s', color: '#c084fc' },
    { name: 'Sakata 3D PLA 850', meta: 'PLA • 210°C / 60°C • 19 mm³/s', color: '#38bdf8' },
    { name: 'Smartfil EP (PETG)', meta: 'PETG • 240°C / 75°C • 14 mm³/s', color: '#10b981' },
    { name: 'Creality Hyper PLA', meta: 'PLA • 220°C / 55°C • 25 mm³/s', color: '#3b82f6' },
    { name: 'Generic TPU 95A', meta: 'TPU • 225°C / 45°C • 3.6 mm³/s', color: '#a855f7' }
  ];

  let activeDb = 'printers';
  const dbGrid = document.getElementById('db-results');
  const dbSearch = document.getElementById('db-search');

  function renderDb() {
    if (!dbGrid) return;
    const q = (dbSearch?.value || '').trim().toLowerCase();
    const list = activeDb === 'printers' ? samplePrinters : sampleFilaments;
    const filtered = list.filter((item) =>
      `${item.name} ${item.meta}`.toLowerCase().includes(q)
    );
    dbGrid.textContent = '';
    if (filtered.length === 0) {
      const empty = document.createElement('p');
      empty.textContent = t('eco.empty');
      empty.style.color = 'var(--text-soft)';
      dbGrid.appendChild(empty);
      return;
    }
    filtered.forEach((item) => {
      const card = document.createElement('div');
      card.className = 'db-item';
      const title = document.createElement('div');
      title.className = 'db-item-title';
      if (item.color) {
        const dot = document.createElement('span');
        dot.className = 'swatch';
        dot.style.background = item.color;
        title.appendChild(dot);
      }
      const nameSpan = document.createElement('span');
      nameSpan.textContent = item.name;
      title.appendChild(nameSpan);

      const meta = document.createElement('div');
      meta.className = 'db-item-meta';
      meta.textContent = item.meta;

      card.append(title, meta);
      dbGrid.appendChild(card);
    });
  }

  document.querySelectorAll('.seg-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('.seg-btn').forEach((b) => {
        b.classList.remove('active');
        b.setAttribute('aria-selected', 'false');
      });
      btn.classList.add('active');
      btn.setAttribute('aria-selected', 'true');
      activeDb = btn.dataset.db;
      renderDb();
    });
  });
  dbSearch?.addEventListener('input', renderDb);

  // Apply language across the entire document
  function applyLanguage(lang) {
    if (!I18N[lang]) return;
    currentLang = lang;
    localStorage.setItem(LANG_KEY, lang);
    document.documentElement.lang = lang;
    document.title = t('meta.title');
    const descMeta = document.querySelector('meta[name="description"]');
    if (descMeta) descMeta.setAttribute('content', t('meta.desc'));

    document.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll('[data-i18n-html]').forEach((el) => {
      el.innerHTML = t(el.dataset.i18nHtml);
    });
    document.querySelectorAll('[data-i18n-placeholder]').forEach((el) => {
      el.setAttribute('placeholder', t(el.dataset.i18nPlaceholder));
    });
    document.querySelectorAll('.lang-btn').forEach((btn) => {
      const active = btn.dataset.lang === lang;
      btn.classList.toggle('active', active);
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    });

    applyTheme(currentTheme);
    updateHeroShot(activeHeroShotIndex);
    renderDb();
  }

  document.querySelectorAll('.lang-btn').forEach((btn) => {
    btn.addEventListener('click', () => applyLanguage(btn.dataset.lang));
  });

  // 4. Copy CLI command buttons
  document.querySelectorAll('.copy-btn').forEach((btn) => {
    btn.addEventListener('click', async () => {
      const text = btn.dataset.copy || '';
      try {
        await navigator.clipboard.writeText(text);
        btn.textContent = t('common.copied');
        setTimeout(() => {
          btn.textContent = t('common.copy');
        }, 1600);
      } catch {
        btn.textContent = t('common.copy');
      }
    });
  });

  // 5. Scroll reveal animations
  const revealEls = document.querySelectorAll('.reveal');
  if ('IntersectionObserver' in window && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12 }
    );
    revealEls.forEach((el) => observer.observe(el));
  } else {
    revealEls.forEach((el) => el.classList.add('is-visible'));
  }

  // Initialize language & UI
  applyLanguage(currentLang);
})();
