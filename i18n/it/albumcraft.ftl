# Testo dell'interfaccia di AlbumCraft, in italiano.

language-name = Italiano

## Shared buttons and words

button-ok = OK
button-cancel = Annulla
button-close = Chiudi
button-remove = Rimuovi
button-save = Salva
add-folder = Aggiungi cartella…
scan-again = Analizza di nuovo

## Settings dialog

settings-title = Impostazioni
settings-saved-note = Le modifiche vengono salvate man mano.

settings-section-interface = Interfaccia
settings-section-folders = Cartelle
settings-section-editing = Modifica
settings-section-slideshow = Presentazione
settings-section-export = Esportazione
settings-section-maps = Mappe
settings-section-storage = Archiviazione
settings-section-ai = Funzioni IA

## Settings > Interface

settings-language = Lingua
settings-language-system = Come il sistema ({ $language })
settings-language-note = È possibile aggiungere altre lingue come file di traduzione; vedi i18n/ nel codice sorgente.
settings-theme = Tema
theme-system = Come il sistema
settings-style = Stile
style-calm = Sobrio
style-bright = Luminoso
settings-style-note = Luminoso aggiunge sfumature e icone a colori.
theme-light = Chiaro
theme-dark = Scuro

## Dialogs (src/dialogs.rs)

dialog-new-album = Nuovo album
dialog-rename-album = Rinomina album
dialog-tags = Tag e persone
dialog-gallery = Galleria web
dialog-movie = Filmato
dialog-about = Informazioni su AlbumCraft
dialog-online-maps = Mappe
dialog-faces = Volti
dialog-print-review = Verifica
dialog-trash = Sposta nel cestino

new-album-name = Nome dell'album:
new-album-adds = { $n ->
    [one] La foto selezionata verrà aggiunta.
   *[other] Le { $n } foto selezionate verranno aggiunte.
}
new-album-create = Crea
rename-album-rename = Rinomina

tags-people = Persone:
tags-intro = { $n ->
    [one] Tag della foto selezionata. Le modifiche valgono subito.
   *[other] Tag delle { $n } foto selezionate. Le modifiche valgono subito.
}
tags-type = Scrivi un tag, o più tag separati da virgole
tags-library = I tuoi tag (un clic lo aggiunge o lo toglie):
tags-none-yet = Ancora nessun tag.
tags-chip-remove = { $n ->
    [one] Clic per toglierlo ({ $n } foto lo ha)
   *[other] Clic per toglierlo ({ $n } foto lo hanno)
}
tags-chip-some = { $n ->
    [one] Solo alcune lo hanno: clic per metterlo su tutte ({ $n } foto lo ha)
   *[other] Solo alcune lo hanno: clic per metterlo su tutte ({ $n } foto lo hanno)
}
tags-chip-add = { $n ->
    [one] Clic per aggiungerlo ({ $n } foto lo ha)
   *[other] Clic per aggiungerlo ({ $n } foto lo hanno)
}
tags-more = +{ $n } altri: scrivi per trovarli
tags-filter = Cerca un tag…
tags-manage = Gestisci i tag…
tags-manage-title = Gestisci i tag
tags-manage-intro = Scegli un tag a sinistra per rinominarlo, unirlo a un altro, metterlo sotto un altro tag o eliminarlo.
tags-manage-note = Un tag mostra anche le foto dei tag che stanno sotto di lui. Le modifiche valgono subito.
tags-new = Nuovo tag
tags-create = Crea
tags-create-hint = Un tag che nessuna foto ha ancora, per esempio un gruppo sotto cui mettere altri tag
tags-count = { $n ->
    [one] { $n } foto
   *[other] { $n } foto
}
tags-count-under = { $n ->
    [one] { $n } foto, { $total } con i tag sottostanti
   *[other] { $n } foto, { $total } con i tag sottostanti
}
tags-name = Nome
tags-rename = Rinomina
tags-merge = Unisci
tags-merge-note = { $tag } esiste già: i due diventano un solo tag.
tags-merge-into = Unisci a
tags-merge-hint = Le foto con { $tag } ricevono invece il tag scelto
tags-choose = Scegli un tag…
tags-under = Sotto
tags-top = (livello principale)
tags-show = Mostra le foto
tags-delete = Elimina il tag
tags-delete-hint = { $n ->
    [one] Lo toglie da { $n } foto; i tag sottostanti salgono
   *[other] Lo toglie da { $n } foto; i tag sottostanti salgono
}
tags-renamed = { $from } rinominato in { $to }
tags-merged = { $from } unito a { $to }
tags-moved = { $tag } spostato
tags-deleted = { $n ->
    [one] { $tag } tolto da { $n } foto
   *[other] { $tag } tolto da { $n } foto
}
button-done = Fatto
info-all-tags = Tutti i tag…
info-all-tags-hint = La finestra Tag, con tutti i tag della libreria
menu-manage-tags = Gestisci i tag…
bar-tags = Tag
bar-tags-hint = I tuoi tag: un clic mostra le foto di un tag
tags-add = Aggiungi
tags-proposed = Proposti:
tags-proposed-hint = Aggiungi questo tag (clic destro: non è adatto)
tags-not-this = Non «{ $tag }»: non proporlo qui

gallery-intro = { $n ->
    [one] Una pagina web con una foto e le tue modifiche, leggibile in qualsiasi browser o da pubblicare su un servizio di hosting.
   *[other] Una pagina web con { $n } foto e le tue modifiche, leggibile in qualsiasi browser o da pubblicare su un servizio di hosting.
}
gallery-title = Titolo:
gallery-theme = Tema:
gallery-layout = Disposizione:
gallery-size = Dimensione delle foto:
gallery-size-medium = Media (1280 pixel, file leggeri)
gallery-size-large = Grande (2048 pixel, per schermi grandi)
gallery-captions = Mostra le didascalie
gallery-make = Scegli la cartella e crea…



# $fade and $motion are "yes" or "no"
movie-intro = { $n ->
    [one] Un video di una foto come nella presentazione: { $seconds } s
   *[other] Un video di { $n } foto come nella presentazione: { $seconds } s ciascuna
}{ $fade ->
    [yes] , con dissolvenze
   *[no] {""}
}{ $motion ->
    [yes] , con panoramica e zoom
   *[no] {""}
}.
movie-length = Durata: circa { $seconds } s. Modifica i tempi e gli effetti nella barra della presentazione o in Impostazioni.
movie-music = Musica
movie-other-music = Altra musica…
movie-add-music = Aggiungi musica…
movie-no-ffmpeg = Questa versione di AlbumCraft è stata compilata senza supporto video, quindi non può creare filmati.
movie-make = Scegli il file e crea…
movie-preview = Anteprima come presentazione

# $count is $n written with thousands separators; $size is like "12.5 MB"
trash-question = { $n ->
    [one] Spostare nel cestino la foto scartata ({ $size })?
   *[other] Spostare nel cestino le { $count } foto scartate ({ $size })?
}
trash-explain = I file vengono rimossi dalle loro cartelle. Puoi recuperarli dal cestino del sistema finché non viene svuotato.
trash-move = Sposta nel cestino

print-review-remove = Rimuovi queste foto
print-review-print = Stampa comunque

about-text = Un organizzatore di foto per il computer: sfoglia le tue cartelle di foto, crea album, scegli, scarta e valuta le foto, correggile e ritoccale, e avvia presentazioni.
about-edits = Le modifiche non alterano mai i file originali; vengono applicate quando guardi o esporti una foto.
about-credits = Mappa integrata: Natural Earth (pubblico dominio). Elenco delle città: GeoNames (CC BY 4.0). Mappe online: © collaboratori di OpenStreetMap (ODbL).

first-start-title = Benvenuto in AlbumCraft
first-start-intro = Scegli dove sono le tue foto e dove conservare le tue note. Non viene letto nulla prima di premere Inizia, e potrai cambiare entrambe le scelte più tardi nelle Impostazioni.
first-start-library-there = In questa cartella c'è già una libreria di AlbumCraft. Verrà aperta con le cartelle e le note salvate al suo interno.
first-start-start = Inizia

online-maps-question = Mostrare mappe dettagliate da Internet?
online-maps-what = AlbumCraft può mostrare dove sono state scattate le tue foto. Con le mappe online scarica le mappe da OpenStreetMap e può cercare indirizzi quando indichi un luogo.
online-maps-privacy = Le tue foto e le loro posizioni non vengono mai inviate. I server delle mappe vedono il tuo indirizzo internet, le zone che guardi e i luoghi che cerchi.
online-maps-offline = Senza le mappe online, AlbumCraft usa la sua mappa del mondo e l'elenco di città integrati e non si connette a Internet.
online-maps-later = Potrai cambiarlo più tardi sulla mappa o in Impostazioni (menu principale): Mappe.
online-maps-use = Usa le mappe online
online-maps-builtin = Solo la mappa integrata
faces-question = Trovare le persone nelle tue foto?
faces-what = AlbumCraft può trovare i volti nelle tue foto e raggrupparli per persona, così devi solo dare un nome a ogni gruppo.
faces-privacy = Avviene solo su questo computer: nessuna foto né alcun volto viene inviato, e ciò che descrive i volti non finisce né nel file della libreria né nelle copie esportate.
faces-download = Serve un download di { $size } (il riconoscitore di volti); poi la libreria viene analizzata in background.
faces-later = Potrai cambiarlo più tardi in Impostazioni (menu principale): Funzioni IA.
faces-yes = Trova i volti
faces-not-now = Non ora

## Notices at the bottom of the window

notice-undo = Annulla
notice-show = Mostra nella cartella
notice-close = Chiudi questo messaggio
notice-no-file-manager = Impossibile aprire il gestore di file: { $error }

## Settings dialog sections (src/settings_view.rs)

count-pictures = { $n ->
    [one] { $n } foto
   *[other] { $n } foto
}

settings-bar = Barra in fondo alla libreria
settings-bar-compact = Compatta: una sola riga, mostrata quando ci sono foto selezionate
settings-bar-tray = Vassoio: miniature delle foto selezionate e pulsanti grandi
settings-bar-note = Nella barra compatta i pulsanti perdono il nome quando la finestra è stretta. Quando i pulsanti non entrano, la barra scorre di lato.
settings-scroll = Barra di scorrimento della libreria
settings-scroll-position = Posizione: il punto della maniglia è il punto nella libreria
settings-scroll-speed = Velocità: la maniglia resta al centro; più la trascini in alto o in basso, più velocemente scorre la libreria
settings-scroll-note = La maniglia è sempre abbastanza alta da essere afferrata. In modalità Velocità torna al centro quando la rilasci; rotellina e tasti funzionano come al solito.
settings-thumb-size = Dimensione delle foto nella libreria
settings-updates = Aggiornamenti
settings-updates-at-start = Cerca aggiornamenti all'avvio di AlbumCraft
settings-updates-note = Questa è AlbumCraft { $version }. La ricerca chiede a GitHub l'ultima versione; non viene inviato nient'altro. Se ce n'è una, scegli tu se installarla.
settings-updates-check-now = Cerca ora

settings-folders-intro = La libreria mostra le foto di queste cartelle e delle loro sottocartelle dove si trovano: nulla viene copiato o spostato. Per copiare foto da una scheda di memoria o da una fotocamera, usa Importa.
settings-folders-none = Ancora nessuna cartella: vengono mostrate foto di esempio.
settings-folders-rescan-hint = Cerca ora le foto nuove, modificate ed eliminate
folders-title = Cartelle della libreria
folders-intro = Scegli quali cartelle e sottocartelle mostra la libreria.
folders-safe = I tuoi file restano dove sono: niente viene copiato, spostato o eliminato.
folders-reading = Lettura delle cartelle…
folders-search = Cerca una cartella
folders-truncated = Ci sono troppe cartelle: sono elencate solo le prime 20 000.
folders-legend-on = Mostrata
folders-legend-partial = Mostrata in parte
folders-legend-off = Esclusa
folders-summary = { $roots ->
    [one] 1 cartella della libreria
   *[other] { $roots } cartelle della libreria
} · { $out ->
    [0] niente escluso
    [one] 1 sottocartella esclusa
   *[other] { $out } sottocartelle escluse
}
folders-note = Una cartella non spuntata non è mostrata nella libreria, con tutto ciò che contiene; le tue note sulle sue foto restano. Le nuove sottocartelle seguono la scelta della cartella che le contiene.
folders-reread-hint = Rileggi le cartelle sul disco
folders-save = Salva
folders-saved = Le cartelle della libreria sono state modificate.
folders-root-on-hint = Togli la spunta per rimuovere questa cartella dalla libreria
folders-root-off-hint = Spunta per tenere questa cartella nella libreria
folders-on-hint = Togli la spunta per escludere questa cartella dalla libreria, con tutto ciò che contiene
folders-off-hint = Spunta per mostrare questa cartella nella libreria
folders-badge-removed = Rimossa
folders-badge-off = Esclusa
settings-folders-left-out = { $n ->
    [one] 1 sottocartella è esclusa.
   *[other] { $n } sottocartelle sono escluse.
}
settings-folders-manage = Scegli le cartelle…
settings-folders-manage-hint = Aggiungi cartelle alla libreria e spunta le sottocartelle da mostrare
hot-title = Cartella osservata
hot-intro = Una cartella osservata per le nuove foto, per esempio quella in cui una fotocamera collegata salva gli scatti: compaiono nella libreria appena vengono scritti.
hot-watch = Osserva la cartella
hot-none = Nessuna cartella scelta.
hot-choose = Scegli…
hot-choose-title = Scegli la cartella osservata
hot-show = Apri ogni nuova foto
hot-show-hint = Mostra la foto più recente nel visore appena arriva
hot-added-to-library = { $path } è stata aggiunta alla libreria.
hot-left-out = Quella cartella è esclusa dalla libreria: spuntala prima in Scegli le cartelle….
hot-new = { $n ->
    [one] Nuova foto: { $name }
   *[other] { $n } nuove foto, l’ultima { $name }
}

settings-edit-opens = La scheda Modifica si apre su
settings-edit-basic = Base: correzioni con un clic e strumenti
settings-edit-advanced = Avanzate: i cursori
settings-info-panel = Pannello informazioni
settings-info-show = Mostra il pannello informazioni nell'editor (I)

