# Texto de la interfaz de AlbumCraft, en español.

language-name = Español

## Shared buttons and words

button-ok = Aceptar
button-cancel = Cancelar
button-close = Cerrar
button-remove = Quitar
button-save = Guardar
add-folder = Añadir carpeta…
scan-again = Analizar de nuevo

## Settings dialog

settings-title = Ajustes
settings-saved-note = Los cambios se guardan sobre la marcha.

settings-section-interface = Interfaz
settings-section-folders = Carpetas
settings-section-editing = Edición
settings-section-slideshow = Presentación
settings-section-export = Exportación
settings-section-maps = Mapas
settings-section-storage = Almacenamiento
settings-section-ai = Funciones de IA

## Settings > Interface

settings-language = Idioma
settings-language-system = Igual que el sistema ({ $language })
settings-language-note = Se pueden añadir más idiomas como archivos de traducción; consulte i18n/ en el código fuente.
settings-theme = Tema
theme-system = Igual que el sistema
settings-style = Estilo
style-calm = Sobrio
style-bright = Luminoso
settings-style-note = Luminoso añade degradados e iconos en color.
theme-light = Claro
theme-dark = Oscuro

## Dialogs (src/dialogs.rs)

dialog-new-album = Álbum nuevo
dialog-rename-album = Cambiar el nombre del álbum
dialog-tags = Etiquetas y personas
dialog-gallery = Galería web
dialog-movie = Película
dialog-about = Acerca de AlbumCraft
dialog-online-maps = Mapas
dialog-faces = Caras
dialog-print-review = Revisión
dialog-trash = Mover a la papelera

new-album-name = Nombre del álbum:
new-album-adds = { $n ->
    [one] Se añadirá la foto seleccionada.
   *[other] Se añadirán las { $n } fotos seleccionadas.
}
new-album-create = Crear
rename-album-rename = Cambiar nombre

tags-people = Personas:
tags-intro = { $n ->
    [one] Etiquetas de la foto seleccionada. Los cambios se aplican al momento.
   *[other] Etiquetas de las { $n } fotos seleccionadas. Los cambios se aplican al momento.
}
tags-type = Escriba una etiqueta, o varias separadas por comas
tags-library = Sus etiquetas (un clic la pone o la quita):
tags-none-yet = Aún no hay etiquetas.
tags-chip-remove = { $n ->
    [one] Clic para quitarla ({ $n } foto la tiene)
   *[other] Clic para quitarla ({ $n } fotos la tienen)
}
tags-chip-some = { $n ->
    [one] Solo algunas la tienen: clic para ponerla en todas ({ $n } foto la tiene)
   *[other] Solo algunas la tienen: clic para ponerla en todas ({ $n } fotos la tienen)
}
tags-chip-add = { $n ->
    [one] Clic para añadirla ({ $n } foto la tiene)
   *[other] Clic para añadirla ({ $n } fotos la tienen)
}
tags-more = +{ $n } más: escriba para encontrarlas
tags-filter = Buscar una etiqueta…
tags-manage = Gestionar etiquetas…
tags-manage-title = Gestionar etiquetas
tags-manage-intro = Elija una etiqueta a la izquierda para cambiarle el nombre, unirla con otra, ponerla bajo otra etiqueta o eliminarla.
tags-manage-note = Una etiqueta muestra también las fotos de las etiquetas que tiene debajo. Los cambios se aplican al momento.
tags-new = Nueva etiqueta
tags-create = Crear
tags-create-hint = Una etiqueta que aún no tiene ninguna foto, por ejemplo un grupo para poner otras debajo
tags-count = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}
tags-count-under = { $n ->
    [one] { $n } foto, { $total } con las etiquetas de debajo
   *[other] { $n } fotos, { $total } con las etiquetas de debajo
}
tags-name = Nombre
tags-rename = Cambiar nombre
tags-merge = Unir
tags-merge-note = { $tag } ya existe: las dos pasan a ser una sola etiqueta.
tags-merge-into = Unir con
tags-merge-hint = Las fotos con { $tag } reciben en su lugar la etiqueta elegida
tags-choose = Elegir una etiqueta…
tags-under = Debajo de
tags-top = (nivel superior)
tags-show = Ver las fotos
tags-delete = Eliminar etiqueta
tags-delete-hint = { $n ->
    [one] La quita de { $n } foto; las etiquetas de debajo suben
   *[other] La quita de { $n } fotos; las etiquetas de debajo suben
}
tags-renamed = { $from } se llama ahora { $to }
tags-merged = { $from } unida con { $to }
tags-moved = { $tag } movida
tags-deleted = { $n ->
    [one] { $tag } quitada de { $n } foto
   *[other] { $tag } quitada de { $n } fotos
}
button-done = Hecho
info-all-tags = Todas las etiquetas…
info-all-tags-hint = La ventana Etiquetas, con todas las etiquetas de la biblioteca
menu-manage-tags = Gestionar etiquetas…
bar-tags = Etiquetas
bar-tags-hint = Sus etiquetas: un clic muestra las fotos de una etiqueta
tags-add = Añadir
tags-proposed = Propuestas:
tags-proposed-hint = Añadir esta etiqueta (clic derecho: no corresponde)
tags-not-this = No es «{ $tag }»: no proponerla aquí

gallery-intro = { $n ->
    [one] Una página web con una foto y sus retoques, que se puede ver en cualquier navegador o subir a un alojamiento web.
   *[other] Una página web con { $n } fotos y sus retoques, que se puede ver en cualquier navegador o subir a un alojamiento web.
}
gallery-title = Título:
gallery-theme = Tema:
gallery-layout = Disposición:
gallery-size = Tamaño de las fotos:
gallery-size-medium = Mediano (1280 píxeles, archivos ligeros)
gallery-size-large = Grande (2048 píxeles, para pantallas grandes)
gallery-captions = Mostrar los pies de foto
gallery-make = Elegir la carpeta y crear…



# $fade and $motion are "yes" or "no"
movie-intro = { $n ->
    [one] Un vídeo de una foto como en la presentación: { $seconds } s
   *[other] Un vídeo de { $n } fotos como en la presentación: { $seconds } s cada una
}{ $fade ->
    [yes] , con fundidos
   *[no] {""}
}{ $motion ->
    [yes] , con paneo y zoom
   *[no] {""}
}.
movie-length = Duración: unos { $seconds } s. Cambie los tiempos y los efectos en la barra de la presentación o en Ajustes.
movie-music = Música
movie-other-music = Otra música…
movie-add-music = Añadir música…
movie-no-ffmpeg = Esta versión de AlbumCraft se compiló sin compatibilidad con vídeo, así que no puede hacer películas.
movie-make = Elegir el archivo y crear…
movie-preview = Vista previa como presentación

# $count is $n written with thousands separators; $size is like "12.5 MB"
trash-question = { $n ->
    [one] ¿Mover a la papelera la foto rechazada ({ $size })?
   *[other] ¿Mover a la papelera las { $count } fotos rechazadas ({ $size })?
}
trash-explain = Los archivos se quitan de sus carpetas. Puede recuperarlos de la papelera del sistema mientras no se vacíe.
trash-move = Mover a la papelera

print-review-remove = Quitar estas fotos
print-review-print = Imprimir de todos modos

about-text = Un organizador de fotos para el ordenador: explore sus carpetas de fotos, cree álbumes, elija, rechace y puntúe sus fotos, corríjalas y retóquelas, y lance presentaciones.
about-edits = Los retoques nunca modifican sus archivos originales; se aplican cuando ve o exporta una foto.
about-credits = Mapa integrado: Natural Earth (dominio público). Lista de ciudades: GeoNames (CC BY 4.0). Mapas en línea: © colaboradores de OpenStreetMap (ODbL).

first-start-title = Bienvenido a AlbumCraft
first-start-intro = Elija dónde están sus fotos y dónde guardar sus notas. No se lee nada antes de pulsar Empezar, y podrá cambiar ambas cosas más tarde en Ajustes.
first-start-library-there = En esta carpeta ya hay una biblioteca de AlbumCraft. Se abrirá con las carpetas y notas guardadas en ella.
first-start-start = Empezar

online-maps-question = ¿Mostrar mapas detallados desde Internet?
online-maps-what = AlbumCraft puede mostrar dónde se tomaron sus fotos. Con los mapas en línea, descarga planos de OpenStreetMap y puede buscar direcciones cuando indica un lugar.
online-maps-privacy = Sus fotos y sus ubicaciones nunca se envían. Los servidores de mapas ven su dirección de Internet, las zonas que mira y los lugares que busca.
online-maps-offline = Sin los mapas en línea, AlbumCraft usa su mapamundi y su lista de ciudades integrados, y no se conecta a Internet.
online-maps-later = Puede cambiarlo más tarde en el mapa o en Ajustes (menú principal): Mapas.
online-maps-use = Usar los mapas en línea
online-maps-builtin = Solo el mapa integrado
faces-question = ¿Encontrar a las personas de sus fotos?
faces-what = AlbumCraft puede encontrar las caras de sus fotos y agruparlas por persona, para que solo tenga que dar nombre a cada grupo.
faces-privacy = Todo ocurre en este ordenador: no se envía ninguna foto ni ninguna cara, y lo que describe las caras no se guarda en el archivo de la biblioteca ni en las copias exportadas.
faces-download = Hace falta descargar { $size } (el reconocedor de caras); después la biblioteca se analiza en segundo plano.
faces-later = Puede cambiarlo más tarde en Ajustes (menú principal): Funciones de IA.
faces-yes = Encontrar caras
faces-not-now = Ahora no

## Notices at the bottom of the window

notice-undo = Deshacer
notice-show = Mostrar en la carpeta
notice-close = Cerrar este mensaje
notice-no-file-manager = No se pudo abrir el administrador de archivos: { $error }

## Settings dialog sections (src/settings_view.rs)

count-pictures = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}

settings-bar = Barra en la parte inferior de la biblioteca
settings-bar-compact = Compacta: una sola línea, visible cuando hay fotos seleccionadas
settings-bar-tray = Bandeja: miniaturas de las fotos seleccionadas y botones grandes
settings-bar-note = En la barra compacta, los botones pierden su nombre cuando la ventana es estrecha. Si los botones no caben, la barra se desplaza hacia un lado.
settings-scroll = Barra de desplazamiento de la biblioteca
settings-scroll-position = Posición: el lugar del control es el lugar en la biblioteca
settings-scroll-speed = Velocidad: el control queda en el centro; cuanto más lo arrastras hacia arriba o abajo, más rápido se desplaza la biblioteca
settings-scroll-note = El control siempre es lo bastante alto para agarrarlo. En el modo Velocidad vuelve al centro al soltarlo; la rueda y las teclas funcionan como siempre.
settings-thumb-size = Tamaño de las fotos en la biblioteca
settings-updates = Actualizaciones
settings-updates-at-start = Buscar actualizaciones al iniciar AlbumCraft
settings-updates-note = Esta es AlbumCraft { $version }. La búsqueda pregunta a GitHub por la versión más reciente; no se envía nada más. Si hay una, usted decide si instalarla.
settings-updates-check-now = Buscar ahora

settings-folders-intro = La biblioteca muestra las fotos de estas carpetas y sus subcarpetas allí donde están: no se copia ni se mueve nada. Para copiar fotos de una tarjeta de memoria o de una cámara, use Importar.
settings-folders-none = Todavía no hay carpetas: se muestran fotos de ejemplo.
settings-folders-rescan-hint = Buscar ahora las fotos nuevas, modificadas y eliminadas
folders-title = Carpetas de la biblioteca
folders-intro = Elija qué carpetas y subcarpetas muestra la biblioteca.
folders-safe = Tus archivos se quedan donde están: no se copia, mueve ni borra nada.
folders-reading = Leyendo las carpetas…
folders-search = Buscar una carpeta
folders-truncated = Hay demasiadas carpetas: solo se muestran las 20 000 primeras.
folders-legend-on = Mostrada
folders-legend-partial = Mostrada en parte
folders-legend-off = Excluida
folders-summary = { $roots ->
    [one] 1 carpeta de biblioteca
   *[other] { $roots } carpetas de biblioteca
} · { $out ->
    [0] nada excluido
    [one] 1 subcarpeta excluida
   *[other] { $out } subcarpetas excluidas
}
folders-note = Una carpeta desmarcada no se muestra en la biblioteca, con todo lo que contiene; tus notas sobre sus fotos se conservan. Las subcarpetas nuevas siguen la elección de la carpeta que las contiene.
folders-reread-hint = Volver a leer las carpetas del disco
folders-save = Guardar
folders-saved = Se cambiaron las carpetas de la biblioteca.
folders-root-on-hint = Desmarcar para quitar esta carpeta de la biblioteca
folders-root-off-hint = Marcar para mantener esta carpeta en la biblioteca
folders-on-hint = Desmarcar para excluir esta carpeta de la biblioteca, con todo lo que contiene
folders-off-hint = Marcar para mostrar esta carpeta en la biblioteca
folders-badge-removed = Quitada
folders-badge-off = Excluida
settings-folders-left-out = { $n ->
    [one] 1 subcarpeta está excluida.
   *[other] { $n } subcarpetas están excluidas.
}
settings-folders-manage = Elegir carpetas…
settings-folders-manage-hint = Añadir carpetas a la biblioteca y marcar las subcarpetas que se muestran
hot-title = Carpeta vigilada
hot-intro = Una carpeta vigilada para las fotos nuevas, por ejemplo aquella donde una cámara conectada guarda sus tomas: aparecen en la biblioteca en cuanto se escriben.
hot-watch = Vigilar la carpeta
hot-none = Ninguna carpeta elegida.
hot-choose = Elegir…
hot-choose-title = Elegir la carpeta vigilada
hot-show = Abrir cada foto nueva
hot-show-hint = Mostrar la foto más reciente en el visor en cuanto llega
hot-added-to-library = Se añadió { $path } a la biblioteca.
hot-left-out = Esa carpeta está excluida de la biblioteca: márcala primero en Elegir carpetas….
hot-new = { $n ->
    [one] Foto nueva: { $name }
   *[other] { $n } fotos nuevas, la última { $name }
}

settings-edit-opens = La pestaña Editar se abre en
settings-edit-basic = Básico: correcciones con un clic y herramientas
settings-edit-advanced = Avanzado: los deslizadores
settings-info-panel = Panel de información
settings-info-show = Mostrar el panel de información en el editor (I)

settings-timing = Tiempos
settings-next-after = Foto siguiente después de
settings-note-paused = La barra espaciadora pausa la presentación; ← y → permiten navegar.
settings-note-manual = Cada foto se queda en pantalla hasta que pase a la siguiente con → o con los botones. El visor a pantalla completa (F11) sigue avanzando solo.
settings-effects = Efectos
settings-fade = Fundido entre las fotos
settings-motion = Paneo y zoom lentos
settings-motion-subtle = Sutil
settings-motion-medium = Medio
settings-captions = Mostrar los pies de foto
settings-viewer-note = El visor a pantalla completa (F11 en el editor) siempre empieza sin fundido ni paneo y zoom.
settings-music = Música
settings-music-play = Reproducir música durante las presentaciones
settings-music-another = Elegir otra…
settings-music-choose = Elegir música…
settings-movies-note = Las películas hechas con fotos también usan estos ajustes.

settings-export-note = Con lo que empieza la vista Exportar.
settings-export-size = Tamaño de las fotos
settings-export-quality = Calidad JPEG
settings-export-info = Información en las copias
settings-export-gps = Incluir el lugar de la toma (GPS)
settings-export-gps-hint = Desactívelo antes de compartir fotos si no quiere que otros vean el lugar.
settings-export-exif = Incluir los datos de la cámara (EXIF)
settings-export-exif-hint = Cámara, objetivo, exposición y fecha de la toma, copiados del archivo original. El lugar sigue el ajuste anterior.
settings-creator = Autor
settings-creator-hint = Su nombre
settings-copyright = Derechos de autor
settings-copyright-hint = © Su nombre
settings-credit-note = Se escriben en cada copia (EXIF), en lugar de los del original. Las copias enviadas por correo también siguen estos ajustes. La firma o el logotipo se elige en la vista Exportar.

settings-maps-online = Mapas en línea
settings-maps-use = Usar los mapas en línea (OpenStreetMap)
settings-maps-note = Planos detallados y búsqueda de direcciones. Sus fotos y sus ubicaciones nunca se envían; los servidores de mapas ven su dirección de Internet, las zonas que mira y los lugares que busca. Desactivado: solo el mapamundi y la lista de ciudades integrados, y ninguna conexión a Internet.
settings-maps-tiles = Teselas de mapa descargadas
settings-maps-tiles-after = Las teselas de mapa se descargan de nuevo cuando hace falta.

settings-notes = Sus notas
settings-notes-note = Las notas, pies de foto, etiquetas, retoques y álbumes se guardan en un solo archivo; sus archivos de fotos nunca se modifican.
settings-library-change = Cambiar de carpeta…
settings-library-change-hint = Guardar el archivo de la biblioteca en otra carpeta, por ejemplo junto a sus fotos
settings-library-default = Volver a la carpeta predeterminada
settings-library-default-hint = Guardar de nuevo el archivo de la biblioteca en la carpeta de AlbumCraft
settings-library-note = En una carpeta que usted elija, el archivo se llama albumcraft-library.json. Si esa carpeta ya tiene uno, AlbumCraft ofrece abrirlo.
settings-library-portable = Guárdelo en su carpeta de fotos y ambos seguirán juntos: puede mover esa carpeta, restaurarla de una copia de seguridad o abrirla en otro ordenador, y AlbumCraft vuelve a encontrar las fotos.
settings-library-moved = La biblioteca se guarda ahora en { $path }
settings-library-move-failed = No se pudo mover la biblioteca: { $error }
settings-library-open-failed = No se pudo abrir esa biblioteca: { $error }
settings-library-opened = Biblioteca abierta desde { $path }
dialog-library-there = Ya hay una biblioteca ahí
library-there-text =
    Esa carpeta ya contiene una biblioteca de AlbumCraft:
    { $path }

    ¿Abrirla en lugar de la actual?
library-there-current = La biblioteca actual se queda como está, en { $path }.
library-there-open = Abrir esa biblioteca
settings-thumbs = Miniaturas
settings-thumbs-after = Las miniaturas se rehacen a partir de las fotos cuando hace falta (más lento durante un rato).
cache-on-disk = { $size } en el disco
cache-measuring = Midiendo…
cache-empty = Vaciar

settings-ai-soon = Todavía no disponible. Previsto:
settings-ai-faces = Caras
settings-ai-faces-text = detectar las caras y agruparlas por persona; usted pone nombre a los grupos. Una descarga de unos 10 a 40 MB.
settings-ai-search = Búsqueda inteligente
settings-ai-search-text = encontrar fotos describiéndolas («nieve», «tarta de cumpleaños»). Ligera (inglés, unos 100 MB) o multilingüe (unos 400 MB).
settings-ai-tags = Sugerencias de etiquetas
settings-ai-tags-text = etiquetas propuestas según el contenido de la foto.
settings-ai-intro = Encontrar caras, buscar describiendo una foto, proponer etiquetas. Todo se calcula en este ordenador: ninguna foto, cara ni texto de búsqueda se envía a ninguna parte. Las redes que necesitan estas funciones solo se descargan cuando usted lo pide, desde las versiones publicadas de AlbumCraft.
settings-ai-unavailable = Esta versión de AlbumCraft no puede ejecutar redes: estas funciones no están disponibles en ella.
settings-ai-library-missing = No se encontró junto al programa el archivo { $file } que acompaña a AlbumCraft, por lo que no puede ejecutar redes: estas funciones no están disponibles. Volver a instalar AlbumCraft lo restaura.
settings-ai-networks = Redes
settings-ai-pack-size = { $size }  ·  licencia: { $licence }
settings-ai-remove = Quitar
settings-ai-enable = Usar las funciones de IA
settings-ai-enable-hint = Análisis de la biblioteca en segundo plano, búsqueda inteligente, Más fotos parecidas y etiquetas propuestas
settings-ai-off-note = Las funciones de IA están desactivadas: no se carga ni se ejecuta ninguna red y la biblioteca no se analiza. Las redes descargadas y lo ya encontrado se quedan en este equipo.
settings-ai-other-kept = { $pack } sigue en este equipo ({ $size })
settings-ai-remove-hint = Quitar las redes de este ordenador. Lo que se encontró en sus fotos se conserva.
settings-ai-downloaded = Descargado
settings-ai-downloading = Descargando… (vea la barra de abajo)
settings-ai-download = Descargar
settings-ai-remove-failed = No se pudieron quitar las redes: { $error }
settings-ai-search-uses = La búsqueda inteligente usa
settings-ai-download-task = Descargando { $pack }
settings-ai-analysis = Análisis de la biblioteca
settings-ai-analysis-text = Cada foto se analiza una vez, en segundo plano, cuando AlbumCraft no tiene nada más que hacer. Se detiene al cerrar AlbumCraft y continúa en el siguiente inicio.
settings-ai-progress = { $n ->
    [one] { $done } de { $total } foto analizada
   *[other] { $done } de { $total } fotos analizadas
}
settings-ai-progress-paused = { $n ->
    [one] { $done } de { $total } foto analizada (en pausa)
   *[other] { $done } de { $total } fotos analizadas (en pausa)
}
settings-ai-all-analysed = Todas las fotos están analizadas.
settings-ai-nothing = Nada que analizar: no hay ninguna red descargada.
settings-ai-pause = Pausar el análisis
settings-faces-enable = Encontrar caras y agruparlas por persona
settings-faces-enable-hint = Las caras se encuentran en el análisis en segundo plano; la red Caras las agrupa por persona
settings-faces-privacy = Los datos de las caras se quedan en este ordenador, fuera del archivo de la biblioteca, de los archivos adjuntos y de las copias exportadas.
settings-faces-without-pack = Sin la red Caras, las caras se encuentran pero no se agrupan por persona.
settings-faces-count = Caras encontradas: { $faces }. En un grupo: { $grouped }. Grupos de tres caras o más: { $groups }.

export-size-original = Tamaño original
export-size-very-large = Muy grande (2560 píxeles)
export-size-large = Grande (1600 píxeles)
export-size-small = Pequeño, para correo (800 píxeles)

## Export view (src/export_view.rs)

filter-pictures = Fotos
view-back-editor = Editor
view-back-library = Biblioteca
view-back-hint = Volver (Esc)

export-title = Exportar
export-count-all = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}
export-count-some = { $n } de { $total } fotos
export-select-first = Seleccione primero algunas fotos.
export-logo-unreadable = No se puede leer el logotipo { $path }.
export-task = { $n ->
    [one] Exportando { $n } foto
   *[other] Exportando { $n } fotos
}
export-save-into = Guardar en
export-choose-folder = Elegir carpeta…
export-choose-folder-hint = Elegir la carpeta de las copias
export-safe = No se sobrescribe nada; los originales no se modifican.
export-go = { $n ->
    [one] Exportar { $n } foto
   *[other] Exportar { $n } fotos
}
export-dialog-title = Exportar las fotos a…

export-size = Tamaño
export-size-other = Otro:
export-size-pixels = { " " }píxeles
export-size-note = El lado más largo. Las fotos nunca se amplían.
export-format = Formato
export-format-none = Libre (tamaño abajo)
export-format-note = Cada copia se recorta a esta forma y se ajusta a este tamaño. Arrastre el marco sobre una imagen para elegir lo que se conserva.
export-format-crop = Recortar a la forma
export-format-fit = Ajustar la imagen entera
export-fit-background = Fondo
export-fit-white = Blanco
export-fit-black = Negro
export-fit-custom = Otro color
export-fit-margin = Margen
export-fit-margin-hint = El borde mínimo en cada lado, en porcentaje del lado más corto del formato
export-fit-note = Cada copia conserva la imagen entera, con el color de fondo alrededor, en esta forma y este tamaño.
export-leave-out-or-drag = Arrastre para mover el marco; haga clic para dejar fuera esta imagen
format-youtube-video = Vídeo de YouTube
format-youtube-thumbnail = Miniatura de YouTube
format-instagram-portrait = Instagram vertical
format-instagram-square = Instagram cuadrado
format-instagram-landscape = Instagram horizontal
format-instagram-story = Historia / reel de Instagram
format-tiktok = TikTok
format-facebook-post = Publicación de Facebook
format-x-post = Publicación de X
format-linkedin-post = Publicación de LinkedIn
format-pinterest-pin = Pin de Pinterest
format-screen-full-hd = Pantalla Full HD
format-screen-4k = Pantalla 4K
export-quality = Calidad JPEG

export-signature = Firma
export-signature-on = Añadir una firma o un logotipo
export-sig-text = Texto
export-sig-logo = Imagen (logotipo)
export-logo-other = Otra imagen…
export-logo-choose = Elegir una imagen…
export-logo-dialog = Imagen del logotipo o de la firma
export-logo-note = Un PNG con fondo transparente da el mejor resultado.
export-sig-text-hint = Su nombre, o © Su nombre
export-sig-position = Posición
export-sig-size = Tamaño
export-sig-size-hint = Relativo al lado más corto de la foto
export-sig-opacity = Opacidad
export-sig-colour = Color
export-sig-shadow = Sombra
export-sig-shadow-hint = Un ligero halo para que el texto se lea sobre cualquier foto

export-info = Información en los archivos
export-gps = Lugar de la toma (GPS)
export-gps-hint = Desactívelo antes de compartir fotos si no quiere que otros vean el lugar.
export-exif = Datos de la cámara (EXIF)
export-exif-hint = Cámara, objetivo, exposición y fecha de la toma, copiados del archivo original.
export-creator = Autor
export-creator-hint = Su nombre
export-copyright = Derechos de autor
export-copyright-hint = © Su nombre
export-credit-note = Se escriben en cada copia. La firma, el autor y los derechos de autor se recuerdan para la próxima vez (también en Ajustes, Exportación).

export-left-out = Excluida: haga clic para exportarla también
export-leave-out = Haga clic para excluir esta foto

## Library: top bar, sidebar, grid (src/shell.rs)

nav-all = Todas las fotos
nav-picks = Elegidas
nav-timeline = Cronología
nav-timeline-hint = Todas las imágenes por mes
timeline-year-only = { $year } · mes desconocido
timeline-no-date = Sin fecha
timeline-select = Seleccionar estas imágenes
timeline-set-date = Fijar la fecha…
timeline-scrubber-hint = Haga clic o arrastre para ir a un mes; Mayús+arrastrar muestra solo esas fechas
timeline-scrubber-hide = Ocultar las fechas junto a las fotos
timeline-scrubber-show = Mostrar las fechas junto a las fotos
timeline-range = { $from } – { $to }
timeline-range-hint = Solo las imágenes tomadas entonces. Haga clic para cambiar las fechas.
filter-dates = Fechas
filter-dates-hint = Mostrar solo las imágenes tomadas entre dos fechas
dates-title = Tomadas entre
dates-all = Todas las fechas
dates-none = Ninguna imagen tiene fecha todavía.
dates-hint = Arrastre sobre los meses o haga clic en uno; elija un año (Mayús añade años). Mayús+arrastrar en la franja junto a las imágenes también funciona.
settings-timeline-order = Orden de la cronología
timeline-newest-first = Las más recientes primero
timeline-oldest-first = Las más antiguas primero
nav-places = Lugares
nav-places-hint = Sus fotos en un mapa
nav-albums = Álbumes
nav-people = Personas
nav-folders = Carpetas
nav-tags = Etiquetas
folders-by-year = Por año
folders-as-on-disk = Como en el disco
settings-folder-view = Lista de carpetas
people-hint = Indique las personas desde la barra de selección.
count-people = { $n ->
    [one] 1 persona
   *[other] { $n } personas
}
people-all = Todas las personas
people-unnamed = Persona sin nombre
people-more = { $n ->
    [one] Una persona más…
   *[other] { $n } personas más…
}
people-page-off = Las caras se encuentran y se agrupan por persona cuando se activa la agrupación de caras (Ajustes, menú principal: Funciones de IA).
people-page-count = Con nombre: { $named }. Sin nombre aún: { $unnamed }. Escriba un nombre bajo una cara; un nombre ya dado hace de las dos una sola persona.
people-page-analysing = La biblioteca aún se está analizando: aparecerán más caras y personas.
people-add-name = Añadir un nombre
people-pictures = { $n ->
    [one] 1 foto
   *[other] { $n } fotos
}
people-show-pictures = Ver las fotos
people-merge-question = { $name } ya existe. ¿Es la misma persona?
people-merge-yes = Sí, añadir a { $name }
people-is-it = ¿Es { $name }?
people-yes = Sí
people-no = No
people-merged = Añadido a { $name }
filter-people = Personas
filter-people-any = Con o sin personas
filter-people-with = Con personas
filter-people-portrait = Una persona
filter-people-group = Tres personas o más
filter-people-none = Sin personas
faces-page-title = Caras de { $name }
count-faces = { $n ->
    [one] 1 cara
   *[other] { $n } caras
}
faces-check = Revisar las caras
faces-check-hint = Todas las caras de esta persona, para corregir las que no son suyas
faces-hide = Ocultar
faces-unhide = Volver a mostrar
faces-hide-hint = Desconocidos, transeúntes: fuera de la lista de personas (sus caras siguen agrupadas)
faces-show-hidden = Mostrar los grupos ocultos ({ $n })
faces-same-person = ¿La misma persona que { $name }?
faces-same-person-unnamed = ¿La misma persona que esta?
faces-merge = Sí, una sola persona
faces-move-to = Mover a…
faces-new-person = Una persona nueva
faces-unnamed-n = Persona sin nombre ({ $n } fotos)
faces-not-this-person = { $n ->
    [one] No es esta persona
   *[other] No es esta persona (estas { $n } caras)
}
faces-ignore = { $n ->
    [one] Ignorar esta cara
   *[other] Ignorar estas { $n } caras
}
faces-ignore-hint = Un desconocido, un cartel, una estatua: fuera de los grupos
faces-not-a-face = { $n ->
    [one] No es una cara
   *[other] No son caras ({ $n })
}
faces-corrected = { $n ->
    [one] 1 cara corregida
   *[other] { $n } caras corregidas
}
faces-selected = { $n ->
    [one] 1 cara seleccionada
   *[other] { $n } caras seleccionadas
}
faces-select-all = Seleccionar todo
faces-clear = Quitar
faces-back = Personas
faces-hint = Haga clic en las caras para seleccionarlas, clic derecho para corregir una.
scanning = Buscando fotos…

bar-import = Importar
bar-import-hint = Copiar fotos de una tarjeta de memoria, una cámara o una carpeta a su biblioteca
bar-folders = Carpetas
bar-folders-hint = Las carpetas que se muestran en la biblioteca, donde están (no se copia nada)
bar-size-hint = Tamaño de las fotos
bar-picks-hint = Mostrar solo las fotos elegidas
bar-hide-rejects = Ocultar las fotos rechazadas

sort-name = Nombre de archivo
sort-taken = Fecha de la toma
sort-rating = Puntuación
sort-hint = Orden de las fotos: { $order }

filter-any = Todas
filter-any-no-rejects = Todas, sin las rechazadas
filter-min = { $n }+
filter-min-no-rejects = { $n }+, sin las rechazadas
filter-hint = Filtrar por puntuación; ocultar las fotos rechazadas
filter-any-rating = Todas las puntuaciones
filter-or-more = { $rating } o más

album-rename = Cambiar nombre…
album-delete = Eliminar el álbum
album-show-map = Mostrar en el mapa
album-slideshow = Reproducir como presentación
album-deleted = Se ha eliminado el álbum «{ $name }». Sus fotos no se han modificado.

# smart albums: saved searches that stay up to date
smart-new-title = Nuevo álbum inteligente
smart-rename-title = Cambiar el nombre del álbum inteligente
smart-new-note = Contiene siempre las fotos que coinciden con esta búsqueda:
smart-save-hint = Guardar esta búsqueda como álbum inteligente, que se mantiene al día solo
smart-text = «{ $text }»
smart-no-rejects = Sin las fotos rechazadas
smart-edit = Editar la búsqueda…
smart-edit-hint = Cambiar la búsqueda de este álbum inteligente
smart-editing = Editando la búsqueda de «{ $name }»
smart-update = Actualizar
smart-duplicate = Duplicar
smart-copy-name = { $name } (copia)
smart-to-album = Guardar como álbum normal
smart-to-album-hint = Un álbum nuevo con las fotos encontradas ahora; no cambia por sí solo
smart-to-album-done = Se ha creado el álbum «{ $name }»
smart-delete = Eliminar el álbum inteligente
smart-deleted = Se ha eliminado el álbum inteligente «{ $name }». Sus fotos no se han modificado.
smart-empty = Ninguna foto coincide con la búsqueda de este álbum inteligente.
smart-not-here = Un álbum inteligente busca en toda la biblioteca: haga clic primero en «{ $all }» en la barra lateral.
smart-name-person = Dé primero un nombre a esta persona y guarde después la búsqueda.
smart-no-like = Una búsqueda de fotos parecidas no se puede guardar como álbum inteligente.
smart-nothing = Elija primero qué buscar: palabras, etiquetas, personas, lugares, estrellas o fechas.

empty-scanning = Buscando fotos…
empty-no-match = Ninguna foto coincide con su búsqueda o su filtro.
empty-album = Este álbum está vacío. Seleccione fotos y añádalas desde la barra de selección.
empty-person = Todavía no hay nadie indicado.
empty-picks = Todavía no hay fotos elegidas. Pase el ratón sobre una foto y haga clic en su bandera, o pulse P.
empty-unreachable = No se encontró ninguna foto en las carpetas de su biblioteca. Si están en un disco que no está conectado, conéctelo y analice de nuevo.
empty-library = Su biblioteca está vacía. Importe fotos o añada una carpeta que ya tenga.
empty-folders-hint = Las carpetas que se muestran en la biblioteca
empty-import = Importar fotos
empty-import-hint = Copiar fotos de una tarjeta de memoria, una cámara o una carpeta
empty-add = Añadir una carpeta
empty-add-hint = Mostrar las fotos de una carpeta donde están, sin copiarlas