settings-timing = Tempi
settings-next-after = Foto successiva dopo
settings-note-paused = La barra spaziatrice mette in pausa la presentazione, ← e → permettono di spostarsi.
settings-note-manual = Ogni foto resta visibile finché non passi alla successiva con → o con i pulsanti. Il visualizzatore a schermo intero (F11) avanza comunque da solo.
settings-effects = Effetti
settings-fade = Dissolvenza tra le foto
settings-motion = Panoramica e zoom lenti
settings-motion-subtle = Lieve
settings-motion-medium = Medio
settings-captions = Mostra le didascalie
settings-viewer-note = Il visualizzatore a schermo intero (F11 nell'editor) parte sempre senza dissolvenza né panoramica e zoom.
settings-music = Musica
settings-music-play = Riproduci musica durante le presentazioni
settings-music-another = Scegline un'altra…
settings-music-choose = Scegli la musica…
settings-movies-note = Anche i filmati creati con le foto usano queste impostazioni.

settings-export-note = Con cosa parte la vista Esporta.
settings-export-size = Dimensione delle foto
settings-export-quality = Qualità JPEG
settings-export-info = Informazioni nelle copie
settings-export-gps = Includi il luogo dello scatto (GPS)
settings-export-gps-hint = Disattiva prima di condividere le foto se non vuoi che altri vedano il luogo.
settings-export-exif = Includi i dati della fotocamera (EXIF)
settings-export-exif-hint = Fotocamera, obiettivo, esposizione e data dello scatto, copiati dal file originale. Il luogo segue l'impostazione precedente.
settings-creator = Autore
settings-creator-hint = Il tuo nome
settings-copyright = Copyright
settings-copyright-hint = © Il tuo nome
settings-credit-note = Scritti in ogni copia (EXIF), al posto di quelli dell'originale. Anche le copie inviate per e-mail seguono queste impostazioni. La firma o il logo si sceglie nella vista Esporta.

settings-maps-online = Mappe online
settings-maps-use = Usa le mappe online (OpenStreetMap)
settings-maps-note = Mappe dettagliate e ricerca di indirizzi. Le tue foto e le loro posizioni non vengono mai inviate; i server delle mappe vedono il tuo indirizzo internet, le zone che guardi e i luoghi che cerchi. Disattivate: solo la mappa del mondo e l'elenco di città integrati, e nessuna connessione a Internet.
settings-maps-tiles = Tessere di mappa scaricate
settings-maps-tiles-after = Le tessere di mappa vengono scaricate di nuovo quando serve.

settings-notes = Le tue note
settings-notes-note = Note, didascalie, tag, modifiche e album sono conservati in un unico file; i tuoi file di foto non vengono mai modificati.
settings-library-change = Cambia cartella…
settings-library-change-hint = Tieni il file della libreria in un'altra cartella, per esempio accanto alle tue foto
settings-library-default = Torna alla cartella predefinita
settings-library-default-hint = Tieni di nuovo il file della libreria nella cartella di AlbumCraft
settings-library-note = In una cartella scelta da te, il file si chiama albumcraft-library.json. Se la cartella ne contiene già uno, AlbumCraft propone di aprirlo.
settings-library-portable = Tienilo nella cartella delle foto e resteranno insieme: puoi spostare quella cartella, ripristinarla da un backup o aprirla su un altro computer, e AlbumCraft ritrova le foto.
settings-library-moved = La libreria ora è salvata in { $path }
settings-library-move-failed = Impossibile spostare la libreria: { $error }
settings-library-open-failed = Impossibile aprire quella libreria: { $error }
settings-library-opened = Libreria aperta da { $path }
dialog-library-there = C'è già una libreria
library-there-text =
    Quella cartella contiene già una libreria di AlbumCraft:
    { $path }

    Aprirla al posto di quella attuale?
library-there-current = La libreria attuale resta com'è, in { $path }.
library-there-open = Apri quella libreria
settings-thumbs = Miniature
settings-thumbs-after = Le miniature vengono rifatte dalle foto quando serve (più lento per un po').
cache-on-disk = { $size } su disco
cache-measuring = Misurazione in corso…
cache-empty = Svuota

settings-ai-soon = Non ancora disponibile. Previsto:
settings-ai-faces = Volti
settings-ai-faces-text = individuare i volti e raggrupparli per persona; i gruppi li nomini tu. Un download di circa 10-40 MB.
settings-ai-search = Ricerca intelligente
settings-ai-search-text = trovare foto descrivendole («neve», «torta di compleanno»). Leggera (inglese, circa 100 MB) o multilingue (circa 400 MB).
settings-ai-tags = Suggerimenti di tag
settings-ai-tags-text = tag proposti in base al contenuto della foto.
settings-ai-intro = Trovare i volti, cercare descrivendo una foto, proporre tag. Tutto viene calcolato su questo computer: nessuna foto, nessun volto e nessun testo di ricerca viene inviato altrove. Le reti di cui queste funzioni hanno bisogno vengono scaricate solo quando lo chiedi, dalle versioni pubblicate di AlbumCraft.
settings-ai-unavailable = Questa versione di AlbumCraft non può eseguire reti: queste funzioni non sono disponibili.
settings-ai-library-missing = Il file { $file } fornito con AlbumCraft non è stato trovato accanto al programma, che quindi non può eseguire reti: queste funzioni non sono disponibili. Reinstallare AlbumCraft lo ripristina.
settings-ai-networks = Reti
settings-ai-pack-size = { $size }  ·  licenza: { $licence }
settings-ai-remove = Rimuovi
settings-ai-enable = Usa le funzioni di IA
settings-ai-enable-hint = Analisi della libreria in background, ricerca intelligente, Altre foto simili e tag proposti
settings-ai-off-note = Le funzioni di IA sono disattivate: nessuna rete viene caricata o eseguita e la libreria non viene analizzata. Le reti scaricate e quanto già trovato restano su questo computer.
settings-ai-other-kept = { $pack } è ancora su questo computer ({ $size })
settings-ai-remove-hint = Rimuovi le reti da questo computer. Ciò che è stato trovato nelle tue foto viene conservato.
settings-ai-downloaded = Scaricato
settings-ai-downloading = Download in corso… (vedi la barra in basso)
settings-ai-download = Scarica
settings-ai-remove-failed = Impossibile rimuovere le reti: { $error }
settings-ai-search-uses = La ricerca intelligente usa
settings-ai-download-task = Download di { $pack }
settings-ai-analysis = Analisi della libreria
settings-ai-analysis-text = Ogni foto viene analizzata una volta, in background, quando AlbumCraft non ha altro da fare. Si ferma alla chiusura di AlbumCraft e riprende all'avvio successivo.
settings-ai-progress = { $n ->
    [one] { $done } di { $total } foto analizzata
   *[other] { $done } di { $total } foto analizzate
}
settings-ai-progress-paused = { $n ->
    [one] { $done } di { $total } foto analizzata (in pausa)
   *[other] { $done } di { $total } foto analizzate (in pausa)
}
settings-ai-all-analysed = Tutte le foto sono analizzate.
settings-ai-nothing = Niente da analizzare: nessuna rete è scaricata.
settings-ai-pause = Metti in pausa l'analisi
settings-faces-enable = Trova i volti e raggruppali per persona
settings-faces-enable-hint = I volti vengono trovati dall'analisi in background; la rete Volti li raggruppa per persona
settings-faces-privacy = I dati dei volti restano su questo computer, fuori dal file della libreria, dai file collaterali e dalle copie esportate.
settings-faces-without-pack = Senza la rete Volti, i volti vengono trovati ma non raggruppati per persona.
settings-faces-count = Volti trovati: { $faces }. In un gruppo: { $grouped }. Gruppi di almeno tre volti: { $groups }.

export-size-original = Dimensione originale
export-size-very-large = Molto grande (2560 pixel)
export-size-large = Grande (1600 pixel)
export-size-small = Piccola, per e-mail (800 pixel)

## Export view (src/export_view.rs)

filter-pictures = Foto
view-back-editor = Editor
view-back-library = Libreria
view-back-hint = Indietro (Esc)

export-title = Esporta
export-count-all = { $n ->
    [one] { $n } foto
   *[other] { $n } foto
}
export-count-some = { $n } su { $total } foto
export-select-first = Seleziona prima delle foto.
export-logo-unreadable = Il logo { $path } non è leggibile.
export-task = { $n ->
    [one] Esportazione di { $n } foto
   *[other] Esportazione di { $n } foto
}
export-save-into = Salva in
export-choose-folder = Scegli una cartella…
export-choose-folder-hint = Scegli la cartella per le copie
export-safe = Nulla viene sovrascritto; gli originali non vengono modificati.
export-go = { $n ->
    [one] Esporta { $n } foto
   *[other] Esporta { $n } foto
}
export-dialog-title = Esporta le foto in…

export-size = Dimensione
export-size-other = Altra:
export-size-pixels = { " " }pixel
export-size-note = Il lato più lungo. Le foto non vengono mai ingrandite.
export-format = Formato
export-format-none = Libero (dimensione sotto)
export-format-note = Ogni copia viene ritagliata in questa forma e portata a questa dimensione. Trascina la cornice su un'immagine per scegliere cosa tenere.
export-format-crop = Ritaglia nella forma
export-format-fit = Adatta l'immagine intera
export-fit-background = Sfondo
export-fit-white = Bianco
export-fit-black = Nero
export-fit-custom = Un altro colore
export-fit-margin = Margine
export-fit-margin-hint = Il bordo minimo su ogni lato, in percentuale del lato più corto del formato
export-fit-note = Ogni copia mantiene l'immagine intera, con il colore di sfondo intorno, in questa forma e dimensione.
export-leave-out-or-drag = Trascina per spostare la cornice; fai clic per escludere questa immagine
format-youtube-video = Video YouTube
format-youtube-thumbnail = Miniatura YouTube
format-instagram-portrait = Instagram verticale
format-instagram-square = Instagram quadrato
format-instagram-landscape = Instagram orizzontale
format-instagram-story = Storia / reel Instagram
format-tiktok = TikTok
format-facebook-post = Post Facebook
format-x-post = Post X
format-linkedin-post = Post LinkedIn
format-pinterest-pin = Pin Pinterest
format-screen-full-hd = Schermo Full HD
format-screen-4k = Schermo 4K
export-quality = Qualità JPEG

export-signature = Firma
export-signature-on = Aggiungi una firma o un logo
export-sig-text = Testo
export-sig-logo = Immagine (logo)
export-logo-other = Altra immagine…
export-logo-choose = Scegli un'immagine…
export-logo-dialog = Immagine del logo o della firma
export-logo-note = Un PNG con sfondo trasparente dà il risultato migliore.
export-sig-text-hint = Il tuo nome, oppure © Il tuo nome
export-sig-position = Posizione
export-sig-size = Dimensione
export-sig-size-hint = In rapporto al lato più corto della foto
export-sig-opacity = Opacità
export-sig-colour = Colore
export-sig-shadow = Ombra
export-sig-shadow-hint = Un leggero alone perché il testo resti leggibile su qualsiasi foto

export-info = Informazioni nei file
export-gps = Luogo dello scatto (GPS)
export-gps-hint = Disattiva prima di condividere le foto se non vuoi che altri vedano il luogo.
export-exif = Dati della fotocamera (EXIF)
export-exif-hint = Fotocamera, obiettivo, esposizione e data dello scatto, copiati dal file originale.
export-creator = Autore
export-creator-hint = Il tuo nome
export-copyright = Copyright
export-copyright-hint = © Il tuo nome
export-credit-note = Scritti in ogni copia. Firma, autore e copyright vengono ricordati per la volta successiva (anche in Impostazioni, Esportazione).

export-left-out = Esclusa: clicca per esportarla comunque
export-leave-out = Clicca per escludere questa foto

## Library: top bar, sidebar, grid (src/shell.rs)

nav-all = Tutte le foto
nav-picks = Scelte
nav-timeline = Cronologia
nav-timeline-hint = Tutte le immagini per mese
timeline-year-only = { $year } · mese sconosciuto
timeline-no-date = Senza data
timeline-select = Seleziona queste immagini
timeline-set-date = Imposta la data…
timeline-scrubber-hint = Fai clic o trascina per andare a un mese; Maiusc+trascina mostra solo quelle date
timeline-scrubber-hide = Nascondi le date accanto alle foto
timeline-scrubber-show = Mostra le date accanto alle foto
timeline-range = { $from } – { $to }
timeline-range-hint = Solo le immagini scattate in quel periodo. Fai clic per cambiare le date.
filter-dates = Date
filter-dates-hint = Mostra solo le immagini scattate tra due date
dates-title = Scattate tra
dates-all = Tutte le date
dates-none = Nessuna immagine ha ancora una data.
dates-hint = Trascina sui mesi o fai clic su uno; scegli un anno (Maiusc aggiunge anni). Funziona anche Maiusc+trascina sulla striscia accanto alle immagini.
settings-timeline-order = Ordine della cronologia
timeline-newest-first = Prima le più recenti
timeline-oldest-first = Prima le più vecchie
nav-places = Luoghi
nav-places-hint = Le tue foto su una mappa
nav-albums = Album
nav-people = Persone
nav-folders = Cartelle
nav-tags = Tag
folders-by-year = Per anno
folders-as-on-disk = Come sul disco
settings-folder-view = Elenco delle cartelle
people-hint = Indica le persone dalla barra di selezione.
count-people = { $n ->
    [one] 1 persona
   *[other] { $n } persone
}
people-all = Tutte le persone
people-unnamed = Persona senza nome
people-more = { $n ->
    [one] Un'altra persona…
   *[other] Altre { $n } persone…
}
people-page-off = I volti vengono trovati e raggruppati per persona quando il raggruppamento dei volti è attivo (Impostazioni, menu principale: Funzioni IA).
people-page-count = Con nome: { $named }. Ancora senza nome: { $unnamed }. Scrivi un nome sotto un volto; un nome già dato rende i due una sola persona.
people-page-analysing = La libreria è ancora in analisi: compariranno altri volti e persone.
people-add-name = Aggiungi un nome
people-pictures = { $n ->
    [one] 1 foto
   *[other] { $n } foto
}
people-show-pictures = Mostra le foto
people-merge-question = { $name } esiste già. È la stessa persona?
people-merge-yes = Sì, aggiungi a { $name }
people-is-it = È { $name }?
people-yes = Sì
people-no = No
people-merged = Aggiunto a { $name }
filter-people = Persone
filter-people-any = Con o senza persone
filter-people-with = Con persone
filter-people-portrait = Una persona
filter-people-group = Tre persone o più
filter-people-none = Senza persone
faces-page-title = Volti di { $name }
count-faces = { $n ->
    [one] 1 volto
   *[other] { $n } volti
}
faces-check = Controlla i volti
faces-check-hint = Tutti i volti di questa persona, per correggere quelli che non sono suoi
faces-hide = Nascondi
faces-unhide = Mostra di nuovo
faces-hide-hint = Sconosciuti, passanti: fuori dall'elenco delle persone (i loro volti restano raggruppati)
faces-show-hidden = Mostra i gruppi nascosti ({ $n })
faces-same-person = La stessa persona di { $name }?
faces-same-person-unnamed = La stessa persona di questa?
faces-merge = Sì, una sola persona
faces-move-to = Sposta in…
faces-new-person = Una nuova persona
faces-unnamed-n = Persona senza nome ({ $n } foto)
faces-not-this-person = { $n ->
    [one] Non è questa persona
   *[other] Non è questa persona (questi { $n } volti)
}
faces-ignore = { $n ->
    [one] Ignora questo volto
   *[other] Ignora questi { $n } volti
}
faces-ignore-hint = Uno sconosciuto, un manifesto, una statua: fuori dai gruppi
faces-not-a-face = { $n ->
    [one] Non è un volto
   *[other] Non sono volti ({ $n })
}
faces-corrected = { $n ->
    [one] 1 volto corretto
   *[other] { $n } volti corretti
}
faces-selected = { $n ->
    [one] 1 volto selezionato
   *[other] { $n } volti selezionati
}
faces-select-all = Seleziona tutto
faces-clear = Deseleziona
faces-back = Persone
faces-hint = Fai clic sui volti per selezionarli, clic destro per correggerne uno.
scanning = Ricerca delle foto…

bar-import = Importa
bar-import-hint = Copia le foto da una scheda di memoria, una fotocamera o una cartella nella tua libreria
bar-folders = Cartelle
bar-folders-hint = Le cartelle mostrate nella libreria, dove si trovano (nulla viene copiato)
bar-size-hint = Dimensione delle foto
bar-picks-hint = Mostra solo le foto scelte
bar-hide-rejects = Nascondi le foto scartate

sort-name = Nome del file
sort-taken = Data dello scatto
sort-rating = Valutazione
sort-hint = Ordine delle foto: { $order }

filter-any = Tutte
filter-any-no-rejects = Tutte, tranne le scartate
filter-min = { $n }+
filter-min-no-rejects = { $n }+, tranne le scartate
filter-hint = Filtra per valutazione; nascondi le foto scartate
filter-any-rating = Tutte le valutazioni
filter-or-more = { $rating } o più

album-rename = Rinomina…
album-delete = Elimina l'album
album-show-map = Mostra sulla mappa
album-slideshow = Riproduci come presentazione
album-deleted = L'album «{ $name }» è stato eliminato. Le sue foto sono intatte.

# smart albums: saved searches that stay up to date
smart-new-title = Nuovo album intelligente
smart-rename-title = Rinomina l'album intelligente
smart-new-note = Contiene sempre le foto che corrispondono a questa ricerca:
smart-save-hint = Salva questa ricerca come album intelligente, che si aggiorna da solo
smart-text = «{ $text }»
smart-no-rejects = Senza le foto scartate
smart-edit = Modifica la ricerca…
smart-edit-hint = Modifica la ricerca di questo album intelligente
smart-editing = Modifica della ricerca di «{ $name }»
smart-update = Aggiorna
smart-duplicate = Duplica
smart-copy-name = { $name } (copia)
smart-to-album = Salva come album normale
smart-to-album-hint = Un nuovo album con le foto trovate ora; non cambia da solo
smart-to-album-done = L'album «{ $name }» è stato creato
smart-delete = Elimina l'album intelligente
smart-deleted = L'album intelligente «{ $name }» è stato eliminato. Le sue foto sono intatte.
smart-empty = Nessuna foto corrisponde alla ricerca di questo album intelligente.
smart-not-here = Un album intelligente cerca in tutta la libreria: fare prima clic su «{ $all }» nella barra laterale.
smart-name-person = Dare prima un nome a questa persona, poi salvare la ricerca.
smart-no-like = Una ricerca di foto simili non può essere salvata come album intelligente.
smart-nothing = Scegliere prima che cosa cercare: parole, tag, persone, luoghi, stelle o date.

empty-scanning = Ricerca delle foto…
empty-no-match = Nessuna foto corrisponde alla ricerca o al filtro.
empty-album = Questo album è vuoto. Seleziona delle foto e aggiungile dalla barra di selezione.
empty-person = Nessuno è ancora indicato.
empty-picks = Ancora nessuna foto scelta. Passa il mouse su una foto e clicca sulla sua bandierina, oppure premi P.
empty-unreachable = Nelle cartelle della tua libreria non è stata trovata nessuna foto. Se si trovano su un disco non collegato, collegalo e analizza di nuovo.
empty-library = La tua libreria è vuota. Importa delle foto oppure aggiungi una cartella che hai già.
empty-folders-hint = Le cartelle mostrate nella libreria
empty-import = Importa foto
empty-import-hint = Copia foto da una scheda di memoria, una fotocamera o una cartella
empty-add = Aggiungi una cartella
empty-add-hint = Mostra le foto di una cartella dove si trovano, senza copiarle

folder-play-hint = Riproduci questa cartella come presentazione
folder-edit-hint = Modifica didascalia e descrizione
folder-map-hint = Mostra questa cartella sulla mappa
tile-pick-hint = Scegli (P): segna questa foto come una delle migliori. Scelte, nella barra laterale, le mostra tutte.
tile-reject-hint = Scarta (X): segna questa foto come una che non vuoi. Non si elimina niente: viene attenuata, il filtro può nasconderla e il menu può spostare nel cestino le foto scartate quando lo decidi tu. Di nuovo X annulla.

## Library: menus, bars, tray (src/library_view.rs)

rating-none = Nessuna valutazione
rating-stars = { $n ->
    [one] { $n } stella
   *[other] { $n } stelle
}
flag-pick = Scegli
flag-unpick = Rimuovi dalle scelte
flag-reject = Scarta
flag-unreject = Non scartare più
flag-rating = Valutazione
album-new = Nuovo album…
menu-copy-edits = Copia le modifiche
menu-paste-edits = Incolla le modifiche
menu-paste-n = { $n ->
    [one] Incolla { $n } modifica
   *[other] Incolla { $n } modifiche
}
copy-edits-select-one = Seleziona una sola foto per copiarne le modifiche.
menu-import = Importa foto…
menu-add-folder = Aggiungi una cartella alla libreria…
menu-folders = Cartelle della libreria…
menu-scan = Analizza di nuovo le cartelle
menu-select-all = Seleziona tutto
menu-select-none = Deseleziona tutto
menu-rotate-left = Ruota a sinistra
menu-rotate-right = Ruota a destra
menu-trash-rejects = Sposta nel cestino le foto scartate…
menu-trash-rejects-hint = Rimuovi dalle loro cartelle i file delle foto scartate, dopo conferma
menu-contact-sheet = Provino a contatto…
menu-contact-sheet-hint = Pagine di piccole foto con un titolo e i nomi dei file, da stampare o salvare in PDF
menu-undo-edits = Annulla tutte le modifiche
menu-settings = Impostazioni…
menu-about = Informazioni su AlbumCraft…
menu-check-updates = Cerca aggiornamenti…
menu-exit = Esci
edits-removed = { $n ->
    [one] Le modifiche di { $n } foto sono state rimosse.
   *[other] Le modifiche di { $n } foto sono state rimosse.
}

status-library = Libreria: { $folders ->
    [one] { $folders } cartella
   *[other] { $folders } cartelle
}, { $pictures ->
    [one] { $pictures } foto
   *[other] { $pictures } foto
}, { $size } su disco
status-importing = Importazione di { $done } su { $total }…
status-stop = Ferma
status-stop-hint = Ferma dopo la foto in corso (quelle già copiate restano)
task-running = { $label }…
task-stopping = { $label }: arresto in corso…
task-cancel-hint = Ferma dopo la foto in corso
status-samples = Vengono mostrate foto di esempio. Usa Importa o Cartelle per aggiungere le tue.
status-analysis = Analisi delle foto { $done } / { $total }
status-analysis-paused = Analisi delle foto in pausa ({ $done } / { $total })
status-analysis-pause = Pausa
status-analysis-pause-hint = Ferma l'analisi per ora. Ciò che è fatto viene conservato; si ferma anche alla chiusura di AlbumCraft e riprende all'avvio successivo.
status-analysis-resume = Riprendi
status-analysis-resume-hint = Continua ad analizzare le foto in background

selected-count = { $n ->
    [one] { $n } foto
   *[other] { $count } foto
}
selected-all = { $n ->
    [one] { $pictures } selezionata
   *[other] { $pictures } selezionate
}
selected-set = { $name } · { $pictures }
fallback-folder = Cartella
fallback-album = Album
tray-nothing = Nessuna selezione
tray-click = Clicca sulle foto per selezionarle

output-web = Pagina web
output-web-tip = Crea una galleria web con queste foto
output-mail = E-mail
output-mail-tip = Piccole copie, allegate a un nuovo messaggio nel tuo programma di posta
output-print = Stampa
output-print-tip = Stampa queste foto (Ctrl+P)
output-export = Esporta
output-export-tip = Salva copie ritoccate in una cartella
output-collage = Collage
output-collage-tip = Crea un collage o un provino a contatto
output-movie = Filmato
output-movie-tip = Crea un filmato

bar-clear-hint = Annulla la selezione (Esc)
bar-pick-hint = Scegli / rimuovi dalle scelte (P): segna le foto come le migliori. Scelte, nella barra laterale, le mostra tutte.
bar-reject-hint = Scarta / non scartare più (X): segna le foto come foto che non vuoi. Non si elimina niente: vengono attenuate, il filtro può nasconderle e il menu può spostare nel cestino le foto scartate quando lo decidi tu. U toglie il segno di scelta o scartata.
stars-hint = Valutazione da 1 a 5 stelle (tasti 1–5; 0 la toglie). Un clic sulla valutazione attuale la toglie.
tile-select-hint = Seleziona questa foto (Ctrl+clic sulle foto aggiunge alla selezione, Maiusc+clic seleziona un intervallo, Ctrl+A seleziona tutto)
nav-picks-hint = Le foto che hai scelto con la bandierina (P)
bar-hide-rejects-hint = Non mostrare le foto segnate come scartate (X). Non vengono eliminate.
bar-to-album-hint = Aggiungi queste foto a un album o a uno nuovo. Puoi anche trascinarle su un album nella barra laterale.
bar-tag-pictures-hint = Tag e persone: aggiungili a queste foto o toglili
app-menu-hint = Menu: cartelle della libreria, tag, foto scartate, impostazioni (Ctrl+,) e altro
edit-back-hint = Torna alla libreria (Esc)
edit-redo-hint = Ripristina la modifica annullata (Ctrl+Maiusc+Z o Ctrl+Y)
bar-rotate-left = Ruota a sinistra (Ctrl+[)
bar-rotate-right = Ruota a destra (Ctrl+])
bar-location = Imposta il luogo: dove sono state scattate queste foto, su una mappa
bar-to-album = In un album
bar-clear = Annulla

ctx-open = Apri nell'editor
ctx-slideshow = Riproduci la presentazione da qui
ctx-more-like-this = Altre foto simili
ctx-more-like-this-hint = Mostra le foto che somigliano a questa
ctx-add-to-album = Aggiungi a un album
ctx-remove-from-album = Rimuovi dall'album
ctx-tags = Tag e persone…
ctx-location = Imposta il luogo…
ctx-export = Esporta…
ctx-show-file = Mostra nel gestore di file
ctx-open-default = Apri con il programma predefinito
ctx-open-with = Apri con…
ctx-open-with-menu = Apri con
ctx-copy-path = Copia il percorso
ctx-rename = Rinomina…
ctx-move = Sposta in una cartella…
ctx-trash = Sposta nel cestino…
notice-copied-path = { $n ->
    [one] Percorso copiato.
   *[other] { $n } percorsi copiati.
}
notice-open-failed = Impossibile aprire il programma: { $error }
folder-select = Seleziona questa cartella
folder-texts = Didascalia e descrizione…
folder-open = Apri nel gestore di file
folder-refresh = Aggiorna le miniature
folder-refresh-hint = Rifai le miniature di questa cartella a partire dai file
folder-refreshing = Le miniature di { $name } vengono rifatte.
folder-move = Sposta in…
folder-remove = Rimuovi dalla libreria
folder-remove-hint = I file e le tue note su di essi restano intatti.
removed-folder = { $path } è stata tolta dalla libreria. I suoi file e le tue note su di essi sono intatti.
dialog-folder-texts = Didascalia e descrizione
folder-caption-label = Didascalia (una riga, sotto il nome della cartella):
folder-description-label = Descrizione (sopra le foto della cartella):
dialog-rename-picture = Rinomina la foto
dialog-rename-folder = Rinomina la cartella
rename-label = Nuovo nome:
rename-keeps-ext = L'estensione .{ $ext } resta.
rename-button = Rinomina
dialog-move = Sposta in una cartella
move-pictures-into = { $n ->
    [one] Sposta { $name } in:
   *[other] Sposta le { $count } foto in:
}
move-folder-into = Sposta la cartella { $name } in:
move-filter = Filtra le cartelle
move-other = Altra cartella…
move-none = Nessun'altra cartella della libreria corrisponde.
files-renamed = { $from } rinominato in { $to }.
folder-trash = Sposta la cartella nel cestino…
trash-folder-question = { $n ->
    [one] Spostare nel cestino la cartella { $name } con tutto ciò che contiene (1 foto, { $size })?
   *[other] Spostare nel cestino la cartella { $name } con tutto ciò che contiene ({ $count } foto, { $size })?
}
dialog-delete-forever = Eliminare definitivamente?
delete-forever-question = { $n ->
    [one] Questo elemento non è potuto andare nel cestino (il suo disco non ne ha, per esempio un'unità di rete). Eliminarlo definitivamente? Non si potrà recuperare.
   *[other] Questi { $n } elementi non sono potuti andare nel cestino (il loro disco non ne ha, per esempio un'unità di rete). Eliminarli definitivamente? Non si potranno recuperare.
}
delete-forever-button = Elimina definitivamente
delete-forever-keep = Tienili
task-move-across = { $n ->
    [one] Spostamento di { $n } elemento su un altro disco
   *[other] Spostamento di { $n } elementi su un altro disco
}
task-trash-folder = Spostamento di { $name } nel cestino
task-delete = { $n ->
    [one] Eliminazione di { $n } elemento
   *[other] Eliminazione di { $n } elementi
}
moved-across = { $n ->
    [one] { $n } elemento spostato su un altro disco.
   *[other] { $n } elementi spostati su un altro disco.
}
fail-move = Impossibile spostare i file: errore imprevisto.
fail-delete = Impossibile eliminare i file: errore imprevisto.
files-moved = { $n ->
    [one] { $name } spostato in { $folder }.
   *[other] { $count } foto spostate in { $folder }.
}
files-more-problems = …e altri { $n }.
trash-question-chosen = { $n ->
    [one] Spostare nel cestino questa foto ({ $size })?
   *[other] Spostare nel cestino queste { $count } foto ({ $size })?
}

## Names of looks, effects and edit steps (src/labels.rs)

look-vivid = Vivido
look-vivid-tip = Colori ricchi e saturi da pellicola per diapositive, con neri profondi
look-soft-film = Pellicola morbida
look-soft-film-tip = Delicata pellicola da ritratto: contrasto morbido, caldo e gradevole per la pelle
look-polaroid = Istantanea
look-polaroid-tip = Stampa sbiadita da fotocamera istantanea: neri sollevati, luci calde, ombre fredde
look-cross-process = Sviluppo incrociato
look-cross-process-tip = Luci gialle, ombre verde-azzurre e contrasto marcato
look-lomo = Lomo
look-lomo-tip = Resa satura da fotocamera giocattolo, con angoli scuri
look-matte = Opaco
look-matte-tip = Neri piatti e slavati, colori attenuati
look-teal-orange = Verde-azzurro e arancio
look-teal-orange-tip = Color grading da cinema: ombre verde-azzurre, pelle e luci calde
look-high-key = High key
look-high-key-tip = Luminoso e arioso, con ombre aperte
look-cool = Freddo
look-cool-tip = Una dominante più fredda, più blu
look-warm = Caldo
look-warm-tip = Una dominante più calda, dorata
look-bw = B/N
look-bw-tip = Bianco e nero classico
look-dramatic-bw = B/N drammatico
look-dramatic-bw-tip = Bianco e nero con filtro rosso: cieli scuri, forte contrasto locale
look-sepia = Seppia
look-sepia-tip = Tono marrone da foto antica
look-soft-focus = Sfocato morbido
look-soft-focus-tip = Centro nitido, bordi morbidi e sognanti
look-glow = Bagliore
look-glow-tip = Un morbido alone luminoso
look-film-grain = Grana della pellicola
look-film-grain-tip = Grana in stile pellicola
look-focal-bw = B/N focale
look-focal-bw-tip = Colore al centro, bianco e nero intorno
effect-sharpen = Nitidezza
effect-sepia = Seppia
effect-bw = B/N
effect-warmify = Riscalda
effect-film-grain = Grana della pellicola
effect-tint = Tinta
effect-saturation = Saturazione
effect-soft-focus = Sfocato morbido
effect-glow = Bagliore
effect-filtered-bw = B/N filtrato
effect-focal-bw = B/N focale
effect-graduated-tint = Tinta sfumata
op-rotate-right = Ruota a destra
op-rotate-left = Ruota a sinistra
op-rotate-half = Ruota di 180°
op-mirror-horizontal = Specchia orizzontalmente
op-mirror-vertical = Specchia verticalmente
op-crop = Ritaglia
op-straighten = Raddrizza { $angle }°
op-perspective-v = Prospettiva, verticale { $v }
op-perspective-h = Prospettiva, orizzontale { $h }
op-perspective-both = Prospettiva { $v } / { $h }
op-redeye = Occhi rossi
op-lucky = Correzione automatica (fortuna)
op-auto-contrast = Contrasto automatico
op-auto-color = Colore automatico
op-tuning = Regolazione fine
op-look = { $look } { $amount } %
op-adjust = Regolazione
op-adjust-parts = Regolazione: { $parts }
adj-wb = bilanciamento del bianco
adj-exposure = esposizione
adj-highlights = alte luci
adj-shadows = ombre
adj-blacks = neri
adj-contrast = contrasto
adj-saturation = saturazione
adj-vibrance = vividezza
adj-clarity = chiarezza
adj-sharpen = nitidezza
adj-noise = riduzione del rumore
decor-vignette-light = Vignettatura chiara
decor-vignette = Vignettatura
decor-instant = Cornice istantanea
decor-border = Bordo
decor-shadow = Ombra esterna
decor-rounded = Angoli arrotondati
decor-text = Testo «{ $text }»
wb-as-shot = Come scattata
wb-daylight = Luce diurna
wb-cloudy = Nuvoloso
wb-shade = Ombra
wb-tungsten = Tungsteno
wb-fluorescent = Fluorescente
wb-flash = Flash
wb-custom = Personalizzato
wb-auto = Auto
gallery-theme-paper = Carta
gallery-theme-night = Notte
gallery-theme-museum = Museo
gallery-theme-darkroom = Camera oscura
gallery-theme-instant = Istantanee
gallery-theme-ocean = Oceano
gallery-theme-vintage = Retrò
gallery-theme-blossom = Petali
gallery-layout-grid = Griglia quadrata
gallery-layout-masonry = Colonne
gallery-layout-rows = Righe
crop-free = Libero
crop-original = Forma originale
crop-square = Quadrato
crop-4-3 = 4 × 3
crop-3-2 = 3 × 2 (stampa 10 × 15)
crop-16-9 = 16 × 9 (schermo panoramico)

## Editor (src/edit_view.rs)

edit-slider-hint =
    { $tip }
    Doppio clic per reimpostare
edit-loading = La foto è ancora in caricamento.
edit-straightened = Raddrizzata di { $angle }°.
edit-straightened-perspective = Raddrizzata di { $angle }°, prospettiva corretta ({ $vertical }).
edit-already-level = Questa foto sembra già dritta.
edit-no-horizon = Non è stato trovato nessun orizzonte né linea verticale netta da raddrizzare.
edit-histogram = Istogramma e informazioni sulla fotocamera
edit-hist-luma = Grigio
edit-hist-luma-hint = Luminosità dei pixel
edit-hist-rgb = RGB
edit-hist-rgb-hint = Canali rosso, verde e blu
edit-unknown-camera = Fotocamera sconosciuta
edit-35mm = (equivalente a 35 mm: { $mm } mm)
edit-focal = Lunghezza focale: { $mm } mm
edit-iso = ISO: { $iso }
edit-no-camera = Nessuna informazione sulla fotocamera in questa foto
edit-clip-shadows = ombre { $pct } %
edit-clip-highlights = alte luci { $pct } %
edit-clipped = Clipping: { $parts }
edit-clipped-hint = Parte della foto che è nero puro o bianco puro
edit-back = Torna alla libreria
edit-info = Info
edit-info-hint = Proprietà, luogo e tag (I)
edit-side-by-side-hint = Mostra le foto una accanto all'altra
edit-stacked-hint = Mostra una foto sopra l'altra
edit-focus-hint = Cambia la foto che stai ritoccando (quella che riceve le tue modifiche)
edit-compare = Confronta
edit-compare-hint = Questa foto accanto a un'altra, una di fianco all'altra
edit-original = Originale
edit-original-hint = Tieni premuto per vedere la foto senza le tue modifiche (o tieni premuto O)
edit-slideshow = Presentazione
edit-fullscreen-hint = Schermo intero (F11): da questa foto, una dopo l'altra, con musica
edit-next = Foto successiva (→)
edit-previous = Foto precedente (←)
edit-position = { $n } di { $total }
edit-tab-edit = Modifica
edit-tab-presets = Preimpostazioni
edit-tab-effects = Effetti
edit-undo = Annulla
edit-undo-hint = Annulla l'ultima modifica (Ctrl+Z)
edit-redo = Ripeti
edit-list = Modifiche di questa foto:
edit-list-none = (nessuna: è l'originale)
edit-step-hint =
    { $label }
    Fai clic per cambiarla
edit-step-remove = Rimuovi questa modifica
edit-list-resize = Trascina in alto o in basso per rendere l'elenco più alto o più basso
edit-copy-hint = Copia queste modifiche per incollarle su altre foto (Ctrl+Maiusc+C)
edit-paste-n = Incolla { $n }
edit-paste-hint = Aggiungi le modifiche copiate a questa foto (Ctrl+Maiusc+V)
edit-basic = Base
edit-advanced = Avanzate
edit-wb-help = Clicca su un elemento della foto che dovrebbe essere grigio neutro o bianco.
edit-crop-help = Trascina i bordi o gli angoli del riquadro, trascina all'interno per spostarlo, oppure disegna un nuovo riquadro. Invio applica.
edit-crop-shape = Forma
edit-crop-orientation = Orientamento
edit-landscape = Orizzontale
edit-landscape-hint = Più larga che alta
edit-portrait = Verticale
edit-portrait-hint = Più alta che larga
edit-apply = Applica
edit-remove-crop = Rimuovi il ritaglio
edit-remove-crop-hint = Mostra di nuovo tutta la foto
edit-redeye-help = Disegna un riquadro intorno agli occhi rossi. Solo le pupille rosse all'interno del riquadro vengono scurite.
edit-straighten-title = Raddrizza
edit-straighten-help = Sposta il cursore finché l'orizzonte non è allineato alla griglia.
edit-oneclick = Correzioni con un clic
edit-lucky = Mi sento fortunato
edit-lucky-hint = Esposizione, bilanciamento del bianco, punto del nero e un po' di vividezza, tutto insieme (poi rifiniscili in Avanzate)
edit-auto-exposure = Esposizione automatica
edit-auto-exposure-hint = Schiarisci o scurisci per ottenere un'esposizione equilibrata
edit-auto-colour = Colore automatico
edit-auto-colour-hint = Bilanciamento del bianco automatico: elimina una dominante di colore
edit-auto-contrast = Contrasto automatico
edit-auto-contrast-hint = Estendi i toni più scuri e più chiari
edit-auto-straighten = Raddrizzamento automatico
edit-auto-straighten-hint = Raddrizza un orizzonte o delle verticali inclinati
edit-tools = Strumenti
edit-pick-neutral = Punto neutro
edit-pick-neutral-hint = Clicca su un elemento grigio per impostare il bilanciamento del bianco
edit-sec-wb = BILANCIAMENTO DEL BIANCO
edit-sec-light = LUCE
edit-sec-colour = COLORE
edit-sec-detail = DETTAGLIO
edit-sec-geometry = GEOMETRIA
edit-wb-pick = Scegli
edit-wb-pick-hint = Clicca su un elemento grigio della foto
edit-s-temperature = Temperatura
edit-s-temperature-tip = Più blu (a sinistra) o più caldo (a destra)
edit-s-tint = Tinta
edit-s-tint-tip = Più verde (a sinistra) o più magenta (a destra)
edit-s-exposure = Esposizione
edit-s-exposure-tip = Luminosità complessiva, in stop
edit-s-highlights = Alte luci
edit-s-highlights-tip = Zone chiare: a sinistra recupera dettaglio, a destra schiarisce
edit-s-shadows = Ombre
edit-s-shadows-tip = Zone scure: a destra le apre
edit-s-blacks = Neri
edit-s-blacks-tip = Punto del nero: a sinistra approfondisce, a destra solleva
edit-s-contrast = Contrasto
edit-s-contrast-tip = Distanza tra scuro e chiaro
edit-s-saturation = Saturazione
edit-s-saturation-tip = Tutti i colori
edit-s-vibrance = Vividezza
edit-s-vibrance-tip = Soprattutto i colori spenti; risparmia la pelle e i colori già vivaci
edit-s-clarity = Chiarezza
edit-s-clarity-tip = Contrasto locale nei toni medi
edit-s-sharpen = Nitidezza
edit-s-sharpen-tip = Dettagli fini più nitidi
edit-s-noise = Rumore
edit-s-noise-tip = Riduzione del rumore: leviga la grana mantenendo i contorni
edit-reset-all = Reimposta tutto
edit-crop-btn = Ritaglia…
edit-crop-btn-hint = Scegli la parte della foto da mantenere, o modifica il ritaglio
edit-s-straighten-tip = Ruota leggermente la foto per raddrizzare l'orizzonte (ingrandisce per nascondere gli angoli)
edit-s-vertical = Verticale
edit-s-vertical-tip = Prospettiva: a destra allarga la parte alta, per raddrizzare gli edifici che sembrano cadere all'indietro quando si fotografa dal basso
edit-s-horizontal = Orizzontale
edit-s-horizontal-tip = Prospettiva: a destra ingrandisce il lato destro, per una parete vista di sbieco
edit-intensity = Intensità
edit-remove-preset = Rimuovi la preimpostazione
edit-presets-help = Look per tutta la foto. Clicca su uno, poi regolane l'intensità.
lut-my-presets = I miei preset
lut-my-presets-help = Qui compaiono i preset creati da file LUT (.cube, o un'immagine Hald CLUT in .png).
lut-apply = Applica LUT…
lut-apply-tip = Applica un file LUT (.cube o Hald CLUT .png) solo a questa immagine
lut-new = Nuovo preset da LUT…
lut-new-tip = Conserva un file LUT (.cube o Hald CLUT .png) in I miei preset, per tutte le immagini
lut-apply-title = Applica una LUT a questa immagine
lut-new-title = Nuovo preset da una LUT
lut-filter = File LUT (.cube, Hald CLUT .png)
lut-preset-added = Preset «{ $name }» aggiunto a I miei preset.
lut-preset-removed = Preset «{ $name }» rimosso.
lut-preset-name = Nome
lut-preset-rename = Rinomina
lut-preset-remove = Rimuovi da I miei preset
lut-preset-tip = Un preset creato da un file LUT. Clic destro per rinominarlo o rimuoverlo.
lut-missing = Il file LUT di questo preset non è su questo computer: l'immagine è mostrata senza.
lut-no-folder = non c'è una cartella in cui conservare le LUT
lut-too-big = { $file } è troppo grande per una LUT.
lut-not-hald = Questa immagine non è una Hald CLUT.
lut-kind = Solo i file .cube e le immagini Hald CLUT (.png) possono essere letti come LUT.
lut-unreadable = { $file } non può essere letto come LUT: { $error }
edit-effects-add = Aggiungi sopra o intorno alla foto
edit-add-instant = Cornice istantanea
edit-add-text = Testo
edit-your-text = Il tuo testo
edit-effects-note = Gli effetti si applicano sopra tutte le altre modifiche, sempre nello stesso ordine: vignettatura, angoli arrotondati, bordo, testo, ombra. Scegline uno per regolarlo qui.
edit-p-amount = Intensità
edit-p-size = Dimensione
edit-p-width = Larghezza
edit-p-bottom = In basso
edit-p-colour = Colore
edit-p-darkness = Oscurità
edit-p-background = Sfondo
edit-p-radius = Raggio
edit-vignette-note = A sinistra del centro vengono invece schiariti gli angoli.
edit-halo = Alone leggero (leggibile su qualsiasi foto)
edit-font-default = Carattere integrato
edit-bold = Grassetto
edit-italic = Corsivo
edit-text-box-hint = Trascina il testo per spostarlo; l'angolo quadrato lo ridimensiona, quello tondo lo ruota.
edit-text-level = Raddrizza il testo
edit-remove-effect = Rimuovi questo effetto
edit-caption-hint = Aggiungi una didascalia!
edit-print-hint = Stampa questa foto (Ctrl+P)
edit-album = Album
edit-zoom-hint = Zoom (100 % = i pixel reali della foto)
edit-zoom-slider-hint = Zoom: a sinistra = adatta, al centro = 1:1, a destra = 400 % (funziona anche la rotellina; trascina la foto per ingrandire al 100 % e spostarla)
edit-one-to-one-hint = Dimensione originale (100 %): un pixel della foto per pixel dello schermo
edit-fit = Adatta
edit-fit-hint = Adatta tutta la foto alla finestra (un doppio clic su una foto ingrandita fa lo stesso)
edit-people = Persone:
edit-person-remove = Rimuovi la persona
edit-person-add = aggiungi una persona
edit-compare-none = Nessun'altra foto in questa cartella
edit-compare-selected = Selezionata
edit-compare-swap-hint = Clicca per ritoccare invece questa foto
edit-view-loading = Caricamento…
edit-sharpening = Applicazione della nitidezza…
edit-zoom-label = Zoom { $pct } %
edit-unreadable = Questa foto non è leggibile.
edit-full-unreadable = La foto completa non è leggibile.
edit-full-loading = Caricamento della foto completa…
edit-draw-box = Trascina sulla foto per disegnare un riquadro
edit-click-neutral = Clicca su un elemento che dovrebbe essere grigio o bianco
edit-wb-title = Bilanciamento del bianco

## Info panel, search, slideshow bar

info-hide-hint = Nascondi questo pannello (I)
info-properties = Proprietà
info-camera = Fotocamera
info-lens = Obiettivo
info-taken = Scattata il
info-file-date = { $date } (data del file)
info-size = Dimensione
info-megapixels = { $w } × { $h } ({ $mp } Mpx)
info-file = File
info-focal = Lunghezza focale
info-focal-35 = { $f } mm (35 mm: { $e } mm)
info-aperture = Apertura
info-exposure = Esposizione
info-folder = Cartella
info-sample = Foto di esempio integrata
info-edits = Modifiche
info-no-exif = Nessuna informazione sulla fotocamera (EXIF) in questa foto.
info-exif = EXIF dettagliati
info-flash = Flash
info-bias = Compensazione dell'esposizione
info-program = Programma
info-metering = Misurazione
info-distance = Distanza
info-colour-space = Spazio colore
info-gps = Posizione GPS
info-digitized = Digitalizzata
info-modified = Modificata
info-software = Software
info-preview = Anteprima della fotocamera
info-preview-hint = { $w } × { $h } pixel, memorizzata nel file
info-all-exif = Tutti i dati EXIF ({ $n } voci)
info-location = Luogo
info-set-in-app = Impostato in AlbumCraft
info-from-gps = Dal GPS della fotocamera
info-modify = Modifica…
info-modify-hint = Sposta il segnaposto, rinomina il luogo o rimuovilo
info-show-map-hint = Apri Luoghi su questa foto
info-no-location = Ancora nessun luogo.
info-set-location-hint = Trova il luogo o cliccaci sopra su una mappa
info-tags = Tag
info-no-tags = Ancora nessun tag.
info-remove-tag = Rimuovi questo tag
info-add-tag = Aggiungi un tag…
info-coords = { $lat }° { $ns }, { $lon }° { $ew }
coord-n = N
coord-s = S
coord-e = E
coord-w = O
info-orient-2 = Specchiata
info-orient-3 = Capovolta
info-orient-4 = Specchiata, capovolta
info-orient-5 = Specchiata, ruotata a sinistra
info-orient-6 = Ruotata a destra (fotocamera tenuta dritta)
info-orient-7 = Specchiata, ruotata a destra
info-orient-8 = Ruotata a sinistra (fotocamera tenuta dritta)
search-remove-hint = Rimuovi dalla ricerca
search-hint = Cerca tag, luoghi, didascalie…
search-and = e…
search-clear-hint = Cancella la ricerca
search-for = Cerca «{ $text }»
search-kind-tags = Tag
search-like-chip = Come { $name }
search-looks-like-title = Somiglia a
search-similar-title = Foto simili
search-still-analysing = (analisi in corso: alcune foto non sono ancora classificate)
search-show-more = Mostra altre
search-show-more-hint = { $n ->
    [one] Un'altra foto corrisponde meno bene
   *[other] Altre { $count } foto corrispondono meno bene
}
search-like-no-pack = Per trovare foto simili, scarica un pacchetto di ricerca in Impostazioni › Funzioni IA.
search-failed-because = La ricerca intelligente non è riuscita: { $error }
search-failed = la ricerca si è interrotta in modo imprevisto
search-no-folder = AlbumCraft non ha una cartella per i suoi dati
search-pack-failed = La ricerca intelligente non è potuta partire: { $error }
faces-failed = Impossibile cercare i volti: { $error }
search-not-analysed = Questa foto non è ancora analizzata.
music-dialog-title = Musica per la presentazione
file-dialog-failed = Impossibile mostrare la finestra di selezione dei file: { $error }
filter-music = Musica
ss-previous = Precedente (←)
ss-play-pause = Riproduci / pausa (Spazio)
ss-next = Successiva (→)
ss-seconds = Secondi per foto
ss-interval-off = Disattivato: le foto cambiano solo con → o con i pulsanti (Impostazioni, Presentazione)
ss-fade = Dissolvenza
ss-motion = Movimento
ss-other-music-hint = Scegli un altro file musicale
ss-exit-full = Esci dallo schermo intero (F11 o Esc)
ss-exit = Esci (Esc)

## Messages of the window (src/app.rs)

save-failed-prefix = Non è stato possibile salvare la tua libreria:
save-failed =
    { $prefix } { $error }
    Le tue ultime modifiche per ora sono solo in questa finestra; AlbumCraft continua a riprovare.
save-ok-again = La tua libreria viene di nuovo salvata.
lib-unreadable-kept =
    Non è stato possibile leggere il file della tua libreria ({ $error }).

    È stato conservato in:
    { $backup }

    AlbumCraft è stato avviato con una libreria vuota. Le tue foto non sono state toccate.
lib-unreadable-nosave =
    Non è stato possibile leggere il file della tua libreria ({ $error }).

    AlbumCraft è stato avviato con una libreria vuota e questa volta non salverà nessuna modifica, per non sovrascrivere il file.
dialog-library = Libreria
crash-title = AlbumCraft si è chiuso in modo imprevisto
crash-text =
    AlbumCraft si è arrestato a causa di un errore durante l'ultima esecuzione. Le modifiche fatte negli ultimissimi secondi potrebbero mancare.

    I dettagli sono stati scritti in:
    { $log }

    Allega questo file se segnali il problema.
picasa-imported =
    { $n ->
        [one] Note, didascalie e modifiche importate dal file .picasa.ini di { $n } cartella.
       *[other] Note, didascalie e modifiche importate dai file .picasa.ini di { $n } cartelle.
    }
copy-no-edits = Questa foto non ha modifiche da copiare.
copied-edits =
    { $n ->
        [one] { $n } modifica copiata. Seleziona delle foto e incollala (Ctrl+Maiusc+V).
       *[other] { $n } modifiche copiate. Seleziona delle foto e incollale (Ctrl+Maiusc+V).
    }
paste-first = Copia prima le modifiche di una foto (Ctrl+Maiusc+C).
pasted-edits =
    { $n ->
        [one] Modifiche incollate su { $n } foto.
       *[other] Modifiche incollate su { $n } foto.
    }
no-pictures-to-show = Non ci sono foto da mostrare.
music-error = Nessuna musica: { $error }
choose-folder-dialog = Scegli una cartella di foto
added-to-album =
    { $n ->
        [one] { $n } foto aggiunta a «{ $name }».
       *[other] { $n } foto aggiunte a «{ $name }».
    }
trash-samples = Le foto di esempio non possono essere spostate nel cestino.
trash-no-rejects = Nessuna foto è scartata. Premi X per scartarne una.
task-trash =
    { $n ->
        [one] Spostamento di { $n } foto nel cestino
       *[other] Spostamento di { $n } foto nel cestino
    }
task-email =
    { $n ->
        [one] Preparazione di { $n } foto per un'e-mail
       *[other] Preparazione di { $n } foto per un'e-mail
    }
default-title = Le mie foto
gallery-folder-dialog = Crea la galleria web in…
task-gallery =
    { $n ->
        [one] Creazione della galleria web di { $n } foto
       *[other] Creazione della galleria web di { $n } foto
    }
movie-save-dialog = Salva il filmato come…
filter-mp4 = Video MP4
task-movie = Creazione del filmato
scan-truncated = Vengono mostrate solo le prime { $n } foto: rimuovi delle cartelle dalla libreria per vedere le altre.
selection-none = Nessuna selezione
selection-one = { $name }     { $date }     { $w }x{ $h } pixel     { $size }
selection-several = { $pictures }     { $a }      { $size } su disco
selection-range = { $pictures }     dal { $a } al { $b }     { $size } su disco

## Collage and contact sheet (src/collage_view.rs)

cstyle-pile = Mucchio di foto
cstyle-pile-tip = Foto sparse, come stampe gettate su un tavolo
cstyle-mosaic = Mosaico
cstyle-mosaic-tip = Foto di dimensioni diverse riempiono la pagina
cstyle-frame = Foto al centro
cstyle-frame-tip = Un mosaico attorno a una grande foto al centro
cstyle-grid = Griglia
cstyle-grid-tip = Righe e colonne regolari
cstyle-film = Pellicola
cstyle-film-tip = Foto su strisce di pellicola
cstyle-clothesline = Filo da bucato
cstyle-clothesline-tip = Foto istantanee fissate con mollette a delle corde
cstyle-fan = Ventaglio
cstyle-fan-tip = Aperte come un mazzo di carte
cstyle-shape = Forma
cstyle-shape-tip = Un cuore, un cerchio o una stella fatti di foto
cstyle-blend = Esposizione multipla
cstyle-blend-tip = Le foto si vedono una attraverso l'altra (ideale con 2-4)
cstyle-sheet = Provino a contatto
cstyle-sheet-tip = Pagine di piccole foto con un titolo e i nomi dei file
shape-heart = Cuore
shape-circle = Cerchio
shape-star = Stella
fmt-a4 = A4
fmt-a3 = A3
fmt-letter = Letter (USA)
fmt-10x15 = 10 x 15 cm
fmt-13x18 = 13 x 18 cm
fmt-20x30 = 20 x 30 cm
fmt-square = Quadrato
fmt-wide = Schermo (16:9)
grad-vertical = Dall'alto al basso
grad-diagonal = Diagonale
grad-radial = Dal centro
collage-need-sheet = Seleziona prima le foto del provino a contatto.
collage-need-two = Seleziona almeno due foto per creare un collage.
collage-unreadable = Non è stato possibile leggere questa foto.
collage-new-layout = Nuova disposizione
collage-new-layout-hint = Altre posizioni, rotazioni e dimensioni
collage-shuffle = Mescola
collage-shuffle-hint = Metti le foto in ordine casuale
collage-spacing = Spazio tra le foto
border-none = Nessuno
border-white = Bianco
border-instant = Istantanea
collage-frame-text = Testo sulle cornici
cap-none = Nessuna
cap-caption = Didascalia
collage-shadows = Ombre
bg-gradient = Sfumatura
bg-picture = Immagine
collage-to = a
collage-use-selected = Usa la foto selezionata
collage-use-selected-hint = Clicca prima su una foto del collage
collage-choose-file = Scegli un file…
collage-no-bg = Ancora nessuna immagine scelta
collage-bg-dialog = Immagine di sfondo
collage-page = Pagina
collage-size = Dimensione dell'immagine
collage-px = { $px } pixel
collage-centre = Metti al centro
collage-put-back = Rimetti a posto
collage-put-back-hint = Annulla gli spostamenti di questa foto
collage-leave-out = Escludi
collage-leave-out-hint = Rimuovi questa foto dal collage (Canc)
collage-title = Titolo
collage-no-title = Senza titolo
collage-no-subtitle = Nessuna seconda riga
collage-header = Titolo nella prima pagina
collage-under = Sotto ogni foto
collage-date = Data
collage-pictures = Foto
collage-page-numbers = Numeri di pagina
collage-sending = Invio della pagina { $page } di { $total } alla stampante…
collage-count-pages =
    { $pictures }, { $pages ->
        [one] { $pages } pagina
       *[other] { $pages } pagine
    }
collage-no-printer = Nessuna stampante disponibile
collage-save-pdf = Salva come PDF…
collage-save-picture = Salva l'immagine…
collage-save-picture-hint = Salva il collage come immagine JPEG o PNG
collage-file-sheet = Provino a contatto
collage-file-collage = Collage
collage-save-pdf-title = Salva come PDF
collage-save-picture-title = Salva il collage come immagine
filter-pdf = Documento PDF
filter-jpeg = Immagine JPEG
filter-png = Immagine PNG
collage-saving-sheet = Salvataggio del provino a contatto…
collage-saving = Salvataggio del collage…
task-save-collage = Salvataggio del collage
collage-printed =
    { $n ->
        [one] { $n } pagina inviata a { $printer }.
       *[other] { $n } pagine inviate a { $printer }.
    }
collage-print-failed = La stampa non è stata completata: { $error }
collage-hint-swap = Trascina una foto su un'altra per scambiarle. Clicca su una foto per selezionarla (Canc la esclude).
collage-hint-free = Trascina una foto per spostarla, scorri sopra di essa per ruotarla. Clicca su una foto per selezionarla (Canc la esclude).
collage-page-of = Pagina { $page } di { $total }

## Places map (src/map_view.rs)

map-search-still = Sono ancora in corso le ricerche delle posizioni GPS delle tue foto: riprova tra un attimo.
map-none-located =
    { $n ->
        [one] Questa foto non ha ancora un luogo. Selezionala e clicca su { $icon } (Imposta il luogo) nella barra di selezione per collocarla.
       *[other] Nessuna di queste { $n } foto ha ancora un luogo. Selezionale e clicca su { $icon } (Imposta il luogo) nella barra di selezione per collocarle.
    }
map-location-set =
    { $n ->
        [one] Luogo impostato per { $n } foto.
       *[other] Luogo impostato per { $n } foto.
    }
map-location-removed =
    { $n ->
        [one] Luogo rimosso da { $n } foto.
       *[other] Luogo rimosso da { $n } foto.
    }
map-nothing-online = Non è stato trovato nulla online.
map-set-location = Imposta il luogo
map-sub-scope =
    { $n } su { $total ->
        [one] { $total } foto
       *[other] { $total } foto
    } con un luogo
map-sub-indexing = { $n } con un luogo · ricerca delle posizioni GPS…
map-sub-all =
    { $n ->
        [one] { $n } foto con un luogo
       *[other] { $n } foto con un luogo
    }
map-title-scope = Luoghi · { $title }
map-show-whole = Mostra tutta la libreria
map-online = Mappa online
map-builtin = Mappa integrata
map-online-tip = Viene mostrata OpenStreetMap. Clicca per usare solo la mappa integrata (nessuna connessione a Internet).
map-builtin-tip = Viene mostrata la mappa del mondo integrata. Clicca per mostrare le mappe dettagliate di OpenStreetMap (scarica immagini di mappa da Internet).
map-show-all = Mostra tutto
map-show-all-hint = Zoom per mostrare tutte le foto sulla mappa
map-search-online-hint = Cerca un luogo o un indirizzo
map-search-builtin-hint = Cerca una città o delle coordinate
map-no-city-builtin = Nessuna città con questo nome nell'elenco integrato.
map-no-city-hint = Nessuna città con questo nome. Prova con delle coordinate, come 44,84, -0,58.
map-cities = CITTÀ
map-cities-builtin = CITTÀ (ELENCO INTEGRATO)
map-searching = Ricerca online…
map-places-osm = LUOGHI E INDIRIZZI (OPENSTREETMAP)
map-search-addresses = Cerca indirizzi online   (Invio)
map-where = Dove sono state scattate?
map-where-help = Cerca un luogo qui sopra, oppure clicca sulla mappa per posizionare un segnaposto. Poi potrai trascinarlo.
map-name-hint = Nome del luogo (facoltativo)
map-drag-pin = Trascina il segnaposto per regolarlo.
map-drag-pin-offline = Trascina il segnaposto per regolarlo. Le mappe online mostrano le strade.
map-set-n =
    { $n ->
        [one] Imposta il luogo di { $n } foto
       *[other] Imposta il luogo di { $n } foto
    }
map-remove-location = Rimuovi il luogo
map-remove-location-hint = Queste foto non avranno nessun luogo, anche se la fotocamera ne aveva registrato uno (i file non vengono modificati)
map-close-hint = Chiudi (Esc)
map-change-location = Cambia il luogo…
map-select-in-library = Seleziona nella libreria
map-select-in-library-hint = Seleziona queste foto nella libreria
map-show-hint = Mostra sulla mappa
map-preparing = Preparazione della mappa…
map-hover = { $pictures } · { $place }
map-credit-builtin = Mappa integrata: Natural Earth · GeoNames
map-problem = { $problem }. Viene mostrata la mappa integrata.
map-empty-indexing = Ricerca delle posizioni GPS delle tue foto…
map-empty =
    Ancora nessuna foto con un luogo.

    Le foto di telefoni e fotocamere con GPS compaiono qui da sole. Per collocare le altre, selezionale e clicca su { $icon } (Imposta il luogo) nella barra di selezione.

## Import (src/import_view.rs)

import-subtitle = Copia foto nella tua libreria
import-from = Da
import-choose = Scegli…
import-refresh-hint = Cerca di nuovo schede e dischi, e rileggi la cartella
import-hide-dups = Nascondi le { $n } già presenti nella libreria
import-dups-hint = Foto con lo stesso contenuto di una foto della tua libreria, anche con un nome diverso
import-uncheck-all = Deseleziona tutte
import-check-all = Seleziona tutte
import-copy-into = Copia in
import-another-folder = Un'altra cartella…
import-name-hint = Nome della nuova cartella, es. Estate in Spagna
import-checked = { $chosen } su { $shown } selezionate. Nulla viene sovrascritto; gli originali non vengono modificati.
import-go =
    { $n ->
        [one] Importa { $n } foto
       *[other] Importa { $n } foto
    }
import-dest-dialog = Metti la nuova cartella in…
import-from-dialog = Importa foto da…
import-pick-dest = Scegli dove mettere la nuova cartella.
import-running = Un'importazione è ancora in corso: attendi che finisca (vedi la barra di stato).
import-started =
    { $n ->
        [one] Importazione di { $n } foto in { $path }…
       *[other] Importazione di { $n } foto in { $path }…
    }
import-listing-in = Ricerca delle foto in { $from }…
import-none-in = Nessuna foto in { $path }.
import-choose-another = Scegli un'altra cartella…
import-heading = Importa da una scheda di memoria, una fotocamera o una cartella
import-copy-note = Le foto vengono copiate in una nuova cartella della tua libreria. Gli originali non vengono modificati.
import-no-cards = Nessuna scheda di memoria né fotocamera trovata. Collegane una e clicca su { $icon } qui sopra.
import-instead = Per mostrare le foto dove si trovano già, senza copiarle:
import-add-instead = aggiungi invece una cartella alla libreria
import-all-dups =
    { $n ->
        [one] La foto è già nella tua libreria.
       *[other] Tutte le { $n } foto sono già nella tua libreria.
    }
import-show-anyway = Mostrale comunque
import-truncated = Vengono elencate solo le prime { $n } foto.
import-group-hint = Seleziona o deseleziona tutto questo gruppo
import-in-library = Nella libreria
import-click-preview = Clicca su una foto per vederla qui
import-this = Importa questa foto
import-this-hint = Spazio
import-already = già nella tua libreria

## Print (src/print_view.rs)

print-select-first = Seleziona prima le foto che vuoi stampare.
print-page-layout = Impaginazione
print-layout-full = Pagina intera
print-size-add = Aggiungi un formato…
print-size-usual = Formati comuni
print-size-own = Oppure il tuo:
print-size-add-own = Aggiungi questo formato
print-size-remove = Rimuovi questo formato
print-size-too-large = Più grande della carta: stampato il più grande possibile.
print-shrink = Riduci per adattare
print-shrink-hint = Viene stampata la foto intera, con del bianco dove le proporzioni differiscono
print-crop = Ritaglia per adattare
print-crop-hint = La foto riempie il formato di stampa; i bordi in eccesso vengono tagliati
print-options = Opzioni di bordo e testo
print-border = Bordo
print-no-border = Nessun bordo
print-thin-line = Sottile linea nera
print-white-border = Bordo bianco
print-text-under = Testo sotto ogni foto
print-no-text = Nessun testo
print-printer = Stampante
print-no-printer-found = Nessuna stampante trovata
print-setup = Impostazioni della stampante…
print-setup-hint = Formato della carta, orientamento e impostazioni specifiche della stampante
print-paper = Carta
print-default = Predefinito della stampante
print-no-answer = Nessuna stampante ha risposto: viene mostrata una pagina A4
print-paper-describe = { $dpi } dpi, { $w } x { $h } pollici ({ $orientation })
print-copies = Copie per foto
print-copies-n =
    { $n ->
        [one] { $n } copia
       *[other] { $n } copie
    }
print-counts =
    { $pictures }, { $prints ->
        [one] { $prints } stampa
       *[other] { $prints } stampe
    }
print-cancel = Annulla  { $icon }
print-go = Stampa  { $icon }
print-review = Verifica
print-review-hint = Verifica che ogni foto abbia abbastanza pixel per la sua dimensione di stampa
print-none-left = Non è rimasta nessuna foto da stampare.
print-job-printed =
    { $n ->
        [one] { $n } pagina inviata a { $printer }.
       *[other] { $n } pagine inviate a { $printer }.
    }
print-preview = Anteprima
print-ready = Tutte le tue foto sono pronte per essere stampate.
print-too-small = Alcune delle tue foto sono troppo piccole per essere stampate bene.  Puoi rimuovere queste foto, stamparle comunque, oppure annullare e cambiare il formato di stampa.
print-quality-best = Qualità ottima ({ $ppi } pixel/pollice)
print-quality-good = Buona qualità ({ $ppi } pixel/pollice)
print-quality-bad = Cattiva qualità ({ $ppi } pixel/pollice)

## Results of background work (src/backend.rs)

backend-no-data-dir = Non è stata trovata nessuna cartella per i dati dell'applicazione.
backend-cache-fail = Non è stato possibile svuotare la cache ({ $error })
backend-save-both = Un altro AlbumCraft aveva modificato le stesse note. Le sue sono salvate; la libreria come l'ha lasciata l'altro è conservata in { $path }
fail-export = Impossibile esportare: errore imprevisto.
fail-trash = Impossibile spostare le foto nel cestino: errore imprevisto.
fail-email = Impossibile preparare l'e-mail: errore imprevisto.
fail-gallery = Impossibile creare la galleria web: errore imprevisto.
fail-movie = Impossibile creare il filmato: errore imprevisto
fail-collage = Impossibile salvare il collage: errore imprevisto.
fail-download = Il download si è interrotto: errore imprevisto.
analysis-no-data-dir = Nessuna cartella per i dati dell'applicazione è stata trovata.
analysis-stopped = L'analisi delle foto è stata fermata: è fallita { $n } volte di seguito ({ $error }). Verrà ritentata al prossimo avvio di AlbumCraft.
pack-nothing-downloaded = Non è stato scaricato niente: { $error }.
pack-downloaded = { $pack } è scaricato ({ $size }).
pack-download-stopped = Il download di { $pack } è stato fermato. Avviandolo di nuovo riprende da dove era.
pack-download-failed = Impossibile scaricare { $pack }. { $error }
export-nothing = Non è stato esportato nulla: { $error }.
export-result =
    { $ok } su { $total ->
        [one] { $total } foto esportata
       *[other] { $total } foto esportate
    } in { $path }
export-stopped = L'esportazione è stata fermata prima della fine.
export-failed-list = Non esportate:
export-more = … e altre { $n }
gallery-ready =
    La galleria web è pronta:
    { $path }
gallery-left-out =
    { $n ->
        [one] { $n } foto non ha potuto essere letta ed è stata esclusa.
       *[other] { $n } foto non hanno potuto essere lette e sono state escluse.
    }
gallery-stopped = La galleria web non è stata creata: arresto richiesto.
gallery-failed = Impossibile creare la galleria web: { $error }
movie-ready =
    Il filmato è pronto:
    { $path }
movie-stopped = Il filmato non è stato creato: arresto richiesto.
movie-symlink = La destinazione { $path } è un collegamento simbolico. Scegli un altro file.
movie-adjusted-exists = Aggiungendo .mp4 si ottiene { $path }, che esiste già. Seleziona quel file .mp4 per confermare la sostituzione oppure scegli un altro nome.
movie-failed = Impossibile creare il filmato: { $error }
collage-saved-many =
    { $n } immagini salvate, la prima è:
    { $path }
collage-saved =
    Salvato:
    { $path }
collage-save-failed = Impossibile salvare il collage: { $error }
import-unexpected = L'importazione si è interrotta in modo imprevisto.
import-summary =
    { $n ->
        [one] { $n } foto importata in { $path }.
       *[other] { $n } foto importate in { $path }.
    }
import-already-there =
    { $n ->
        [one] { $n } era già presente.
       *[other] { $n } erano già presenti.
    }
import-was-stopped = L'importazione è stata fermata prima della fine.
import-failed-count = { $n } non hanno potuto essere copiate:

## Dates, numbers and sizes (applied to the core crate by src/i18n.rs)

locale-months-short = gen, feb, mar, apr, mag, giu, lug, ago, set, ott, nov, dic
locale-months-long = gennaio, febbraio, marzo, aprile, maggio, giugno, luglio, agosto, settembre, ottobre, novembre, dicembre
locale-date = { $day } { $month } { $year }
locale-decimal = ,
locale-group = .
locale-unit-kb = KB
locale-unit-mb = MB
locale-unit-gb = GB

## Messages made by the core crate (src/msg.rs in the core; each has its English at the place that makes it)

import-name-empty = Inserisci un nome per la nuova cartella.
import-name-chars = Il nome di una cartella non può contenere / \ : * ? " < > |
import-name-long = Questo nome di cartella è troppo lungo.
import-drive = Disco { $letter }:
import-mkdir-fail = Non è stato possibile creare la cartella { $path }: { $error }
import-too-many = troppi file hanno questo nome
import-appeared = durante la copia è comparso un file con questo nome
export-logo-bad = il logo { $path } non è leggibile ({ $error })
export-unreadable = non è stato possibile leggere la foto
gallery-too-many = troppe gallerie hanno questo nome qui
gallery-none-read = non è stato possibile leggere nessuna delle foto
movie-no-pictures = nessuna foto
root-already = Questa cartella è già nella libreria.
root-inside = Questa cartella è già nella libreria, dentro { $outer }.
root-excluded = Questa cartella è dentro { $folder }, che è esclusa dalla libreria.
exclude-is-root = È una cartella della libreria: rimuovila invece di escluderla.
exclude-outside = Questa cartella non è dentro nessuna cartella della libreria.
tag-empty-name = Un tag ha bisogno di un nome.
tag-no-comma = Un tag non può contenere virgole.
tag-not-found = Non c'è nessun tag { $tag }.
tag-into-own-child = { $tag } sta sotto { $from }: spostalo fuori prima.
tag-under-itself = Un tag non può stare sotto se stesso o sotto un tag che ha sotto di sé.
tag-exists = Il tag { $tag } esiste già.
library-folder-unreachable = la cartella della libreria, { $folder }, non è raggiungibile
library-not-a-folder = { $folder } non è una cartella.
library-none-there = Non c'è nessuna libreria in { $path }.
library-changed-unusable = { $path } è stato modificato da un altro programma e non è più leggibile: non è stato sovrascritto.
exclude-already = Questa cartella è già esclusa.
name-empty = Scrivi un nome.
name-bad-char = Un nome non può contenere { $char }.
name-dot = Un nome non può finire con un punto.
name-long = Questo nome è troppo lungo.
move-no-parent = { $path } non ha una cartella.
move-no-name = { $path } non ha un nome.
move-sample = Le foto di esempio non si possono spostare né rinominare.
move-missing = { $path } non c'è più.
move-into-itself = Una cartella non può essere spostata dentro sé stessa.
move-no-folder = La cartella { $path } non esiste.
move-taken = { $name } esiste già lì.
move-failed = Impossibile spostare { $path }: { $error }
move-outside = { $path } non è nella libreria: scegli una cartella dentro una cartella della libreria.
move-stopped = Interrotto: { $path } non è stato spostato.
move-original-left = { $to } è stato copiato, ma l'originale { $path } non si è potuto rimuovere ({ $error }): ora ci sono entrambi.
deleted-for-good = { $n ->
    [one] { $n } elemento eliminato definitivamente.
   *[other] { $n } elementi eliminati definitivamente.
}
deleted-stopped = Interrotto prima della fine.
online-tile-bad = non è stato possibile leggere una tessera di mappa: { $error }
online-map-down = Mappa online non raggiungibile ({ $error })
online-search-down = La ricerca online non è raggiungibile ({ $error }).
online-search-odd = Risposta imprevista dalla ricerca online: { $error }
collage-nothing = non c'è nulla da salvare
collage-extension = salva come .pdf, .png o .jpg
collage-page-fail = non è stato possibile disegnare una pagina
geo-near = Vicino a { $name }
mail-no-pictures = nessuna foto da allegare
mail-copies-fail = Impossibile creare le copie per l'e-mail: { $error }
mail-stopped = L'e-mail non è stata preparata: arresto richiesto.
mail-none-read = Impossibile creare le copie per l'e-mail: nessuna delle foto ha potuto essere letta.
mail-left-out =
    { $n ->
        [one] { $n } foto non ha potuto essere letta ed è stata esclusa.
       *[other] { $n } foto non hanno potuto essere lette e sono state escluse.
    }
mail-opened =
    Un nuovo messaggio con { $n ->
        [one] { $n } foto
       *[other] { $n } foto
    } è aperto nel tuo programma di posta.{ $left_out }
mail-asked =
    Al tuo programma di posta è stato chiesto un nuovo messaggio con { $n ->
        [one] { $n } foto
       *[other] { $n } foto
    }. Se non sono allegate, allegale da:
    { $path }{ $left_out }
mail-open-fail =
    Impossibile aprire il tuo programma di posta ({ $error }).
    Le piccole copie di { $n ->
        [one] { $n } foto
       *[other] { $n } foto
    } si trovano in:
    { $path }
    Allegale al tuo messaggio.{ $left_out }
mail-too-many = troppe foto
mail-no-mapi = nessun programma di posta (mapi32.dll: { $error })
mail-no-attach = il programma di posta non accetta allegati (nessun MAPISendMailW)
mail-refused = il programma di posta ha rifiutato il messaggio (errore MAPI { $code })
mail-open-mail = impossibile aprire Mail: { $error }
mail-open-mail-short = impossibile aprire Mail
mail-no-xdg = xdg-email (di xdg-utils) non è installato
mail-xdg-fail = impossibile avviare xdg-email: { $error }
gallery-html-lang = it
gallery-count = { $n ->
    [one] { $n } foto
   *[other] { $n } foto
}
gallery-close = Chiudi
gallery-prev = Precedente
gallery-next = Successiva
gallery-zoom = Ingrandisci
sheet-count = { $n ->
    [one] { $n } foto
   *[other] { $n } foto
}

# Tag proposals: the built-in vocabulary (core vocabulary.rs). Short tag names, capitalised.
tag-beach = Spiaggia
tag-sea = Mare
tag-coast = Costa
tag-island = Isola
tag-harbour = Porto
tag-lake = Lago
tag-river = Fiume
tag-waterfall = Cascata
tag-mountain = Montagna
tag-hills = Colline
tag-valley = Valle
tag-forest = Foresta
tag-countryside = Campagna
tag-field = Campi
tag-vineyard = Vigneto
tag-desert = Deserto
tag-glacier = Ghiacciaio
tag-volcano = Vulcano
tag-cave = Grotta
tag-park = Parco
tag-garden = Giardino
tag-city = Città
tag-skyline = Skyline
tag-street = Strada
tag-old-town = Centro storico
tag-village = Villaggio
tag-market = Mercato
tag-square = Piazza
tag-home = A casa
tag-kitchen = Cucina
tag-restaurant = Ristorante
tag-cafe = Caffè
tag-bar = Bar
tag-hotel = Hotel
tag-office = Ufficio
tag-school = Scuola
tag-museum = Museo
tag-stadium = Stadio
tag-airport = Aeroporto
tag-station = Stazione
tag-road = Strada di campagna
tag-campsite = Campeggio
tag-farm = Fattoria
tag-zoo = Zoo
tag-aquarium = Acquario
tag-underwater = Sott'acqua
tag-sky = Cielo
tag-architecture = Architettura
tag-church = Chiesa
tag-cathedral = Cattedrale
tag-temple = Tempio
tag-mosque = Moschea
tag-castle = Castello
tag-palace = Palazzo
tag-ruins = Rovine
tag-monument = Monumento
tag-statue = Statua
tag-tower = Torre
tag-lighthouse = Faro
tag-bridge = Ponte
tag-house = Casa
tag-interior = Interni
tag-stairs = Scale
tag-window = Finestra
tag-door = Porta
tag-snow = Neve
tag-ice = Ghiaccio
tag-rain = Pioggia
tag-fog = Nebbia
tag-storm = Temporale
tag-rainbow = Arcobaleno
tag-clouds = Nuvole
tag-sunset = Tramonto
tag-sunrise = Alba
tag-night = Notte
tag-northern-lights = Aurora boreale
tag-stars = Cielo stellato
tag-moon = Luna
tag-autumn = Autunno
tag-spring = Primavera
tag-summer = Estate
tag-winter = Inverno
tag-flowers = Fiori
tag-tree = Alberi
tag-leaves = Foglie
tag-mushroom = Funghi
tag-rocks = Rocce
tag-sand = Sabbia
tag-portrait = Ritratto
tag-selfie = Selfie
tag-group = Foto di gruppo
tag-family = Famiglia
tag-couple = Coppia
tag-baby = Neonato
tag-children = Bambini
tag-friends = Amici
tag-crowd = Folla
tag-wedding = Matrimonio
tag-birthday = Compleanno
tag-christmas = Natale
tag-easter = Pasqua
tag-halloween = Halloween
tag-new-year = Capodanno
tag-fireworks = Fuochi d'artificio
tag-party = Festa
tag-concert = Concerto
tag-festival = Festival
tag-parade = Sfilata
tag-graduation = Laurea
tag-picnic = Picnic
tag-barbecue = Grigliata
tag-dinner = Cena
tag-ceremony = Cerimonia
tag-performance = Spettacolo
tag-dance = Danza
tag-travel = Viaggio
tag-hiking = Escursionismo
tag-climbing = Arrampicata
tag-skiing = Sci
tag-snowboard = Snowboard
tag-sailing = Vela
tag-surfing = Surf
tag-swimming = Nuoto
tag-diving = Immersione
tag-kayak = Kayak
tag-fishing = Pesca
tag-cycling = Ciclismo
tag-running = Corsa
tag-football = Calcio
tag-tennis = Tennis
tag-golf = Golf
tag-basketball = Pallacanestro
tag-horse-riding = Equitazione
tag-sport = Sport
tag-camping = Campeggio libero
tag-gardening = Giardinaggio
tag-cooking = Cucinare
tag-reading = Lettura
tag-music = Musica
tag-games = Giochi
tag-sightseeing = Turismo
tag-road-trip = Viaggio in auto
tag-animals = Animali
tag-dog = Cane
tag-cat = Gatto
tag-bird = Uccello
tag-horse = Cavallo
tag-cow = Mucche
tag-sheep = Pecore
tag-goat = Capra
tag-pig = Maiale
tag-chicken = Galline
tag-duck = Anatre
tag-fish = Pesci
tag-insect = Insetti
tag-butterfly = Farfalla
tag-rabbit = Coniglio
tag-deer = Cervo
tag-wildlife = Fauna selvatica
tag-whale = Balena
tag-seal = Foca
tag-elephant = Elefante
tag-food = Cibo
tag-meal = Pasto
tag-breakfast = Colazione
tag-cake = Torta
tag-dessert = Dolce
tag-bread = Pane
tag-fruit = Frutta
tag-vegetables = Verdure
tag-seafood = Frutti di mare
tag-pizza = Pizza
tag-coffee = Tazza di caffè
tag-wine = Vino
tag-beer = Birra
tag-drinks = Bevande
tag-car = Auto
tag-vintage-car = Auto d'epoca
tag-motorbike = Moto
tag-bicycle = Bicicletta
tag-bus = Autobus
tag-train = Treno
tag-tram = Tram
tag-plane = Aereo
tag-boat = Barca
tag-ship = Nave
tag-truck = Camion
tag-tractor = Trattore
tag-toys = Giocattoli
tag-books = Libri
tag-art = Arte
tag-street-art = Street art
tag-sculpture = Scultura
tag-instrument = Strumento musicale
tag-computer = Computer
tag-phone = Telefono
tag-clock = Orologio
tag-black-and-white = Bianco e nero
tag-macro = Primo piano
tag-aerial = Vista aerea
tag-panorama = Panorama
tag-landscape = Paesaggio
tag-silhouette = Silhouette
tag-reflection = Riflesso
tag-long-exposure = Lunga esposizione
tag-golden-hour = Ora d'oro
tag-backlight = Controluce
tag-minimalist = Minimalista
tag-abstract = Astratto
tag-vintage = Vintage
tag-lights = Luci della città
tag-screenshot = Screenshot
tag-document = Documento
tag-receipt = Scontrino
tag-whiteboard = Lavagna
tag-map = Mappa
tag-sign = Cartello
tag-ticket = Biglietto

## The check for a newer release and its prompt (src/updates.rs)
update-available = { $app } { $version } è disponibile, con le ultime novità e correzioni.
update-versions = v{ $from } a { $to }
update-by = di { $developer }
update-whats-new = Novità
update-badge = Aggiornamento
update-and-restart = Aggiorna e riavvia
update-restart = Riavvia per aggiornare
update-save-and-update = Salva e aggiorna
update-download = Scarica
update-later = Più tardi
update-dismiss = Ignora
update-close = Chiudi
update-ok = OK
update-check-again = Controlla di nuovo
update-saving = Salvataggio del lavoro...
update-downloading = Download e installazione dell'aggiornamento…
update-checking = Ricerca di aggiornamenti…
update-installing = Installazione dell'aggiornamento…
update-ready-windows = Aggiornamento pronto. Chiudi { $app } per installarlo.
update-ready = L'aggiornamento è installato. Chiudi { $app } per finire; si riavvia da solo.
update-updated = { $app } è stato aggiornato alla { $version }.
update-install-failed = Impossibile installare l'aggiornamento: { $reason }
update-failed = L'aggiornamento non è riuscito in modo inatteso.
update-stopped = L'aggiornamento si è interrotto in modo inatteso.
update-check-failed = Impossibile cercare aggiornamenti.
update-all-releases = Tutte le versioni sono su { $url }
update-up-to-date = { $app } { $version } è la versione più recente.
update-managed = { $app } { $version } segue la versione scelta nel launcher, quindi non si aggiorna da solo.
update-manual = Questo tipo di installazione non può aggiornarsi da solo. Scarica la nuova versione.
update-start-failed = Impossibile avviare l'aggiornamento ({ $error })
update-wait-for-work = Attendi la fine del lavoro in corso (esportazione, importazione…); l'aggiornamento riavvia l'app.

## Videos (video_view.rs)
# the text the Immich server read in a picture (OCR)
info-text-found = Testo letto
# pictures and albums others share with the account on the Immich server
immich-shared-by = Condiviso da { $name }
immich-album-view-only = «{ $name }» è condiviso con te da { $owner } in sola visione: solo questa persona può modificarlo.
immich-shared-local-hint = Foto di un’altra persona: solo lei può modificarla sul server. Le tue note e i tuoi ritocchi restano su questo computer.
immich-trash-not-yours = { $n } di queste foto sono condivise da un’altra persona: solo il proprietario può eliminarle.
info-shared-by = Condiviso da
info-length = Durata
video-panel = Video
video-details = { $width } × { $height } · { $fps } fps · { $codec }
video-no-sound = Senza audio
video-part = Parte riprodotta
video-plays = Da { $from } a { $to }
video-set-start = Inizia qui
video-set-start-hint = Il video inizia dal fotogramma mostrato ([)
video-set-end = Finisci qui
video-set-end-hint = Il video finisce al fotogramma mostrato (])
video-whole = Riproduci tutto il video
video-thumbnail = Miniatura
video-use-frame = Usa questo fotogramma
video-use-frame-hint = La libreria mostra il fotogramma mostrato per questo video
video-default-frame = Fotogramma predefinito
video-keys = Spazio riproduce e mette in pausa, [ e ] fissano l’inizio e la fine, virgola e punto avanzano di un fotogramma, M toglie e rimette l’audio.
video-play = Riproduci (Spazio)
video-pause = Pausa (Spazio)
video-sound-on = Audio
video-sound-off = Muto
video-sound-hint = Togli o rimetti l’audio (M)
video-unreadable = Questo video non può essere riprodotto.

## Immich server
immich-title = Connettersi a un server Immich
immich-intro = AlbumCraft mostra le foto del server con valutazioni, preferiti, didascalie, tag, persone e album. Ciò che modifichi qui viene rimandato al server, così anche le app di Immich lo mostrano.
immich-address = Indirizzo del server
immich-email = E-mail
immich-password = Password
immich-sign-in = Accedi
immich-signing-in = Accesso in corso…
immich-bad-address = Questo indirizzo non si può usare: { $why }
immich-unreachable = Il server non è raggiungibile: { $error }
immich-wrong-login = L'e-mail o la password non sono corrette.
immich-no-password = Questo server accede solo tramite OAuth, che AlbumCraft non supporta ancora.
immich-too-old = Immich { $version } non è supportato: aggiorna il server all'ultima versione di Immich.
immich-failed = Immich: { $error }
immich-trashed = { $n ->
        [one] 1 foto spostata nel cestino del server.
       *[other] { $n } foto spostate nel cestino del server.
    }
immich-waiting = { $n ->
        [one] 1 modifica in attesa
       *[other] { $n } modifiche in attesa
    }
immich-waiting-hint = Modifiche fatte qui che il server non ha ancora ricevuto. Restano su questo computer e vengono inviate appena il server risponde.
immich-refused = Il server ha rifiutato una modifica ({ $what }): { $error }
immich-edits-taken = { $n ->
        [one] Un ritaglio o una rotazione fatti in Immich sono stati ripresi nelle modifiche di 1 foto.
       *[other] Ritagli o rotazioni fatti in Immich sono stati ripresi nelle modifiche di { $n } foto.
    }
immich-recipe-too-large = le modifiche sono troppo grandi per essere conservate sul server
ctx-publish-edited = Pubblica la versione modificata su Immich
ctx-publish-edited-hint = Carica la foto così come è stata modificata qui, impilata sull'originale, perché le app di Immich la mostrino con tutte le modifiche. Occupa spazio sul server; pubblicare di nuovo la sostituisce.
task-publish = { $n ->
        [one] Pubblicazione di 1 foto modificata
       *[other] Pubblicazione di { $n } foto modificate
    }
immich-published = { $n ->
        [one] 1 foto modificata pubblicata sul server.
       *[other] { $n } foto modificate pubblicate sul server.
    }
ctx-send-immich = Invia a Immich
folder-send-immich = Invia la cartella a Immich
ctx-send-immich-hint = Carica sul server Immich le foto che non ha ancora, con valutazioni, didascalie, tag, modifiche e album. I file qui non vengono cambiati.
task-send = { $n ->
        [one] Invio di 1 foto a Immich
       *[other] Invio di { $n } foto a Immich
    }
immich-sent = Inviate al server: { $uploaded }. Già presenti: { $already }.
immich-send-was-stopped = Fermato prima della fine: invia di nuovo per inviare il resto.
task-copy-from-server = { $n ->
        [one] Copia di 1 foto da Immich
       *[other] Copia di { $n } foto da Immich
    }
drop-to-album = { $n ->
        [one] Metti 1 foto in { $name }
       *[other] Metti { $n } foto in { $name }
    }
drop-send-immich = { $n ->
        [one] Invia 1 foto a Immich
       *[other] Invia { $n } foto a Immich
    }
drop-copy-here = { $n ->
        [one] Copia 1 foto da Immich in { $folder }
       *[other] Copia { $n } foto da Immich in { $folder }
    }
immich-copied = Copiate dal server in { $folder }: { $copied }. Già presenti: { $already }.
immich-copy-was-stopped = Interrotto prima della fine: copia di nuovo per copiare il resto.
immich-no-original = non è stato possibile scaricare l'originale
immich-not-signed-in = Accedi prima al server Immich.
immich-send-stopped = { $n } non inviate: { $error }
immich-notes-unreadable = Le note salvate per questo server non sono leggibili ({ $error }); sono state lasciate com'erano.
immich-not-here = Non disponibile per le foto di un server Immich.
immich-switch-hint = Le foto di { $server }
immich-section = Immich – { $name }
immich-all-pictures = Tutte le foto del server
immich-new-album = Nuovo album sul server
immich-sync-now = Leggi le modifiche ora
immich-empty = Ancora nessuna foto sul server.
immich-album-local-left = { $n ->
    [one] 1 foto di questo computer è stata lasciata fuori: un album del server contiene solo le sue foto. Inviala prima al server.
   *[other] { $n } foto di questo computer sono state lasciate fuori: un album del server contiene solo le sue foto. Inviale prima al server.
}
immich-syncing = Immich: lettura delle modifiche…
immich-up-to-date = Immich: aggiornato
immich-offline = Immich: non in linea
immich-signed-out = Immich: disconnesso
immich-reading-tags = Lettura dei tag { $done } / { $total }
immich-search-failed = La ricerca intelligente del server non è riuscita: { $error }
immich-person-hide-hint = Togliere questa persona dall'elenco delle persone, anche sul server (uno sconosciuto). I suoi volti restano sul server.
immich-person-from-server = Immich
immich-person-from-server-hint = Volti trovati e raggruppati dal server Immich
immich-person-name-empty = Serve un nome.
immich-person-hidden = una persona nascosta
menu-immich-connect = Connetti a Immich…
menu-immich-sign-out = Esci da Immich
menu-immich-show = Mostra le foto del server
menu-immich-hide = Nascondi le foto del server
# XMP (xmp_view.rs, backend.rs, settings_view.rs)
ctx-write-xmp = Scrivi le note in XMP
ctx-write-xmp-hint = Mettere valutazione, didascalia, tag, persone e modifiche nell'XMP delle foto, per gli altri programmi di foto
settings-xmp-title = XMP
settings-xmp-intro = A ogni scansione, AlbumCraft legge le note che altri programmi di foto tengono in XMP, nella foto o in un file accessorio accanto. Scrivi le note in XMP, nel menu di una foto, vi mette le note di AlbumCraft.
settings-xmp-embedded = Modifica l'XMP all'interno dei file delle foto
settings-xmp-embedded-hint = Quando una foto contiene già XMP (JPEG, PNG), scrivere lì le note. Disattivato: vanno in un file accessorio (foto.jpg.xmp) e il file della foto non viene modificato.
xmp-read = { $n ->
        [one] Note di una foto riprese dal suo XMP
       *[other] Note di { $n } foto riprese dal loro XMP
    }
xmp-read-failures = Impossibile leggere l’XMP di { $n } immagini. Le note della libreria sono state conservate.
xmp-write-unverified = L’XMP è stato scritto per { $n } immagini, ma non è stato possibile verificare le modifiche. Ripeti la scansione per controllare l’XMP salvato.
xmp-task = { $n ->
        [one] Scrittura dell'XMP di una foto
       *[other] Scrittura dell'XMP di { $n } foto
    }
xmp-result =
    Note scritte nell'XMP di { $ok } su { $total ->
        [one] { $total } foto
       *[other] { $total } foto
    } ({ $sidecars } in file accessori, { $inside } nelle foto)
xmp-stopped = La scrittura è stata interrotta prima della fine.
xmp-failed-list = Non scritte:
fail-xmp = Impossibile scrivere l'XMP: errore imprevisto.
settings-export-notes = Includi le note (XMP)
settings-export-notes-hint = Valutazione, didascalia, tag e persone, nell'XMP della copia, per altri programmi di foto e siti web. Il luogo segue l'impostazione sopra.
export-notes = Note (XMP)
export-notes-hint = Valutazione, didascalia, tag e persone, nell'XMP della copia.
settings-export-original-colours = Mantieni lo spazio colore dell'originale
export-original-colours = Spazio colore originale
export-original-colours-hint = Le copie di immagini Display P3 o Adobe RGB mantengono i loro colori e il loro profilo, per la stampa o il ritocco altrove. Disattivato: ogni copia è sRGB, che ogni schermo e sito web mostra correttamente. Le copie inviate per email sono sempre sRGB.

# folder_dates.rs: a folder's pictures were taken from one date to another
folder-dates = { $first } – { $last }

## Date taken (src/date_view.rs; taken-* are made by the core crate's taken.rs)

ctx-date = Data di scatto…
info-date-hint = Cambia la data di scatto…
date-title = Data di scatto
date-intro = { $n ->
    [one] Quando è stata scattata questa foto. Il file stesso non viene modificato.
   *[other] Quando sono state scattate queste { $n } foto. I file stessi non vengono modificati.
}
date-mode-set = La stessa data per tutte
date-mode-shift = Sposta tutte le date della stessa quantità (l'orologio della fotocamera era sbagliato)
date-shift-intro = Scrivi la data e l'ora vere di { $name } (ora { $date }): le altre si spostano della stessa quantità.
date-shift-by = Sposta ogni foto di { $by }
date-shift-none = nessuna modifica
date-shift-years = { $n ->
    [one] { $n } anno
   *[other] { $n } anni
}
date-shift-days = { $n ->
    [one] { $n } giorno
   *[other] { $n } giorni
}
date-unknown-parts = Lascia vuoti il mese, il giorno o l'ora se non li conosci.
date-year = Anno
date-month = Mese
date-day = Giorno
date-time = Ora
date-time-hint = se nota
date-unknown = Non noto
date-apply = Imposta la data
date-reset = Usa la data del file
date-reset-hint = Dimentica la data impostata in AlbumCraft e usa di nuovo quella del file
date-bad-year = Scrivi un anno, per esempio 1978.
date-bad-day = Quel giorno non esiste.
date-bad-time = Scrivi l'ora come 10:30.
date-shift-needs-day = Per spostare le date serve il giorno esatto.
date-changed = { $n ->
    [one] Data cambiata per 1 foto.
   *[other] Data cambiata per { $n } foto.
}
date-left-alone = { $left ->
    [one] 1 foto senza una data esatta è rimasta com'era.
   *[other] { $left } foto senza una data esatta sono rimaste com'erano.
}
date-month-year = { $month } { $year }
taken-bad-date = { $text } non è una data (scrivila come 1978, 1978-07, 1978-07-14 o 1978-07-14T10:30)
taken-bad-year = l'anno deve essere tra { $first } e { $last }

# Locations from a GPS track (geotag_view.rs; core geotag.rs)
ctx-geotag = Luoghi da una traccia GPS…
ctx-geotag-hint = Collocare le foto lungo una traccia GPX, secondo l'ora di ciascuna
geotag-title = Luoghi da una traccia GPS
geotag-intro = { $n ->
    [one] La foto riceve la posizione che aveva la traccia GPS quando è stata scattata. Il file non viene modificato.
   *[other] Ognuna di queste { $n } foto riceve la posizione che aveva la traccia GPS quando è stata scattata. I file non vengono modificati.
}
geotag-pick-title = Tracce GPX
geotag-filter = Tracce GPX
geotag-no-file = Nessuna traccia scelta.
geotag-pick = Scegli file GPX…
geotag-reading = Lettura della traccia e delle date delle foto…
geotag-read-failed = non è stato possibile leggere la traccia
geotag-track-span = { $points ->
    [one] 1 punto, il { $from } (ora di questo computer)
   *[other] { $points } punti, dal { $from } al { $to } (ora di questo computer)
}
geotag-zone = Fuso orario delle foto
geotag-zone-pictures = Quello indicato dalle foto, altrimenti quello di questo computer
geotag-clock = Orologio della fotocamera
geotag-clock-right = Giusto
geotag-clock-slow = Indietro
geotag-clock-fast = Avanti
geotag-by = di
geotag-gap = Al massimo
geotag-gap-hint = da un punto della traccia
geotag-replace = Sostituisci anche i luoghi che le foto hanno già
geotag-will-place = { $n ->
    [one] Verrà collocata 1 foto.
   *[other] Verranno collocate { $n } foto.
}
geotag-outside = { $n ->
    [one] 1 scattata quando non si registrava nulla
   *[other] { $n } scattate quando non si registrava nulla
}
geotag-kept = { $n ->
    [one] 1 mantiene il suo luogo
   *[other] { $n } mantengono il loro luogo
}
geotag-no-date = { $n ->
    [one] 1 senza data e ora
   *[other] { $n } senza data e ora
}
geotag-best-zone = { $n ->
    [one] In { $zone } ne verrebbe collocata 1.
   *[other] In { $zone } ne verrebbero collocate { $n }.
}
geotag-use-zone = Usalo
geotag-apply = Imposta luoghi
geotag-apply-show = Imposta e mostra sulla mappa
geotag-done = { $n ->
    [one] Luogo impostato per 1 foto.
   *[other] Luogo impostato per { $n } foto.
}
geotag-map-title = Collocate dalla traccia
geotag-gpx-too-large = { $name } è troppo grande per essere una traccia GPS
geotag-no-points = la traccia non ha punti con l'ora

info-persons = Persone
persons-show-boxes = Mostra i volti sulla foto
persons-no-faces = Nessun volto trovato in questa foto.
persons-unnamed = Persona senza nome
persons-add-face = Aggiungi un volto
persons-add-face-hint = Disegna un riquadro attorno a un volto sfuggito al programma
persons-remove-face = Rimuovi questo volto
face-added = Volto aggiunto
face-removed = Volto rimosso

ctx-not-person = Non è { $name }
ctx-not-this-person = Non è questa persona
ctx-not-person-hint = Queste foto non ritraggono questa persona: i volti vengono tolti dal gruppo e il nome scritto sulle foto viene rimosso
ctx-split-person = Crea una nuova persona con queste
ctx-split-person-hint = Per un gruppo che mescola due persone che si somigliano: i volti delle foto selezionate diventano una persona a sé, e gli altri volti che corrispondono li seguono
persons-use-name = Assegna questo volto a questa persona
dialog-person = Persona
person-name-label = Nome
person-name-empty = Scrivi un nome.
person-name-taken = Un'altra persona si chiama già { $name }. Per farne una sola, trascina l'una sull'altra nella barra laterale.
person-edit = Modifica persona…
person-edit-hint = Nome, didascalia e descrizione di questa persona
person-remove = Rimuovi persona
person-remove-hint = Toglie il nome dalle foto e toglie i volti dall’elenco delle persone (si possono mostrare di nuovo dalla pagina Persone)
person-removed = { $name } rimosso
person-removed-unnamed = Persona rimossa
dialog-delete-faces = Elimina tutti i dati dei volti
delete-faces-question = Eliminare da questo computer tutti i volti trovati nelle tue foto, i gruppi e le immagini dei volti salvate? I nomi che hai dato, le tue correzioni e i nomi scritti sulle foto restano. La ricerca dei volti viene disattivata; puoi riattivarla nelle Impostazioni, e le foto verranno analizzate di nuovo.
delete-faces-yes = Elimina i dati dei volti
delete-faces-done = Dati dei volti eliminati
settings-faces-delete = Elimina tutti i dati dei volti…
settings-faces-delete-hint = Rimuove da questo computer i volti trovati, i loro gruppi e le immagini dei volti salvate; i nomi e le correzioni restano
ctx-no-faces = Escludi dal rilevamento dei volti
ctx-no-faces-hint = Quadri, manifesti, schermate di giochi: i loro volti non vengono cercati né mostrati con le persone
ctx-faces-again = Cerca di nuovo i volti
ctx-faces-again-hint = Qui i volti vengono di nuovo cercati e mostrati con le persone
ctx-no-faces-by-folder = Escluso dal rilevamento dei volti con { $folder }
notice-no-faces = Escluso dal rilevamento dei volti
notice-faces-again = I volti vengono di nuovo cercati
settings-faces-excluded = Esclusi dal rilevamento dei volti
settings-faces-excluded-none = Niente è escluso. Fai clic destro su foto o su una cartella per escluderle (quadri, schermate di giochi).
settings-faces-excluded-remove-hint = Cerca di nuovo i volti qui
movie-encode-failed = Non è stato possibile creare il filmato: { $error }

## Batch rename
ctx-batch-rename = Rinomina immagini…
ctx-batch-rename-hint = Cerca e sostituisci testo nei nomi delle immagini scelte, con anteprima
folder-batch-rename = Rinomina immagini…
batch-rename-title = Rinomina immagini
batch-rename-intro = { $n ->
    [one] Cerca testo nel nome di un'immagine e sostituiscilo. I file con lo stesso nome (un raw e il suo JPEG) e i file XMP collegati vengono rinominati con essa.
   *[other] Cerca testo nei nomi di { $count } immagini e sostituiscilo. I file con lo stesso nome (un raw e il suo JPEG) e i file XMP collegati vengono rinominati con esse.
}
batch-rename-no-files = Le immagini di esempio e quelle del server non si possono rinominare.
batch-rename-preset = Preimpostazione:
batch-rename-preset-none = Nessuna
batch-rename-preset-empty = Nessuna preimpostazione salvata
batch-rename-preset-name = Nome della preimpostazione
batch-rename-preset-save = Salva preimpostazione
batch-rename-preset-saved = Preimpostazione { $name } salvata
batch-rename-preset-delete = Elimina preimpostazione
batch-rename-find = Cerca:
batch-rename-replace = Sostituisci con:
batch-rename-match-case = Maiuscole/minuscole
batch-rename-lower-ext = Estensioni in minuscolo (.JPG → .jpg)
batch-rename-jpeg = Scrivi .jpeg come .jpg
batch-rename-jpeg-hint = Cambia solo il nome: il file non viene convertito.
batch-rename-will = { $n ->
    [one] Un file da rinominare
   *[other] { $count } file da rinominare
}
batch-rename-unchanged = { $n ->
    [one] uno invariato
   *[other] { $count } invariati
}
batch-rename-skipped = { $n ->
    [one] uno non si può rinominare
   *[other] { $count } non si possono rinominare
}
batch-rename-unchanged-row = invariato
batch-rename-companion = stesso nome
batch-rename-sidecar = file collegato
batch-rename-case = solo maiuscole
batch-rename-nothing = Scrivi il testo da cercare o scegli un'opzione per l'estensione.
batch-rename-button = Rinomina
batch-rename-confirm = { $n ->
    [one] Rinominare un file?
   *[other] Rinominare { $count } file?
}
batch-rename-confirm-safe = Nessun file viene sostituito, e puoi annullare.
batch-rename-confirm-skipped = { $n ->
    [one] Un file non si può rinominare e mantiene il suo nome.
   *[other] { $count } file non si possono rinominare e mantengono il loro nome.
}
batch-rename-back = Indietro
batch-rename-changed = I file sono cambiati dopo l'anteprima: controlla la nuova anteprima.
batch-rename-done = { $n ->
    [one] Un file rinominato
   *[other] { $count } file rinominati
}
batch-rename-undone = { $n ->
    [one] Un file ha di nuovo il vecchio nome
   *[other] { $count } file hanno di nuovo il vecchio nome
}
rename-preset-no-name = Scrivi un nome per la preimpostazione.
rename-problem-taken = Questo nome è già usato.
rename-problem-duplicate = Un altro file riceverebbe lo stesso nome.
rename-problem-missing = Il file non c'è più.
rename-problem-not-local = Non è un file di questo computer.
rename-problem-group = Resta con un file dello stesso nome che non si può rinominare.
rename-problem-shared-sidecar = Resta: il suo file XMP appartiene anche a un file che non viene rinominato.
rename-problem-split = Resta: i file con questo nome riceverebbero nomi diversi.
rename-problem-notes-there = La libreria conserva note per un'immagine con quel nome.
rename-problem-hidden = Un nome che inizia con . o $ nasconderebbe l'immagine dalla libreria.
rename-notes-there = La libreria conserva note per { $name } (un'immagine che era lì): non è stato rinominato nulla.
rename-no-library = Per rinominare serve una libreria salvata: non è stato rinominato nulla.
rename-recover-undecided = La registrazione di una rinomina in blocco nella libreria non è leggibile, quindi le rinomine in { $path } restano come sono: controlla entrambi prima di rimuoverlo.
library-rename-pending = Una rinomina in blocco interrotta va completata prima: riavvia AlbumCraft, poi sposta la libreria.
rename-problem-name-in-use = Altri file hanno già questo nome con un'altra estensione.
rename-problem-spaces = Un nome non può iniziare o finire con uno spazio.
rename-problem-no-stem = Il nome sarebbe vuoto.
rename-failed = Impossibile rinominare { $path }: { $error }
rename-changed = { $name } è cambiato dopo l'anteprima: guarda di nuovo.
rename-stranded = Alcuni file non sono stati rimessi a posto: { $list }. L'elenco è in { $journal }.

## Batch rename: camera numbering
batch-rename-mode-replace = Trova e sostituisci
batch-rename-mode-camera = Numerazione della fotocamera
batch-camera-label = Fotocamera:
batch-camera-none = Scegli una fotocamera
batch-camera-edit = Modifica…
batch-camera-new = Nuova fotocamera…
batch-camera-no-profiles = Crea prima una fotocamera: i nomi che assegna (come DSC_####), l'inizio dei nuovi nomi e il ciclo.
batch-camera-counter = Contatore: ciclo { $cycle }, scatto { $frame }
batch-camera-counter-date = Contatore: ciclo { $cycle }, scatto { $frame } ({ $date })
batch-camera-counter-none = Il contatore non è ancora impostato.
batch-camera-learn = Leggi il contatore da queste immagini
batch-camera-learned = Trovato: ciclo { $cycle }, scatto { $frame }. Nomi rinominati: { $renamed } · nomi della fotocamera: { $camera } · esclusi: { $other }.
batch-camera-learned-nothing = Queste immagini non danno alcun contatore: nessuna ha un nome rinominato o una data.
batch-camera-use-counter = Usa questo contatore
batch-camera-counter-set = Contatore impostato: ciclo { $cycle }, scatto { $frame }.
batch-camera-start = Ciclo della prima immagine:
batch-camera-start-auto = Automatico
batch-camera-start-auto-hint = Riprendi il ciclo dal contatore della fotocamera
batch-camera-from-counter = (dal contatore)
batch-camera-span = Le immagini vanno dal ciclo { $first } al { $last }.
batch-camera-checked = Ho controllato il ciclo
batch-camera-checked-counter = Ho controllato il contatore
batch-camera-check-first = Controlla prima il ciclo.
batch-camera-name = Nome
batch-camera-make = Marca
batch-camera-model = Modello
batch-camera-serial = Numero di serie
batch-camera-from-pictures = Dalle immagini
batch-camera-patterns = Nomi della fotocamera
batch-camera-patterns-hint = I nomi che assegna la fotocamera, # per ogni cifra, separati da virgole: DSC_####, _DSC####
batch-camera-prefix = I nuovi nomi iniziano con
batch-camera-cycle-digits = Cifre del ciclo
batch-camera-first-cycle = Primo ciclo
batch-camera-example = Esempio: { $from } → { $to }
batch-camera-set-counter = Imposta il contatore:
batch-camera-cycle = ciclo
batch-camera-frame = scatto
batch-camera-set = Imposta
batch-camera-clear-counter = Cancella
batch-camera-save = Salva fotocamera
batch-camera-delete = Elimina fotocamera
batch-camera-confirm-counter = Il contatore della fotocamera sarà poi al ciclo { $cycle }, scatto { $frame }.
camera-check-pattern = Indica i nomi della fotocamera con un # per ogni cifra, come DSC_####.
camera-check-digits = Ogni schema deve avere lo stesso numero di #.
camera-check-cycle = Il numero del ciclo ha da 1 a 4 cifre.
camera-check-name = Dai un nome alla fotocamera.
camera-check-same-name = Un'altra fotocamera ha questo nome.
camera-cycle-too-big = Il ciclo { $cycle } richiede più cifre di quante ne preveda il profilo.
camera-doubt-no-counter = Il contatore di questa fotocamera non è ancora impostato: controlla il ciclo iniziale.
camera-doubt-older = Alcune immagini sono più vecchie del contatore della fotocamera: controlla il ciclo iniziale.
camera-doubt-reset = Il numero scende da { $after } a { $then }: la numerazione della fotocamera potrebbe essere stata azzerata. Controlla i cicli.
camera-doubt-same-frame = Lo scatto { $frame } c'è due volte (copie in due cartelle, o un'altra fotocamera): entrambi ricevono lo stesso ciclo. Controllali.
camera-doubt-bodies = Queste immagini vengono da più corpi di questo modello ({ $bodies } numeri di serie), con conteggi separati: dai un numero di serie alla fotocamera, o controlla i cicli.
camera-doubt-no-serial = Immagini senza il numero di serie della fotocamera: { $pictures }. Controlla che vengano da questa fotocamera.
camera-doubt-out-of-order = Immagini rinominate fuori ordine per data: { $pictures }. Controlla il contatore.
camera-doubt-no-date = Nomi della fotocamera senza data di scatto, esclusi: { $pictures }. Il contatore potrebbe essere troppo basso.
camera-doubt-same-second = Nomi della fotocamera scattati nello stesso secondo del più alto rinominato, senza frazione di secondo per ordinarli: { $pictures }. Il contatore potrebbe essere di un ciclo troppo alto.
rename-problem-no-number = Il nome non segue lo schema della fotocamera.
rename-problem-other-camera = Scattata con un'altra fotocamera.
rename-problem-no-date = Nessuna data di scatto: la sua posizione nel conteggio della fotocamera non è nota.
rename-problem-disagree = Il file raw e il suo JPEG non concordano su data, fotocamera o numero di serie.
batch-rename-intro-camera = { $n ->
    [one] Nomina un'immagine secondo la numerazione della sua fotocamera: un prefisso, il ciclo (quante volte il contatore della fotocamera ha fatto il giro) e il numero della fotocamera. Un raw e il suo JPEG ricevono lo stesso nome.
   *[other] Nomina { $count } immagini secondo la numerazione della loro fotocamera: un prefisso, il ciclo (quante volte il contatore della fotocamera ha fatto il giro) e il numero della fotocamera. Un raw e il suo JPEG ricevono lo stesso nome.
}
rename-journal-failed = Impossibile conservare l'elenco delle rinominazioni ({ $error }): nulla è stato rinominato.
rename-recover-unreadable = L'elenco delle rinominazioni { $path } non è leggibile: controllalo prima di eliminarlo.
rename-recover-kept = Alcune rinominazioni interrotte non si sono potute completare senza tirare a indovinare: { $list }. L'elenco è in { $path }.
rename-recover-missing = { $name } non è dove era stato lasciato
rename-recover-taken = { $name } è occupato da un altro file
rename-recover-twice = { $name } ha più nomi
rename-undo-unknown = Questa rinominazione non è nota alla libreria (non si può più annullare).
rename-undo-twice = Questa rinominazione è già stata annullata.
rename-undo-undo = Un Annulla non si può annullare: rinomina di nuovo i file.
rename-undo-changed = { $name } è cambiato dopo la rinominazione: viene lasciato com'è.
rename-undo-gone = { $name } non è più nella libreria.
rename-unsafe-disk = questo disco non può rinominare un file senza rischiare di sostituirne un altro ({ $error })
rename-twice = { $name } compare due volte nell'elenco.
rename-not-saved = I file sono stati rinominati ma la libreria non si è potuta salvare ({ $error }): AlbumCraft completa al prossimo avvio.
batch-rename-undo-sidecars = { $n ->
    [one] Un file XMP è stato riscritto dopo la rinominazione ({ $names }). Annulla lo riporta com'è adesso.
   *[other] { $n } file XMP sono stati riscritti dopo la rinominazione ({ $names }). Annulla li riporta come sono adesso.
}

## Stacks
info-stack = Pila
stack-open = Apri la pila
stack-close = Chiudi la pila
stack-make-cover = Metti in cima alla pila
stack-unstack = Disfa la pila
stack-unstack-hint = Mostra di nuovo queste foto separatamente
stack-unstacked = { $n ->
    [one] Pila disfatta
   *[other] { $n } pile disfatte
}
stack-cover-set = { $name } è ora in cima alla sua pila
rename-stack-too = { $n ->
    [one] L'altra foto della sua pila riceve lo stesso nome.
   *[other] Le altre { $n } foto della sua pila ricevono lo stesso nome.
}
menu-open-stacks = Apri tutte le pile
menu-close-stacks = Chiudi tutte le pile
settings-stacks = Pile
settings-stacks-by-name = Impila le foto che differiscono solo per l'estensione
settings-stacks-by-name-hint = Un file RAW e il suo JPEG (DSC_0001.NEF e DSC_0001.JPG), o una foto e il suo video Live Photo, sono mostrati come una sola foto con un numero. Il JPEG è mostrato in cima.

## Settings › Interface › Monitor colour profile (monitor.rs)
settings-monitor = Profilo colore dello schermo
settings-monitor-system = Il profilo del sistema per questo schermo
settings-monitor-off = Nessuno (mostra le immagini in sRGB)
settings-monitor-file = Un file di profilo
settings-monitor-choose = Scegli file…
settings-monitor-pick-title = Profilo colore dello schermo
settings-monitor-filter = Profili ICC
settings-monitor-reading = Lettura del profilo…
settings-monitor-converted = Le immagini sono mostrate attraverso «{ $name }».
settings-monitor-same = «{ $name }» descrive sRGB: le immagini sono mostrate così come sono.
settings-monitor-unusable = Questo profilo non è utilizzabile ({ $why }): le immagini sono mostrate in sRGB.
settings-monitor-problem = Impossibile leggere il profilo: { $why }
settings-monitor-none = Il sistema non fornisce alcun profilo: le immagini sono mostrate in sRGB.
settings-monitor-macos = macOS mostra già ogni finestra attraverso il profilo dello schermo.
settings-monitor-from = Da { $from }
settings-monitor-again = Rileggi
settings-monitor-again-hint = Dopo aver cambiato il profilo dello schermo nelle impostazioni di sistema
settings-monitor-note = Su uno schermo a gamut esteso, senza il suo profilo le immagini appaiono troppo sature. Il profilo dello schermo principale vale per tutti gli schermi.

## Print screen: the printer's colours (print_view.rs, printer_colours_ui)
print-colours-driver = Colori: adattati da CUPS al profilo del driver «{ $name }» (percettivo).
print-colours-none = Colori: inviati in sRGB (il driver di questa stampante non ha un profilo colore).
print-colours-unknown = Colori: impossibile leggere il profilo del driver ({ $why }).
print-colours-hint = { $n ->
    [one] Il driver ha un profilo colore.
   *[other] Il driver ha { $n } profili colore; CUPS usa quello per il tipo di carta e la qualità impostati per questa stampante nelle impostazioni di sistema.
}

## Named imports (core)
import-name-no-camera = Il profilo fotocamera scelto per i nomi non esiste più: scegline un altro.
import-name-no-cameras = Non c'è ancora nessun profilo fotocamera: creane prima uno in Rinomina immagini…
import-name-no-preset = Non esiste nessuna impostazione di rinomina chiamata { $name }.
import-name-preset-camera = L'impostazione { $name } indica un profilo fotocamera che non esiste più: modificala.
import-reason-taken = Nella cartella c'è già un file con quel nome.
import-reason-twice = Un'altra immagine riceverebbe lo stesso nome.
import-reason-in-use = Nella cartella ci sono già immagini con quel nome, oppure lo riceve anche un'altra immagine.
import-reason-notes = La libreria conserva note per un'immagine con quel nome in quel punto.
import-reason-no-profile = Nessun profilo fotocamera corrisponde senza dubbio: scegline uno.
import-reason-unknown-profile = Il suo profilo fotocamera non esiste più.
import-reason-unsupported = { $name } non può essere importato da questa versione, e l'immagine non viene separata da esso.
import-reason-unreadable = { $name } non può essere letto sulla scheda.
import-reason-in-library = La libreria ha già queste immagini.
import-reason-imported = Un'importazione precedente ha copiato queste immagini.
import-reason-partly = La libreria ha alcuni di questi file, non tutti: copia l'immagine intera, o lasciala.
import-dest-bad = La destinazione deve essere il percorso completo di una cartella in una cartella esistente.
import-dest-name = Il nome della cartella di destinazione non può essere letto come testo: scegline un altro.
import-dest-parent = { $folder } non può essere usata: { $error }
import-dest-unreadable = La cartella { $folder } non può essere letta: { $error }
import-dest-not-folder = { $folder } non è una cartella.
import-dest-overlap = La destinazione non può trovarsi dentro la cartella di origine, né contenerla.
import-name-no-library = Per dare un nome durante l'importazione serve una libreria salvata.
import-source-bad = L'origine deve essere il percorso completo di una cartella.
import-source-unreadable = { $folder } non può essere letta: { $error }
import-source-not-folder = { $folder } non è una cartella.
import-files-unknown = Non sono immagini dell'origine: { $files }
import-commit-unreadable = Il registro { $path } non può essere letto: controllalo prima di eliminarlo.
import-busy = È in corso un'altra importazione in questa libreria: riprova quando finisce.
import-stale = Qualcosa è cambiato dall'anteprima (un file, un nome, il contatore di una fotocamera): guarda la nuova anteprima.
import-confirm = Controlla prima i dubbi della numerazione della fotocamera e confermali.
import-conflicts = { $n } immagini non possono essere copiate con i nomi mostrati: lasciale fuori, o cambia i nomi.
import-named-truncated = La cartella ha più immagini di quante ne elenchi un'importazione: scegli una cartella più piccola.
import-nothing = Niente da copiare.
import-dest-unsafe = In { $folder } le copie non possono essere nominate senza rischiare di sostituire un file ({ $error }): scegli una cartella su un altro disco.
import-source-changed = { $name } è cambiato sulla scheda dopo l'anteprima.
import-source-gone = { $name } non può più essere letto.
import-copy-failed = { $name } non è stato copiato: { $error }
import-verify-failed = La copia di { $name } non è uguale all'originale: il disco potrebbe essere guasto.
import-name-appeared = { $name } è comparso nella cartella dopo l'anteprima.
import-publish-failed = Non è stato possibile dare il nome a { $name }: { $error }
import-commit-failed = L'importazione non è stata registrata ({ $error }): l'immagine è stata ritirata.
import-recover-unreadable = Il registro di un'importazione in { $path } non può essere letto: controllalo prima di eliminarlo.
import-recover-changed = { $path } è cambiato da quando AlbumCraft lo ha creato: controllalo prima di eliminarlo.
import-recover-unproven = { $path } ha un nome riservato da un'importazione, ma AlbumCraft non lo ha creato: controllalo prima di eliminarlo.
import-recover-evidence = Il registro { $path } di un'importazione non può essere letto ({ $error }): le sue copie vengono mantenute.
import-library-unreadable = Non è stato possibile leggere la libreria durante l'importazione ({ $error }): le foto copiate finora restano.
import-profile-changed = La fotocamera { $name } è stata modificata in un'altra finestra o programma durante l'importazione: le foto copiate finora restano; rifai l'anteprima per importare il resto.
import-copy-changed = { $name } è stato modificato, sostituito o rimosso nella cartella durante l'importazione: ciò che c'è ora resta.
import-name-claimed = { $name } ha ricevuto note nella libreria durante l'importazione: rifai l'anteprima per importare il resto.
import-request-reused = L'id di richiesta { $id } è stato usato per un'altra importazione ({ $transaction }): usa un nuovo id per una nuova importazione.
import-unresolved = Un'importazione precedente in questa libreria non è stata completata; non si importa nulla finché questi non vengono controllati:
import-recovered = AlbumCraft si è fermato durante questa importazione; è stata completata alla riapertura della libreria.
library-import-pending = Un'importazione è in corso o si è fermata a metà: lasciala finire (o riavvia AlbumCraft), poi sposta la libreria.

## Named imports (window)
import-names = Nomi
import-names-keep = Mantieni i nomi della scheda
import-names-preset = Impostazione di rinomina
import-names-camera = Numerazione della fotocamera
import-names-replace = Trova e sostituisci
import-names-each-camera = La fotocamera di ogni immagine
import-names-no-presets = Non è ancora salvata nessuna impostazione di rinomina.
import-names-no-cameras = Ancora nessun profilo fotocamera: creane uno in Rinomina immagini…
import-names-find = Trova
import-names-replace-with = Sostituisci con
import-names-match-case = Maiuscole/minuscole
import-names-lower-ext = Estensione in minuscolo
import-names-jpg = .jpeg come .jpg
import-names-planning = Calcolo dei nomi…
import-names-summary = { $n ->
    [one] Un'immagine ({ $files } file) sarà copiata con il nuovo nome.
   *[other] { $n } immagini ({ $files } file) saranno copiate con i nuovi nomi.
}
import-names-example = { $from } → { $to }
import-names-counter = { $camera }: { $before } → { $after }
import-names-dups = { $n ->
    [one] Un'immagine è già nella libreria.
   *[other] { $n } immagini sono già nella libreria.
}
import-names-held = { $n ->
    [one] Un'immagine non può essere copiata come previsto: { $why }
   *[other] { $n } immagini non possono essere copiate come previsto, ad esempio: { $why }
}
import-names-skip = Copia le altre e lascia quelle sulla scheda
import-names-doubts = { $camera }: { $doubts }
import-names-confirm = Ho controllato la numerazione: è corretta
import-names-no-undo = Un'importazione non può essere annullata; la sua ricevuta elenca ogni copia.
import-names-new = Nuovo nome: { $name }
import-names-held-one = Resta sulla scheda: { $why }
import-named-done = { $n ->
    [one] Un'immagine ({ $files } file) copiata in { $path }.
   *[other] { $n } immagini ({ $files } file) copiate in { $path }.
}
import-named-held = { $n ->
    [one] Un'immagine è rimasta sulla scheda.
   *[other] { $n } immagini sono rimaste sulla scheda.
}
import-named-failed = L'importazione non è partita: { $error }