folder-play-hint = Reproducir esta carpeta como presentación
folder-edit-hint = Cambiar la leyenda y la descripción
folder-map-hint = Mostrar esta carpeta en el mapa
tile-pick-hint = Elegir (P): marcar esta foto como una de las mejores. Elegidas, en la barra lateral, las muestra todas.
tile-reject-hint = Rechazar (X): marcar esta foto como una que no quiere. No se borra nada: se atenúa, el filtro puede ocultarla y el menú puede mover las fotos rechazadas a la papelera cuando usted lo decida. X otra vez lo deshace.

## Library: menus, bars, tray (src/library_view.rs)

rating-none = Sin puntuación
rating-stars = { $n ->
    [one] { $n } estrella
   *[other] { $n } estrellas
}
flag-pick = Elegir
flag-unpick = Dejar de elegir
flag-reject = Rechazar
flag-unreject = Dejar de rechazar
flag-rating = Puntuación
album-new = Álbum nuevo…
menu-copy-edits = Copiar los retoques
menu-paste-edits = Pegar los retoques
menu-paste-n = { $n ->
    [one] Pegar { $n } retoque
   *[other] Pegar { $n } retoques
}
copy-edits-select-one = Seleccione una sola foto para copiar sus retoques.
menu-import = Importar fotos…
menu-add-folder = Añadir una carpeta a la biblioteca…
menu-folders = Carpetas de la biblioteca…
menu-scan = Analizar las carpetas de nuevo
menu-select-all = Seleccionar todo
menu-select-none = No seleccionar nada
menu-rotate-left = Girar a la izquierda
menu-rotate-right = Girar a la derecha
menu-trash-rejects = Mover las fotos rechazadas a la papelera…
menu-trash-rejects-hint = Quitar de sus carpetas los archivos de las fotos rechazadas, tras confirmar
menu-contact-sheet = Hoja de contactos…
menu-contact-sheet-hint = Páginas de fotos pequeñas con un título y sus nombres de archivo, para imprimir o guardar como PDF
menu-undo-edits = Deshacer todos los retoques
menu-settings = Ajustes…
menu-about = Acerca de AlbumCraft…
menu-check-updates = Buscar actualizaciones…
menu-exit = Salir
edits-removed = { $n ->
    [one] Se han quitado los retoques de { $n } foto.
   *[other] Se han quitado los retoques de { $n } fotos.
}

status-library = Biblioteca: { $folders ->
    [one] { $folders } carpeta
   *[other] { $folders } carpetas
}, { $pictures ->
    [one] { $pictures } foto
   *[other] { $pictures } fotos
}, { $size } en el disco
status-importing = Importando { $done } de { $total }…
status-stop = Detener
status-stop-hint = Detener tras la foto en curso (las ya copiadas se quedan)
task-running = { $label }…
task-stopping = { $label }: deteniendo…
task-cancel-hint = Detener tras la foto en curso
status-samples = Se muestran fotos de ejemplo. Use Importar o Carpetas para añadir las suyas.
status-analysis = Analizando fotos { $done } / { $total }
status-analysis-paused = Análisis de las fotos en pausa ({ $done } / { $total })
status-analysis-pause = Pausar
status-analysis-pause-hint = Detener el análisis por ahora. Lo hecho se conserva; también se detiene al cerrar AlbumCraft y continúa en el siguiente inicio.
status-analysis-resume = Reanudar
status-analysis-resume-hint = Seguir analizando las fotos en segundo plano

selected-count = { $n ->
    [one] { $n } foto
   *[other] { $count } fotos
}
selected-all = { $n ->
    [one] { $pictures } seleccionada
   *[other] { $pictures } seleccionadas
}
selected-set = { $name } · { $pictures }
fallback-folder = Carpeta
fallback-album = Álbum
tray-nothing = Nada seleccionado
tray-click = Haga clic en las fotos para seleccionarlas

output-web = Página web
output-web-tip = Crear una galería web con estas fotos
output-mail = Correo
output-mail-tip = Pequeñas copias, adjuntas a un mensaje nuevo en su programa de correo
output-print = Imprimir
output-print-tip = Imprimir estas fotos (Ctrl+P)
output-export = Exportar
output-export-tip = Guardar copias retocadas en una carpeta
output-collage = Collage
output-collage-tip = Crear un collage o una hoja de contactos
output-movie = Película
output-movie-tip = Crear una película

bar-clear-hint = Quitar la selección (Esc)
bar-pick-hint = Elegir / dejar de elegir (P): marcar las fotos como las mejores. Elegidas, en la barra lateral, las muestra todas.
bar-reject-hint = Rechazar / dejar de rechazar (X): marcar las fotos como unas que no quiere. No se borra nada: se atenúan, el filtro puede ocultarlas y el menú puede mover las fotos rechazadas a la papelera cuando usted lo decida. U quita la marca de elegida o rechazada.
stars-hint = Valoración de 1 a 5 estrellas (teclas 1–5; 0 la quita). Un clic en la valoración actual la quita.
tile-select-hint = Seleccionar esta foto (Ctrl+clic en fotos añade a la selección, Mayús+clic selecciona un intervalo, Ctrl+A selecciona todo)
nav-picks-hint = Las fotos que eligió con la bandera (P)
bar-hide-rejects-hint = No mostrar las fotos marcadas como rechazadas (X). No se borran.
bar-to-album-hint = Añadir estas fotos a un álbum o a uno nuevo. También puede arrastrarlas a un álbum de la barra lateral.
bar-tag-pictures-hint = Etiquetas y personas: añadirlas a estas fotos o quitarlas
app-menu-hint = Menú: carpetas de la biblioteca, etiquetas, fotos rechazadas, ajustes (Ctrl+,) y más
edit-back-hint = Volver a la biblioteca (Esc)
edit-redo-hint = Recuperar el cambio deshecho (Ctrl+Mayús+Z o Ctrl+Y)
bar-rotate-left = Girar a la izquierda (Ctrl+[)
bar-rotate-right = Girar a la derecha (Ctrl+])
bar-location = Definir el lugar: dónde se tomaron estas fotos, en un mapa
bar-to-album = A un álbum
bar-clear = Quitar

ctx-open = Abrir en el editor
ctx-slideshow = Reproducir la presentación desde aquí
ctx-more-like-this = Más fotos parecidas
ctx-more-like-this-hint = Mostrar las fotos que se parecen a esta
ctx-add-to-album = Añadir a un álbum
ctx-remove-from-album = Quitar del álbum
ctx-tags = Etiquetas y personas…
ctx-location = Definir el lugar…
ctx-export = Exportar…
ctx-show-file = Mostrar en el administrador de archivos
ctx-open-default = Abrir con el programa predeterminado
ctx-open-with = Abrir con…
ctx-open-with-menu = Abrir con
ctx-copy-path = Copiar la ruta
ctx-rename = Cambiar el nombre…
ctx-move = Mover a una carpeta…
ctx-trash = Mover a la papelera…
notice-copied-path = { $n ->
    [one] Ruta copiada.
   *[other] { $n } rutas copiadas.
}
notice-open-failed = No se pudo abrir el programa: { $error }
folder-select = Seleccionar esta carpeta
folder-texts = Leyenda y descripción…
folder-open = Abrir en el administrador de archivos
folder-refresh = Actualizar las miniaturas
folder-refresh-hint = Volver a crear las miniaturas de esta carpeta a partir de los archivos
folder-refreshing = Se están volviendo a crear las miniaturas de { $name }.
folder-move = Mover a…
folder-remove = Quitar de la biblioteca
folder-remove-hint = Los archivos y sus notas no se modifican.
removed-folder = Se ha quitado { $path } de la biblioteca. Sus archivos y sus notas no se han modificado.
dialog-folder-texts = Leyenda y descripción
folder-caption-label = Leyenda (una línea, bajo el nombre de la carpeta):
folder-description-label = Descripción (encima de las fotos de la carpeta):
dialog-rename-picture = Cambiar el nombre de la foto
dialog-rename-folder = Cambiar el nombre de la carpeta
rename-label = Nombre nuevo:
rename-keeps-ext = Se conserva la extensión .{ $ext }.
rename-button = Cambiar el nombre
dialog-move = Mover a una carpeta
move-pictures-into = { $n ->
    [one] Mover { $name } a:
   *[other] Mover las { $count } fotos a:
}
move-folder-into = Mover la carpeta { $name } a:
move-filter = Filtrar carpetas
move-other = Otra carpeta…
move-none = Ninguna otra carpeta de la biblioteca coincide.
files-renamed = Se ha cambiado { $from } a { $to }.
folder-trash = Mover la carpeta a la papelera…
trash-folder-question = { $n ->
    [one] ¿Mover a la papelera la carpeta { $name } con todo lo que contiene (1 foto, { $size })?
   *[other] ¿Mover a la papelera la carpeta { $name } con todo lo que contiene ({ $count } fotos, { $size })?
}
dialog-delete-forever = ¿Eliminar definitivamente?
delete-forever-question = { $n ->
    [one] Este elemento no pudo ir a la papelera (su disco no tiene, por ejemplo una unidad de red). ¿Eliminarlo definitivamente? No se podrá recuperar.
   *[other] Estos { $n } elementos no pudieron ir a la papelera (su disco no tiene, por ejemplo una unidad de red). ¿Eliminarlos definitivamente? No se podrán recuperar.
}
delete-forever-button = Eliminar definitivamente
delete-forever-keep = Conservarlos
task-move-across = { $n ->
    [one] Moviendo { $n } elemento a otro disco
   *[other] Moviendo { $n } elementos a otro disco
}
task-trash-folder = Moviendo { $name } a la papelera
task-delete = { $n ->
    [one] Eliminando { $n } elemento
   *[other] Eliminando { $n } elementos
}
moved-across = { $n ->
    [one] Se ha movido { $n } elemento a otro disco.
   *[other] Se han movido { $n } elementos a otro disco.
}
fail-move = No se pudieron mover los archivos: error inesperado.
fail-delete = No se pudieron eliminar los archivos: error inesperado.
files-moved = { $n ->
    [one] Se ha movido { $name } a { $folder }.
   *[other] Se han movido { $count } fotos a { $folder }.
}
files-more-problems = …y { $n } más.
trash-question-chosen = { $n ->
    [one] ¿Mover a la papelera esta foto ({ $size })?
   *[other] ¿Mover a la papelera estas { $count } fotos ({ $size })?
}

## Names of looks, effects and edit steps (src/labels.rs)

look-vivid = Vívido
look-vivid-tip = Colores ricos y saturados de película de diapositivas, con negros profundos
look-soft-film = Película suave
look-soft-film-tip = Película de retrato delicada: contraste suave, cálido y favorecedor para la piel
look-polaroid = Instantánea
look-polaroid-tip = Copia de cámara instantánea desvaída: negros elevados, luces cálidas, sombras frías
look-cross-process = Proceso cruzado
look-cross-process-tip = Luces amarillas, sombras verdeazuladas y contraste marcado
look-lomo = Lomo
look-lomo-tip = Aspecto saturado de cámara de juguete, con esquinas oscuras
look-matte = Mate
look-matte-tip = Negros planos y lavados, colores apagados
look-teal-orange = Verdeazulado y naranja
look-teal-orange-tip = Etalonaje de cine: sombras verdeazuladas, piel y luces cálidas
look-high-key = High key
look-high-key-tip = Luminoso y aireado, con sombras abiertas
look-cool = Frío
look-cool-tip = Una dominante más fría, más azul
look-warm = Cálido
look-warm-tip = Una dominante más cálida, dorada
look-bw = B/N
look-bw-tip = Blanco y negro clásico
look-dramatic-bw = B/N dramático
look-dramatic-bw-tip = Blanco y negro con filtro rojo: cielos oscuros, fuerte contraste local
look-sepia = Sepia
look-sepia-tip = Tono marrón de foto antigua
look-soft-focus = Enfoque suave
look-soft-focus-tip = Centro nítido, bordes suaves y soñadores
look-glow = Resplandor
look-glow-tip = Un suave halo luminoso
look-film-grain = Grano de película
look-film-grain-tip = Grano al estilo de la película
look-focal-bw = B/N focal
look-focal-bw-tip = Color en el centro, blanco y negro alrededor
effect-sharpen = Nitidez
effect-sepia = Sepia
effect-bw = B/N
effect-warmify = Calentar
effect-film-grain = Grano de película
effect-tint = Tinte
effect-saturation = Saturación
effect-soft-focus = Enfoque suave
effect-glow = Resplandor
effect-filtered-bw = B/N filtrado
effect-focal-bw = B/N focal
effect-graduated-tint = Tinte degradado
op-rotate-right = Girar a la derecha
op-rotate-left = Girar a la izquierda
op-rotate-half = Girar 180°
op-mirror-horizontal = Voltear horizontalmente
op-mirror-vertical = Voltear verticalmente
op-crop = Recortar
op-straighten = Enderezar { $angle }°
op-perspective-v = Perspectiva, vertical { $v }
op-perspective-h = Perspectiva, horizontal { $h }
op-perspective-both = Perspectiva { $v } / { $h }
op-redeye = Ojos rojos
op-lucky = Corrección automática (suerte)
op-auto-contrast = Contraste automático
op-auto-color = Color automático
op-tuning = Ajuste fino
op-look = { $look } { $amount } %
op-adjust = Ajuste
op-adjust-parts = Ajuste: { $parts }
adj-wb = balance de blancos
adj-exposure = exposición
adj-highlights = luces
adj-shadows = sombras
adj-blacks = negros
adj-contrast = contraste
adj-saturation = saturación
adj-vibrance = intensidad
adj-clarity = claridad
adj-sharpen = nitidez
adj-noise = reducción de ruido
decor-vignette-light = Viñeteado claro
decor-vignette = Viñeteado
decor-instant = Marco de instantánea
decor-border = Borde
decor-shadow = Sombra paralela
decor-rounded = Esquinas redondeadas
decor-text = Texto «{ $text }»
wb-as-shot = Como se tomó
wb-daylight = Luz del día
wb-cloudy = Nublado
wb-shade = Sombra
wb-tungsten = Tungsteno
wb-fluorescent = Fluorescente
wb-flash = Flash
wb-custom = Personalizado
wb-auto = Automático
gallery-theme-paper = Papel
gallery-theme-night = Noche
gallery-theme-museum = Museo
gallery-theme-darkroom = Cuarto oscuro
gallery-theme-instant = Instantáneas
gallery-theme-ocean = Océano
gallery-theme-vintage = Retro
gallery-theme-blossom = Pétalos
gallery-layout-grid = Cuadrícula
gallery-layout-masonry = Columnas
gallery-layout-rows = Filas
crop-free = Libre
crop-original = Forma original
crop-square = Cuadrado
crop-4-3 = 4 × 3
crop-3-2 = 3 × 2 (copia de 10 × 15)
crop-16-9 = 16 × 9 (pantalla panorámica)

## Editor (src/edit_view.rs)

edit-slider-hint =
    { $tip }
    Doble clic para restablecer
edit-loading = La foto todavía se está cargando.
edit-straightened = Enderezada { $angle }°.
edit-straightened-perspective = Enderezada { $angle }°, perspectiva corregida ({ $vertical }).
edit-already-level = Esta foto ya parece estar derecha.
edit-no-horizon = No se encontró ningún horizonte ni línea vertical nítida para enderezar.
edit-histogram = Histograma y datos de la cámara
edit-hist-luma = Gris
edit-hist-luma-hint = Luminosidad de los píxeles
edit-hist-rgb = RGB
edit-hist-rgb-hint = Canales rojo, verde y azul
edit-unknown-camera = Cámara desconocida
edit-35mm = (equivalente a 35 mm: { $mm } mm)
edit-focal = Distancia focal: { $mm } mm
edit-iso = ISO: { $iso }
edit-no-camera = Esta foto no tiene datos de la cámara
edit-clip-shadows = sombras { $pct } %
edit-clip-highlights = luces { $pct } %
edit-clipped = Recorte: { $parts }
edit-clipped-hint = Parte de la foto que es negro puro o blanco puro
edit-back = Volver a la biblioteca
edit-info = Info
edit-info-hint = Propiedades, lugar y etiquetas (I)
edit-side-by-side-hint = Mostrar las fotos una al lado de la otra
edit-stacked-hint = Mostrar una foto encima de la otra
edit-focus-hint = Cambiar la foto que se retoca (la que recibe sus cambios)
edit-compare = Comparar
edit-compare-hint = Esta foto junto a otra, una al lado de la otra
edit-original = Original
edit-original-hint = Mantener pulsado para ver la foto sin sus retoques (o mantener O)
edit-slideshow = Presentación
edit-fullscreen-hint = Pantalla completa (F11): desde esta foto, una tras otra, con música
edit-next = Foto siguiente (→)
edit-previous = Foto anterior (←)
edit-position = { $n } de { $total }
edit-tab-edit = Editar
edit-tab-presets = Ajustes preestablecidos
edit-tab-effects = Efectos
edit-undo = Deshacer
edit-undo-hint = Deshacer el último cambio (Ctrl+Z)
edit-redo = Rehacer
edit-list = Retoques de esta foto:
edit-list-none = (ninguno: es el original)
edit-step-hint =
    { $label }
    Haga clic para cambiarlo
edit-step-remove = Quitar este retoque
edit-list-resize = Arrastre hacia arriba o hacia abajo para hacer la lista más alta o más baja
edit-copy-hint = Copiar estos retoques para pegarlos en otras fotos (Ctrl+Mayús+C)
edit-paste-n = Pegar { $n }
edit-paste-hint = Añadir los retoques copiados a esta foto (Ctrl+Mayús+V)
edit-basic = Básico
edit-advanced = Avanzado
edit-wb-help = Haga clic en un elemento de la foto que debería ser gris neutro o blanco.
edit-crop-help = Arrastre los bordes o las esquinas del marco, arrastre dentro para moverlo, o dibuje un marco nuevo. Intro lo aplica.
edit-crop-shape = Forma
edit-crop-orientation = Orientación
edit-landscape = Horizontal
edit-landscape-hint = Más ancha que alta
edit-portrait = Vertical
edit-portrait-hint = Más alta que ancha
edit-apply = Aplicar
edit-remove-crop = Quitar el recorte
edit-remove-crop-hint = Volver a mostrar toda la foto
edit-redeye-help = Dibuje un marco alrededor de los ojos rojos. Solo se oscurecen las pupilas rojas dentro del marco.
edit-straighten-title = Enderezar
edit-straighten-help = Mueva el deslizador hasta que el horizonte quede alineado con la cuadrícula.
edit-oneclick = Correcciones con un clic
edit-lucky = Me siento afortunado
edit-lucky-hint = Exposición, balance de blancos, punto negro y un poco de intensidad, todo a la vez (luego ajústelos en Avanzado)
edit-auto-exposure = Exposición automática
edit-auto-exposure-hint = Aclarar u oscurecer para lograr una exposición equilibrada
edit-auto-colour = Color automático
edit-auto-colour-hint = Balance de blancos automático: quitar una dominante de color
edit-auto-contrast = Contraste automático
edit-auto-contrast-hint = Estirar los tonos más oscuros y más claros
edit-auto-straighten = Enderezado automático
edit-auto-straighten-hint = Enderezar un horizonte o unas verticales inclinados
edit-tools = Herramientas
edit-pick-neutral = Punto neutro
edit-pick-neutral-hint = Haga clic en un elemento gris para ajustar el balance de blancos
edit-sec-wb = BALANCE DE BLANCOS
edit-sec-light = LUZ
edit-sec-colour = COLOR
edit-sec-detail = DETALLE
edit-sec-geometry = GEOMETRÍA
edit-wb-pick = Elegir
edit-wb-pick-hint = Haga clic en un elemento gris de la foto
edit-s-temperature = Temperatura
edit-s-temperature-tip = Más azul (a la izquierda) o más cálido (a la derecha)
edit-s-tint = Tinte
edit-s-tint-tip = Más verde (a la izquierda) o más magenta (a la derecha)
edit-s-exposure = Exposición
edit-s-exposure-tip = Luminosidad global, en pasos de diafragma
edit-s-highlights = Luces
edit-s-highlights-tip = Zonas claras: a la izquierda recupera detalle, a la derecha aclara
edit-s-shadows = Sombras
edit-s-shadows-tip = Zonas oscuras: a la derecha las abre
edit-s-blacks = Negros
edit-s-blacks-tip = Punto negro: a la izquierda profundiza, a la derecha eleva
edit-s-contrast = Contraste
edit-s-contrast-tip = Diferencia entre lo oscuro y lo claro
edit-s-saturation = Saturación
edit-s-saturation-tip = Todos los colores
edit-s-vibrance = Intensidad
edit-s-vibrance-tip = Sobre todo los colores apagados; respeta la piel y los colores ya vivos
edit-s-clarity = Claridad
edit-s-clarity-tip = Contraste local en los tonos medios
edit-s-sharpen = Nitidez
edit-s-sharpen-tip = Detalles finos más nítidos
edit-s-noise = Ruido
edit-s-noise-tip = Reducción de ruido: suaviza el grano y conserva los contornos
edit-reset-all = Restablecer todo
edit-crop-btn = Recortar…
edit-crop-btn-hint = Elegir la parte de la foto que se conserva, o cambiar el recorte
edit-s-straighten-tip = Girar un poco la foto para enderezar el horizonte (amplía para ocultar las esquinas)
edit-s-vertical = Vertical
edit-s-vertical-tip = Perspectiva: a la derecha ensancha la parte superior, para corregir los edificios que se inclinan hacia atrás al fotografiar desde abajo
edit-s-horizontal = Horizontal
edit-s-horizontal-tip = Perspectiva: a la derecha agranda el lado derecho, para una pared vista en diagonal
edit-intensity = Intensidad
edit-remove-preset = Quitar el ajuste preestablecido
edit-presets-help = Aspectos para toda la foto. Haga clic en uno y luego ajuste su intensidad.
lut-my-presets = Mis ajustes
lut-my-presets-help = Aquí aparecen los ajustes creados a partir de archivos LUT (.cube, o una imagen Hald CLUT en .png).
lut-apply = Aplicar LUT…
lut-apply-tip = Aplicar un archivo LUT (.cube o Hald CLUT .png) solo a esta imagen
lut-new = Nuevo ajuste desde LUT…
lut-new-tip = Guardar un archivo LUT (.cube o Hald CLUT .png) en Mis ajustes, para cualquier imagen
lut-apply-title = Aplicar una LUT a esta imagen
lut-new-title = Nuevo ajuste desde una LUT
lut-filter = Archivos LUT (.cube, Hald CLUT .png)
lut-preset-added = Ajuste «{ $name }» añadido a Mis ajustes.
lut-preset-removed = Ajuste «{ $name }» quitado.
lut-preset-name = Nombre
lut-preset-rename = Cambiar nombre
lut-preset-remove = Quitar de Mis ajustes
lut-preset-tip = Un ajuste creado a partir de un archivo LUT. Clic derecho para cambiarle el nombre o quitarlo.
lut-missing = El archivo LUT de este ajuste no está en este ordenador: la imagen se muestra sin él.
lut-no-folder = no hay ninguna carpeta donde guardar las LUT
lut-too-big = { $file } es demasiado grande para una LUT.
lut-not-hald = Esta imagen no es una Hald CLUT.
lut-kind = Solo se pueden leer como LUT los archivos .cube y las imágenes Hald CLUT (.png).
lut-unreadable = { $file } no se puede leer como LUT: { $error }
edit-effects-add = Añadir sobre la foto o a su alrededor
edit-add-instant = Marco de instantánea
edit-add-text = Texto
edit-your-text = Su texto
edit-effects-note = Los efectos se aplican encima de todos los demás retoques, siempre en el mismo orden: viñeteado, esquinas redondeadas, borde, texto, sombra. Elija uno para ajustarlo aquí.
edit-p-amount = Intensidad
edit-p-size = Tamaño
edit-p-width = Anchura
edit-p-bottom = Inferior
edit-p-colour = Color
edit-p-darkness = Oscuridad
edit-p-background = Fondo
edit-p-radius = Radio
edit-vignette-note = A la izquierda del centro, en cambio, se aclaran las esquinas.
edit-halo = Halo ligero (legible sobre cualquier foto)
edit-font-default = Fuente integrada
edit-bold = Negrita
edit-italic = Cursiva
edit-text-box-hint = Arrastra el texto para moverlo; la esquina cuadrada lo redimensiona y la redonda lo gira.
edit-text-level = Enderezar el texto
edit-remove-effect = Quitar este efecto
edit-caption-hint = ¡Añada un pie de foto!
edit-print-hint = Imprimir esta foto (Ctrl+P)
edit-album = Álbum
edit-zoom-hint = Zoom (100 % = los píxeles reales de la foto)
edit-zoom-slider-hint = Zoom: a la izquierda = ajustada, en el medio = 1:1, a la derecha = 400 % (la rueda también funciona; arrastre la foto para ampliar al 100 % y moverla)
edit-one-to-one-hint = Tamaño original (100 %): un píxel de la foto por píxel de pantalla
edit-fit = Ajustar
edit-fit-hint = Ajustar toda la foto a la ventana (un doble clic en una foto ampliada hace lo mismo)
edit-people = Personas:
edit-person-remove = Quitar la persona
edit-person-add = añadir una persona
edit-compare-none = No hay otra foto en esta carpeta
edit-compare-selected = Seleccionada
edit-compare-swap-hint = Haga clic para retocar esta foto en su lugar
edit-view-loading = Cargando…
edit-sharpening = Aplicando nitidez…
edit-zoom-label = Zoom { $pct } %
edit-unreadable = No se puede leer esta foto.
edit-full-unreadable = No se puede leer la foto completa.
edit-full-loading = Cargando la foto completa…
edit-draw-box = Arrastre sobre la foto para dibujar un marco
edit-click-neutral = Haga clic en un elemento que debería ser gris o blanco
edit-wb-title = Balance de blancos

## Info panel, search, slideshow bar

info-hide-hint = Ocultar este panel (I)
info-properties = Propiedades
info-camera = Cámara
info-lens = Objetivo
info-taken = Tomada el
info-file-date = { $date } (fecha del archivo)
info-size = Tamaño
info-megapixels = { $w } × { $h } ({ $mp } Mpx)
info-file = Archivo
info-focal = Distancia focal
info-focal-35 = { $f } mm (35 mm: { $e } mm)
info-aperture = Apertura
info-exposure = Exposición
info-folder = Carpeta
info-sample = Foto de ejemplo integrada
info-edits = Retoques
info-no-exif = Esta foto no tiene datos de la cámara (EXIF).
info-exif = EXIF detallado
info-flash = Flash
info-bias = Compensación de exposición
info-program = Programa
info-metering = Medición
info-distance = Distancia
info-colour-space = Espacio de color
info-gps = Posición GPS
info-digitized = Digitalizada
info-modified = Modificada
info-software = Software
info-preview = Vista previa de la cámara
info-preview-hint = { $w } × { $h } píxeles, almacenada en el archivo
info-all-exif = Todos los datos EXIF ({ $n } entradas)
info-location = Lugar
info-set-in-app = Definido en AlbumCraft
info-from-gps = Del GPS de la cámara
info-modify = Modificar…
info-modify-hint = Mover el marcador, cambiar el nombre del lugar o quitarlo
info-show-map-hint = Abrir Lugares en esta foto
info-no-location = Todavía no hay lugar.
info-set-location-hint = Buscar el lugar o hacer clic en él en un mapa
info-tags = Etiquetas
info-no-tags = Todavía no hay etiquetas.
info-remove-tag = Quitar esta etiqueta
info-add-tag = Añadir una etiqueta…
info-coords = { $lat }° { $ns }, { $lon }° { $ew }
coord-n = N
coord-s = S
coord-e = E
coord-w = O
info-orient-2 = En espejo
info-orient-3 = Boca abajo
info-orient-4 = En espejo, boca abajo
info-orient-5 = En espejo, girada a la izquierda
info-orient-6 = Girada a la derecha (cámara en posición vertical)
info-orient-7 = En espejo, girada a la derecha
info-orient-8 = Girada a la izquierda (cámara en posición vertical)
search-remove-hint = Quitar de la búsqueda
search-hint = Buscar etiquetas, lugares, pies de foto…
search-and = y…
search-clear-hint = Borrar la búsqueda
search-for = Buscar «{ $text }»
search-kind-tags = Etiquetas
search-like-chip = Como { $name }
search-looks-like-title = Se parece a
search-similar-title = Fotos parecidas
search-still-analysing = (análisis en curso: algunas fotos aún no están clasificadas)
search-show-more = Mostrar más
search-show-more-hint = { $n ->
    [one] Una foto más coincide peor
   *[other] { $count } fotos más coinciden peor
}
search-like-no-pack = Para encontrar fotos parecidas, descargue un paquete de búsqueda en Ajustes › Funciones de IA.
search-failed-because = La búsqueda inteligente falló: { $error }
search-failed = la búsqueda se detuvo de forma inesperada
search-no-folder = AlbumCraft no tiene carpeta para sus datos
search-pack-failed = La búsqueda inteligente no pudo iniciarse: { $error }
faces-failed = No se pudieron buscar las caras: { $error }
search-not-analysed = Esta foto aún no está analizada.
music-dialog-title = Música para la presentación
file-dialog-failed = No se pudo mostrar el selector de archivos: { $error }
filter-music = Música
ss-previous = Anterior (←)
ss-play-pause = Reproducir / pausa (Espacio)
ss-next = Siguiente (→)
ss-seconds = Segundos por foto
ss-interval-off = Desactivado: las fotos solo cambian con → o con los botones (Ajustes, Presentación)
ss-fade = Fundido
ss-motion = Movimiento
ss-other-music-hint = Elegir otro archivo de música
ss-exit-full = Salir de la pantalla completa (F11 o Esc)
ss-exit = Salir (Esc)

## Messages of the window (src/app.rs)

save-failed-prefix = No se pudo guardar su biblioteca:
save-failed =
    { $prefix } { $error }
    Sus últimos cambios solo están por ahora en esta ventana; AlbumCraft sigue intentándolo.
save-ok-again = Su biblioteca se vuelve a guardar.
lib-unreadable-kept =
    No se pudo leer el archivo de su biblioteca ({ $error }).

    Se ha conservado en:
    { $backup }

    AlbumCraft ha arrancado con una biblioteca vacía. Sus fotos no se han tocado.
lib-unreadable-nosave =
    No se pudo leer el archivo de su biblioteca ({ $error }).

    AlbumCraft ha arrancado con una biblioteca vacía y esta vez no guardará ningún cambio, para no sobrescribir el archivo.
dialog-library = Biblioteca
crash-title = AlbumCraft se cerró inesperadamente
crash-text =
    AlbumCraft se detuvo por un error la última vez que se ejecutó. Pueden faltar los cambios hechos en los últimos segundos.

    Los detalles se han escrito en:
    { $log }

    Adjunte este archivo si informa del problema.
picasa-imported =
    { $n ->
        [one] Notas, pies de foto y retoques importados del archivo .picasa.ini de { $n } carpeta.
       *[other] Notas, pies de foto y retoques importados de los archivos .picasa.ini de { $n } carpetas.
    }
copy-no-edits = Esta foto no tiene retoques que copiar.
copied-edits =
    { $n ->
        [one] { $n } retoque copiado. Seleccione fotos y péguelo (Ctrl+Mayús+V).
       *[other] { $n } retoques copiados. Seleccione fotos y péguelos (Ctrl+Mayús+V).
    }
paste-first = Primero copie los retoques de una foto (Ctrl+Mayús+C).
pasted-edits =
    { $n ->
        [one] Retoques pegados en { $n } foto.
       *[other] Retoques pegados en { $n } fotos.
    }
no-pictures-to-show = No hay ninguna foto que mostrar.
music-error = Sin música: { $error }
choose-folder-dialog = Elija una carpeta de fotos
added-to-album =
    { $n ->
        [one] { $n } foto añadida a «{ $name }».
       *[other] { $n } fotos añadidas a «{ $name }».
    }
trash-samples = Las fotos de ejemplo no se pueden mover a la papelera.
trash-no-rejects = No hay ninguna foto rechazada. Pulse X para rechazar una.
task-trash =
    { $n ->
        [one] Moviendo { $n } foto a la papelera
       *[other] Moviendo { $n } fotos a la papelera
    }
task-email =
    { $n ->
        [one] Preparando { $n } foto para un correo
       *[other] Preparando { $n } fotos para un correo
    }
default-title = Mis fotos
gallery-folder-dialog = Crear la galería web en…
task-gallery =
    { $n ->
        [one] Creando la galería web de { $n } foto
       *[other] Creando la galería web de { $n } fotos
    }
movie-save-dialog = Guardar la película como…
filter-mp4 = Vídeo MP4
task-movie = Creando la película
scan-truncated = Solo se muestran las primeras { $n } fotos: quite carpetas de la biblioteca para ver las demás.
selection-none = Nada seleccionado
selection-one = { $name }     { $date }     { $w }x{ $h } píxeles     { $size }
selection-several = { $pictures }     { $a }      { $size } en el disco
selection-range = { $pictures }     del { $a } al { $b }     { $size } en el disco

## Collage and contact sheet (src/collage_view.rs)

cstyle-pile = Montón de fotos
cstyle-pile-tip = Fotos esparcidas, como copias tiradas sobre una mesa
cstyle-mosaic = Mosaico
cstyle-mosaic-tip = Fotos de distintos tamaños llenan la página
cstyle-frame = Foto central
cstyle-frame-tip = Un mosaico alrededor de una foto grande en el centro
cstyle-grid = Cuadrícula
cstyle-grid-tip = Filas y columnas regulares
cstyle-film = Tira de película
cstyle-film-tip = Fotos sobre tiras de película
cstyle-clothesline = Tendedero
cstyle-clothesline-tip = Fotos instantáneas sujetas con pinzas a cuerdas
cstyle-fan = Abanico
cstyle-fan-tip = Extendidas como una baraja
cstyle-shape = Forma
cstyle-shape-tip = Un corazón, un círculo o una estrella hechos de fotos
cstyle-blend = Exposición múltiple
cstyle-blend-tip = Las fotos se ven unas a través de otras (ideal con 2 a 4)
cstyle-sheet = Hoja de contactos
cstyle-sheet-tip = Páginas de fotos pequeñas con un título y sus nombres de archivo
shape-heart = Corazón
shape-circle = Círculo
shape-star = Estrella
fmt-a4 = A4
fmt-a3 = A3
fmt-letter = Carta (EE. UU.)
fmt-10x15 = 10 x 15 cm
fmt-13x18 = 13 x 18 cm
fmt-20x30 = 20 x 30 cm
fmt-square = Cuadrado
fmt-wide = Pantalla (16:9)
grad-vertical = De arriba abajo
grad-diagonal = Diagonal
grad-radial = Desde el centro
collage-need-sheet = Seleccione primero las fotos de la hoja de contactos.
collage-need-two = Seleccione al menos dos fotos para crear un collage.
collage-unreadable = No se pudo leer esta foto.
collage-new-layout = Nueva disposición
collage-new-layout-hint = Otras posiciones, giros y tamaños
collage-shuffle = Mezclar
collage-shuffle-hint = Poner las fotos en orden aleatorio
collage-spacing = Espacio entre las fotos
border-none = Ninguno
border-white = Blanco
border-instant = Instantánea
collage-frame-text = Texto en los marcos
cap-none = Ninguno
cap-caption = Pie de foto
collage-shadows = Sombras
bg-gradient = Degradado
bg-picture = Imagen
collage-to = a
collage-use-selected = Usar la foto seleccionada
collage-use-selected-hint = Haga clic primero en una foto del collage
collage-choose-file = Elegir un archivo…
collage-no-bg = Todavía no se ha elegido ninguna imagen
collage-bg-dialog = Imagen de fondo
collage-page = Página
collage-size = Tamaño de la imagen
collage-px = { $px } píxeles
collage-centre = Poner en el centro
collage-put-back = Restaurar
collage-put-back-hint = Deshacer los movimientos de esta foto
collage-leave-out = Excluir
collage-leave-out-hint = Quitar esta foto del collage (Supr)
collage-title = Título
collage-no-title = Sin título
collage-no-subtitle = Sin segunda línea
collage-header = Título en la primera página
collage-under = Bajo cada foto
collage-date = Fecha
collage-pictures = Fotos
collage-page-numbers = Números de página
collage-sending = Enviando la página { $page } de { $total } a la impresora…
collage-count-pages =
    { $pictures }, { $pages ->
        [one] { $pages } página
       *[other] { $pages } páginas
    }
collage-no-printer = No hay ninguna impresora disponible
collage-save-pdf = Guardar como PDF…
collage-save-picture = Guardar la imagen…
collage-save-picture-hint = Guardar el collage como imagen JPEG o PNG
collage-file-sheet = Hoja de contactos
collage-file-collage = Collage
collage-save-pdf-title = Guardar como PDF
collage-save-picture-title = Guardar el collage como imagen
filter-pdf = Documento PDF
filter-jpeg = Imagen JPEG
filter-png = Imagen PNG
collage-saving-sheet = Guardando la hoja de contactos…
collage-saving = Guardando el collage…
task-save-collage = Guardando el collage
collage-printed =
    { $n ->
        [one] { $n } página enviada a { $printer }.
       *[other] { $n } páginas enviadas a { $printer }.
    }
collage-print-failed = La impresión no terminó: { $error }
collage-hint-swap = Arrastre una foto sobre otra para intercambiarlas. Haga clic en una foto para seleccionarla (Supr la excluye).
collage-hint-free = Arrastre una foto para moverla, desplácese sobre ella para girarla. Haga clic en una foto para seleccionarla (Supr la excluye).
collage-page-of = Página { $page } de { $total }

## Places map (src/map_view.rs)

map-search-still = Aún se están buscando las posiciones GPS de sus fotos: inténtelo de nuevo en un momento.
map-none-located =
    { $n ->
        [one] Esta foto todavía no tiene lugar. Selecciónela y haga clic en { $icon } (Definir el lugar) en la barra de selección para situarla.
       *[other] Ninguna de estas { $n } fotos tiene todavía lugar. Selecciónelas y haga clic en { $icon } (Definir el lugar) en la barra de selección para situarlas.
    }
map-location-set =
    { $n ->
        [one] Lugar definido para { $n } foto.
       *[other] Lugar definido para { $n } fotos.
    }
map-location-removed =
    { $n ->
        [one] Lugar quitado de { $n } foto.
       *[other] Lugar quitado de { $n } fotos.
    }
map-nothing-online = No se encontró nada en línea.
map-set-location = Definir el lugar
map-sub-scope =
    { $n } de { $total ->
        [one] { $total } foto
       *[other] { $total } fotos
    } con lugar
map-sub-indexing = { $n } con lugar · buscando posiciones GPS…
map-sub-all =
    { $n ->
        [one] { $n } foto con lugar
       *[other] { $n } fotos con lugar
    }
map-title-scope = Lugares · { $title }
map-show-whole = Mostrar toda la biblioteca
map-online = Mapa en línea
map-builtin = Mapa integrado
map-online-tip = Se muestra OpenStreetMap. Haga clic para usar solo el mapa integrado (sin conexión a Internet).
map-builtin-tip = Se muestra el mapamundi integrado. Haga clic para mostrar los mapas detallados de OpenStreetMap (descarga imágenes de mapa desde Internet).
map-show-all = Mostrar todo
map-show-all-hint = Ajustar el zoom para mostrar todas las fotos en el mapa
map-search-online-hint = Buscar un lugar o una dirección
map-search-builtin-hint = Buscar una ciudad o unas coordenadas
map-no-city-builtin = No hay ninguna ciudad con ese nombre en la lista integrada.
map-no-city-hint = No hay ninguna ciudad con ese nombre. Pruebe con coordenadas, como 44,84, -0,58.
map-cities = CIUDADES
map-cities-builtin = CIUDADES (LISTA INTEGRADA)
map-searching = Buscando en línea…
map-places-osm = LUGARES Y DIRECCIONES (OPENSTREETMAP)
map-search-addresses = Buscar direcciones en línea   (Intro)
map-where = ¿Dónde se tomaron?
map-where-help = Busque un lugar arriba, o haga clic en el mapa para colocar un marcador. Después podrá arrastrarlo.
map-name-hint = Nombre del lugar (opcional)
map-drag-pin = Arrastre el marcador para ajustarlo.
map-drag-pin-offline = Arrastre el marcador para ajustarlo. Los mapas en línea muestran las calles.
map-set-n =
    { $n ->
        [one] Definir el lugar de { $n } foto
       *[other] Definir el lugar de { $n } fotos
    }
map-remove-location = Quitar el lugar
map-remove-location-hint = Estas fotos no tendrán ningún lugar, aunque la cámara hubiera guardado uno (los archivos no se modifican)
map-close-hint = Cerrar (Esc)
map-change-location = Cambiar el lugar…
map-select-in-library = Seleccionar en la biblioteca
map-select-in-library-hint = Seleccionar estas fotos en la biblioteca
map-show-hint = Mostrar en el mapa
map-preparing = Preparando el mapa…
map-hover = { $pictures } · { $place }
map-credit-builtin = Mapa integrado: Natural Earth · GeoNames
map-problem = { $problem }. Se muestra el mapa integrado.
map-empty-indexing = Buscando las posiciones GPS de sus fotos…
map-empty =
    Todavía no hay fotos con lugar.

    Las fotos de teléfonos y de cámaras con GPS aparecen aquí solas. Para situar las demás, selecciónelas y haga clic en { $icon } (Definir el lugar) en la barra de selección.

## Import (src/import_view.rs)

import-subtitle = Copiar fotos a su biblioteca
import-from = Desde
import-choose = Elegir…
import-refresh-hint = Buscar de nuevo tarjetas y discos, y volver a leer la carpeta
import-hide-dups = Ocultar las { $n } que ya están en la biblioteca
import-dups-hint = Fotos con el mismo contenido que una foto de su biblioteca, aunque tengan otro nombre
import-uncheck-all = Desmarcar todas
import-check-all = Marcar todas
import-copy-into = Copiar en
import-another-folder = Otra carpeta…
import-name-hint = Nombre de la carpeta nueva, p. ej. Verano en España
import-checked = { $chosen } de { $shown } marcadas. No se sobrescribe nada; los originales no se modifican.
import-go =
    { $n ->
        [one] Importar { $n } foto
       *[other] Importar { $n } fotos
    }
import-dest-dialog = Colocar la carpeta nueva en…
import-from-dialog = Importar fotos desde…
import-pick-dest = Elija dónde colocar la carpeta nueva.
import-running = Todavía hay una importación en curso: espere a que termine (vea la barra de estado).
import-started =
    { $n ->
        [one] Importando { $n } foto en { $path }…
       *[other] Importando { $n } fotos en { $path }…
    }
import-listing-in = Buscando fotos en { $from }…
import-none-in = No hay fotos en { $path }.
import-choose-another = Elegir otra carpeta…
import-heading = Importar desde una tarjeta de memoria, una cámara o una carpeta
import-copy-note = Las fotos se copian en una carpeta nueva de su biblioteca. Los originales no se modifican.
import-no-cards = No se encontró ninguna tarjeta de memoria ni cámara. Conecte una y haga clic en { $icon } arriba.
import-instead = Para mostrar fotos donde ya están, sin copiarlas:
import-add-instead = añada una carpeta a la biblioteca
import-all-dups =
    { $n ->
        [one] La foto ya está en su biblioteca.
       *[other] Las { $n } fotos ya están todas en su biblioteca.
    }
import-show-anyway = Mostrarlas de todos modos
import-truncated = Solo se enumeran las primeras { $n } fotos.
import-group-hint = Marcar o desmarcar todo este grupo
import-in-library = En la biblioteca
import-click-preview = Haga clic en una foto para verla aquí
import-this = Importar esta foto
import-this-hint = Espacio
import-already = ya está en su biblioteca

## Print (src/print_view.rs)

print-select-first = Seleccione primero las fotos que quiere imprimir.
print-page-layout = Diseño de página
print-layout-full = Página completa
print-size-add = Añadir un tamaño…
print-size-usual = Tamaños habituales
print-size-own = O el suyo:
print-size-add-own = Añadir este tamaño
print-size-remove = Quitar este tamaño
print-size-too-large = Más grande que el papel: se imprime tan grande como quepa.
print-shrink = Reducir para ajustar
print-shrink-hint = Se imprime la foto entera, con blanco donde las formas difieren
print-crop = Recortar para ajustar
print-crop-hint = La foto llena el formato de impresión; se cortan los bordes que sobresalen
print-options = Opciones de borde y de texto
print-border = Borde
print-no-border = Sin borde
print-thin-line = Línea negra fina
print-white-border = Borde blanco
print-text-under = Texto bajo cada foto
print-no-text = Sin texto
print-printer = Impresora
print-no-printer-found = No se encontró ninguna impresora
print-setup = Ajustes de la impresora…
print-setup-hint = Tamaño del papel, orientación y ajustes propios de la impresora
print-paper = Papel
print-default = Predeterminado de la impresora
print-no-answer = Ninguna impresora ha respondido: se muestra una página A4
print-paper-describe = { $dpi } ppp, { $w } x { $h } pulg. ({ $orientation })
print-copies = Copias por foto
print-copies-n =
    { $n ->
        [one] { $n } copia
       *[other] { $n } copias
    }
print-counts =
    { $pictures }, { $prints ->
        [one] { $prints } impresión
       *[other] { $prints } impresiones
    }
print-cancel = Cancelar  { $icon }
print-go = Imprimir  { $icon }
print-review = Revisar
print-review-hint = Comprobar que cada foto tiene suficientes píxeles para su tamaño de impresión
print-none-left = No queda ninguna foto por imprimir.
print-job-printed =
    { $n ->
        [one] { $n } página enviada a { $printer }.
       *[other] { $n } páginas enviadas a { $printer }.
    }
print-preview = Vista previa
print-ready = Todas sus fotos están listas para imprimirse.
print-too-small = Algunas de sus fotos son demasiado pequeñas para imprimirse bien.  Puede quitar esas fotos, imprimirlas de todos modos, o cancelar y cambiar el tamaño de impresión.
print-quality-best = Calidad óptima ({ $ppi } píxeles/pulgada)
print-quality-good = Buena calidad ({ $ppi } píxeles/pulgada)
print-quality-bad = Mala calidad ({ $ppi } píxeles/pulgada)

## Results of background work (src/backend.rs)

backend-no-data-dir = No se encontró ninguna carpeta para los datos de la aplicación.
backend-cache-fail = No se pudo vaciar la caché ({ $error })
backend-save-both = Otro AlbumCraft había cambiado las mismas notas. Las suyas están guardadas; la biblioteca tal como la dejó el otro se conserva en { $path }
fail-export = No se puede exportar: error inesperado.
fail-trash = No se pueden mover las fotos a la papelera: error inesperado.
fail-email = No se puede preparar el correo: error inesperado.
fail-gallery = No se puede crear la galería web: error inesperado.
fail-movie = No se puede crear la película: error inesperado
fail-collage = No se puede guardar el collage: error inesperado.
fail-download = La descarga se detuvo: error inesperado.
analysis-no-data-dir = No se encontró ninguna carpeta para los datos de la aplicación.
analysis-stopped = El análisis de las fotos se detuvo: falló { $n } veces seguidas ({ $error }). Se intentará de nuevo la próxima vez que se inicie AlbumCraft.
pack-nothing-downloaded = No se descargó nada: { $error }.
pack-downloaded = { $pack } está descargado ({ $size }).
pack-download-stopped = La descarga de { $pack } se detuvo. Al iniciarla de nuevo continúa donde estaba.
pack-download-failed = No se pudo descargar { $pack }. { $error }
export-nothing = No se exportó nada: { $error }.
export-result =
    { $ok } de { $total ->
        [one] { $total } foto exportada
       *[other] { $total } fotos exportadas
    } a { $path }
export-stopped = La exportación se detuvo antes de terminar.
export-failed-list = No exportadas:
export-more = … y { $n } más
gallery-ready =
    La galería web está lista:
    { $path }
gallery-left-out =
    { $n ->
        [one] { $n } foto no se pudo leer y se ha omitido.
       *[other] { $n } fotos no se pudieron leer y se han omitido.
    }
gallery-stopped = No se creó la galería web: se pidió detenerla.
gallery-failed = No se puede crear la galería web: { $error }
movie-ready =
    La película está lista:
    { $path }
movie-stopped = No se creó la película: se pidió detenerla.
movie-symlink = El destino { $path } es un enlace simbólico. Elija otro archivo.
movie-adjusted-exists = Al añadir .mp4 se obtiene { $path }, que ya existe. Elija ese archivo .mp4 para confirmar su reemplazo o elija otro nombre.
movie-failed = No se puede crear la película: { $error }
collage-saved-many =
    { $n } imágenes guardadas, la primera es:
    { $path }
collage-saved =
    Guardado:
    { $path }
collage-save-failed = No se puede guardar el collage: { $error }
import-unexpected = La importación se detuvo inesperadamente.
import-summary =
    { $n ->
        [one] { $n } foto importada en { $path }.
       *[other] { $n } fotos importadas en { $path }.
    }
import-already-there =
    { $n ->
        [one] { $n } ya estaba.
       *[other] { $n } ya estaban.
    }
import-was-stopped = La importación se detuvo antes de terminar.
import-failed-count = No se pudieron copiar { $n }:

## Dates, numbers and sizes (applied to the core crate by src/i18n.rs)

locale-months-short = ene., feb., mar., abr., may., jun., jul., ago., sept., oct., nov., dic.
locale-months-long = enero, febrero, marzo, abril, mayo, junio, julio, agosto, septiembre, octubre, noviembre, diciembre
locale-date = { $day } { $month } { $year }
locale-decimal = ,
locale-group = .
locale-unit-kb = KB
locale-unit-mb = MB
locale-unit-gb = GB

## Messages made by the core crate (src/msg.rs in the core; each has its English at the place that makes it)

import-name-empty = Escriba un nombre para la carpeta nueva.
import-name-chars = Un nombre de carpeta no puede contener / \ : * ? " < > |
import-name-long = Este nombre de carpeta es demasiado largo.
import-drive = Disco { $letter }:
import-mkdir-fail = No se pudo crear la carpeta { $path }: { $error }
import-too-many = demasiados archivos tienen este nombre
import-appeared = ha aparecido un archivo con este nombre durante la copia
export-logo-bad = no se puede leer el logotipo { $path } ({ $error })
export-unreadable = no se pudo leer la foto
gallery-too-many = demasiadas galerías tienen este nombre aquí
gallery-none-read = no se pudo leer ninguna de las fotos
movie-no-pictures = no hay fotos
root-already = Esta carpeta ya está en la biblioteca.
root-inside = Esta carpeta ya está en la biblioteca, dentro de { $outer }.
root-excluded = Esta carpeta está dentro de { $folder }, que está excluida de la biblioteca.
exclude-is-root = Es una carpeta de la biblioteca: quítela en vez de excluirla.
exclude-outside = Esta carpeta no está dentro de ninguna carpeta de la biblioteca.
tag-empty-name = Una etiqueta necesita un nombre.
tag-no-comma = Una etiqueta no puede contener comas.
tag-not-found = No hay ninguna etiqueta { $tag }.
tag-into-own-child = { $tag } está debajo de { $from }: sáquela primero.
tag-under-itself = Una etiqueta no puede ir debajo de sí misma ni de una etiqueta que tiene debajo.
tag-exists = Ya hay una etiqueta { $tag }.
library-folder-unreachable = no se puede acceder a la carpeta de la biblioteca, { $folder }
library-not-a-folder = { $folder } no es una carpeta.
library-none-there = No hay ninguna biblioteca en { $path }.
library-changed-unusable = Otro programa cambió { $path } y ya no se puede leer: no se sobrescribió.
exclude-already = Esta carpeta ya está excluida.
name-empty = Escriba un nombre.
name-bad-char = Un nombre no puede contener { $char }.
name-dot = Un nombre no puede terminar en punto.
name-long = Ese nombre es demasiado largo.
move-no-parent = { $path } no tiene carpeta.
move-no-name = { $path } no tiene nombre.
move-sample = Las fotos de ejemplo no se pueden mover ni cambiar de nombre.
move-missing = { $path } ya no está.
move-into-itself = Una carpeta no se puede mover dentro de sí misma.
move-no-folder = La carpeta { $path } no existe.
move-taken = Ya existe { $name } allí.
move-failed = No se pudo mover { $path }: { $error }
move-outside = { $path } no está en la biblioteca: elija una carpeta dentro de una carpeta de la biblioteca.
move-stopped = Detenido: { $path } no se ha movido.
move-original-left = { $to } se ha copiado, pero el original { $path } no se pudo quitar ({ $error }): ahora están los dos.
deleted-for-good = { $n ->
    [one] Se ha eliminado definitivamente { $n } elemento.
   *[other] Se han eliminado definitivamente { $n } elementos.
}
deleted-stopped = Detenido antes del final.
online-tile-bad = no se pudo leer una tesela de mapa: { $error }
online-map-down = Mapa en línea no accesible ({ $error })
online-search-down = La búsqueda en línea no es accesible ({ $error }).
online-search-odd = Respuesta inesperada de la búsqueda en línea: { $error }
collage-nothing = no hay nada que guardar
collage-extension = guarde como .pdf, .png o .jpg
collage-page-fail = no se pudo dibujar una página
geo-near = Cerca de { $name }
mail-no-pictures = no hay fotos que adjuntar
mail-copies-fail = No se pudieron hacer las copias para el correo: { $error }
mail-stopped = No se preparó el correo: se pidió detenerlo.
mail-none-read = No se pudieron hacer las copias para el correo: no se pudo leer ninguna de las fotos.
mail-left-out =
    { $n ->
        [one] { $n } foto no se pudo leer y se ha omitido.
       *[other] { $n } fotos no se pudieron leer y se han omitido.
    }
mail-opened =
    Se ha abierto en su programa de correo un mensaje nuevo con { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    }.{ $left_out }
mail-asked =
    Se ha pedido a su programa de correo un mensaje nuevo con { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    }. Si no están adjuntas, adjúntelas desde:
    { $path }{ $left_out }
mail-open-fail =
    No se pudo abrir su programa de correo ({ $error }).
    Las copias pequeñas de { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    } están en:
    { $path }
    Adjúntelas a su mensaje.{ $left_out }
mail-too-many = demasiadas fotos
mail-no-mapi = no hay programa de correo (mapi32.dll: { $error })
mail-no-attach = el programa de correo no acepta archivos adjuntos (no hay MAPISendMailW)
mail-refused = el programa de correo rechazó el mensaje (error MAPI { $code })
mail-open-mail = no se pudo abrir Mail: { $error }
mail-open-mail-short = no se pudo abrir Mail
mail-no-xdg = xdg-email (de xdg-utils) no está instalado
mail-xdg-fail = no se pudo ejecutar xdg-email: { $error }
gallery-html-lang = es
gallery-count = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}
gallery-close = Cerrar
gallery-prev = Anterior
gallery-next = Siguiente
gallery-zoom = Ampliar
sheet-count = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}

# Tag proposals: the built-in vocabulary (core vocabulary.rs). Short tag names, capitalised.
tag-beach = Playa
tag-sea = Mar
tag-coast = Costa
tag-island = Isla
tag-harbour = Puerto
tag-lake = Lago
tag-river = Río
tag-waterfall = Cascada
tag-mountain = Montaña
tag-hills = Colinas
tag-valley = Valle
tag-forest = Bosque
tag-countryside = Campo
tag-field = Campos
tag-vineyard = Viñedo
tag-desert = Desierto
tag-glacier = Glaciar
tag-volcano = Volcán
tag-cave = Cueva
tag-park = Parque
tag-garden = Jardín
tag-city = Ciudad
tag-skyline = Horizonte urbano
tag-street = Calle
tag-old-town = Casco antiguo
tag-village = Pueblo
tag-market = Mercado
tag-square = Plaza
tag-home = En casa
tag-kitchen = Cocina
tag-restaurant = Restaurante
tag-cafe = Cafetería
tag-bar = Bar
tag-hotel = Hotel
tag-office = Oficina
tag-school = Escuela
tag-museum = Museo
tag-stadium = Estadio
tag-airport = Aeropuerto
tag-station = Estación de tren
tag-road = Carretera
tag-campsite = Camping
tag-farm = Granja
tag-zoo = Zoo
tag-aquarium = Acuario
tag-underwater = Bajo el agua
tag-sky = Cielo
tag-architecture = Arquitectura
tag-church = Iglesia
tag-cathedral = Catedral
tag-temple = Templo
tag-mosque = Mezquita
tag-castle = Castillo
tag-palace = Palacio
tag-ruins = Ruinas
tag-monument = Monumento
tag-statue = Estatua
tag-tower = Torre
tag-lighthouse = Faro
tag-bridge = Puente
tag-house = Casa
tag-interior = Interior
tag-stairs = Escaleras
tag-window = Ventana
tag-door = Puerta
tag-snow = Nieve
tag-ice = Hielo
tag-rain = Lluvia
tag-fog = Niebla
tag-storm = Tormenta
tag-rainbow = Arcoíris
tag-clouds = Nubes
tag-sunset = Puesta de sol
tag-sunrise = Amanecer
tag-night = Noche
tag-northern-lights = Aurora boreal
tag-stars = Cielo estrellado
tag-moon = Luna
tag-autumn = Otoño
tag-spring = Primavera
tag-summer = Verano
tag-winter = Invierno
tag-flowers = Flores
tag-tree = Árboles
tag-leaves = Hojas
tag-mushroom = Setas
tag-rocks = Rocas
tag-sand = Arena
tag-portrait = Retrato
tag-selfie = Selfi
tag-group = Foto de grupo
tag-family = Familia
tag-couple = Pareja
tag-baby = Bebé
tag-children = Niños
tag-friends = Amigos
tag-crowd = Multitud
tag-wedding = Boda
tag-birthday = Cumpleaños
tag-christmas = Navidad
tag-easter = Pascua
tag-halloween = Halloween
tag-new-year = Año Nuevo
tag-fireworks = Fuegos artificiales
tag-party = Fiesta
tag-concert = Concierto
tag-festival = Festival
tag-parade = Desfile
tag-graduation = Graduación
tag-picnic = Pícnic
tag-barbecue = Barbacoa
tag-dinner = Cena
tag-ceremony = Ceremonia
tag-performance = Espectáculo
tag-dance = Baile
tag-travel = Viaje
tag-hiking = Senderismo
tag-climbing = Escalada
tag-skiing = Esquí
tag-snowboard = Snowboard
tag-sailing = Vela
tag-surfing = Surf
tag-swimming = Natación
tag-diving = Buceo
tag-kayak = Kayak
tag-fishing = Pesca
tag-cycling = Ciclismo
tag-running = Correr
tag-football = Fútbol
tag-tennis = Tenis
tag-golf = Golf
tag-basketball = Baloncesto
tag-horse-riding = Equitación
tag-sport = Deporte
tag-camping = Acampada
tag-gardening = Jardinería
tag-cooking = Cocinar
tag-reading = Lectura
tag-music = Música
tag-games = Juegos
tag-sightseeing = Turismo
tag-road-trip = Viaje en coche
tag-animals = Animales
tag-dog = Perro
tag-cat = Gato
tag-bird = Pájaro
tag-horse = Caballo
tag-cow = Vacas
tag-sheep = Ovejas
tag-goat = Cabra
tag-pig = Cerdo
tag-chicken = Gallinas
tag-duck = Patos
tag-fish = Peces
tag-insect = Insectos
tag-butterfly = Mariposa
tag-rabbit = Conejo
tag-deer = Ciervo
tag-wildlife = Fauna salvaje
tag-whale = Ballena
tag-seal = Foca
tag-elephant = Elefante
tag-food = Comida
tag-meal = Plato
tag-breakfast = Desayuno
tag-cake = Pastel
tag-dessert = Postre
tag-bread = Pan
tag-fruit = Fruta
tag-vegetables = Verduras
tag-seafood = Marisco
tag-pizza = Pizza
tag-coffee = Taza de café
tag-wine = Vino
tag-beer = Cerveza
tag-drinks = Bebidas
tag-car = Coche
tag-vintage-car = Coche antiguo
tag-motorbike = Moto
tag-bicycle = Bicicleta
tag-bus = Autobús
tag-train = Tren
tag-tram = Tranvía
tag-plane = Avión
tag-boat = Barco
tag-ship = Barco grande
tag-truck = Camión
tag-tractor = Tractor
tag-toys = Juguetes
tag-books = Libros
tag-art = Arte
tag-street-art = Arte urbano
tag-sculpture = Escultura
tag-instrument = Instrumento musical
tag-computer = Ordenador
tag-phone = Teléfono
tag-clock = Reloj
tag-black-and-white = Blanco y negro
tag-macro = Primer plano
tag-aerial = Vista aérea
tag-panorama = Panorámica
tag-landscape = Paisaje
tag-silhouette = Silueta
tag-reflection = Reflejo
tag-long-exposure = Larga exposición
tag-golden-hour = Hora dorada
tag-backlight = Contraluz
tag-minimalist = Minimalista
tag-abstract = Abstracto
tag-vintage = Vintage
tag-lights = Luces de la ciudad
tag-screenshot = Captura de pantalla
tag-document = Documento
tag-receipt = Recibo
tag-whiteboard = Pizarra blanca
tag-map = Mapa
tag-sign = Letrero
tag-ticket = Entrada

## The check for a newer release and its prompt (src/updates.rs)
update-available = { $app } { $version } está disponible, con las últimas novedades y correcciones.
update-versions = v{ $from } a { $to }
update-by = por { $developer }
update-whats-new = Novedades
update-badge = Actualización
update-and-restart = Actualizar y reiniciar
update-restart = Reiniciar para actualizar
update-save-and-update = Guardar y actualizar
update-download = Descargar
update-later = Más tarde
update-dismiss = Descartar
update-close = Cerrar
update-ok = Aceptar
update-check-again = Volver a buscar
update-saving = Guardando su trabajo...
update-downloading = Descargando e instalando la actualización…
update-checking = Buscando actualizaciones…
update-installing = Instalando la actualización…
update-ready-windows = Actualización lista. Cierre { $app } para instalarla.
update-ready = La actualización está instalada. Cierre { $app } para terminar; se reinicia solo.
update-updated = { $app } se actualizó a { $version }.
update-install-failed = No se pudo instalar la actualización: { $reason }
update-failed = La actualización falló de forma inesperada.
update-stopped = La actualización se detuvo de forma inesperada.
update-check-failed = No se pudo buscar actualizaciones.
update-all-releases = Todas las versiones están en { $url }
update-up-to-date = { $app } { $version } es la versión más reciente.
update-managed = { $app } { $version } sigue la versión elegida en el lanzador, así que no se actualiza solo.
update-manual = Este tipo de instalación no puede actualizarse solo. Descargue la nueva versión.
update-start-failed = No se pudo iniciar la actualización ({ $error })
update-wait-for-work = Espere a que termine el trabajo en curso (exportar, importar…); la actualización reinicia la aplicación.

## Videos (video_view.rs)
# the text the Immich server read in a picture (OCR)
info-text-found = Texto leído
# pictures and albums others share with the account on the Immich server
immich-shared-by = Compartido por { $name }
immich-album-view-only = «{ $name }» lo comparte { $owner } contigo solo para ver: solo esa persona puede cambiarlo.
immich-shared-local-hint = Foto de otra persona: solo ella puede cambiarla en el servidor. Tus notas y retoques se quedan en este ordenador.
immich-trash-not-yours = { $n } de estas fotos las comparte otra persona: solo su propietario puede eliminarlas.
info-shared-by = Compartido por
info-length = Duración
video-panel = Vídeo
video-details = { $width } × { $height } · { $fps } fps · { $codec }
video-no-sound = Sin sonido
video-part = Parte reproducida
video-plays = De { $from } a { $to }
video-set-start = Empezar aquí
video-set-start-hint = El vídeo empieza en el fotograma mostrado ([)
video-set-end = Terminar aquí
video-set-end-hint = El vídeo termina en el fotograma mostrado (])
video-whole = Reproducir todo el vídeo
video-thumbnail = Miniatura
video-use-frame = Usar este fotograma
video-use-frame-hint = La biblioteca muestra el fotograma mostrado para este vídeo
video-default-frame = Fotograma predeterminado
video-keys = Espacio reproduce y pausa, [ y ] fijan el inicio y el final, la coma y el punto avanzan un fotograma, M quita y pone el sonido.
video-play = Reproducir (Espacio)
video-pause = Pausa (Espacio)
video-sound-on = Sonido
video-sound-off = Silencio
video-sound-hint = Quitar o poner el sonido (M)
video-unreadable = Este vídeo no se puede reproducir.

## Immich server
immich-title = Conectarse a un servidor Immich
immich-intro = AlbumCraft muestra las fotos del servidor con sus valoraciones, favoritos, leyendas, etiquetas, personas y álbumes. Lo que cambie aquí se envía de vuelta al servidor, y las aplicaciones de Immich también lo muestran.
immich-address = Dirección del servidor
immich-email = Correo electrónico
immich-password = Contraseña
immich-sign-in = Iniciar sesión
immich-signing-in = Iniciando sesión…
immich-bad-address = Esta dirección no se puede usar: { $why }
immich-unreachable = No se puede contactar con el servidor: { $error }
immich-wrong-login = El correo o la contraseña no son correctos.
immich-no-password = Este servidor solo inicia sesión mediante OAuth, que AlbumCraft aún no admite.
immich-too-old = Immich { $version } no es compatible: actualice el servidor a la última versión de Immich.
immich-failed = Immich: { $error }
immich-trashed = { $n ->
        [one] 1 foto movida a la papelera del servidor.
       *[other] { $n } fotos movidas a la papelera del servidor.
    }
immich-waiting = { $n ->
        [one] 1 cambio pendiente
       *[other] { $n } cambios pendientes
    }
immich-waiting-hint = Cambios hechos aquí que el servidor aún no ha recibido. Se guardan en este equipo y se envían en cuanto el servidor responde.
immich-refused = El servidor rechazó un cambio ({ $what }): { $error }
immich-edits-taken = { $n ->
        [one] Un recorte o giro hecho en Immich se incorporó a las ediciones de 1 foto.
       *[other] Recortes o giros hechos en Immich se incorporaron a las ediciones de { $n } fotos.
    }
immich-recipe-too-large = las ediciones son demasiado grandes para guardarlas en el servidor
ctx-publish-edited = Publicar la versión editada en Immich
ctx-publish-edited-hint = Subir la foto tal como se editó aquí, apilada sobre la original, para que las aplicaciones de Immich la muestren con todas sus ediciones. Ocupa espacio en el servidor; publicar de nuevo la reemplaza.
task-publish = { $n ->
        [one] Publicando 1 foto editada
       *[other] Publicando { $n } fotos editadas
    }
immich-published = { $n ->
        [one] 1 foto editada publicada en el servidor.
       *[other] { $n } fotos editadas publicadas en el servidor.
    }
ctx-send-immich = Enviar a Immich
folder-send-immich = Enviar la carpeta a Immich
ctx-send-immich-hint = Subir al servidor Immich las fotos que aún no tiene, con sus valoraciones, leyendas, etiquetas, ediciones y álbumes. Los archivos de aquí no cambian.
task-send = { $n ->
        [one] Enviando 1 foto a Immich
       *[other] Enviando { $n } fotos a Immich
    }
immich-sent = Enviadas al servidor: { $uploaded }. Ya estaban: { $already }.
immich-send-was-stopped = Detenido antes del final: envíe de nuevo para enviar el resto.
task-copy-from-server = { $n ->
        [one] Copiando 1 foto desde Immich
       *[other] Copiando { $n } fotos desde Immich
    }
drop-to-album = { $n ->
        [one] Poner 1 foto en { $name }
       *[other] Poner { $n } fotos en { $name }
    }
drop-send-immich = { $n ->
        [one] Enviar 1 foto a Immich
       *[other] Enviar { $n } fotos a Immich
    }
drop-copy-here = { $n ->
        [one] Copiar 1 foto de Immich en { $folder }
       *[other] Copiar { $n } fotos de Immich en { $folder }
    }
immich-copied = Copiadas del servidor en { $folder }: { $copied }. Ya estaban: { $already }.
immich-copy-was-stopped = Detenido antes del final: copie de nuevo para copiar el resto.
immich-no-original = no se pudo descargar el original
immich-not-signed-in = Inicie sesión primero en el servidor Immich.
immich-send-stopped = { $n } sin enviar: { $error }
immich-notes-unreadable = Las notas guardadas para este servidor no se pueden leer ({ $error }); se han dejado como estaban.
immich-not-here = No disponible para las fotos de un servidor Immich.
immich-switch-hint = Las fotos de { $server }
immich-section = Immich – { $name }
immich-all-pictures = Todas las fotos del servidor
immich-new-album = Nuevo álbum en el servidor
immich-sync-now = Leer los cambios ahora
immich-empty = Todavía no hay fotos en el servidor.
immich-album-local-left = { $n ->
    [one] Se dejó fuera 1 foto de este ordenador: un álbum del servidor solo contiene sus fotos. Envíela primero al servidor.
   *[other] Se dejaron fuera { $n } fotos de este ordenador: un álbum del servidor solo contiene sus fotos. Envíelas primero al servidor.
}
immich-syncing = Immich: leyendo cambios…
immich-up-to-date = Immich: al día
immich-offline = Immich: sin conexión
immich-signed-out = Immich: sesión cerrada
immich-reading-tags = Leyendo etiquetas { $done } / { $total }
immich-search-failed = La búsqueda inteligente del servidor ha fallado: { $error }
immich-person-hide-hint = Quitar a esta persona de la lista de personas, también en el servidor (un desconocido). Sus caras se quedan en el servidor.
immich-person-from-server = Immich
immich-person-from-server-hint = Caras encontradas y agrupadas por el servidor Immich
immich-person-name-empty = Hace falta un nombre.
immich-person-hidden = una persona oculta
menu-immich-connect = Conectarse a Immich…
menu-immich-sign-out = Cerrar sesión en Immich
menu-immich-show = Mostrar las fotos del servidor
menu-immich-hide = Ocultar las fotos del servidor
# XMP (xmp_view.rs, backend.rs, settings_view.rs)
ctx-write-xmp = Escribir las notas en XMP
ctx-write-xmp-hint = Poner la valoración, el pie, las etiquetas, las personas y los retoques en el XMP de las fotos, para otros programas de fotos
settings-xmp-title = XMP
settings-xmp-intro = En cada exploración, AlbumCraft lee las notas que otros programas de fotos guardan en XMP, dentro de la foto o en un archivo complementario al lado. Escribir las notas en XMP, en el menú de una foto, pone allí las notas de AlbumCraft.
settings-xmp-embedded = Cambiar el XMP dentro de los archivos de foto
settings-xmp-embedded-hint = Cuando una foto ya contiene XMP (JPEG, PNG), escribir allí las notas. Desactivado: van a un archivo complementario (foto.jpg.xmp) y el archivo de la foto no cambia.
xmp-read = { $n ->
        [one] Notas de una foto tomadas de su XMP
       *[other] Notas de { $n } fotos tomadas de su XMP
    }
xmp-read-failures = No se pudo leer XMP para { $n } imágenes. Se conservaron las notas de la biblioteca.
xmp-write-unverified = Se escribió XMP para { $n } imágenes cuyos cambios no se pudieron verificar. Vuelva a escanear para comprobar el XMP guardado.
xmp-task = { $n ->
        [one] Escribiendo el XMP de una foto
       *[other] Escribiendo el XMP de { $n } fotos
    }
xmp-result =
    Notas escritas en el XMP de { $ok } de { $total ->
        [one] { $total } foto
       *[other] { $total } fotos
    } ({ $sidecars } en archivos complementarios, { $inside } dentro de las fotos)
xmp-stopped = La escritura se detuvo antes del final.
xmp-failed-list = No escritas:
fail-xmp = No se pudo escribir el XMP: error inesperado.
settings-export-notes = Incluir las notas (XMP)
settings-export-notes-hint = La valoración, el pie, las etiquetas y las personas, en el XMP de la copia, para otros programas de fotos y sitios web. El lugar sigue el ajuste de arriba.
export-notes = Notas (XMP)
export-notes-hint = La valoración, el pie, las etiquetas y las personas, en el XMP de la copia.
settings-export-original-colours = Conservar el espacio de color del original
export-original-colours = Espacio de color original
export-original-colours-hint = Las copias de imágenes Display P3 o Adobe RGB conservan sus colores y su perfil, para imprimir o editar en otro programa. Desactivado: cada copia es sRGB, que todas las pantallas y sitios web muestran bien. Las copias enviadas por correo son siempre sRGB.

# folder_dates.rs: a folder's pictures were taken from one date to another
folder-dates = { $first } – { $last }

## Date taken (src/date_view.rs; taken-* are made by the core crate's taken.rs)

ctx-date = Fecha de la toma…
info-date-hint = Cambiar la fecha de la toma…
date-title = Fecha de la toma
date-intro = { $n ->
    [one] Cuándo se tomó esta foto. El archivo en sí no se modifica.
   *[other] Cuándo se tomaron estas { $n } fotos. Los archivos en sí no se modifican.
}
date-mode-set = La misma fecha para todas
date-mode-shift = Mover todas las fechas lo mismo (el reloj de la cámara estaba mal)
date-shift-intro = Escriba la fecha y la hora reales de { $name } (ahora { $date }): las demás se mueven lo mismo.
date-shift-by = Mueve cada foto { $by }
date-shift-none = sin cambios
date-shift-years = { $n ->
    [one] { $n } año
   *[other] { $n } años
}
date-shift-days = { $n ->
    [one] { $n } día
   *[other] { $n } días
}
date-unknown-parts = Deje vacíos el mes, el día o la hora si no los conoce.
date-year = Año
date-month = Mes
date-day = Día
date-time = Hora
date-time-hint = si se conoce
date-unknown = Desconocido
date-apply = Definir la fecha
date-reset = Usar la fecha del archivo
date-reset-hint = Olvidar la fecha definida en AlbumCraft y volver a usar la del archivo
date-bad-year = Escriba un año, por ejemplo 1978.
date-bad-day = Ese día no existe.
date-bad-time = Escriba la hora como 10:30.
date-shift-needs-day = Para mover las fechas hace falta el día exacto.
date-changed = { $n ->
    [one] Fecha cambiada para 1 foto.
   *[other] Fecha cambiada para { $n } fotos.
}
date-left-alone = { $left ->
    [one] 1 foto sin fecha exacta se quedó como estaba.
   *[other] { $left } fotos sin fecha exacta se quedaron como estaban.
}
date-month-year = { $month } de { $year }
taken-bad-date = { $text } no es una fecha (escríbala como 1978, 1978-07, 1978-07-14 o 1978-07-14T10:30)
taken-bad-year = el año debe estar entre { $first } y { $last }

# Locations from a GPS track (geotag_view.rs; core geotag.rs)
ctx-geotag = Lugares desde una ruta GPS…
ctx-geotag-hint = Situar las fotos a lo largo de una ruta GPX, según la hora de cada una
geotag-title = Lugares desde una ruta GPS
geotag-intro = { $n ->
    [one] La foto recibe la posición que tenía la ruta GPS cuando se tomó. El archivo no se modifica.
   *[other] Cada una de estas { $n } fotos recibe la posición que tenía la ruta GPS cuando se tomó. Los archivos no se modifican.
}
geotag-pick-title = Rutas GPX
geotag-filter = Rutas GPX
geotag-no-file = Aún no se ha elegido ninguna ruta.
geotag-pick = Elegir archivos GPX…
geotag-reading = Leyendo la ruta y las fechas de las fotos…
geotag-read-failed = no se pudo leer la ruta
geotag-track-span = { $points ->
    [one] 1 punto, el { $from } (hora de este ordenador)
   *[other] { $points } puntos, del { $from } al { $to } (hora de este ordenador)
}
geotag-zone = Zona horaria de las fotos
geotag-zone-pictures = La que indican las fotos, si no la de este ordenador
geotag-clock = Reloj de la cámara
geotag-clock-right = En hora
geotag-clock-slow = Atrasado
geotag-clock-fast = Adelantado
geotag-by = { "" }
geotag-gap = Como mucho
geotag-gap-hint = de un punto de la ruta
geotag-replace = Reemplazar también los lugares que las fotos ya tienen
geotag-will-place = { $n ->
    [one] Se situará 1 foto.
   *[other] Se situarán { $n } fotos.
}
geotag-outside = { $n ->
    [one] 1 tomada cuando no se registraba nada
   *[other] { $n } tomadas cuando no se registraba nada
}
geotag-kept = { $n ->
    [one] 1 conserva su lugar
   *[other] { $n } conservan su lugar
}
geotag-no-date = { $n ->
    [one] 1 sin fecha ni hora
   *[other] { $n } sin fecha ni hora
}
geotag-best-zone = { $n ->
    [one] En { $zone } se situaría 1.
   *[other] En { $zone } se situarían { $n }.
}
geotag-use-zone = Usarla
geotag-apply = Fijar lugares
geotag-apply-show = Fijar y ver en el mapa
geotag-done = { $n ->
    [one] Lugar fijado para 1 foto.
   *[other] Lugar fijado para { $n } fotos.
}
geotag-map-title = Situadas desde la ruta
geotag-gpx-too-large = { $name } es demasiado grande para ser una ruta GPS
geotag-no-points = la ruta no tiene puntos con hora

info-persons = Personas
persons-show-boxes = Mostrar las caras en la foto
persons-no-faces = No se encontraron caras en esta foto.
persons-unnamed = Persona sin nombre
persons-add-face = Añadir una cara
persons-add-face-hint = Dibuje un recuadro alrededor de una cara que el programa no ha visto
persons-remove-face = Quitar esta cara
face-added = Cara añadida
face-removed = Cara quitada

ctx-not-person = No es { $name }
ctx-not-this-person = No es esta persona
ctx-not-person-hint = Estas fotos no son de esta persona: las caras se sacan del grupo y se quita el nombre escrito en ellas
ctx-split-person = Hacer con estas una persona nueva
ctx-split-person-hint = Para un grupo que mezcla a dos personas parecidas: las caras de las fotos seleccionadas pasan a ser una persona aparte, y las demás caras que coinciden con ellas las siguen
persons-use-name = Asignar esta cara a esta persona
dialog-person = Persona
person-name-label = Nombre
person-name-empty = Escriba un nombre.
person-name-taken = Otra persona ya se llama { $name }. Para que sean una sola, arrastre una sobre la otra en la barra lateral.
person-edit = Editar persona…
person-edit-hint = Nombre, pie de foto y descripción de esta persona
person-remove = Quitar persona
person-remove-hint = Quita el nombre de las fotos y saca sus caras de la lista de personas (se pueden volver a mostrar desde la página Personas)
person-removed = { $name } quitado
person-removed-unnamed = Persona quitada
dialog-delete-faces = Eliminar todos los datos de las caras
delete-faces-question = ¿Eliminar de este ordenador todas las caras encontradas en sus fotos, los grupos y las imágenes de caras guardadas? Se conservan los nombres que ha dado, sus correcciones y los nombres escritos en las fotos. La búsqueda de caras se desactiva; puede volver a activarla en Ajustes, y las fotos se analizarán de nuevo.
delete-faces-yes = Eliminar los datos de las caras
delete-faces-done = Datos de las caras eliminados
settings-faces-delete = Eliminar todos los datos de las caras…
settings-faces-delete-hint = Elimina de este ordenador las caras encontradas, sus grupos y las imágenes de caras guardadas; los nombres y las correcciones se conservan
ctx-no-faces = Excluir de la detección de caras
ctx-no-faces-hint = Cuadros, carteles, capturas de pantalla de juegos: no se buscan sus caras ni se muestran con las personas
ctx-faces-again = Volver a buscar caras
ctx-faces-again-hint = Aquí se vuelven a buscar caras y se muestran con las personas
ctx-no-faces-by-folder = Excluido de la detección de caras con { $folder }
notice-no-faces = Excluido de la detección de caras
notice-faces-again = Se vuelven a buscar caras
settings-faces-excluded = Excluidos de la detección de caras
settings-faces-excluded-none = No hay nada excluido. Haga clic derecho en fotos o en una carpeta para excluirlas (cuadros, capturas de pantalla de juegos).
settings-faces-excluded-remove-hint = Volver a buscar caras aquí
movie-encode-failed = No se pudo hacer la película: { $error }

## Batch rename
ctx-batch-rename = Renombrar imágenes…
ctx-batch-rename-hint = Buscar y reemplazar texto en los nombres de las imágenes elegidas, con vista previa
folder-batch-rename = Renombrar imágenes…
batch-rename-title = Renombrar imágenes
batch-rename-intro = { $n ->
    [one] Buscar texto en el nombre de una imagen y reemplazarlo. Los archivos con el mismo nombre (un raw y su JPEG) y los archivos XMP adjuntos se renombran con ella.
   *[other] Buscar texto en los nombres de { $count } imágenes y reemplazarlo. Los archivos con el mismo nombre (un raw y su JPEG) y los archivos XMP adjuntos se renombran con ellas.
}
batch-rename-no-files = Las imágenes de ejemplo y las del servidor no se pueden renombrar.
batch-rename-preset = Ajuste guardado:
batch-rename-preset-none = Ninguno
batch-rename-preset-empty = Aún no hay ajustes guardados
batch-rename-preset-name = Nombre del ajuste
batch-rename-preset-save = Guardar ajuste
batch-rename-preset-saved = Ajuste { $name } guardado
batch-rename-preset-delete = Eliminar ajuste
batch-rename-find = Buscar:
batch-rename-replace = Reemplazar por:
batch-rename-match-case = Distinguir mayúsculas
batch-rename-lower-ext = Extensiones en minúsculas (.JPG → .jpg)
batch-rename-jpeg = Escribir .jpeg como .jpg
batch-rename-jpeg-hint = Solo cambia el nombre: el archivo no se convierte.
batch-rename-will = { $n ->
    [one] Un archivo para renombrar
   *[other] { $count } archivos para renombrar
}
batch-rename-unchanged = { $n ->
    [one] uno sin cambios
   *[other] { $count } sin cambios
}
batch-rename-skipped = { $n ->
    [one] uno no se puede renombrar
   *[other] { $count } no se pueden renombrar
}
batch-rename-unchanged-row = sin cambios
batch-rename-companion = mismo nombre
batch-rename-sidecar = archivo adjunto
batch-rename-case = solo mayúsculas
batch-rename-nothing = Escriba el texto que buscar o elija una opción de extensión.
batch-rename-button = Renombrar
batch-rename-confirm = { $n ->
    [one] ¿Renombrar un archivo?
   *[other] ¿Renombrar { $count } archivos?
}
batch-rename-confirm-safe = No se reemplaza ningún archivo, y puede deshacerlo.
batch-rename-confirm-skipped = { $n ->
    [one] Un archivo no se puede renombrar y conserva su nombre.
   *[other] { $count } archivos no se pueden renombrar y conservan su nombre.
}
batch-rename-back = Atrás
batch-rename-changed = Los archivos cambiaron desde la vista previa: revise la nueva vista previa.
batch-rename-done = { $n ->
    [one] Un archivo renombrado
   *[other] { $count } archivos renombrados
}
batch-rename-undone = { $n ->
    [one] Un archivo recuperó su nombre anterior
   *[other] { $count } archivos recuperaron su nombre anterior
}
rename-preset-no-name = Escriba un nombre para el ajuste.
rename-problem-taken = Ese nombre ya existe.
rename-problem-duplicate = Otro archivo recibiría el mismo nombre.
rename-problem-missing = El archivo ya no está.
rename-problem-not-local = No es un archivo de este ordenador.
rename-problem-group = Se queda con un archivo del mismo nombre que no se puede renombrar.
rename-problem-shared-sidecar = Se queda: su archivo XMP también pertenece a un archivo que no se renombra.
rename-problem-split = Se queda: los archivos de este nombre recibirían nombres distintos.
rename-problem-notes-there = La biblioteca guarda notas de una imagen con ese nombre.
rename-problem-hidden = Un nombre que empieza por . o $ ocultaría la imagen de la biblioteca.
rename-notes-there = La biblioteca guarda notas de { $name } (una imagen que estuvo ahí): no se renombró nada.
rename-no-library = Para renombrar hace falta una biblioteca guardada: no se renombró nada.
rename-recover-undecided = No se puede leer el registro de un renombrado por lotes en la biblioteca, así que los cambios de { $path } se dejan como están: revise ambos antes de quitarlo.
library-rename-pending = Primero hay que terminar un renombrado por lotes que quedó a medias: inicie AlbumCraft de nuevo y luego mueva la biblioteca.
rename-problem-name-in-use = Otros archivos ya tienen ese nombre con otra extensión.
rename-problem-spaces = Un nombre no puede empezar ni terminar con un espacio.
rename-problem-no-stem = El nombre quedaría vacío.
rename-failed = No se pudo renombrar { $path }: { $error }
rename-changed = { $name } cambió desde la vista previa: vuelva a mirar.
rename-stranded = Algunos archivos no se pudieron devolver: { $list }. La lista está en { $journal }.

## Batch rename: camera numbering
batch-rename-mode-replace = Buscar y reemplazar
batch-rename-mode-camera = Numeración de la cámara
batch-camera-label = Cámara:
batch-camera-none = Elegir una cámara
batch-camera-edit = Editar…
batch-camera-new = Nueva cámara…
batch-camera-no-profiles = Cree primero una cámara: los nombres que da (como DSC_####), cómo empiezan los nombres nuevos y el ciclo.
batch-camera-counter = Contador: ciclo { $cycle }, foto { $frame }
batch-camera-counter-date = Contador: ciclo { $cycle }, foto { $frame } ({ $date })
batch-camera-counter-none = El contador aún no está definido.
batch-camera-learn = Leer el contador de estas imágenes
batch-camera-learned = Encontrado: ciclo { $cycle }, foto { $frame }. Nombres renombrados: { $renamed } · nombres de la cámara: { $camera } · omitidos: { $other }.
batch-camera-learned-nothing = Estas imágenes no dan ningún contador: ninguna tiene un nombre renombrado o una fecha.
batch-camera-use-counter = Usar este contador
batch-camera-counter-set = Contador definido: ciclo { $cycle }, foto { $frame }.
batch-camera-start = Ciclo de la primera imagen:
batch-camera-start-auto = Automático
batch-camera-start-auto-hint = Volver a tomar el ciclo del contador de la cámara
batch-camera-from-counter = (del contador)
batch-camera-span = Las imágenes van del ciclo { $first } al { $last }.
batch-camera-checked = He comprobado el ciclo
batch-camera-checked-counter = He comprobado el contador
batch-camera-check-first = Compruebe primero el ciclo.
batch-camera-name = Nombre
batch-camera-make = Marca
batch-camera-model = Modelo
batch-camera-serial = Número de serie
batch-camera-from-pictures = De las imágenes
batch-camera-patterns = Nombres de la cámara
batch-camera-patterns-hint = Los nombres que da la cámara, # por cada cifra, separados por comas: DSC_####, _DSC####
batch-camera-prefix = Los nombres nuevos empiezan por
batch-camera-cycle-digits = Cifras del ciclo
batch-camera-first-cycle = Primer ciclo
batch-camera-example = Ejemplo: { $from } → { $to }
batch-camera-set-counter = Definir el contador:
batch-camera-cycle = ciclo
batch-camera-frame = foto
batch-camera-set = Definir
batch-camera-clear-counter = Borrar
batch-camera-save = Guardar cámara
batch-camera-delete = Eliminar cámara
batch-camera-confirm-counter = El contador de la cámara quedará en el ciclo { $cycle }, foto { $frame }.
camera-check-pattern = Indique los nombres de la cámara con un # por cada cifra, como DSC_####.
camera-check-digits = Todos los patrones necesitan el mismo número de #.
camera-check-cycle = El número de ciclo tiene de 1 a 4 cifras.
camera-check-name = Dé un nombre a la cámara.
camera-check-same-name = Otra cámara tiene ese nombre.
camera-cycle-too-big = El ciclo { $cycle } necesita más cifras de las que da el perfil.
camera-doubt-no-counter = El contador de esta cámara aún no está definido: compruebe el ciclo inicial.
camera-doubt-older = Algunas imágenes son más antiguas que el contador de la cámara: compruebe el ciclo inicial.
camera-doubt-reset = El número baja de { $after } a { $then }: puede que la numeración de la cámara se haya reiniciado. Compruebe los ciclos.
camera-doubt-same-frame = La foto { $frame } está dos veces (copias en dos carpetas, u otra cámara): las dos reciben el mismo ciclo. Compruébelas.
camera-doubt-bodies = Estas imágenes vienen de varios cuerpos de este modelo ({ $bodies } números de serie), con cuentas separadas: dé a la cámara un número de serie, o compruebe los ciclos.
camera-doubt-no-serial = Imágenes sin el número de serie de la cámara: { $pictures }. Compruebe que vienen de esta cámara.
camera-doubt-out-of-order = Imágenes renombradas fuera de orden por fecha: { $pictures }. Compruebe el contador.
camera-doubt-no-date = Nombres de la cámara sin fecha de toma, dejados fuera: { $pictures }. El contador puede quedar demasiado bajo.
camera-doubt-same-second = Nombres de la cámara tomados en el mismo segundo que el más alto renombrado, sin fracción de segundo para ordenarlos: { $pictures }. El contador puede quedar un ciclo demasiado alto.
rename-problem-no-number = El nombre no sigue el patrón de la cámara.
rename-problem-other-camera = Tomada con otra cámara.
rename-problem-no-date = Sin fecha de toma: no se conoce su lugar en la cuenta de la cámara.
rename-problem-disagree = El archivo raw y su JPEG no coinciden en la fecha, la cámara o su número de serie.
batch-rename-intro-camera = { $n ->
    [one] Nombrar una imagen según la numeración de su cámara: un prefijo, el ciclo (cuántas veces dio la vuelta el contador de la cámara) y el número de la cámara. Un raw y su JPEG reciben el mismo nombre.
   *[other] Nombrar { $count } imágenes según la numeración de su cámara: un prefijo, el ciclo (cuántas veces dio la vuelta el contador de la cámara) y el número de la cámara. Un raw y su JPEG reciben el mismo nombre.
}
rename-journal-failed = No se pudo guardar la lista de cambios de nombre ({ $error }): no se renombró nada.
rename-recover-unreadable = La lista de cambios de nombre { $path } no se puede leer: revísela antes de borrarla.
rename-recover-kept = Algunos cambios de nombre interrumpidos no se pudieron terminar sin adivinar: { $list }. La lista está en { $path }.
rename-recover-missing = { $name } no está donde se dejó
rename-recover-taken = { $name } lo ocupa otro archivo
rename-recover-twice = { $name } tiene varios nombres
rename-undo-unknown = La biblioteca no conoce este cambio de nombre (ya no se puede deshacer).
rename-undo-twice = Este cambio de nombre ya se deshizo.
rename-undo-undo = Un Deshacer no se puede deshacer: vuelva a renombrar los archivos.
rename-undo-changed = { $name } cambió desde que se renombró: se deja como está.
rename-undo-gone = { $name } ya no está en la biblioteca.
rename-unsafe-disk = este disco no puede renombrar un archivo sin riesgo de reemplazar otro ({ $error })
rename-twice = { $name } aparece dos veces en la lista.
rename-not-saved = Los archivos se renombraron pero la biblioteca no se pudo guardar ({ $error }): AlbumCraft lo termina al volver a iniciarse.
batch-rename-undo-sidecars = { $n ->
    [one] Un archivo XMP se reescribió después del cambio de nombre ({ $names }). Deshacer lo devuelve tal como está ahora.
   *[other] { $n } archivos XMP se reescribieron después del cambio de nombre ({ $names }). Deshacer los devuelve tal como están ahora.
}

## Stacks
info-stack = Pila
stack-open = Abrir pila
stack-close = Cerrar pila
stack-make-cover = Poner encima de la pila
stack-unstack = Deshacer la pila
stack-unstack-hint = Volver a mostrar estas fotos por separado
stack-unstacked = { $n ->
    [one] Pila deshecha
   *[other] { $n } pilas deshechas
}
stack-cover-set = { $name } está ahora encima de su pila
rename-stack-too = { $n ->
    [one] La otra foto de su pila recibe el mismo nombre.
   *[other] Las { $n } otras fotos de su pila reciben el mismo nombre.
}
menu-open-stacks = Abrir todas las pilas
menu-close-stacks = Cerrar todas las pilas
settings-stacks = Pilas
settings-stacks-by-name = Apilar las fotos que solo difieren en la extensión
settings-stacks-by-name-hint = Un archivo RAW y su JPEG (DSC_0001.NEF y DSC_0001.JPG), o una foto y su vídeo Live Photo, se muestran como una sola foto con un número. El JPEG se muestra encima.

## Settings › Interface › Monitor colour profile (monitor.rs)
settings-monitor = Perfil de color de la pantalla
settings-monitor-system = El perfil del sistema para esta pantalla
settings-monitor-off = Ninguno (mostrar las imágenes en sRGB)
settings-monitor-file = Un archivo de perfil
settings-monitor-choose = Elegir archivo…
settings-monitor-pick-title = Perfil de color de la pantalla
settings-monitor-filter = Perfiles ICC
settings-monitor-reading = Leyendo el perfil…
settings-monitor-converted = Las imágenes se muestran a través de «{ $name }».
settings-monitor-same = «{ $name }» describe sRGB: las imágenes se muestran tal cual.
settings-monitor-unusable = Este perfil no se puede usar ({ $why }): las imágenes se muestran en sRGB.
settings-monitor-problem = No se pudo leer el perfil: { $why }
settings-monitor-none = El sistema no da ningún perfil: las imágenes se muestran en sRGB.
settings-monitor-macos = macOS ya muestra cada ventana a través del perfil de la pantalla.
settings-monitor-from = Desde { $from }
settings-monitor-again = Leer de nuevo
settings-monitor-again-hint = Tras cambiar el perfil de la pantalla en los ajustes del sistema
settings-monitor-note = En una pantalla de gama amplia, las imágenes parecen demasiado saturadas sin su perfil. El perfil de la pantalla principal se usa en todas las pantallas.

## Print screen: the printer's colours (print_view.rs, printer_colours_ui)
print-colours-driver = Colores: ajustados por CUPS al perfil del controlador «{ $name }» (perceptual).
print-colours-none = Colores: enviados en sRGB (el controlador de esta impresora no tiene perfil de color).
print-colours-unknown = Colores: no se pudo leer el perfil del controlador ({ $why }).
print-colours-hint = { $n ->
    [one] El controlador tiene un perfil de color.
   *[other] El controlador tiene { $n } perfiles de color; CUPS usa el del tipo de papel y la calidad ajustados para esta impresora en la configuración del sistema.
}

## Named imports (core)
import-name-no-camera = El perfil de cámara elegido para los nombres ya no existe: elija otro.
import-name-no-cameras = Todavía no hay ningún perfil de cámara: cree uno primero en Renombrar imágenes…
import-name-no-preset = No hay ningún ajuste de renombrado llamado { $name }.
import-name-preset-camera = El ajuste { $name } usa un perfil de cámara que ya no existe: cambie el ajuste.
import-reason-taken = Ya hay un archivo con ese nombre en la carpeta.
import-reason-twice = Otra imagen recibiría el mismo nombre.
import-reason-in-use = Ya hay imágenes con ese nombre en la carpeta, u otra imagen también lo recibe.
import-reason-notes = La biblioteca guarda notas de una imagen con ese nombre allí.
import-reason-no-profile = Ningún perfil de cámara encaja sin duda: elija uno.
import-reason-unknown-profile = Su perfil de cámara ya no existe.
import-reason-unsupported = Esta versión no puede importar { $name }, y la imagen no se separa de él.
import-reason-unreadable = { $name } no se puede leer en la tarjeta.
import-reason-in-library = La biblioteca ya tiene estas imágenes.
import-reason-imported = Una importación anterior copió estas imágenes.
import-reason-partly = La biblioteca tiene algunos de estos archivos, no todos: copie la imagen entera o déjela.
import-dest-bad = El destino debe ser la ruta completa de una carpeta dentro de una carpeta existente.
import-dest-name = El nombre de la carpeta de destino no se puede leer como texto: elija otro.
import-dest-parent = No se puede usar { $folder }: { $error }
import-dest-unreadable = No se puede leer la carpeta { $folder }: { $error }
import-dest-not-folder = { $folder } no es una carpeta.
import-dest-overlap = El destino no puede estar dentro de la carpeta de origen ni contenerla.
import-name-no-library = Para nombrar al importar hace falta una biblioteca guardada.
import-source-bad = El origen debe ser la ruta completa de una carpeta.
import-source-unreadable = No se puede leer { $folder }: { $error }
import-source-not-folder = { $folder } no es una carpeta.
import-files-unknown = No son imágenes del origen: { $files }
import-commit-unreadable = No se puede leer el registro { $path }: revíselo antes de borrarlo.
import-busy = Hay otra importación en curso en esta biblioteca: vuelva a intentarlo cuando termine.
import-stale = Algo cambió desde la vista previa (un archivo, un nombre, el contador de una cámara): revise la nueva vista previa.
import-confirm = Revise primero las dudas de la numeración de cámara y confírmelas.
import-conflicts = { $n } imágenes no se pueden copiar con los nombres mostrados: déjelas fuera o cambie los nombres.
import-named-truncated = La carpeta tiene más imágenes de las que lista una importación: elija una carpeta más pequeña.
import-nothing = No hay nada que copiar.
import-dest-unsafe = En { $folder } no se pueden nombrar copias sin riesgo de reemplazar un archivo ({ $error }): elija una carpeta en otro disco.
import-source-changed = { $name } cambió en la tarjeta desde la vista previa.
import-source-gone = Ya no se puede leer { $name }.
import-copy-failed = No se pudo copiar { $name }: { $error }
import-verify-failed = La copia de { $name } no es igual al original: puede que el disco esté fallando.
import-name-appeared = { $name } apareció en la carpeta desde la vista previa.
import-publish-failed = No se pudo dar su nombre a { $name }: { $error }
import-commit-failed = No se pudo registrar la importación ({ $error }): la imagen se retiró.
import-recover-unreadable = No se puede leer el registro de una importación en { $path }: revíselo antes de borrarlo.
import-recover-changed = { $path } cambió desde que AlbumCraft lo creó: revíselo antes de borrarlo.
import-recover-unproven = { $path } tiene un nombre que reservó una importación, pero AlbumCraft no lo creó: revíselo antes de borrarlo.
import-recover-evidence = No se puede leer el registro { $path } de una importación ({ $error }): sus copias se conservan.
import-library-unreadable = No se pudo leer la biblioteca durante la importación ({ $error }): las fotos copiadas hasta ahora se quedan.
import-profile-changed = La cámara { $name } se cambió en otra ventana o programa durante la importación: las fotos copiadas hasta ahora se quedan; vuelve a previsualizar para importar el resto.
import-copy-changed = { $name } se cambió, sustituyó o quitó en la carpeta durante la importación: lo que hay ahora se queda.
import-name-claimed = { $name } recibió notas en la biblioteca durante la importación: vuelve a previsualizar para importar el resto.
import-request-reused = El id de solicitud { $id } se usó para otra importación ({ $transaction }): use un id nuevo para una importación nueva.
import-unresolved = Una importación anterior a esta biblioteca no pudo terminarse; no se importa nada hasta revisar esto:
import-recovered = AlbumCraft se detuvo durante esta importación; se terminó al volver a abrir la biblioteca.
library-import-pending = Hay una importación en curso o detenida a medias: deje que termine (o vuelva a abrir AlbumCraft) y luego mueva la biblioteca.

## Named imports (window)
import-names = Nombres
import-names-keep = Mantener los nombres de la tarjeta
import-names-preset = Ajuste de renombrado
import-names-camera = Numeración de cámara
import-names-replace = Buscar y reemplazar
import-names-each-camera = La cámara de cada imagen
import-names-no-presets = Todavía no hay ningún ajuste de renombrado guardado.
import-names-no-cameras = Todavía no hay perfiles de cámara: cree uno en Renombrar imágenes…
import-names-find = Buscar
import-names-replace-with = Reemplazar por
import-names-match-case = Distinguir mayúsculas
import-names-lower-ext = Extensión en minúsculas
import-names-jpg = .jpeg como .jpg
import-names-planning = Calculando los nombres…
import-names-summary = { $n ->
    [one] Una imagen ({ $files } archivos) se copiará con su nombre nuevo.
   *[other] { $n } imágenes ({ $files } archivos) se copiarán con sus nombres nuevos.
}
import-names-example = { $from } → { $to }
import-names-counter = { $camera }: { $before } → { $after }
import-names-dups = { $n ->
    [one] Una imagen ya está en la biblioteca.
   *[other] { $n } imágenes ya están en la biblioteca.
}
import-names-held = { $n ->
    [one] Una imagen no se puede copiar como estaba previsto: { $why }
   *[other] { $n } imágenes no se pueden copiar como estaba previsto, por ejemplo: { $why }
}
import-names-skip = Copiar las demás y dejar esas en la tarjeta
import-names-doubts = { $camera }: { $doubts }
import-names-confirm = He revisado la numeración: es correcta
import-names-no-undo = Una importación no se puede deshacer; su recibo enumera cada copia.
import-names-new = Nombre nuevo: { $name }
import-names-held-one = Se queda en la tarjeta: { $why }
import-named-done = { $n ->
    [one] Una imagen ({ $files } archivos) copiada en { $path }.
   *[other] { $n } imágenes ({ $files } archivos) copiadas en { $path }.
}
import-named-held = { $n ->
    [one] Una imagen se quedó en la tarjeta.
   *[other] { $n } imágenes se quedaron en la tarjeta.
}
import-named-failed = La importación no empezó: { $error }
