# Text der AlbumCraft-Oberfläche auf Deutsch.

language-name = Deutsch

## Shared buttons and words

button-ok = OK
button-cancel = Abbrechen
button-close = Schließen
button-remove = Entfernen
button-save = Speichern
add-folder = Ordner hinzufügen…
scan-again = Erneut durchsuchen

## Settings dialog

settings-title = Einstellungen
settings-saved-note = Änderungen werden sofort gespeichert.

settings-section-interface = Oberfläche
settings-section-folders = Ordner
settings-section-editing = Bearbeitung
settings-section-slideshow = Diashow
settings-section-export = Export
settings-section-maps = Karten
settings-section-storage = Speicher
settings-section-ai = KI-Funktionen

## Settings > Interface

settings-language = Sprache
settings-language-system = Wie das System ({ $language })
settings-language-note = Weitere Sprachen können als Übersetzungsdateien hinzugefügt werden; siehe i18n/ im Quellcode.
settings-theme = Design
theme-system = Wie das System
settings-style = Stil
style-calm = Ruhig
style-bright = Farbenfroh
settings-style-note = Farbenfroh fügt Farbverläufe und farbige Symbole hinzu.
theme-light = Hell
theme-dark = Dunkel

## Dialogs (src/dialogs.rs)

dialog-new-album = Neues Album
dialog-rename-album = Album umbenennen
dialog-tags = Stichwörter und Personen
dialog-gallery = Web-Galerie
dialog-movie = Film
dialog-about = Über AlbumCraft
dialog-online-maps = Karten
dialog-faces = Gesichter
dialog-print-review = Prüfung
dialog-trash = In den Papierkorb legen

new-album-name = Name des Albums:
new-album-adds = { $n ->
    [one] Das ausgewählte Foto wird hinzugefügt.
   *[other] Die { $n } ausgewählten Fotos werden hinzugefügt.
}
new-album-create = Erstellen
rename-album-rename = Umbenennen

tags-people = Personen:
tags-intro = { $n ->
    [one] Stichwörter des ausgewählten Fotos. Änderungen gelten sofort.
   *[other] Stichwörter der { $n } ausgewählten Fotos. Änderungen gelten sofort.
}
tags-type = Ein Stichwort eingeben, oder mehrere durch Kommas getrennt
tags-library = Ihre Stichwörter (ein Klick fügt es hinzu oder entfernt es):
tags-none-yet = Noch keine Stichwörter.
tags-chip-remove = { $n ->
    [one] Klicken zum Entfernen ({ $n } Foto hat es)
   *[other] Klicken zum Entfernen ({ $n } Fotos haben es)
}
tags-chip-some = { $n ->
    [one] Nur einige haben es: klicken, um es allen zu geben ({ $n } Foto hat es)
   *[other] Nur einige haben es: klicken, um es allen zu geben ({ $n } Fotos haben es)
}
tags-chip-add = { $n ->
    [one] Klicken zum Hinzufügen ({ $n } Foto hat es)
   *[other] Klicken zum Hinzufügen ({ $n } Fotos haben es)
}
tags-more = +{ $n } weitere: tippen, um sie zu finden
tags-filter = Stichwort suchen…
tags-manage = Stichwörter verwalten…
tags-manage-title = Stichwörter verwalten
tags-manage-intro = Wählen Sie links ein Stichwort, um es umzubenennen, mit einem anderen zusammenzuführen, unter ein anderes einzuordnen oder zu löschen.
tags-manage-note = Ein Stichwort zeigt auch die Fotos der darunter eingeordneten Stichwörter. Änderungen gelten sofort.
tags-new = Neues Stichwort
tags-create = Anlegen
tags-create-hint = Ein Stichwort, das noch kein Foto hat, zum Beispiel eine Gruppe für andere Stichwörter
tags-count = { $n ->
    [one] { $n } Foto
   *[other] { $n } Fotos
}
tags-count-under = { $n ->
    [one] { $n } Foto, { $total } mit den Stichwörtern darunter
   *[other] { $n } Fotos, { $total } mit den Stichwörtern darunter
}
tags-name = Name
tags-rename = Umbenennen
tags-merge = Zusammenführen
tags-merge-note = { $tag } gibt es schon: beide werden ein Stichwort.
tags-merge-into = Zusammenführen mit
tags-merge-hint = Die Fotos mit { $tag } erhalten stattdessen das gewählte Stichwort
tags-choose = Stichwort wählen…
tags-under = Eingeordnet unter
tags-top = (oberste Ebene)
tags-show = Fotos zeigen
tags-delete = Stichwort löschen
tags-delete-hint = { $n ->
    [one] Entfernt es von { $n } Foto; die Stichwörter darunter rücken auf
   *[other] Entfernt es von { $n } Fotos; die Stichwörter darunter rücken auf
}
tags-renamed = { $from } in { $to } umbenannt
tags-merged = { $from } mit { $to } zusammengeführt
tags-moved = { $tag } verschoben
tags-deleted = { $n ->
    [one] { $tag } von { $n } Foto entfernt
   *[other] { $tag } von { $n } Fotos entfernt
}
button-done = Fertig
info-all-tags = Alle Stichwörter…
info-all-tags-hint = Das Stichwort-Fenster mit allen Stichwörtern der Bibliothek
menu-manage-tags = Stichwörter verwalten…
bar-tags = Stichwörter
bar-tags-hint = Ihre Stichwörter: ein Klick zeigt die Fotos eines Stichworts
tags-add = Hinzufügen
tags-proposed = Vorschläge:
tags-proposed-hint = Dieses Stichwort hinzufügen (Rechtsklick: es passt nicht)
tags-not-this = Nicht „{ $tag }“: hier nicht mehr vorschlagen

gallery-intro = { $n ->
    [one] Eine Webseite mit einem Foto und Ihren Bearbeitungen, in jedem Browser lesbar oder auf einem Webhoster zu veröffentlichen.
   *[other] Eine Webseite mit { $n } Fotos und Ihren Bearbeitungen, in jedem Browser lesbar oder auf einem Webhoster zu veröffentlichen.
}
gallery-title = Titel:
gallery-theme = Design:
gallery-layout = Anordnung:
gallery-size = Größe der Fotos:
gallery-size-medium = Mittel (1280 Pixel, kleine Dateien)
gallery-size-large = Groß (2048 Pixel, für große Bildschirme)
gallery-captions = Bildunterschriften anzeigen
gallery-make = Ordner wählen und erstellen…



# $fade and $motion are "yes" or "no"
movie-intro = { $n ->
    [one] Ein Video mit einem Foto wie in der Diashow: { $seconds } s
   *[other] Ein Video mit { $n } Fotos wie in der Diashow: je { $seconds } s
}{ $fade ->
    [yes] , mit Überblendungen
   *[no] {""}
}{ $motion ->
    [yes] , mit Schwenk und Zoom
   *[no] {""}
}.
movie-length = Dauer: etwa { $seconds } s. Zeiten und Effekte ändern Sie in der Diashow-Leiste oder in den Einstellungen.
movie-music = Musik
movie-other-music = Andere Musik…
movie-add-music = Musik hinzufügen…
movie-no-ffmpeg = Diese Version von AlbumCraft wurde ohne Videounterstützung gebaut und kann daher keine Filme erstellen.
movie-make = Datei wählen und erstellen…
movie-preview = Vorschau als Diashow

# $count is $n written with thousands separators; $size is like "12.5 MB"
trash-question = { $n ->
    [one] Das abgelehnte Foto ({ $size }) in den Papierkorb legen?
   *[other] Die { $count } abgelehnten Fotos ({ $size }) in den Papierkorb legen?
}
trash-explain = Die Dateien werden aus ihren Ordnern entfernt. Sie können sie im Papierkorb des Systems wiederherstellen, solange er nicht geleert wurde.
trash-move = In den Papierkorb legen

print-review-remove = Diese Fotos entfernen
print-review-print = Trotzdem drucken

about-text = Ein Fotoorganizer für den Computer: Durchsuchen Sie Ihre Fotoordner, erstellen Sie Alben, wählen Sie Fotos aus, lehnen Sie sie ab und bewerten Sie sie, korrigieren und bearbeiten Sie sie und starten Sie Diashows.
about-edits = Bearbeitungen verändern Ihre Originaldateien nie; sie werden angewendet, wenn Sie ein Foto ansehen oder exportieren.
about-credits = Integrierte Karte: Natural Earth (gemeinfrei). Städteliste: GeoNames (CC BY 4.0). Online-Karten: © OpenStreetMap-Mitwirkende (ODbL).

first-start-title = Willkommen bei AlbumCraft
first-start-intro = Wählen Sie, wo Ihre Fotos liegen und wo Ihre Notizen gespeichert werden. Vor dem Klick auf Starten wird nichts gelesen, und beides lässt sich später in den Einstellungen ändern.
first-start-library-there = In diesem Ordner gibt es bereits eine AlbumCraft-Bibliothek. Sie wird mit den darin gespeicherten Ordnern und Notizen geöffnet.
first-start-start = Starten

online-maps-question = Detaillierte Karten aus dem Internet anzeigen?
online-maps-what = AlbumCraft kann zeigen, wo Ihre Fotos aufgenommen wurden. Mit Online-Karten lädt es Kartenbilder von OpenStreetMap herunter und kann nach Adressen suchen, wenn Sie einen Ort angeben.
online-maps-privacy = Ihre Fotos und deren Orte werden nie gesendet. Die Kartenserver sehen Ihre Internetadresse, die Bereiche, die Sie ansehen, und die Orte, nach denen Sie suchen.
online-maps-offline = Ohne Online-Karten verwendet AlbumCraft seine integrierte Weltkarte und Städteliste und verbindet sich nicht mit dem Internet.
online-maps-later = Sie können das später auf der Karte oder in den Einstellungen (Hauptmenü) unter Karten ändern.
online-maps-use = Online-Karten verwenden
online-maps-builtin = Nur integrierte Karte
faces-question = Die Personen auf Ihren Bildern finden?
faces-what = AlbumCraft kann die Gesichter auf Ihren Bildern finden und nach Personen gruppieren, sodass Sie nur noch jede Gruppe benennen müssen.
faces-privacy = Das geschieht nur auf diesem Computer: Kein Bild und kein Gesicht wird irgendwohin gesendet, und was die Gesichter beschreibt, kommt weder in Ihre Bibliotheksdatei noch in exportierte Kopien.
faces-download = Dafür ist ein Download von { $size } nötig (die Gesichtserkennung); danach wird die Bibliothek im Hintergrund durchgesehen.
faces-later = Sie können das später in den Einstellungen (Hauptmenü) unter KI-Funktionen ändern.
faces-yes = Gesichter finden
faces-not-now = Nicht jetzt

## Notices at the bottom of the window

notice-undo = Rückgängig
notice-show = Im Ordner anzeigen
notice-close = Diese Meldung schließen
notice-no-file-manager = Der Dateimanager konnte nicht geöffnet werden: { $error }

## Settings dialog sections (src/settings_view.rs)

count-pictures = { $n ->
    [one] { $n } Foto
   *[other] { $n } Fotos
}

settings-bar = Leiste unten in der Bibliothek
settings-bar-compact = Kompakt: eine einzelne Zeile, sichtbar bei ausgewählten Fotos
settings-bar-tray = Ablage: Miniaturen der ausgewählten Fotos und große Schaltflächen
settings-bar-note = In der kompakten Leiste verlieren die Schaltflächen ihre Beschriftung, wenn das Fenster schmal ist. Passen die Schaltflächen nicht hinein, lässt sich die Leiste seitlich scrollen.
settings-scroll = Bildlaufleiste der Bibliothek
settings-scroll-position = Position: Die Stelle des Griffs ist die Stelle in der Bibliothek
settings-scroll-speed = Geschwindigkeit: Der Griff bleibt in der Mitte; je weiter man ihn nach oben oder unten zieht, desto schneller läuft die Bibliothek
settings-scroll-note = Der Griff ist immer hoch genug zum Greifen. Im Geschwindigkeitsmodus springt er beim Loslassen in die Mitte zurück; Mausrad und Tasten funktionieren wie gewohnt.
settings-thumb-size = Größe der Fotos in der Bibliothek
settings-updates = Updates
settings-updates-at-start = Beim Start von AlbumCraft nach Updates suchen
settings-updates-note = Dies ist AlbumCraft { $version }. Die Suche fragt GitHub nach der neuesten Version; sonst wird nichts gesendet. Gibt es eine, entscheiden Sie, ob sie installiert wird.
settings-updates-check-now = Jetzt suchen

settings-folders-intro = Die Bibliothek zeigt die Fotos dieser Ordner und ihrer Unterordner dort, wo sie liegen: Nichts wird kopiert oder verschoben. Um Fotos von einer Speicherkarte oder Kamera zu kopieren, verwenden Sie Importieren.
settings-folders-none = Noch keine Ordner: Stattdessen werden Beispielfotos angezeigt.
settings-folders-rescan-hint = Jetzt nach neuen, geänderten und gelöschten Fotos suchen
folders-title = Bibliotheksordner
folders-intro = Wähle, welche Ordner und Unterordner die Bibliothek zeigt.
folders-safe = Deine Dateien bleiben, wo sie sind: Nichts wird kopiert, verschoben oder gelöscht.
folders-reading = Ordner werden gelesen…
folders-search = Ordner suchen
folders-truncated = Es gibt zu viele Ordner: Nur die ersten 20 000 werden aufgelistet.
folders-legend-on = Angezeigt
folders-legend-partial = Teilweise angezeigt
folders-legend-off = Ausgeschlossen
folders-summary = { $roots ->
    [one] 1 Bibliotheksordner
   *[other] { $roots } Bibliotheksordner
} · { $out ->
    [0] nichts ausgeschlossen
    [one] 1 Unterordner ausgeschlossen
   *[other] { $out } Unterordner ausgeschlossen
}
folders-note = Ein abgewählter Ordner wird mit allem darin nicht in der Bibliothek angezeigt; deine Notizen zu seinen Bildern bleiben erhalten. Neue Unterordner folgen der Auswahl ihres übergeordneten Ordners.
folders-reread-hint = Die Ordner auf dem Datenträger erneut lesen
folders-save = Speichern
folders-saved = Die Bibliotheksordner wurden geändert.
folders-root-on-hint = Abwählen, um diesen Ordner aus der Bibliothek zu entfernen
folders-root-off-hint = Anhaken, um diesen Ordner in der Bibliothek zu behalten
folders-on-hint = Abwählen, um diesen Ordner mit allem darin aus der Bibliothek auszuschließen
folders-off-hint = Anhaken, um diesen Ordner in der Bibliothek anzuzeigen
folders-badge-removed = Entfernt
folders-badge-off = Ausgeschlossen
settings-folders-left-out = { $n ->
    [one] 1 Unterordner ist ausgeschlossen.
   *[other] { $n } Unterordner sind ausgeschlossen.
}
settings-folders-manage = Ordner auswählen…
settings-folders-manage-hint = Bibliotheksordner hinzufügen und die anzuzeigenden Unterordner anhaken
hot-title = Überwachter Ordner
hot-intro = Ein Ordner, der auf neue Bilder überwacht wird, zum Beispiel der, in den eine angeschlossene Kamera ihre Aufnahmen speichert: Sie erscheinen in der Bibliothek, sobald sie geschrieben sind.
hot-watch = Ordner überwachen
hot-none = Kein Ordner gewählt.
hot-choose = Wählen…
hot-choose-title = Überwachten Ordner wählen
hot-show = Jedes neue Bild öffnen
hot-show-hint = Das neueste Bild sofort in der Ansicht zeigen
hot-added-to-library = { $path } wurde zur Bibliothek hinzugefügt.
hot-left-out = Dieser Ordner ist aus der Bibliothek ausgeschlossen: Hake ihn zuerst unter Ordner auswählen… an.
hot-new = { $n ->
    [one] Neues Bild: { $name }
   *[other] { $n } neue Bilder, das letzte { $name }
}

settings-edit-opens = Die Registerkarte Bearbeiten öffnet sich mit
settings-edit-basic = Einfach: Korrekturen mit einem Klick und Werkzeuge
settings-edit-advanced = Erweitert: die Regler
settings-info-panel = Infofeld
settings-info-show = Infofeld im Editor anzeigen (I)

settings-timing = Zeiten
settings-next-after = Nächstes Foto nach
settings-note-paused = Mit der Leertaste pausieren Sie die Diashow, mit ← und → navigieren Sie.
settings-note-manual = Jedes Foto bleibt stehen, bis Sie mit → oder den Schaltflächen zum nächsten wechseln. Der Vollbild-Betrachter (F11) schaltet trotzdem von selbst weiter.
settings-effects = Effekte
settings-fade = Überblendung zwischen den Fotos
settings-motion = Langsamer Schwenk und Zoom
settings-motion-subtle = Dezent
settings-motion-medium = Mittel
settings-captions = Bildunterschriften anzeigen
settings-viewer-note = Der Vollbild-Betrachter (F11 im Editor) startet immer ohne Überblendung und ohne Schwenk und Zoom.
settings-music = Musik
settings-music-play = Während der Diashows Musik abspielen
settings-music-another = Andere wählen…
settings-music-choose = Musik wählen…
settings-movies-note = Aus Fotos erstellte Filme verwenden ebenfalls diese Einstellungen.

settings-export-note = Womit die Exportansicht startet.
settings-export-size = Größe der Fotos
settings-export-quality = JPEG-Qualität
settings-export-info = Angaben in den Kopien
settings-export-gps = Aufnahmeort (GPS) einbeziehen
settings-export-gps-hint = Schalten Sie das aus, bevor Sie Fotos weitergeben, wenn andere den Ort nicht sehen sollen.
settings-export-exif = Kameradaten (EXIF) einbeziehen
settings-export-exif-hint = Kamera, Objektiv, Belichtung und Aufnahmedatum, aus der Originaldatei übernommen. Der Ort folgt der Einstellung oben.
settings-creator = Urheber
settings-creator-hint = Ihr Name
settings-copyright = Copyright
settings-copyright-hint = © Ihr Name
settings-credit-note = In jede Kopie geschrieben (EXIF), anstelle der Angaben des Originals. Per E-Mail gesendete Kopien folgen ebenfalls diesen Einstellungen. Signatur oder Logo wählen Sie in der Exportansicht.

settings-maps-online = Online-Karten
settings-maps-use = Online-Karten verwenden (OpenStreetMap)
settings-maps-note = Detaillierte Karten und Adresssuche. Ihre Fotos und deren Orte werden nie gesendet; die Kartenserver sehen Ihre Internetadresse, die Bereiche, die Sie ansehen, und die Orte, nach denen Sie suchen. Ausgeschaltet: nur die Weltkarte und die Städteliste des Programms, keine Verbindung zum Internet.
settings-maps-tiles = Heruntergeladene Kartenkacheln
settings-maps-tiles-after = Kartenkacheln werden bei Bedarf erneut heruntergeladen.

settings-notes = Ihre Notizen
settings-notes-note = Notizen, Bildunterschriften, Stichwörter, Bearbeitungen und Alben werden in einer einzigen Datei gespeichert; Ihre Fotodateien werden nie verändert.
settings-library-change = Ordner ändern…
settings-library-change-hint = Die Bibliotheksdatei in einem anderen Ordner aufbewahren, zum Beispiel neben Ihren Fotos
settings-library-default = Zurück zum Standardordner
settings-library-default-hint = Die Bibliotheksdatei wieder im Ordner von AlbumCraft aufbewahren
settings-library-note = In einem selbst gewählten Ordner heißt die Datei albumcraft-library.json. Enthält der Ordner bereits eine, bietet AlbumCraft an, sie zu öffnen.
settings-library-portable = Liegt sie in Ihrem Fotoordner, bleibt beides zusammen: Sie können diesen Ordner verschieben, aus einer Sicherung wiederherstellen oder auf einem anderen Computer öffnen, und AlbumCraft findet die Fotos wieder.
settings-library-moved = Die Bibliothek wird jetzt in { $path } gespeichert
settings-library-move-failed = Die Bibliothek konnte nicht verschoben werden: { $error }
settings-library-open-failed = Diese Bibliothek konnte nicht geöffnet werden: { $error }
settings-library-opened = Bibliothek aus { $path } geöffnet
dialog-library-there = Dort gibt es bereits eine Bibliothek
library-there-text =
    Dieser Ordner enthält bereits eine AlbumCraft-Bibliothek:
    { $path }

    Diese statt der aktuellen öffnen?
library-there-current = Die aktuelle Bibliothek bleibt unverändert in { $path }.
library-there-open = Diese Bibliothek öffnen
settings-thumbs = Miniaturen
settings-thumbs-after = Miniaturen werden bei Bedarf aus den Fotos neu erstellt (eine Zeit lang langsamer).
cache-on-disk = { $size } auf der Festplatte
cache-measuring = Wird gemessen…
cache-empty = Leeren

settings-ai-soon = Noch nicht verfügbar. Geplant:
settings-ai-faces = Gesichter
settings-ai-faces-text = Gesichter erkennen und nach Person gruppieren; die Gruppen benennen Sie selbst. Ein Download von etwa 10 bis 40 MB.
settings-ai-search = Intelligente Suche
settings-ai-search-text = Fotos finden, indem Sie sie beschreiben („Schnee“, „Geburtstagskuchen“). Leicht (Englisch, etwa 100 MB) oder mehrsprachig (etwa 400 MB).
settings-ai-tags = Stichwortvorschläge
settings-ai-tags-text = Stichwörter, die anhand des Fotoinhalts vorgeschlagen werden.
settings-ai-intro = Gesichter finden, Fotos durch Beschreiben suchen, Stichwörter vorschlagen. Alles wird auf diesem Computer berechnet: Kein Foto, kein Gesicht und kein Suchtext wird irgendwohin gesendet. Die Netze, die diese Funktionen brauchen, werden nur heruntergeladen, wenn Sie es wünschen, aus den eigenen Veröffentlichungen von AlbumCraft.
settings-ai-unavailable = Diese Ausgabe von AlbumCraft kann keine Netze ausführen: Diese Funktionen sind darin nicht verfügbar.
settings-ai-library-missing = Die Datei { $file }, die zu AlbumCraft gehört, wurde neben dem Programm nicht gefunden; es kann daher keine Netze ausführen: Diese Funktionen sind nicht verfügbar. Eine erneute Installation von AlbumCraft stellt sie wieder her.
settings-ai-networks = Netze
settings-ai-pack-size = { $size }  ·  Lizenz: { $licence }
settings-ai-remove = Entfernen
settings-ai-enable = KI-Funktionen verwenden
settings-ai-enable-hint = Analyse der Bibliothek im Hintergrund, intelligente Suche, Ähnliche Fotos und Stichwortvorschläge
settings-ai-off-note = Die KI-Funktionen sind aus: Kein Netz wird geladen oder ausgeführt, und die Bibliothek wird nicht analysiert. Heruntergeladene Netze und bereits Gefundenes bleiben auf diesem Computer.
settings-ai-other-kept = { $pack } ist noch auf diesem Computer ({ $size })
settings-ai-remove-hint = Die Netze von diesem Computer entfernen. Was in Ihren Fotos gefunden wurde, bleibt erhalten.
settings-ai-downloaded = Heruntergeladen
settings-ai-downloading = Wird heruntergeladen… (siehe die Leiste unten)
settings-ai-download = Herunterladen
settings-ai-remove-failed = Die Netze konnten nicht entfernt werden: { $error }
settings-ai-search-uses = Die intelligente Suche verwendet
settings-ai-download-task = { $pack } wird heruntergeladen
settings-ai-analysis = Analyse der Bibliothek
settings-ai-analysis-text = Jedes Foto wird einmal im Hintergrund analysiert, wenn AlbumCraft nichts anderes zu tun hat. Die Analyse hält an, wenn AlbumCraft geschlossen wird, und geht beim nächsten Start weiter.
settings-ai-progress = { $n ->
    [one] { $done } von { $total } Foto analysiert
   *[other] { $done } von { $total } Fotos analysiert
}
settings-ai-progress-paused = { $n ->
    [one] { $done } von { $total } Foto analysiert (angehalten)
   *[other] { $done } von { $total } Fotos analysiert (angehalten)
}
settings-ai-all-analysed = Alle Fotos sind analysiert.
settings-ai-nothing = Nichts zu analysieren: Es ist kein Netz heruntergeladen.
settings-ai-pause = Analyse anhalten
settings-faces-enable = Gesichter finden und nach Personen gruppieren
settings-faces-enable-hint = Die Gesichter werden bei der Analyse im Hintergrund gefunden; das Netz Gesichter gruppiert sie nach Personen
settings-faces-privacy = Gesichtsdaten bleiben auf diesem Computer, außerhalb der Bibliotheksdatei, der Begleitdateien und exportierter Kopien.
settings-faces-without-pack = Ohne das Netz Gesichter werden Gesichter gefunden, aber nicht nach Personen gruppiert.
settings-faces-count = Gefundene Gesichter: { $faces }. In einer Gruppe: { $grouped }. Gruppen ab drei Gesichtern: { $groups }.

export-size-original = Originalgröße
export-size-very-large = Sehr groß (2560 Pixel)
export-size-large = Groß (1600 Pixel)
export-size-small = Klein, für E-Mail (800 Pixel)

## Export view (src/export_view.rs)

filter-pictures = Fotos
view-back-editor = Editor
view-back-library = Bibliothek
view-back-hint = Zurück (Esc)

export-title = Export
export-count-all = { $n ->
    [one] { $n } Foto
   *[other] { $n } Fotos
}
export-count-some = { $n } von { $total } Fotos
export-select-first = Wählen Sie zuerst Fotos aus.
export-logo-unreadable = Das Logo { $path } ist nicht lesbar.
export-task = { $n ->
    [one] Export von { $n } Foto
   *[other] Export von { $n } Fotos
}
export-save-into = Speichern in
export-choose-folder = Ordner wählen…
export-choose-folder-hint = Ordner für die Kopien wählen
export-safe = Nichts wird überschrieben; die Originale bleiben unverändert.
export-go = { $n ->
    [one] { $n } Foto exportieren
   *[other] { $n } Fotos exportieren
}
export-dialog-title = Fotos exportieren nach…

export-size = Größe
export-size-other = Andere:
export-size-pixels = { " " }Pixel
export-size-note = Die längste Seite. Fotos werden nie vergrößert.
export-format = Format
export-format-none = Frei (Größe unten)
export-format-note = Jede Kopie wird auf diese Form zugeschnitten und auf diese Größe gebracht. Ziehen Sie den Rahmen auf einem Bild, um zu wählen, was bleibt.
export-format-crop = Auf die Form zuschneiden
export-format-fit = Ganzes Bild einpassen
export-fit-background = Hintergrund
export-fit-white = Weiß
export-fit-black = Schwarz
export-fit-custom = Andere Farbe
export-fit-margin = Rand
export-fit-margin-hint = Der kleinste Rand auf jeder Seite, in Prozent der kürzeren Seite des Formats
export-fit-note = Jede Kopie behält das ganze Bild, mit der Hintergrundfarbe darum, in dieser Form und Größe.
export-leave-out-or-drag = Ziehen, um den Rahmen zu verschieben; klicken, um dieses Bild auszulassen
format-youtube-video = YouTube-Video
format-youtube-thumbnail = YouTube-Vorschaubild
format-instagram-portrait = Instagram hoch
format-instagram-square = Instagram quadratisch
format-instagram-landscape = Instagram quer
format-instagram-story = Instagram-Story / Reel
format-tiktok = TikTok
format-facebook-post = Facebook-Beitrag
format-x-post = X-Beitrag
format-linkedin-post = LinkedIn-Beitrag
format-pinterest-pin = Pinterest-Pin
format-screen-full-hd = Full-HD-Bildschirm
format-screen-4k = 4K-Bildschirm
export-quality = JPEG-Qualität

export-signature = Signatur
export-signature-on = Signatur oder Logo hinzufügen
export-sig-text = Text
export-sig-logo = Bild (Logo)
export-logo-other = Anderes Bild…
export-logo-choose = Bild wählen…
export-logo-dialog = Bild für Logo oder Signatur
export-logo-note = Ein PNG mit transparentem Hintergrund liefert das beste Ergebnis.
export-sig-text-hint = Ihr Name oder © Ihr Name
export-sig-position = Position
export-sig-size = Größe
export-sig-size-hint = Im Verhältnis zur kürzeren Seite des Fotos
export-sig-opacity = Deckkraft
export-sig-colour = Farbe
export-sig-shadow = Schatten
export-sig-shadow-hint = Ein leichter Schein, damit der Text auf jedem Foto lesbar bleibt

export-info = Angaben in den Dateien
export-gps = Aufnahmeort (GPS)
export-gps-hint = Schalten Sie das aus, bevor Sie Fotos weitergeben, wenn andere den Ort nicht sehen sollen.
export-exif = Kameradaten (EXIF)
export-exif-hint = Kamera, Objektiv, Belichtung und Aufnahmedatum, aus der Originaldatei übernommen.
export-creator = Urheber
export-creator-hint = Ihr Name
export-copyright = Copyright
export-copyright-hint = © Ihr Name
export-credit-note = In jede Kopie geschrieben. Signatur, Urheber und Copyright werden für das nächste Mal gemerkt (auch in den Einstellungen unter Export).

export-left-out = Ausgelassen: Klicken, um es mit zu exportieren
export-leave-out = Klicken, um dieses Foto auszulassen

## Library: top bar, sidebar, grid (src/shell.rs)

nav-all = Alle Fotos
nav-picks = Favoriten
nav-timeline = Zeitleiste
nav-timeline-hint = Alle Bilder nach Monat
timeline-year-only = { $year } · Monat unbekannt
timeline-no-date = Ohne Datum
timeline-select = Diese Bilder auswählen
timeline-set-date = Datum festlegen…
timeline-scrubber-hint = Klicken oder ziehen, um zu einem Monat zu springen; Umschalt+Ziehen zeigt nur diese Daten
timeline-scrubber-hide = Daten neben den Bildern ausblenden
timeline-scrubber-show = Daten neben den Bildern einblenden
timeline-range = { $from } – { $to }
timeline-range-hint = Nur Bilder aus dieser Zeit. Klicken, um die Daten zu ändern.
filter-dates = Daten
filter-dates-hint = Nur Bilder zeigen, die zwischen zwei Daten aufgenommen wurden
dates-title = Aufgenommen zwischen
dates-all = Alle Daten
dates-none = Noch kein Bild hat ein Datum.
dates-hint = Über die Monate ziehen oder einen anklicken; ein Jahr wählen (Umschalt fügt Jahre hinzu). Umschalt+Ziehen auf der Leiste neben den Bildern geht auch.
settings-timeline-order = Reihenfolge der Zeitleiste
timeline-newest-first = Neueste zuerst
timeline-oldest-first = Älteste zuerst
nav-places = Orte
nav-places-hint = Ihre Fotos auf einer Karte
nav-albums = Alben
nav-people = Personen
nav-folders = Ordner
nav-tags = Stichwörter
folders-by-year = Nach Jahr
folders-as-on-disk = Wie auf der Festplatte
settings-folder-view = Ordnerliste
people-hint = Personen legen Sie über die Auswahlleiste fest.
count-people = { $n ->
    [one] 1 Person
   *[other] { $n } Personen
}
people-all = Alle Personen
people-unnamed = Person ohne Namen
people-more = { $n ->
    [one] Eine weitere Person…
   *[other] { $n } weitere Personen…
}
people-page-off = Gesichter werden gefunden und nach Personen gruppiert, sobald die Gesichtsgruppierung eingeschaltet ist (Einstellungen, Hauptmenü: KI-Funktionen).
people-page-count = Benannt: { $named }. Noch ohne Namen: { $unnamed }. Tippen Sie einen Namen unter ein Gesicht; ein schon vergebener Name macht beide zu einer Person.
people-page-analysing = Die Bibliothek wird noch analysiert: Weitere Gesichter und Personen kommen hinzu.
people-add-name = Namen hinzufügen
people-pictures = { $n ->
    [one] 1 Bild
   *[other] { $n } Bilder
}
people-show-pictures = Bilder zeigen
people-merge-question = { $name } gibt es schon. Dieselbe Person?
people-merge-yes = Ja, zu { $name } hinzufügen
people-is-it = Ist das { $name }?
people-yes = Ja
people-no = Nein
people-merged = Zu { $name } hinzugefügt
filter-people = Personen
filter-people-any = Mit oder ohne Personen
filter-people-with = Mit Personen
filter-people-portrait = Eine Person
filter-people-group = Drei Personen oder mehr
filter-people-none = Ohne Personen
faces-page-title = Gesichter von { $name }
count-faces = { $n ->
    [one] 1 Gesicht
   *[other] { $n } Gesichter
}
faces-check = Gesichter prüfen
faces-check-hint = Alle Gesichter dieser Person, um die zu korrigieren, die nicht ihre sind
faces-hide = Ausblenden
faces-unhide = Wieder zeigen
faces-hide-hint = Fremde, Passanten: aus der Liste der Personen herausgehalten (ihre Gesichter bleiben gruppiert)
faces-show-hidden = Ausgeblendete Gruppen zeigen ({ $n })
faces-same-person = Dieselbe Person wie { $name }?
faces-same-person-unnamed = Dieselbe Person wie diese?
faces-merge = Ja, eine Person
faces-move-to = Verschieben zu…
faces-new-person = Eine neue Person
faces-unnamed-n = Person ohne Namen ({ $n } Bilder)
faces-not-this-person = { $n ->
    [one] Nicht diese Person
   *[other] Nicht diese Person (diese { $n } Gesichter)
}
faces-ignore = { $n ->
    [one] Dieses Gesicht ignorieren
   *[other] Diese { $n } Gesichter ignorieren
}
faces-ignore-hint = Ein Fremder, ein Plakat, eine Statue: aus den Gruppen herausgehalten
faces-not-a-face = { $n ->
    [one] Kein Gesicht
   *[other] Keine Gesichter ({ $n })
}
faces-corrected = { $n ->
    [one] 1 Gesicht korrigiert
   *[other] { $n } Gesichter korrigiert
}
faces-selected = { $n ->
    [one] 1 Gesicht ausgewählt
   *[other] { $n } Gesichter ausgewählt
}
faces-select-all = Alle auswählen
faces-clear = Aufheben
faces-back = Personen
faces-hint = Gesichter anklicken, um sie auszuwählen, Rechtsklick, um eines zu korrigieren.
scanning = Fotos werden gesucht…

bar-import = Importieren
bar-import-hint = Fotos von einer Speicherkarte, Kamera oder aus einem Ordner in Ihre Bibliothek kopieren
bar-folders = Ordner
bar-folders-hint = Die in der Bibliothek angezeigten Ordner, dort wo sie liegen (nichts wird kopiert)
bar-size-hint = Größe der Fotos
bar-picks-hint = Nur Favoriten anzeigen
bar-hide-rejects = Abgelehnte Fotos ausblenden

sort-name = Dateiname
sort-taken = Aufnahmedatum
sort-rating = Bewertung
sort-hint = Reihenfolge der Fotos: { $order }

filter-any = Alle
filter-any-no-rejects = Alle, ohne abgelehnte
filter-min = { $n }+
filter-min-no-rejects = { $n }+, ohne abgelehnte
filter-hint = Nach Bewertung filtern; abgelehnte Fotos ausblenden
filter-any-rating = Alle Bewertungen
filter-or-more = { $rating } oder mehr

album-rename = Umbenennen…
album-delete = Album löschen
album-show-map = Auf der Karte anzeigen
album-slideshow = Als Diashow abspielen
album-deleted = Das Album „{ $name }“ wurde gelöscht. Seine Fotos sind unverändert.

# smart albums: saved searches that stay up to date
smart-new-title = Neues intelligentes Album
smart-rename-title = Intelligentes Album umbenennen
smart-new-note = Es enthält immer die Fotos, die zu dieser Suche passen:
smart-save-hint = Diese Suche als intelligentes Album speichern, das sich selbst aktuell hält
smart-text = „{ $text }“
smart-no-rejects = Ohne abgelehnte Fotos
smart-edit = Suche bearbeiten…
smart-edit-hint = Die Suche dieses intelligenten Albums ändern
smart-editing = Suche von „{ $name }“ bearbeiten
smart-update = Übernehmen
smart-duplicate = Duplizieren
smart-copy-name = { $name } (Kopie)
smart-to-album = Als normales Album speichern
smart-to-album-hint = Ein neues Album mit den jetzt gefundenen Fotos; es ändert sich nicht von selbst
smart-to-album-done = Das Album „{ $name }“ wurde erstellt
smart-delete = Intelligentes Album löschen
smart-deleted = Das intelligente Album „{ $name }“ wurde gelöscht. Seine Fotos sind unverändert.
smart-empty = Kein Foto passt zur Suche dieses intelligenten Albums.
smart-not-here = Ein intelligentes Album durchsucht die ganze Bibliothek: Klicken Sie zuerst in der Seitenleiste auf „{ $all }“.
smart-name-person = Geben Sie dieser Person zuerst einen Namen und speichern Sie dann die Suche.
smart-no-like = Eine Suche nach ähnlichen Fotos kann nicht als intelligentes Album gespeichert werden.
smart-nothing = Wählen Sie zuerst, wonach gesucht wird: Wörter, Stichwörter, Personen, Orte, Sterne oder Daten.

empty-scanning = Fotos werden gesucht…
empty-no-match = Kein Foto passt zu Ihrer Suche oder Ihrem Filter.
empty-album = Dieses Album ist leer. Wählen Sie Fotos aus und fügen Sie sie über die Auswahlleiste hinzu.
empty-person = Noch niemand ist markiert.
empty-picks = Noch keine Favoriten. Fahren Sie mit der Maus über ein Foto und klicken Sie auf die Flagge, oder drücken Sie P.
empty-unreachable = In den Ordnern Ihrer Bibliothek wurden keine Fotos gefunden. Liegen sie auf einem nicht angeschlossenen Laufwerk, schließen Sie es an und durchsuchen Sie erneut.
empty-library = Ihre Bibliothek ist leer. Importieren Sie Fotos oder fügen Sie einen vorhandenen Ordner hinzu.
empty-folders-hint = Die in der Bibliothek angezeigten Ordner
empty-import = Fotos importieren
empty-import-hint = Fotos von einer Speicherkarte, Kamera oder aus einem Ordner kopieren
empty-add = Ordner hinzufügen
empty-add-hint = Die Fotos eines Ordners dort anzeigen, wo sie liegen, ohne sie zu kopieren

folder-play-hint = Diesen Ordner als Diashow abspielen
folder-edit-hint = Bildunterschrift und Beschreibung ändern
folder-map-hint = Diesen Ordner auf der Karte anzeigen
tile-pick-hint = Als Favorit markieren (P): dieses Foto als eines der besten kennzeichnen. Favoriten in der Seitenleiste zeigt sie alle.
tile-reject-hint = Ablehnen (X): dieses Foto als unerwünscht kennzeichnen. Nichts wird gelöscht: Es wird abgeblendet, der Filter kann es ausblenden, und über das Menü können Sie abgelehnte Fotos in den Papierkorb legen, wenn Sie es wünschen. Erneut X hebt es auf.

## Library: menus, bars, tray (src/library_view.rs)

rating-none = Keine Bewertung
rating-stars = { $n ->
    [one] { $n } Stern
   *[other] { $n } Sterne
}
flag-pick = Als Favorit markieren
flag-unpick = Favorit entfernen
flag-reject = Ablehnen
flag-unreject = Ablehnung aufheben
flag-rating = Bewertung
album-new = Neues Album…
menu-copy-edits = Bearbeitungen kopieren
menu-paste-edits = Bearbeitungen einfügen
menu-paste-n = { $n ->
    [one] { $n } Bearbeitung einfügen
   *[other] { $n } Bearbeitungen einfügen
}
copy-edits-select-one = Wählen Sie genau ein Foto aus, um seine Bearbeitungen zu kopieren.
menu-import = Fotos importieren…
menu-add-folder = Ordner zur Bibliothek hinzufügen…
menu-folders = Ordner der Bibliothek…
menu-scan = Ordner erneut durchsuchen
menu-select-all = Alles auswählen
menu-select-none = Auswahl aufheben
menu-rotate-left = Nach links drehen
menu-rotate-right = Nach rechts drehen
menu-trash-rejects = Abgelehnte Fotos in den Papierkorb legen…
menu-trash-rejects-hint = Die Dateien abgelehnter Fotos nach Bestätigung aus ihren Ordnern entfernen
menu-contact-sheet = Kontaktbogen…
menu-contact-sheet-hint = Seiten mit kleinen Fotos, Titel und Dateinamen, zum Drucken oder Speichern als PDF
menu-undo-edits = Alle Bearbeitungen rückgängig machen
menu-settings = Einstellungen…
menu-about = Über AlbumCraft…
menu-check-updates = Nach Updates suchen…
menu-exit = Beenden
edits-removed = { $n ->
    [one] Die Bearbeitungen von { $n } Foto wurden entfernt.
   *[other] Die Bearbeitungen von { $n } Fotos wurden entfernt.
}

status-library = Bibliothek: { $folders ->
    [one] { $folders } Ordner
   *[other] { $folders } Ordner
}, { $pictures ->
    [one] { $pictures } Foto
   *[other] { $pictures } Fotos
}, { $size } auf der Festplatte
status-importing = Import: { $done } von { $total }…
status-stop = Anhalten
status-stop-hint = Nach dem aktuellen Foto anhalten (bereits kopierte bleiben)
task-running = { $label }…
task-stopping = { $label }: wird angehalten…
task-cancel-hint = Nach dem aktuellen Foto anhalten
status-samples = Beispielfotos werden angezeigt. Mit Importieren oder Ordner fügen Sie Ihre eigenen hinzu.
status-analysis = Fotos werden analysiert { $done } / { $total }
status-analysis-paused = Analyse der Fotos angehalten ({ $done } / { $total })
status-analysis-pause = Anhalten
status-analysis-pause-hint = Die Analyse vorerst anhalten. Was erledigt ist, bleibt erhalten; sie hält auch an, wenn AlbumCraft geschlossen wird, und geht beim nächsten Start weiter.
status-analysis-resume = Fortsetzen
status-analysis-resume-hint = Die Fotos weiter im Hintergrund analysieren

selected-count = { $n ->
    [one] { $n } Foto
   *[other] { $count } Fotos
}
selected-all = { $n ->
    [one] { $pictures } ausgewählt
   *[other] { $pictures } ausgewählt
}
selected-set = { $name } · { $pictures }
fallback-folder = Ordner
fallback-album = Album
tray-nothing = Keine Auswahl
tray-click = Klicken Sie auf Fotos, um sie auszuwählen

output-web = Webseite
output-web-tip = Eine Web-Galerie mit diesen Fotos erstellen
output-mail = E-Mail
output-mail-tip = Kleine Kopien, angehängt an eine neue Nachricht in Ihrem E-Mail-Programm
output-print = Drucken
output-print-tip = Diese Fotos drucken (Strg+P)
output-export = Exportieren
output-export-tip = Bearbeitete Kopien in einem Ordner speichern
output-collage = Collage
output-collage-tip = Eine Collage oder einen Kontaktbogen erstellen
output-movie = Film
output-movie-tip = Einen Film erstellen

bar-clear-hint = Auswahl aufheben (Esc)
bar-pick-hint = Als Favorit markieren / Favorit entfernen (P): die Fotos als die besten kennzeichnen. Favoriten in der Seitenleiste zeigt sie alle.
bar-reject-hint = Ablehnen / Ablehnung aufheben (X): die Fotos als unerwünscht kennzeichnen. Nichts wird gelöscht: Sie werden abgeblendet, der Filter kann sie ausblenden, und über das Menü können Sie abgelehnte Fotos in den Papierkorb legen, wenn Sie es wünschen. U entfernt die Markierung als Favorit oder abgelehnt.
stars-hint = Bewertung von 1 bis 5 Sternen (Tasten 1–5; 0 entfernt sie). Ein Klick auf die aktuelle Bewertung entfernt sie.
tile-select-hint = Dieses Foto auswählen (Strg+Klick auf Fotos fügt zur Auswahl hinzu, Umschalt+Klick wählt einen Bereich, Strg+A wählt alles)
nav-picks-hint = Die Fotos, die Sie mit der Fahne als Favorit markiert haben (P)
bar-hide-rejects-hint = Als abgelehnt markierte Fotos (X) nicht anzeigen. Sie werden nicht gelöscht.
bar-to-album-hint = Diese Fotos einem Album oder einem neuen Album hinzufügen. Sie können sie auch auf ein Album in der Seitenleiste ziehen.
bar-tag-pictures-hint = Stichwörter und Personen: diesen Fotos hinzufügen oder entfernen
app-menu-hint = Menü: Bibliotheksordner, Stichwörter, abgelehnte Fotos, Einstellungen (Strg+,) und mehr
edit-back-hint = Zurück zur Bibliothek (Esc)
edit-redo-hint = Die rückgängig gemachte Änderung wiederherstellen (Strg+Umschalt+Z oder Strg+Y)
bar-rotate-left = Nach links drehen (Strg+[)
bar-rotate-right = Nach rechts drehen (Strg+])
bar-location = Ort festlegen: wo diese Fotos aufgenommen wurden, auf einer Karte
bar-to-album = In ein Album
bar-clear = Aufheben

ctx-open = Im Editor öffnen
ctx-slideshow = Diashow ab hier abspielen
ctx-more-like-this = Ähnliche Fotos
ctx-more-like-this-hint = Die Fotos anzeigen, die diesem ähneln
ctx-add-to-album = Zu einem Album hinzufügen
ctx-remove-from-album = Aus dem Album entfernen
ctx-tags = Stichwörter und Personen…
ctx-location = Ort festlegen…
ctx-export = Exportieren…
ctx-show-file = Im Dateimanager anzeigen
ctx-open-default = Mit Standardprogramm öffnen
ctx-open-with = Öffnen mit…
ctx-open-with-menu = Öffnen mit
ctx-copy-path = Pfad kopieren
ctx-rename = Umbenennen…
ctx-move = In Ordner verschieben…
ctx-trash = In den Papierkorb legen…
notice-copied-path = { $n ->
    [one] Pfad kopiert.
   *[other] { $n } Pfade kopiert.
}
notice-open-failed = Das Programm konnte nicht geöffnet werden: { $error }
folder-select = Diesen Ordner auswählen
folder-texts = Bildunterschrift und Beschreibung…
folder-open = Im Dateimanager öffnen
folder-refresh = Miniaturen aktualisieren
folder-refresh-hint = Die Miniaturen dieses Ordners neu aus den Dateien erstellen
folder-refreshing = Die Miniaturen von { $name } werden neu erstellt.
folder-move = Verschieben nach…
folder-remove = Aus der Bibliothek entfernen
folder-remove-hint = Die Dateien und Ihre Notizen dazu bleiben unverändert.
removed-folder = { $path } wurde aus der Bibliothek genommen. Die Dateien und Ihre Notizen dazu sind unverändert.
dialog-folder-texts = Bildunterschrift und Beschreibung
folder-caption-label = Bildunterschrift (eine Zeile, unter dem Ordnernamen):
folder-description-label = Beschreibung (über den Fotos des Ordners):
dialog-rename-picture = Foto umbenennen
dialog-rename-folder = Ordner umbenennen
rename-label = Neuer Name:
rename-keeps-ext = Die Endung .{ $ext } bleibt erhalten.
rename-button = Umbenennen
dialog-move = In Ordner verschieben
move-pictures-into = { $n ->
    [one] { $name } verschieben nach:
   *[other] Die { $count } Fotos verschieben nach:
}
move-folder-into = Den Ordner { $name } verschieben nach:
move-filter = Ordner filtern
move-other = Anderer Ordner…
move-none = Kein anderer Ordner der Bibliothek passt.
files-renamed = { $from } in { $to } umbenannt.
folder-trash = Ordner in den Papierkorb legen…
trash-folder-question = { $n ->
    [one] Den Ordner { $name } mit allem darin (1 Foto, { $size }) in den Papierkorb legen?
   *[other] Den Ordner { $name } mit allem darin ({ $count } Fotos, { $size }) in den Papierkorb legen?
}
dialog-delete-forever = Endgültig löschen?
delete-forever-question = { $n ->
    [one] Dieses Element konnte nicht in den Papierkorb (sein Laufwerk hat keinen, etwa ein Netzlaufwerk). Endgültig löschen? Es kann nicht wiederhergestellt werden.
   *[other] Diese { $n } Elemente konnten nicht in den Papierkorb (ihr Laufwerk hat keinen, etwa ein Netzlaufwerk). Endgültig löschen? Sie können nicht wiederhergestellt werden.
}
delete-forever-button = Endgültig löschen
delete-forever-keep = Behalten
task-move-across = { $n ->
    [one] { $n } Element wird auf ein anderes Laufwerk verschoben
   *[other] { $n } Elemente werden auf ein anderes Laufwerk verschoben
}
task-trash-folder = { $name } wird in den Papierkorb gelegt
task-delete = { $n ->
    [one] { $n } Element wird gelöscht
   *[other] { $n } Elemente werden gelöscht
}
moved-across = { $n ->
    [one] { $n } Element auf ein anderes Laufwerk verschoben.
   *[other] { $n } Elemente auf ein anderes Laufwerk verschoben.
}
fail-move = Die Dateien konnten nicht verschoben werden: unerwarteter Fehler.
fail-delete = Die Dateien konnten nicht gelöscht werden: unerwarteter Fehler.
files-moved = { $n ->
    [one] { $name } nach { $folder } verschoben.
   *[other] { $count } Fotos nach { $folder } verschoben.
}
files-more-problems = …und { $n } weitere.
trash-question-chosen = { $n ->
    [one] Dieses Foto ({ $size }) in den Papierkorb legen?
   *[other] Diese { $count } Fotos ({ $size }) in den Papierkorb legen?
}

## Names of looks, effects and edit steps (src/labels.rs)

look-vivid = Lebendig
look-vivid-tip = Satte, kräftige Farben wie beim Diafilm, mit tiefem Schwarz
look-soft-film = Weicher Film
look-soft-film-tip = Zarter Porträtfilm: weicher, warmer Kontrast, schmeichelhaft für die Haut
look-polaroid = Sofortbild
look-polaroid-tip = Verblasster Sofortbildabzug: angehobenes Schwarz, warme Lichter, kühle Schatten
look-cross-process = Cross-Entwicklung
look-cross-process-tip = Gelbe Lichter, blaugrüne Schatten und starker Kontrast
look-lomo = Lomo
look-lomo-tip = Gesättigter Spielzeugkamera-Look mit dunklen Ecken
look-matte = Matt
look-matte-tip = Flaches, verwaschenes Schwarz, gedämpfte Farben
look-teal-orange = Blaugrün und Orange
look-teal-orange-tip = Kino-Farbgebung: blaugrüne Schatten, warme Haut und Lichter
look-high-key = High Key
look-high-key-tip = Hell und luftig, mit offenen Schatten
look-cool = Kühl
look-cool-tip = Ein kühlerer, bläulicherer Farbstich
look-warm = Warm
look-warm-tip = Ein wärmerer, goldener Farbstich
look-bw = S/W
look-bw-tip = Klassisches Schwarzweiß
look-dramatic-bw = Dramatisches S/W
look-dramatic-bw-tip = Schwarzweiß mit Rotfilter: dunkle Himmel, starker lokaler Kontrast
look-sepia = Sepia
look-sepia-tip = Brauner Ton alter Fotos
look-soft-focus = Weichzeichner
look-soft-focus-tip = Scharfe Mitte, weiche, verträumte Ränder
look-glow = Leuchten
look-glow-tip = Ein sanfter Lichtschein
look-film-grain = Filmkorn
look-film-grain-tip = Körnung wie bei Film
look-focal-bw = Fokus-S/W
look-focal-bw-tip = Farbe in der Mitte, ringsum Schwarzweiß
effect-sharpen = Schärfen
effect-sepia = Sepia
effect-bw = S/W
effect-warmify = Wärmer machen
effect-film-grain = Filmkorn
effect-tint = Tönung
effect-saturation = Sättigung
effect-soft-focus = Weichzeichner
effect-glow = Leuchten
effect-filtered-bw = Gefiltertes S/W
effect-focal-bw = Fokus-S/W
effect-graduated-tint = Verlaufstönung
op-rotate-right = Nach rechts drehen
op-rotate-left = Nach links drehen
op-rotate-half = Um 180° drehen
op-mirror-horizontal = Horizontal spiegeln
op-mirror-vertical = Vertikal spiegeln
op-crop = Zuschneiden
op-straighten = Ausrichten { $angle }°
op-perspective-v = Perspektive, vertikal { $v }
op-perspective-h = Perspektive, horizontal { $h }
op-perspective-both = Perspektive { $v } / { $h }
op-redeye = Rote Augen
op-lucky = Auto-Korrektur (Glückstreffer)
op-auto-contrast = Auto-Kontrast
op-auto-color = Auto-Farbe
op-tuning = Feinabstimmung
op-look = { $look } { $amount } %
op-adjust = Anpassung
op-adjust-parts = Anpassung: { $parts }
adj-wb = Weißabgleich
adj-exposure = Belichtung
adj-highlights = Lichter
adj-shadows = Schatten
adj-blacks = Schwarz
adj-contrast = Kontrast
adj-saturation = Sättigung
adj-vibrance = Dynamik
adj-clarity = Klarheit
adj-sharpen = Schärfe
adj-noise = Rauschminderung
decor-vignette-light = Helle Vignette
decor-vignette = Vignette
decor-instant = Sofortbildrahmen
decor-border = Rand
decor-shadow = Schlagschatten
decor-rounded = Abgerundete Ecken
decor-text = Text „{ $text }“
wb-as-shot = Wie aufgenommen
wb-daylight = Tageslicht
wb-cloudy = Bewölkt
wb-shade = Schatten
wb-tungsten = Kunstlicht
wb-fluorescent = Leuchtstofflampe
wb-flash = Blitz
wb-custom = Benutzerdefiniert
wb-auto = Auto
gallery-theme-paper = Papier
gallery-theme-night = Nacht
gallery-theme-museum = Museum
gallery-theme-darkroom = Dunkelkammer
gallery-theme-instant = Sofortbilder
gallery-theme-ocean = Ozean
gallery-theme-vintage = Nostalgie
gallery-theme-blossom = Blüten
gallery-layout-grid = Quadratisches Raster
gallery-layout-masonry = Spalten
gallery-layout-rows = Zeilen
crop-free = Frei
crop-original = Originalformat
crop-square = Quadrat
crop-4-3 = 4 × 3
crop-3-2 = 3 × 2 (Abzug 10 × 15)
crop-16-9 = 16 × 9 (Breitbild)

## Editor (src/edit_view.rs)

edit-slider-hint =
    { $tip }
    Doppelklick zum Zurücksetzen
edit-loading = Das Foto wird noch geladen.
edit-straightened = Um { $angle }° ausgerichtet.
edit-straightened-perspective = Um { $angle }° ausgerichtet, Perspektive korrigiert ({ $vertical }).
edit-already-level = Dieses Foto scheint bereits gerade zu sein.
edit-no-horizon = Kein klarer Horizont und keine klare senkrechte Linie zum Ausrichten gefunden.
edit-histogram = Histogramm und Kamerainfos
edit-hist-luma = Grau
edit-hist-luma-hint = Helligkeit der Pixel
edit-hist-rgb = RGB
edit-hist-rgb-hint = Rot-, Grün- und Blaukanal
edit-unknown-camera = Unbekannte Kamera
edit-35mm = (Kleinbild-äquivalent: { $mm } mm)
edit-focal = Brennweite: { $mm } mm
edit-iso = ISO: { $iso }
edit-no-camera = Keine Kamerainformationen in diesem Foto
edit-clip-shadows = Schatten { $pct } %
edit-clip-highlights = Lichter { $pct } %
edit-clipped = Beschneidung: { $parts }
edit-clipped-hint = Anteil des Fotos, der reines Schwarz oder reines Weiß ist
edit-back = Zurück zur Bibliothek
edit-info = Infos
edit-info-hint = Eigenschaften, Ort und Stichwörter (I)
edit-side-by-side-hint = Die Fotos nebeneinander anzeigen
edit-stacked-hint = Die Fotos übereinander anzeigen
edit-focus-hint = Wechseln, welches Foto bearbeitet wird (dort landen Ihre Änderungen)
edit-compare = Vergleichen
edit-compare-hint = Dieses Foto neben einem anderen, nebeneinander
edit-original = Original
edit-original-hint = Gedrückt halten, um das Foto ohne Ihre Bearbeitungen zu sehen (oder O gedrückt halten)
edit-slideshow = Diashow
edit-fullscreen-hint = Vollbild (F11): ab diesem Foto eines nach dem anderen, mit Musik
edit-next = Nächstes Foto (→)
edit-previous = Vorheriges Foto (←)
edit-position = { $n } von { $total }
edit-tab-edit = Bearbeiten
edit-tab-presets = Voreinstellungen
edit-tab-effects = Effekte
edit-undo = Rückgängig
edit-undo-hint = Letzte Änderung rückgängig machen (Strg+Z)
edit-redo = Wiederholen
edit-list = Bearbeitungen dieses Fotos:
edit-list-none = (keine – es ist das Original)
edit-step-hint =
    { $label }
    Klicken, um sie zu ändern
edit-step-remove = Diese Bearbeitung entfernen
edit-list-resize = Nach oben oder unten ziehen, um die Liste höher oder niedriger zu machen
edit-copy-hint = Diese Bearbeitungen kopieren, um sie in andere Fotos einzufügen (Strg+Umschalt+C)
edit-paste-n = { $n } einfügen
edit-paste-hint = Die kopierten Bearbeitungen zu diesem Foto hinzufügen (Strg+Umschalt+V)
edit-basic = Einfach
edit-advanced = Erweitert
edit-wb-help = Klicken Sie auf eine Stelle im Foto, die neutral grau oder weiß sein sollte.
edit-crop-help = Ziehen Sie die Kanten oder Ecken des Rahmens, ziehen Sie innen, um ihn zu verschieben, oder zeichnen Sie einen neuen Rahmen. Die Eingabetaste wendet an.
edit-crop-shape = Format
edit-crop-orientation = Ausrichtung
edit-landscape = Querformat
edit-landscape-hint = Breiter als hoch
edit-portrait = Hochformat
edit-portrait-hint = Höher als breit
edit-apply = Anwenden
edit-remove-crop = Zuschnitt entfernen
edit-remove-crop-hint = Wieder das ganze Foto anzeigen
edit-redeye-help = Ziehen Sie einen Rahmen um die roten Augen. Nur die roten Pupillen innerhalb des Rahmens werden abgedunkelt.
edit-straighten-title = Ausrichten
edit-straighten-help = Bewegen Sie den Regler, bis der Horizont am Raster ausgerichtet ist.
edit-oneclick = Korrekturen mit einem Klick
edit-lucky = Auf gut Glück
edit-lucky-hint = Belichtung, Weißabgleich, Schwarzpunkt und etwas Dynamik auf einmal (danach unter Erweitert verfeinern)
edit-auto-exposure = Auto-Belichtung
edit-auto-exposure-hint = Aufhellen oder abdunkeln für eine ausgewogene Belichtung
edit-auto-colour = Auto-Farbe
edit-auto-colour-hint = Automatischer Weißabgleich: einen Farbstich entfernen
edit-auto-contrast = Auto-Kontrast
edit-auto-contrast-hint = Die dunkelsten und hellsten Töne strecken
edit-auto-straighten = Auto-Ausrichtung
edit-auto-straighten-hint = Einen schiefen Horizont oder schiefe senkrechte Linien ausrichten
edit-tools = Werkzeuge
edit-pick-neutral = Neutralpunkt
edit-pick-neutral-hint = Auf eine graue Stelle klicken, um den Weißabgleich einzustellen
edit-sec-wb = WEISSABGLEICH
edit-sec-light = LICHT
edit-sec-colour = FARBE
edit-sec-detail = DETAIL
edit-sec-geometry = GEOMETRIE
edit-wb-pick = Wählen
edit-wb-pick-hint = Auf eine graue Stelle im Foto klicken
edit-s-temperature = Temperatur
edit-s-temperature-tip = Bläulicher (links) oder wärmer (rechts)
edit-s-tint = Tönung
edit-s-tint-tip = Grüner (links) oder magentafarbener (rechts)
edit-s-exposure = Belichtung
edit-s-exposure-tip = Gesamthelligkeit, in Blendenstufen
edit-s-highlights = Lichter
edit-s-highlights-tip = Helle Bereiche: links holt Zeichnung zurück, rechts hellt auf
edit-s-shadows = Schatten
edit-s-shadows-tip = Dunkle Bereiche: rechts öffnet sie
edit-s-blacks = Schwarz
edit-s-blacks-tip = Schwarzpunkt: links vertieft, rechts hebt an
edit-s-contrast = Kontrast
edit-s-contrast-tip = Abstand zwischen Dunkel und Hell
edit-s-saturation = Sättigung
edit-s-saturation-tip = Alle Farben
edit-s-vibrance = Dynamik
edit-s-vibrance-tip = Vor allem matte Farben; schont Haut und bereits kräftige Farben
edit-s-clarity = Klarheit
edit-s-clarity-tip = Lokaler Kontrast in den Mitteltönen
edit-s-sharpen = Schärfe
edit-s-sharpen-tip = Feine Details schärfer
edit-s-noise = Rauschen
edit-s-noise-tip = Rauschminderung: glättet das Korn und behält die Kanten
edit-reset-all = Alles zurücksetzen
edit-crop-btn = Zuschneiden…
edit-crop-btn-hint = Den Teil des Fotos wählen, der bleibt, oder den Zuschnitt ändern
edit-s-straighten-tip = Das Foto leicht drehen, um den Horizont auszurichten (zoomt, um die Ecken zu verbergen)
edit-s-vertical = Vertikal
edit-s-vertical-tip = Perspektive: rechts verbreitert die Oberseite, um stürzende Linien bei Aufnahmen von unten auszugleichen
edit-s-horizontal = Horizontal
edit-s-horizontal-tip = Perspektive: rechts vergrößert die rechte Seite, für eine schräg gesehene Wand
edit-intensity = Stärke
edit-remove-preset = Voreinstellung entfernen
edit-presets-help = Looks für das ganze Foto. Klicken Sie auf einen und stellen Sie dann seine Stärke ein.
lut-my-presets = Meine Vorgaben
lut-my-presets-help = Aus LUT-Dateien erstellte Vorgaben (.cube oder ein Hald-CLUT-Bild als .png) erscheinen hier.
lut-apply = LUT anwenden…
lut-apply-tip = Eine LUT-Datei (.cube oder Hald-CLUT .png) nur auf dieses Bild anwenden
lut-new = Neue Vorgabe aus LUT…
lut-new-tip = Eine LUT-Datei (.cube oder Hald-CLUT .png) unter Meine Vorgaben behalten, für alle Bilder
lut-apply-title = Eine LUT auf dieses Bild anwenden
lut-new-title = Neue Vorgabe aus einer LUT
lut-filter = LUT-Dateien (.cube, Hald-CLUT .png)
lut-preset-added = Vorgabe „{ $name }“ zu Meine Vorgaben hinzugefügt.
lut-preset-removed = Vorgabe „{ $name }“ entfernt.
lut-preset-name = Name
lut-preset-rename = Umbenennen
lut-preset-remove = Aus Meine Vorgaben entfernen
lut-preset-tip = Eine aus einer LUT-Datei erstellte Vorgabe. Rechtsklick zum Umbenennen oder Entfernen.
lut-missing = Die LUT-Datei dieser Vorgabe ist nicht auf diesem Computer: Das Bild wird ohne sie gezeigt.
lut-no-folder = es gibt keinen Ordner für LUTs
lut-too-big = { $file } ist zu groß für eine LUT.
lut-not-hald = Dieses Bild ist keine Hald-CLUT.
lut-kind = Nur .cube-Dateien und Hald-CLUT-Bilder (.png) können als LUT gelesen werden.
lut-unreadable = { $file } kann nicht als LUT gelesen werden: { $error }
edit-effects-add = Auf dem Foto oder um das Foto hinzufügen
edit-add-instant = Sofortbildrahmen
edit-add-text = Text
edit-your-text = Ihr Text
edit-effects-note = Effekte werden über allen anderen Bearbeitungen angewendet, immer in derselben Reihenfolge: Vignette, abgerundete Ecken, Rand, Text, Schatten. Wählen Sie einen aus, um ihn hier einzustellen.
edit-p-amount = Stärke
edit-p-size = Größe
edit-p-width = Breite
edit-p-bottom = Unten
edit-p-colour = Farbe
edit-p-darkness = Dunkelheit
edit-p-background = Hintergrund
edit-p-radius = Radius
edit-vignette-note = Links von der Mitte werden stattdessen die Ecken aufgehellt.
edit-halo = Leichter Schein (auf jedem Foto lesbar)
edit-font-default = Eingebaute Schrift
edit-bold = Fett
edit-italic = Kursiv
edit-text-box-hint = Text ziehen zum Verschieben; die eckige Ecke ändert die Größe, die runde dreht ihn.
edit-text-level = Text geradestellen
edit-remove-effect = Diesen Effekt entfernen
edit-caption-hint = Fügen Sie eine Bildunterschrift hinzu!
edit-print-hint = Dieses Foto drucken (Strg+P)
edit-album = Album
edit-zoom-hint = Zoom (100 % = die tatsächlichen Pixel des Fotos)
edit-zoom-slider-hint = Zoom: links = einpassen, Mitte = 1:1, rechts = 400 % (das Mausrad funktioniert auch; ziehen Sie das Foto, um bei 100 % zu zoomen und es zu verschieben)
edit-one-to-one-hint = Originalgröße (100 %): ein Pixel des Fotos pro Bildschirmpixel
edit-fit = Einpassen
edit-fit-hint = Das ganze Foto ins Fenster einpassen (ein Doppelklick auf ein gezoomtes Foto tut dasselbe)
edit-people = Personen:
edit-person-remove = Person entfernen
edit-person-add = Person hinzufügen
edit-compare-none = Kein weiteres Foto in diesem Ordner
edit-compare-selected = Ausgewählt
edit-compare-swap-hint = Klicken, um stattdessen dieses Foto zu bearbeiten
edit-view-loading = Wird geladen…
edit-sharpening = Schärfen läuft…
edit-zoom-label = Zoom { $pct } %
edit-unreadable = Dieses Foto ist nicht lesbar.
edit-full-unreadable = Das vollständige Foto ist nicht lesbar.
edit-full-loading = Das vollständige Foto wird geladen…
edit-draw-box = Ziehen Sie über das Foto, um einen Rahmen aufzuziehen
edit-click-neutral = Klicken Sie auf eine Stelle, die grau oder weiß sein sollte
edit-wb-title = Weißabgleich

## Info panel, search, slideshow bar

info-hide-hint = Dieses Feld ausblenden (I)
info-properties = Eigenschaften
info-camera = Kamera
info-lens = Objektiv
info-taken = Aufgenommen am
info-file-date = { $date } (Dateidatum)
info-size = Größe
info-megapixels = { $w } × { $h } ({ $mp } MP)
info-file = Datei
info-focal = Brennweite
info-focal-35 = { $f } mm (Kleinbild: { $e } mm)
info-aperture = Blende
info-exposure = Belichtung
info-folder = Ordner
info-sample = Integriertes Beispielfoto
info-edits = Bearbeitungen
info-no-exif = Keine Kamerainformationen (EXIF) in diesem Foto.
info-exif = Erweiterte EXIF-Daten
info-flash = Blitz
info-bias = Belichtungskorrektur
info-program = Programm
info-metering = Messung
info-distance = Entfernung
info-colour-space = Farbraum
info-gps = GPS-Position
info-digitized = Digitalisiert
info-modified = Geändert
info-software = Software
info-preview = Kameravorschau
info-preview-hint = { $w } × { $h } Pixel, in der Datei gespeichert
info-all-exif = Alle EXIF-Daten ({ $n } Einträge)
info-location = Ort
info-set-in-app = In AlbumCraft festgelegt
info-from-gps = Vom GPS der Kamera
info-modify = Ändern…
info-modify-hint = Die Nadel verschieben, den Ort umbenennen oder entfernen
info-show-map-hint = Orte mit diesem Foto öffnen
info-no-location = Noch kein Ort.
info-set-location-hint = Den Ort suchen oder auf einer Karte anklicken
info-tags = Stichwörter
info-no-tags = Noch keine Stichwörter.
info-remove-tag = Dieses Stichwort entfernen
info-add-tag = Stichwort hinzufügen…
info-coords = { $lat }° { $ns }, { $lon }° { $ew }
coord-n = N
coord-s = S
coord-e = O
coord-w = W
info-orient-2 = Gespiegelt
info-orient-3 = Auf dem Kopf
info-orient-4 = Gespiegelt, auf dem Kopf
info-orient-5 = Gespiegelt, nach links gedreht
info-orient-6 = Nach rechts gedreht (Kamera aufrecht gehalten)
info-orient-7 = Gespiegelt, nach rechts gedreht
info-orient-8 = Nach links gedreht (Kamera aufrecht gehalten)
search-remove-hint = Aus der Suche entfernen
search-hint = Stichwörter, Orte, Bildunterschriften suchen…
search-and = und…
search-clear-hint = Suche löschen
search-for = Nach „{ $text }“ suchen
search-kind-tags = Stichwörter
search-like-chip = Wie { $name }
search-looks-like-title = Sieht aus wie
search-similar-title = Ähnliche Fotos
search-still-analysing = (Analyse läuft noch: einige Fotos sind noch nicht eingeordnet)
search-show-more = Mehr anzeigen
search-show-more-hint = { $n ->
    [one] Ein weiteres Foto passt weniger gut
   *[other] { $count } weitere Fotos passen weniger gut
}
search-like-no-pack = Um ähnliche Fotos zu finden, laden Sie unter Einstellungen › KI-Funktionen ein Suchpaket herunter.
search-failed-because = Die intelligente Suche ist fehlgeschlagen: { $error }
search-failed = die Suche wurde unerwartet beendet
search-no-folder = AlbumCraft hat keinen Ordner für seine Daten
search-pack-failed = Die intelligente Suche konnte nicht starten: { $error }
faces-failed = Gesichter konnten nicht gesucht werden: { $error }
search-not-analysed = Dieses Foto ist noch nicht analysiert.
music-dialog-title = Musik für die Diashow
file-dialog-failed = Die Dateiauswahl konnte nicht angezeigt werden: { $error }
filter-music = Musik
ss-previous = Zurück (←)
ss-play-pause = Wiedergabe / Pause (Leertaste)
ss-next = Weiter (→)
ss-seconds = Sekunden pro Foto
ss-interval-off = Aus: Die Fotos wechseln nur mit → oder den Schaltflächen (Einstellungen, Diashow)
ss-fade = Überblendung
ss-motion = Bewegung
ss-other-music-hint = Eine andere Musikdatei wählen
ss-exit-full = Vollbild beenden (F11 oder Esc)
ss-exit = Beenden (Esc)

## Messages of the window (src/app.rs)

save-failed-prefix = Ihre Bibliothek konnte nicht gespeichert werden:
save-failed =
    { $prefix } { $error }
    Ihre letzten Änderungen sind vorerst nur in diesem Fenster; AlbumCraft versucht es weiter.
save-ok-again = Ihre Bibliothek wird wieder gespeichert.
lib-unreadable-kept =
    Die Datei Ihrer Bibliothek konnte nicht gelesen werden ({ $error }).

    Sie wurde aufbewahrt unter:
    { $backup }

    AlbumCraft wurde mit einer leeren Bibliothek gestartet. Ihre Fotos selbst sind nicht betroffen.
lib-unreadable-nosave =
    Die Datei Ihrer Bibliothek konnte nicht gelesen werden ({ $error }).

    AlbumCraft wurde mit einer leeren Bibliothek gestartet und speichert diesmal keine Änderungen, damit die Datei nicht überschrieben wird.
dialog-library = Bibliothek
crash-title = AlbumCraft wurde unerwartet beendet
crash-text =
    AlbumCraft wurde beim letzten Mal wegen eines Fehlers beendet. Änderungen aus den allerletzten Sekunden fehlen möglicherweise.

    Die Einzelheiten wurden geschrieben nach:
    { $log }

    Bitte fügen Sie diese Datei bei, wenn Sie das Problem melden.
picasa-imported =
    { $n ->
        [one] Notizen, Bildunterschriften und Bearbeitungen aus der .picasa.ini-Datei von { $n } Ordner importiert.
       *[other] Notizen, Bildunterschriften und Bearbeitungen aus den .picasa.ini-Dateien von { $n } Ordnern importiert.
    }
copy-no-edits = Dieses Foto hat keine Bearbeitungen zum Kopieren.
copied-edits =
    { $n ->
        [one] { $n } Bearbeitung kopiert. Wählen Sie Fotos aus und fügen Sie sie ein (Strg+Umschalt+V).
       *[other] { $n } Bearbeitungen kopiert. Wählen Sie Fotos aus und fügen Sie sie ein (Strg+Umschalt+V).
    }
paste-first = Kopieren Sie zuerst die Bearbeitungen eines Fotos (Strg+Umschalt+C).
pasted-edits =
    { $n ->
        [one] Bearbeitungen in { $n } Foto eingefügt.
       *[other] Bearbeitungen in { $n } Fotos eingefügt.
    }
no-pictures-to-show = Es gibt keine Fotos zum Anzeigen.
music-error = Keine Musik: { $error }
choose-folder-dialog = Wählen Sie einen Fotoordner
added-to-album =
    { $n ->
        [one] { $n } Foto zu „{ $name }“ hinzugefügt.
       *[other] { $n } Fotos zu „{ $name }“ hinzugefügt.
    }
trash-samples = Beispielfotos können nicht in den Papierkorb gelegt werden.
trash-no-rejects = Es ist kein Foto abgelehnt. Drücken Sie X, um eines abzulehnen.
task-trash =
    { $n ->
        [one] { $n } Foto wird in den Papierkorb gelegt
       *[other] { $n } Fotos werden in den Papierkorb gelegt
    }
task-email =
    { $n ->
        [one] { $n } Foto wird für eine E-Mail vorbereitet
       *[other] { $n } Fotos werden für eine E-Mail vorbereitet
    }
default-title = Meine Fotos
gallery-folder-dialog = Web-Galerie erstellen in…
task-gallery =
    { $n ->
        [one] Web-Galerie mit { $n } Foto wird erstellt
       *[other] Web-Galerie mit { $n } Fotos wird erstellt
    }
movie-save-dialog = Film speichern unter…
filter-mp4 = MP4-Video
task-movie = Film wird erstellt
scan-truncated = Nur die ersten { $n } Fotos werden angezeigt: Entfernen Sie Ordner aus der Bibliothek, um die übrigen zu sehen.
selection-none = Keine Auswahl
selection-one = { $name }     { $date }     { $w }x{ $h } Pixel     { $size }
selection-several = { $pictures }     { $a }      { $size } auf der Festplatte
selection-range = { $pictures }     vom { $a } bis { $b }     { $size } auf der Festplatte

## Collage and contact sheet (src/collage_view.rs)

cstyle-pile = Fotohaufen
cstyle-pile-tip = Verstreute Fotos, wie auf einen Tisch geworfene Abzüge
cstyle-mosaic = Mosaik
cstyle-mosaic-tip = Fotos in verschiedenen Größen füllen die Seite
cstyle-frame = Foto in der Mitte
cstyle-frame-tip = Ein Mosaik um ein großes Foto in der Mitte
cstyle-grid = Raster
cstyle-grid-tip = Gleichmäßige Zeilen und Spalten
cstyle-film = Filmstreifen
cstyle-film-tip = Fotos auf Filmstreifen
cstyle-clothesline = Wäscheleine
cstyle-clothesline-tip = Sofortbilder, an Leinen geklammert
cstyle-fan = Fächer
cstyle-fan-tip = Ausgebreitet wie ein Kartenspiel
cstyle-shape = Form
cstyle-shape-tip = Ein Herz, ein Kreis oder ein Stern aus Fotos
cstyle-blend = Mehrfachbelichtung
cstyle-blend-tip = Die Fotos scheinen durcheinander hindurch (ideal mit 2 bis 4)
cstyle-sheet = Kontaktbogen
cstyle-sheet-tip = Seiten mit kleinen Fotos, Titel und Dateinamen
shape-heart = Herz
shape-circle = Kreis
shape-star = Stern
fmt-a4 = A4
fmt-a3 = A3
fmt-letter = US Letter
fmt-10x15 = 10 x 15 cm
fmt-13x18 = 13 x 18 cm
fmt-20x30 = 20 x 30 cm
fmt-square = Quadrat
fmt-wide = Bildschirm (16:9)
grad-vertical = Von oben nach unten
grad-diagonal = Diagonal
grad-radial = Von der Mitte aus
collage-need-sheet = Wählen Sie zuerst die Fotos für den Kontaktbogen aus.
collage-need-two = Wählen Sie mindestens zwei Fotos aus, um eine Collage zu erstellen.
collage-unreadable = Dieses Foto konnte nicht gelesen werden.
collage-new-layout = Neue Anordnung
collage-new-layout-hint = Andere Positionen, Drehungen und Größen
collage-shuffle = Mischen
collage-shuffle-hint = Die Fotos in zufällige Reihenfolge bringen
collage-spacing = Abstand zwischen den Fotos
border-none = Keiner
border-white = Weiß
border-instant = Sofortbild
collage-frame-text = Text auf den Rahmen
cap-none = Keine
cap-caption = Bildunterschrift
collage-shadows = Schatten
bg-gradient = Verlauf
bg-picture = Bild
collage-to = bis
collage-use-selected = Ausgewähltes Foto verwenden
collage-use-selected-hint = Klicken Sie zuerst auf ein Foto der Collage
collage-choose-file = Datei wählen…
collage-no-bg = Noch kein Bild gewählt
collage-bg-dialog = Hintergrundbild
collage-page = Seite
collage-size = Bildgröße
collage-px = { $px } Pixel
collage-centre = In die Mitte setzen
collage-put-back = Zurücksetzen
collage-put-back-hint = Die Verschiebungen dieses Fotos rückgängig machen
collage-leave-out = Auslassen
collage-leave-out-hint = Dieses Foto aus der Collage nehmen (Entf)
collage-title = Titel
collage-no-title = Ohne Titel
collage-no-subtitle = Keine zweite Zeile
collage-header = Titel auf der ersten Seite
collage-under = Unter jedem Foto
collage-date = Datum
collage-pictures = Fotos
collage-page-numbers = Seitenzahlen
collage-sending = Seite { $page } von { $total } wird an den Drucker gesendet…
collage-count-pages =
    { $pictures }, { $pages ->
        [one] { $pages } Seite
       *[other] { $pages } Seiten
    }
collage-no-printer = Kein Drucker verfügbar
collage-save-pdf = Als PDF speichern…
collage-save-picture = Bild speichern…
collage-save-picture-hint = Die Collage als JPEG- oder PNG-Bild speichern
collage-file-sheet = Kontaktbogen
collage-file-collage = Collage
collage-save-pdf-title = Als PDF speichern
collage-save-picture-title = Collage als Bild speichern
filter-pdf = PDF-Dokument
filter-jpeg = JPEG-Bild
filter-png = PNG-Bild
collage-saving-sheet = Kontaktbogen wird gespeichert…
collage-saving = Collage wird gespeichert…
task-save-collage = Collage wird gespeichert
collage-printed =
    { $n ->
        [one] { $n } Seite an { $printer } gesendet.
       *[other] { $n } Seiten an { $printer } gesendet.
    }
collage-print-failed = Der Druck wurde nicht abgeschlossen: { $error }
collage-hint-swap = Ziehen Sie ein Foto auf ein anderes, um sie zu tauschen. Klicken Sie auf ein Foto, um es auszuwählen (Entf lässt es aus).
collage-hint-free = Ziehen Sie ein Foto, um es zu verschieben, scrollen Sie darüber, um es zu drehen. Klicken Sie auf ein Foto, um es auszuwählen (Entf lässt es aus).
collage-page-of = Seite { $page } von { $total }

## Places map (src/map_view.rs)

map-search-still = Die GPS-Positionen Ihrer Fotos werden noch gesucht: Versuchen Sie es gleich noch einmal.
map-none-located =
    { $n ->
        [one] Dieses Foto hat noch keinen Ort. Wählen Sie es aus und klicken Sie in der Auswahlleiste auf { $icon } (Ort festlegen), um es zu platzieren.
       *[other] Keines dieser { $n } Fotos hat bisher einen Ort. Wählen Sie sie aus und klicken Sie in der Auswahlleiste auf { $icon } (Ort festlegen), um sie zu platzieren.
    }
map-location-set =
    { $n ->
        [one] Ort für { $n } Foto festgelegt.
       *[other] Ort für { $n } Fotos festgelegt.
    }
map-location-removed =
    { $n ->
        [one] Ort von { $n } Foto entfernt.
       *[other] Ort von { $n } Fotos entfernt.
    }
map-nothing-online = Online nichts gefunden.
map-set-location = Ort festlegen
map-sub-scope =
    { $n } von { $total ->
        [one] { $total } Foto
       *[other] { $total } Fotos
    } mit Ort
map-sub-indexing = { $n } mit Ort · GPS-Positionen werden gesucht…
map-sub-all =
    { $n ->
        [one] { $n } Foto mit Ort
       *[other] { $n } Fotos mit Ort
    }
map-title-scope = Orte · { $title }
map-show-whole = Ganze Bibliothek anzeigen
map-online = Online-Karte
map-builtin = Integrierte Karte
map-online-tip = OpenStreetMap wird angezeigt. Klicken, um nur die integrierte Karte zu verwenden (keine Verbindung zum Internet).
map-builtin-tip = Die integrierte Weltkarte wird angezeigt. Klicken, um die detaillierten OpenStreetMap-Karten anzuzeigen (lädt Kartenbilder aus dem Internet).
map-show-all = Alle anzeigen
map-show-all-hint = Zoomen, sodass alle Fotos auf der Karte zu sehen sind
map-search-online-hint = Einen Ort oder eine Adresse suchen
map-search-builtin-hint = Eine Stadt oder Koordinaten suchen
map-no-city-builtin = Keine Stadt dieses Namens in der integrierten Liste.
map-no-city-hint = Keine Stadt dieses Namens. Versuchen Sie Koordinaten, z. B. 44,84, -0,58.
map-cities = STÄDTE
map-cities-builtin = STÄDTE (INTEGRIERTE LISTE)
map-searching = Online-Suche…
map-places-osm = ORTE UND ADRESSEN (OPENSTREETMAP)
map-search-addresses = Online nach Adressen suchen   (Eingabetaste)
map-where = Wo wurden sie aufgenommen?
map-where-help = Suchen Sie oben einen Ort oder klicken Sie auf die Karte, um eine Nadel zu setzen. Danach können Sie sie ziehen.
map-name-hint = Name des Ortes (optional)
map-drag-pin = Ziehen Sie die Nadel, um sie anzupassen.
map-drag-pin-offline = Ziehen Sie die Nadel, um sie anzupassen. Online-Karten zeigen die Straßen.
map-set-n =
    { $n ->
        [one] Ort für { $n } Foto festlegen
       *[other] Ort für { $n } Fotos festlegen
    }
map-remove-location = Ort entfernen
map-remove-location-hint = Diese Fotos haben dann keinen Ort, auch wenn die Kamera einen gespeichert hat (die Dateien werden nicht verändert)
map-close-hint = Schließen (Esc)
map-change-location = Ort ändern…
map-select-in-library = In der Bibliothek auswählen
map-select-in-library-hint = Diese Fotos in der Bibliothek auswählen
map-show-hint = Auf der Karte anzeigen
map-preparing = Karte wird vorbereitet…
map-hover = { $pictures } · { $place }
map-credit-builtin = Integrierte Karte: Natural Earth · GeoNames
map-problem = { $problem }. Die integrierte Karte wird angezeigt.
map-empty-indexing = GPS-Positionen Ihrer Fotos werden gesucht…
map-empty =
    Noch keine Fotos mit Ort.

    Fotos von Smartphones und GPS-Kameras erscheinen hier von selbst. Um die anderen zu platzieren, wählen Sie sie aus und klicken in der Auswahlleiste auf { $icon } (Ort festlegen).

## Import (src/import_view.rs)

import-subtitle = Fotos in Ihre Bibliothek kopieren
import-from = Von
import-choose = Wählen…
import-refresh-hint = Erneut nach Karten und Laufwerken suchen und den Ordner neu lesen
import-hide-dups = Die { $n } bereits in der Bibliothek ausblenden
import-dups-hint = Fotos mit demselben Inhalt wie ein Foto Ihrer Bibliothek, auch unter anderem Namen
import-uncheck-all = Alle abwählen
import-check-all = Alle anwählen
import-copy-into = Kopieren nach
import-another-folder = Ein anderer Ordner…
import-name-hint = Name des neuen Ordners, z. B. Sommer in Spanien
import-checked = { $chosen } von { $shown } angewählt. Nichts wird überschrieben; die Originale bleiben unverändert.
import-go =
    { $n ->
        [one] { $n } Foto importieren
       *[other] { $n } Fotos importieren
    }
import-dest-dialog = Den neuen Ordner ablegen in…
import-from-dialog = Fotos importieren von…
import-pick-dest = Wählen Sie, wo der neue Ordner liegen soll.
import-running = Ein Import läuft noch: Warten Sie, bis er beendet ist (siehe Statusleiste).
import-started =
    { $n ->
        [one] { $n } Foto wird nach { $path } importiert…
       *[other] { $n } Fotos werden nach { $path } importiert…
    }
import-listing-in = Fotos in { $from } werden gesucht…
import-none-in = Keine Fotos in { $path }.
import-choose-another = Anderen Ordner wählen…
import-heading = Von einer Speicherkarte, Kamera oder einem Ordner importieren
import-copy-note = Die Fotos werden in einen neuen Ordner Ihrer Bibliothek kopiert. Die Originale bleiben unverändert.
import-no-cards = Keine Speicherkarte und keine Kamera gefunden. Schließen Sie eine an und klicken Sie oben auf { $icon }.
import-instead = Um Fotos dort anzuzeigen, wo sie bereits liegen, ohne sie zu kopieren:
import-add-instead = fügen Sie stattdessen einen Ordner zur Bibliothek hinzu
import-all-dups =
    { $n ->
        [one] Das Foto ist bereits in Ihrer Bibliothek.
       *[other] Alle { $n } Fotos sind bereits in Ihrer Bibliothek.
    }
import-show-anyway = Trotzdem anzeigen
import-truncated = Nur die ersten { $n } Fotos werden aufgelistet.
import-group-hint = Diese ganze Gruppe an- oder abwählen
import-in-library = In der Bibliothek
import-click-preview = Klicken Sie auf ein Foto, um es hier zu sehen
import-this = Dieses Foto importieren
import-this-hint = Leertaste
import-already = bereits in Ihrer Bibliothek

## Print (src/print_view.rs)

print-select-first = Wählen Sie zuerst die Fotos aus, die Sie drucken möchten.
print-page-layout = Seitenlayout
print-layout-full = Ganze Seite
print-size-add = Größe hinzufügen…
print-size-usual = Übliche Größen
print-size-own = Oder eine eigene:
print-size-add-own = Diese Größe hinzufügen
print-size-remove = Diese Größe entfernen
print-size-too-large = Größer als das Papier: wird so groß wie möglich gedruckt.
print-shrink = Verkleinern, um einzupassen
print-shrink-hint = Das ganze Foto wird gedruckt, mit weißen Rändern, wo die Formate abweichen
print-crop = Beschneiden, um einzupassen
print-crop-hint = Das Foto füllt das Druckformat; überstehende Ränder werden abgeschnitten
print-options = Rand- und Textoptionen
print-border = Rand
print-no-border = Kein Rand
print-thin-line = Dünne schwarze Linie
print-white-border = Weißer Rand
print-text-under = Text unter jedem Foto
print-no-text = Kein Text
print-printer = Drucker
print-no-printer-found = Kein Drucker gefunden
print-setup = Druckereinstellungen…
print-setup-hint = Papierformat, Ausrichtung und druckerspezifische Einstellungen
print-paper = Papier
print-default = Standard des Druckers
print-no-answer = Kein Drucker hat geantwortet – es wird eine A4-Seite angezeigt
print-paper-describe = { $dpi } dpi, { $w } x { $h } Zoll ({ $orientation })
print-copies = Kopien pro Foto
print-copies-n =
    { $n ->
        [one] { $n } Kopie
       *[other] { $n } Kopien
    }
print-counts =
    { $pictures }, { $prints ->
        [one] { $prints } Abzug
       *[other] { $prints } Abzüge
    }
print-cancel = Abbrechen  { $icon }
print-go = Drucken  { $icon }
print-review = Prüfen
print-review-hint = Prüfen, ob jedes Foto genug Pixel für seine Druckgröße hat
print-none-left = Es sind keine Fotos mehr zu drucken.
print-job-printed =
    { $n ->
        [one] { $n } Seite an { $printer } gesendet.
       *[other] { $n } Seiten an { $printer } gesendet.
    }
print-preview = Vorschau
print-ready = Alle Ihre Fotos sind druckbereit.
print-too-small = Einige Ihrer Fotos sind zu klein für einen guten Druck.  Sie können diese Fotos entfernen, trotzdem drucken oder abbrechen und das Druckformat ändern.
print-quality-best = Beste Qualität ({ $ppi } Pixel/Zoll)
print-quality-good = Gute Qualität ({ $ppi } Pixel/Zoll)
print-quality-bad = Schlechte Qualität ({ $ppi } Pixel/Zoll)

## Results of background work (src/backend.rs)

backend-no-data-dir = Es wurde kein Ordner für die Programmdaten gefunden.
backend-cache-fail = Der Cache konnte nicht geleert werden ({ $error })
backend-save-both = Ein anderes AlbumCraft hatte dieselben Notizen geändert. Ihre sind gespeichert; die Bibliothek, wie das andere sie hinterließ, liegt in { $path }
fail-export = Export nicht möglich: unerwarteter Fehler.
fail-trash = Die Fotos konnten nicht in den Papierkorb gelegt werden: unerwarteter Fehler.
fail-email = Die E-Mail konnte nicht vorbereitet werden: unerwarteter Fehler.
fail-gallery = Die Web-Galerie konnte nicht erstellt werden: unerwarteter Fehler.
fail-movie = Der Film konnte nicht erstellt werden: unerwarteter Fehler
fail-collage = Die Collage konnte nicht gespeichert werden: unerwarteter Fehler.
fail-download = Der Download wurde abgebrochen: unerwarteter Fehler.
analysis-no-data-dir = Es wurde kein Ordner für Anwendungsdaten gefunden.
analysis-stopped = Die Analyse der Fotos wurde angehalten: Sie ist { $n } Mal hintereinander fehlgeschlagen ({ $error }). Sie wird beim nächsten Start von AlbumCraft erneut versucht.
pack-nothing-downloaded = Es wurde nichts heruntergeladen: { $error }.
pack-downloaded = { $pack } ist heruntergeladen ({ $size }).
pack-download-stopped = Der Download von { $pack } wurde angehalten. Ein erneuter Start setzt dort fort, wo er war.
pack-download-failed = { $pack } konnte nicht heruntergeladen werden. { $error }
export-nothing = Es wurde nichts exportiert: { $error }.
export-result =
    { $ok } von { $total ->
        [one] { $total } Foto
       *[other] { $total } Fotos
    } exportiert nach { $path }
export-stopped = Der Export wurde vor dem Ende angehalten.
export-failed-list = Nicht exportiert:
export-more = … und { $n } weitere
gallery-ready =
    Die Web-Galerie ist fertig:
    { $path }
gallery-left-out =
    { $n ->
        [one] { $n } Foto konnte nicht gelesen werden und wurde ausgelassen.
       *[other] { $n } Fotos konnten nicht gelesen werden und wurden ausgelassen.
    }
gallery-stopped = Die Web-Galerie wurde nicht erstellt: Abbruch angefordert.
gallery-failed = Die Web-Galerie konnte nicht erstellt werden: { $error }
movie-ready =
    Der Film ist fertig:
    { $path }
movie-stopped = Der Film wurde nicht erstellt: Abbruch angefordert.
movie-symlink = Das Filmziel { $path } ist ein symbolischer Link. Wählen Sie eine andere Datei.
movie-adjusted-exists = Durch Anhängen von .mp4 entsteht { $path }. Diese Datei existiert bereits. Wählen Sie genau diese .mp4-Datei, um das Ersetzen zu bestätigen, oder wählen Sie einen anderen Namen.
movie-failed = Der Film konnte nicht erstellt werden: { $error }
collage-saved-many =
    { $n } Bilder gespeichert, das erste ist:
    { $path }
collage-saved =
    Gespeichert:
    { $path }
collage-save-failed = Die Collage konnte nicht gespeichert werden: { $error }
import-unexpected = Der Import wurde unerwartet beendet.
import-summary =
    { $n ->
        [one] { $n } Foto nach { $path } importiert.
       *[other] { $n } Fotos nach { $path } importiert.
    }
import-already-there =
    { $n ->
        [one] { $n } war schon vorhanden.
       *[other] { $n } waren schon vorhanden.
    }
import-was-stopped = Der Import wurde vor dem Ende angehalten.
import-failed-count = { $n } konnten nicht kopiert werden:

## Dates, numbers and sizes (applied to the core crate by src/i18n.rs)

locale-months-short = Jan., Feb., März, Apr., Mai, Juni, Juli, Aug., Sept., Okt., Nov., Dez.
locale-months-long = Januar, Februar, März, April, Mai, Juni, Juli, August, September, Oktober, November, Dezember
locale-date = { $day }. { $month } { $year }
locale-decimal = ,
locale-group = .
locale-unit-kb = KB
locale-unit-mb = MB
locale-unit-gb = GB

## Messages made by the core crate (src/msg.rs in the core; each has its English at the place that makes it)

import-name-empty = Geben Sie einen Namen für den neuen Ordner ein.
import-name-chars = Ein Ordnername darf keines der Zeichen / \ : * ? " < > | enthalten.
import-name-long = Dieser Ordnername ist zu lang.
import-drive = Laufwerk { $letter }:
import-mkdir-fail = Der Ordner { $path } konnte nicht erstellt werden: { $error }
import-too-many = zu viele Dateien tragen diesen Namen
import-appeared = während des Kopierens ist eine Datei mit diesem Namen aufgetaucht
export-logo-bad = das Logo { $path } ist nicht lesbar ({ $error })
export-unreadable = das Foto konnte nicht gelesen werden
gallery-too-many = zu viele Galerien tragen hier diesen Namen
gallery-none-read = keines der Fotos konnte gelesen werden
movie-no-pictures = keine Fotos
root-already = Dieser Ordner ist bereits in der Bibliothek.
root-inside = Dieser Ordner ist bereits in der Bibliothek, in { $outer }.
root-excluded = Dieser Ordner liegt in { $folder }, der aus der Bibliothek ausgeschlossen ist.
exclude-is-root = Das ist ein Bibliotheksordner: Entfernen Sie ihn, statt ihn auszuschließen.
exclude-outside = Dieser Ordner liegt in keinem Bibliotheksordner.
tag-empty-name = Ein Stichwort braucht einen Namen.
tag-no-comma = Ein Stichwort darf kein Komma enthalten.
tag-not-found = Es gibt kein Stichwort { $tag }.
tag-into-own-child = { $tag } ist unter { $from } eingeordnet: zuerst herausnehmen.
tag-under-itself = Ein Stichwort kann nicht unter sich selbst oder ein Stichwort darunter eingeordnet werden.
tag-exists = Das Stichwort { $tag } gibt es schon.
library-folder-unreachable = der Ordner der Bibliothek, { $folder }, ist nicht erreichbar
library-not-a-folder = { $folder } ist kein Ordner.
library-none-there = In { $path } gibt es keine Bibliothek.
library-changed-unusable = { $path } wurde von einem anderen Programm geändert und ist nicht mehr lesbar: Die Datei wurde nicht überschrieben.
exclude-already = Dieser Ordner ist bereits ausgeschlossen.
name-empty = Geben Sie einen Namen ein.
name-bad-char = Ein Name darf { $char } nicht enthalten.
name-dot = Ein Name darf nicht mit einem Punkt enden.
name-long = Dieser Name ist zu lang.
move-no-parent = { $path } hat keinen Ordner.
move-no-name = { $path } hat keinen Namen.
move-sample = Beispielfotos können nicht verschoben oder umbenannt werden.
move-missing = { $path } ist nicht mehr da.
move-into-itself = Ein Ordner kann nicht in sich selbst verschoben werden.
move-no-folder = Der Ordner { $path } existiert nicht.
move-taken = { $name } gibt es dort schon.
move-failed = { $path } konnte nicht verschoben werden: { $error }
move-outside = { $path } ist nicht in der Bibliothek: Wählen Sie einen Ordner innerhalb eines Bibliotheksordners.
move-stopped = Angehalten: { $path } wurde nicht verschoben.
move-original-left = { $to } wurde kopiert, aber das Original { $path } konnte nicht entfernt werden ({ $error }): Jetzt gibt es beide.
deleted-for-good = { $n ->
    [one] { $n } Element endgültig gelöscht.
   *[other] { $n } Elemente endgültig gelöscht.
}
deleted-stopped = Vor dem Ende angehalten.
online-tile-bad = eine Kartenkachel konnte nicht gelesen werden: { $error }
online-map-down = Online-Karte nicht erreichbar ({ $error })
online-search-down = Die Online-Suche ist nicht erreichbar ({ $error }).
online-search-odd = Unerwartete Antwort der Online-Suche: { $error }
collage-nothing = es gibt nichts zu speichern
collage-extension = speichern Sie als .pdf, .png oder .jpg
collage-page-fail = eine Seite konnte nicht gezeichnet werden
geo-near = In der Nähe von { $name }
mail-no-pictures = keine Fotos zum Anhängen
mail-copies-fail = Die Kopien für die E-Mail konnten nicht erstellt werden: { $error }
mail-stopped = Die E-Mail wurde nicht vorbereitet: Abbruch angefordert.
mail-none-read = Die Kopien für die E-Mail konnten nicht erstellt werden: Keines der Fotos konnte gelesen werden.
mail-left-out =
    { $n ->
        [one] { $n } Foto konnte nicht gelesen werden und wurde ausgelassen.
       *[other] { $n } Fotos konnten nicht gelesen werden und wurden ausgelassen.
    }
mail-opened =
    Eine neue Nachricht mit { $n ->
        [one] { $n } Foto
       *[other] { $n } Fotos
    } ist in Ihrem E-Mail-Programm geöffnet.{ $left_out }
mail-asked =
    Ihr E-Mail-Programm wurde um eine neue Nachricht mit { $n ->
        [one] { $n } Foto
       *[other] { $n } Fotos
    } gebeten. Sind sie nicht angehängt, fügen Sie sie aus diesem Ordner an:
    { $path }{ $left_out }
mail-open-fail =
    Ihr E-Mail-Programm konnte nicht geöffnet werden ({ $error }).
    Die kleinen Kopien von { $n ->
        [one] { $n } Foto
       *[other] { $n } Fotos
    } liegen in:
    { $path }
    Hängen Sie sie an Ihre Nachricht an.{ $left_out }
mail-too-many = zu viele Fotos
mail-no-mapi = kein E-Mail-Programm (mapi32.dll: { $error })
mail-no-attach = das E-Mail-Programm akzeptiert keine Anhänge (kein MAPISendMailW)
mail-refused = das E-Mail-Programm hat die Nachricht abgelehnt (MAPI-Fehler { $code })
mail-open-mail = Mail konnte nicht geöffnet werden: { $error }
mail-open-mail-short = Mail konnte nicht geöffnet werden
mail-no-xdg = xdg-email (aus xdg-utils) ist nicht installiert
mail-xdg-fail = xdg-email konnte nicht gestartet werden: { $error }
gallery-html-lang = de
gallery-count = { $n ->
    [one] { $n } Foto
   *[other] { $n } Fotos
}
gallery-close = Schließen
gallery-prev = Zurück
gallery-next = Weiter
gallery-zoom = Zoomen
sheet-count = { $n ->
    [one] { $n } Foto
   *[other] { $n } Fotos
}

# Tag proposals: the built-in vocabulary (core vocabulary.rs). Short tag names, capitalised.
tag-beach = Strand
tag-sea = Meer
tag-coast = Küste
tag-island = Insel
tag-harbour = Hafen
tag-lake = See
tag-river = Fluss
tag-waterfall = Wasserfall
tag-mountain = Berge
tag-hills = Hügel
tag-valley = Tal
tag-forest = Wald
tag-countryside = Land
tag-field = Felder
tag-vineyard = Weinberg
tag-desert = Wüste
tag-glacier = Gletscher
tag-volcano = Vulkan
tag-cave = Höhle
tag-park = Park
tag-garden = Garten
tag-city = Stadt
tag-skyline = Skyline
tag-street = Straße
tag-old-town = Altstadt
tag-village = Dorf
tag-market = Markt
tag-square = Platz
tag-home = Zuhause
tag-kitchen = Küche
tag-restaurant = Restaurant
tag-cafe = Café
tag-bar = Bar
tag-hotel = Hotel
tag-office = Büro
tag-school = Schule
tag-museum = Museum
tag-stadium = Stadion
tag-airport = Flughafen
tag-station = Bahnhof
tag-road = Landstraße
tag-campsite = Camping
tag-farm = Bauernhof
tag-zoo = Zoo
tag-aquarium = Aquarium
tag-underwater = Unter Wasser
tag-sky = Himmel
tag-architecture = Architektur
tag-church = Kirche
tag-cathedral = Kathedrale
tag-temple = Tempel
tag-mosque = Moschee
tag-castle = Burg
tag-palace = Palast
tag-ruins = Ruinen
tag-monument = Denkmal
tag-statue = Statue
tag-tower = Turm
tag-lighthouse = Leuchtturm
tag-bridge = Brücke
tag-house = Haus
tag-interior = Innenraum
tag-stairs = Treppe
tag-window = Fenster
tag-door = Tür
tag-snow = Schnee
tag-ice = Eis
tag-rain = Regen
tag-fog = Nebel
tag-storm = Sturm
tag-rainbow = Regenbogen
tag-clouds = Wolken
tag-sunset = Sonnenuntergang
tag-sunrise = Sonnenaufgang
tag-night = Nacht
tag-northern-lights = Polarlicht
tag-stars = Sternenhimmel
tag-moon = Mond
tag-autumn = Herbst
tag-spring = Frühling
tag-summer = Sommer
tag-winter = Winter
tag-flowers = Blumen
tag-tree = Bäume
tag-leaves = Blätter
tag-mushroom = Pilze
tag-rocks = Felsen
tag-sand = Sand
tag-portrait = Porträt
tag-selfie = Selfie
tag-group = Gruppenfoto
tag-family = Familie
tag-couple = Paar
tag-baby = Baby
tag-children = Kinder
tag-friends = Freunde
tag-crowd = Menschenmenge
tag-wedding = Hochzeit
tag-birthday = Geburtstag
tag-christmas = Weihnachten
tag-easter = Ostern
tag-halloween = Halloween
tag-new-year = Silvester
tag-fireworks = Feuerwerk
tag-party = Party
tag-concert = Konzert
tag-festival = Festival
tag-parade = Umzug
tag-graduation = Abschlussfeier
tag-picnic = Picknick
tag-barbecue = Grillen
tag-dinner = Abendessen
tag-ceremony = Zeremonie
tag-performance = Aufführung
tag-dance = Tanz
tag-travel = Reise
tag-hiking = Wandern
tag-climbing = Klettern
tag-skiing = Skifahren
tag-snowboard = Snowboarden
tag-sailing = Segeln
tag-surfing = Surfen
tag-swimming = Schwimmen
tag-diving = Tauchen
tag-kayak = Kajakfahren
tag-fishing = Angeln
tag-cycling = Radfahren
tag-running = Laufen
tag-football = Fußball
tag-tennis = Tennis
tag-golf = Golf
tag-basketball = Basketball
tag-horse-riding = Reiten
tag-sport = Sport
tag-camping = Zelten
tag-gardening = Gartenarbeit
tag-cooking = Kochen
tag-reading = Lesen
tag-music = Musik
tag-games = Spiele
tag-sightseeing = Sightseeing
tag-road-trip = Roadtrip
tag-animals = Tiere
tag-dog = Hund
tag-cat = Katze
tag-bird = Vogel
tag-horse = Pferd
tag-cow = Kühe
tag-sheep = Schafe
tag-goat = Ziege
tag-pig = Schwein
tag-chicken = Hühner
tag-duck = Enten
tag-fish = Fische
tag-insect = Insekten
tag-butterfly = Schmetterling
tag-rabbit = Kaninchen
tag-deer = Hirsch
tag-wildlife = Wildtiere
tag-whale = Wal
tag-seal = Robbe
tag-elephant = Elefant
tag-food = Essen
tag-meal = Mahlzeit
tag-breakfast = Frühstück
tag-cake = Kuchen
tag-dessert = Nachtisch
tag-bread = Brot
tag-fruit = Obst
tag-vegetables = Gemüse
tag-seafood = Meeresfrüchte
tag-pizza = Pizza
tag-coffee = Kaffee
tag-wine = Wein
tag-beer = Bier
tag-drinks = Getränke
tag-car = Auto
tag-vintage-car = Oldtimer
tag-motorbike = Motorrad
tag-bicycle = Fahrrad
tag-bus = Bus
tag-train = Zug
tag-tram = Straßenbahn
tag-plane = Flugzeug
tag-boat = Boot
tag-ship = Schiff
tag-truck = Lastwagen
tag-tractor = Traktor
tag-toys = Spielzeug
tag-books = Bücher
tag-art = Kunst
tag-street-art = Straßenkunst
tag-sculpture = Skulptur
tag-instrument = Musikinstrument
tag-computer = Computer
tag-phone = Telefon
tag-clock = Uhr
tag-black-and-white = Schwarzweiß
tag-macro = Nahaufnahme
tag-aerial = Luftaufnahme
tag-panorama = Panorama
tag-landscape = Landschaft
tag-silhouette = Silhouette
tag-reflection = Spiegelung
tag-long-exposure = Langzeitbelichtung
tag-golden-hour = Goldene Stunde
tag-backlight = Gegenlicht
tag-minimalist = Minimalistisch
tag-abstract = Abstrakt
tag-vintage = Vintage
tag-lights = Lichter der Stadt
tag-screenshot = Bildschirmfoto
tag-document = Dokument
tag-receipt = Kassenbon
tag-whiteboard = Whiteboard
tag-map = Landkarte
tag-sign = Schild
tag-ticket = Ticket

## The check for a newer release and its prompt (src/updates.rs)
update-available = { $app } { $version } ist verfügbar, mit den neuesten Funktionen und Fehlerbehebungen.
update-versions = v{ $from } auf { $to }
update-by = von { $developer }
update-whats-new = Neuigkeiten
update-badge = Update
update-and-restart = Aktualisieren und neu starten
update-restart = Neu starten zum Aktualisieren
update-save-and-update = Speichern und aktualisieren
update-download = Herunterladen
update-later = Später
update-dismiss = Ausblenden
update-close = Schließen
update-ok = OK
update-check-again = Erneut prüfen
update-saving = Ihre Arbeit wird gespeichert...
update-downloading = Update wird heruntergeladen und installiert…
update-checking = Suche nach Updates…
update-installing = Update wird installiert…
update-ready-windows = Update bereit. Schließen Sie { $app }, um es zu installieren.
update-ready = Das Update ist installiert. Schließen Sie { $app } zum Abschluss; es startet von selbst neu.
update-updated = { $app } wurde auf { $version } aktualisiert.
update-install-failed = Das Update konnte nicht installiert werden: { $reason }
update-failed = Das Update ist unerwartet fehlgeschlagen.
update-stopped = Das Update wurde unerwartet abgebrochen.
update-check-failed = Die Suche nach Updates ist fehlgeschlagen.
update-all-releases = Alle Versionen finden Sie unter { $url }
update-up-to-date = { $app } { $version } ist die neueste verfügbare Version.
update-managed = { $app } { $version } folgt der im Launcher gewählten Version und aktualisiert sich daher nicht selbst.
update-manual = Diese Installationsart kann sich nicht selbst aktualisieren. Bitte laden Sie die neue Version herunter.
update-start-failed = Das Update konnte nicht gestartet werden ({ $error })
update-wait-for-work = Warten Sie, bis die laufende Arbeit (Export, Import…) fertig ist; das Update startet die App neu.

## Videos (video_view.rs)
# the text the Immich server read in a picture (OCR)
info-text-found = Erkannter Text
# pictures and albums others share with the account on the Immich server
immich-shared-by = Geteilt von { $name }
immich-album-view-only = „{ $name }“ wurde von { $owner } nur zum Ansehen mit Ihnen geteilt: Nur diese Person kann es ändern.
immich-shared-local-hint = Bild einer anderen Person: Nur sie kann es auf dem Server ändern. Ihre Notizen und Bearbeitungen bleiben auf diesem Computer.
immich-trash-not-yours = { $n } dieser Bilder werden von jemand anderem geteilt: Nur deren Besitzer kann sie löschen.
info-shared-by = Geteilt von
info-length = Länge
video-panel = Video
video-details = { $width } × { $height } · { $fps } B/s · { $codec }
video-no-sound = Ohne Ton
video-part = Abgespielter Teil
video-plays = Von { $from } bis { $to }
video-set-start = Hier beginnen
video-set-start-hint = Das Video beginnt beim gezeigten Bild ([)
video-set-end = Hier enden
video-set-end-hint = Das Video endet beim gezeigten Bild (])
video-whole = Ganzes Video abspielen
video-thumbnail = Vorschaubild
video-use-frame = Dieses Bild verwenden
video-use-frame-hint = Die Bibliothek zeigt für dieses Video das gezeigte Bild
video-default-frame = Standardbild
video-keys = Leertaste spielt ab und hält an, [ und ] setzen Anfang und Ende, Komma und Punkt gehen ein Bild weiter, M schaltet den Ton aus und ein.
video-play = Abspielen (Leertaste)
video-pause = Anhalten (Leertaste)
video-sound-on = Ton
video-sound-off = Stumm
video-sound-hint = Ton aus- oder einschalten (M)
video-unreadable = Dieses Video kann nicht abgespielt werden.

## Immich server
immich-title = Mit einem Immich-Server verbinden
immich-intro = AlbumCraft zeigt die Bilder des Servers mit ihren Bewertungen, Favoriten, Beschriftungen, Schlagwörtern, Personen und Alben. Was Sie hier ändern, wird an den Server zurückgeschickt, sodass die Immich-Apps es ebenfalls zeigen.
immich-address = Serveradresse
immich-email = E-Mail
immich-password = Passwort
immich-sign-in = Anmelden
immich-signing-in = Anmeldung…
immich-bad-address = Diese Adresse kann nicht verwendet werden: { $why }
immich-unreachable = Der Server ist nicht erreichbar: { $error }
immich-wrong-login = E-Mail oder Passwort ist falsch.
immich-no-password = Dieser Server meldet nur über OAuth an; das kann AlbumCraft noch nicht.
immich-too-old = Immich { $version } wird nicht unterstützt: Aktualisieren Sie den Server auf das neueste Immich.
immich-failed = Immich: { $error }
immich-trashed = { $n ->
        [one] 1 Bild in den Papierkorb des Servers verschoben.
       *[other] { $n } Bilder in den Papierkorb des Servers verschoben.
    }
immich-waiting = { $n ->
        [one] 1 Änderung wartet
       *[other] { $n } Änderungen warten
    }
immich-waiting-hint = Hier gemachte Änderungen, die der Server noch nicht erhalten hat. Sie bleiben auf diesem Computer und werden gesendet, sobald der Server antwortet.
immich-refused = Der Server hat eine Änderung abgelehnt ({ $what }): { $error }
immich-edits-taken = { $n ->
        [one] Ein in Immich gemachter Zuschnitt oder eine Drehung wurde in die Bearbeitung von 1 Bild übernommen.
       *[other] In Immich gemachte Zuschnitte oder Drehungen wurden in die Bearbeitung von { $n } Bildern übernommen.
    }
immich-recipe-too-large = die Bearbeitungen sind zu groß, um sie auf dem Server zu speichern
ctx-publish-edited = Bearbeitete Fassung in Immich veröffentlichen
ctx-publish-edited-hint = Das Bild so hochladen, wie es hier bearbeitet wurde, gestapelt auf dem Original, damit die Immich-Apps es mit allen Bearbeitungen zeigen. Belegt Platz auf dem Server; erneutes Veröffentlichen ersetzt es.
task-publish = { $n ->
        [one] 1 bearbeitetes Bild wird veröffentlicht
       *[other] { $n } bearbeitete Bilder werden veröffentlicht
    }
immich-published = { $n ->
        [one] 1 bearbeitetes Bild auf dem Server veröffentlicht.
       *[other] { $n } bearbeitete Bilder auf dem Server veröffentlicht.
    }
ctx-send-immich = An Immich senden
folder-send-immich = Ordner an Immich senden
ctx-send-immich-hint = Die Bilder, die der Immich-Server noch nicht hat, hochladen, mit Bewertungen, Beschriftungen, Schlagwörtern, Bearbeitungen und Alben. Die Dateien hier bleiben unverändert.
task-send = { $n ->
        [one] 1 Bild wird an Immich gesendet
       *[other] { $n } Bilder werden an Immich gesendet
    }
immich-sent = An den Server gesendet: { $uploaded }. Schon vorhanden: { $already }.
immich-send-was-stopped = Vor dem Ende angehalten: erneut senden, um den Rest zu senden.
task-copy-from-server = { $n ->
        [one] 1 Bild wird von Immich kopiert
       *[other] { $n } Bilder werden von Immich kopiert
    }
drop-to-album = { $n ->
        [one] 1 Bild in { $name } legen
       *[other] { $n } Bilder in { $name } legen
    }
drop-send-immich = { $n ->
        [one] 1 Bild an Immich senden
       *[other] { $n } Bilder an Immich senden
    }
drop-copy-here = { $n ->
        [one] 1 Bild von Immich nach { $folder } kopieren
       *[other] { $n } Bilder von Immich nach { $folder } kopieren
    }
immich-copied = Vom Server nach { $folder } kopiert: { $copied }. Schon vorhanden: { $already }.
immich-copy-was-stopped = Vor dem Ende angehalten: Kopieren Sie erneut, um den Rest zu kopieren.
immich-no-original = das Original konnte nicht heruntergeladen werden
immich-not-signed-in = Melden Sie sich zuerst beim Immich-Server an.
immich-send-stopped = { $n } nicht gesendet: { $error }
immich-notes-unreadable = Die für diesen Server gespeicherten Notizen sind nicht lesbar ({ $error }); sie wurden unverändert gelassen.
immich-not-here = Für die Bilder eines Immich-Servers nicht verfügbar.
immich-switch-hint = Die Bilder von { $server }
immich-section = Immich – { $name }
immich-all-pictures = Alle Bilder des Servers
immich-new-album = Neues Album auf dem Server
immich-sync-now = Änderungen jetzt lesen
immich-empty = Noch keine Bilder auf dem Server.
immich-album-local-left = { $n ->
    [one] 1 Bild dieses Computers wurde ausgelassen: Ein Album des Servers enthält nur dessen Bilder. Senden Sie es zuerst an den Server.
   *[other] { $n } Bilder dieses Computers wurden ausgelassen: Ein Album des Servers enthält nur dessen Bilder. Senden Sie sie zuerst an den Server.
}
immich-syncing = Immich: Änderungen werden gelesen…
immich-up-to-date = Immich: aktuell
immich-offline = Immich: offline
immich-signed-out = Immich: abgemeldet
immich-reading-tags = Schlagwörter werden gelesen { $done } / { $total }
immich-search-failed = Die intelligente Suche des Servers ist fehlgeschlagen: { $error }
immich-person-hide-hint = Diese Person aus der Personenliste nehmen, auch auf dem Server (ein Fremder). Ihre Gesichter bleiben auf dem Server.
immich-person-from-server = Immich
immich-person-from-server-hint = Gesichter, die der Immich-Server gefunden und gruppiert hat
immich-person-name-empty = Ein Name ist nötig.
immich-person-hidden = eine ausgeblendete Person
menu-immich-connect = Mit Immich verbinden…
menu-immich-sign-out = Von Immich abmelden
menu-immich-show = Bilder des Servers anzeigen
menu-immich-hide = Bilder des Servers ausblenden
# XMP (xmp_view.rs, backend.rs, settings_view.rs)
ctx-write-xmp = Notizen in XMP schreiben
ctx-write-xmp-hint = Bewertung, Beschriftung, Tags, Personen und Bearbeitungen in das XMP der Bilder schreiben, für andere Fotoprogramme
settings-xmp-title = XMP
settings-xmp-intro = Bei jedem Durchsuchen liest AlbumCraft die Notizen, die andere Fotoprogramme in XMP speichern, im Bild oder in einer Begleitdatei daneben. Notizen in XMP schreiben, im Menü eines Bildes, legt die Notizen von AlbumCraft dort ab.
settings-xmp-embedded = XMP in den Bilddateien ändern
settings-xmp-embedded-hint = Wenn ein Bild bereits XMP enthält (JPEG, PNG), die Notizen dort schreiben. Aus: Sie kommen in eine Begleitdatei (foto.jpg.xmp) und die Bilddatei bleibt unverändert.
xmp-read = { $n ->
        [one] Notizen eines Bildes aus seinem XMP übernommen
       *[other] Notizen von { $n } Bildern aus ihrem XMP übernommen
    }
xmp-read-failures = Für { $n } Bilder konnte XMP nicht gelesen werden. Vorhandene Bibliotheksnotizen wurden beibehalten.
xmp-write-unverified = XMP wurde für { $n } Bilder geschrieben, deren Änderungen nicht überprüft werden konnten. Scannen Sie erneut, um das gespeicherte XMP zu prüfen.
xmp-task = { $n ->
        [one] XMP eines Bildes wird geschrieben
       *[other] XMP von { $n } Bildern wird geschrieben
    }
xmp-result =
    Notizen in das XMP von { $ok } von { $total ->
        [one] { $total } Bild
       *[other] { $total } Bildern
    } ({ $sidecars } in Begleitdateien, { $inside } in den Bildern) geschrieben
xmp-stopped = Das Schreiben wurde vor dem Ende angehalten.
xmp-failed-list = Nicht geschrieben:
fail-xmp = Das XMP konnte nicht geschrieben werden: unerwarteter Fehler.
settings-export-notes = Notizen einschließen (XMP)
settings-export-notes-hint = Bewertung, Beschriftung, Tags und Personen im XMP der Kopie, für andere Fotoprogramme und Websites. Der Ort folgt der Einstellung oben.
export-notes = Notizen (XMP)
export-notes-hint = Bewertung, Beschriftung, Tags und Personen im XMP der Kopie.
settings-export-original-colours = Farbraum des Originals behalten
export-original-colours = Farbraum des Originals
export-original-colours-hint = Kopien von Display-P3- oder Adobe-RGB-Bildern behalten ihre Farben und ihr Profil, zum Drucken oder Weiterbearbeiten. Aus: jede Kopie ist sRGB, das jeder Bildschirm und jede Website richtig zeigt. Per E-Mail verschickte Kopien sind immer sRGB.

# folder_dates.rs: a folder's pictures were taken from one date to another
folder-dates = { $first } – { $last }

## Date taken (src/date_view.rs; taken-* are made by the core crate's taken.rs)

ctx-date = Aufnahmedatum…
info-date-hint = Aufnahmedatum ändern…
date-title = Aufnahmedatum
date-intro = { $n ->
    [one] Wann dieses Bild aufgenommen wurde. Die Datei selbst wird nicht geändert.
   *[other] Wann diese { $n } Bilder aufgenommen wurden. Die Dateien selbst werden nicht geändert.
}
date-mode-set = Dasselbe Datum für alle
date-mode-shift = Alle Daten um denselben Betrag verschieben (die Uhr der Kamera ging falsch)
date-shift-intro = Geben Sie das richtige Datum und die Uhrzeit von { $name } ein (jetzt { $date }): Die anderen werden um denselben Betrag verschoben.
date-shift-by = Verschiebt jedes Bild um { $by }
date-shift-none = keine Änderung
date-shift-years = { $n ->
    [one] { $n } Jahr
   *[other] { $n } Jahre
}
date-shift-days = { $n ->
    [one] { $n } Tag
   *[other] { $n } Tage
}
date-unknown-parts = Lassen Sie Monat, Tag oder Uhrzeit leer, wenn Sie sie nicht kennen.
date-year = Jahr
date-month = Monat
date-day = Tag
date-time = Uhrzeit
date-time-hint = falls bekannt
date-unknown = Unbekannt
date-apply = Datum festlegen
date-reset = Datum der Datei verwenden
date-reset-hint = Das in AlbumCraft festgelegte Datum vergessen und wieder das der Datei verwenden
date-bad-year = Geben Sie ein Jahr ein, zum Beispiel 1978.
date-bad-day = Diesen Tag gibt es nicht.
date-bad-time = Schreiben Sie die Uhrzeit als 10:30.
date-shift-needs-day = Zum Verschieben der Daten wird der genaue Tag gebraucht.
date-changed = { $n ->
    [one] Datum für 1 Bild geändert.
   *[other] Datum für { $n } Bilder geändert.
}
date-left-alone = { $left ->
    [one] 1 Bild ohne genaues Datum blieb unverändert.
   *[other] { $left } Bilder ohne genaues Datum blieben unverändert.
}
date-month-year = { $month } { $year }
taken-bad-date = { $text } ist kein Datum (schreiben Sie es als 1978, 1978-07, 1978-07-14 oder 1978-07-14T10:30)
taken-bad-year = das Jahr muss zwischen { $first } und { $last } liegen

# Locations from a GPS track (geotag_view.rs; core geotag.rs)
ctx-geotag = Orte aus einem GPS-Track…
ctx-geotag-hint = Die Bilder entlang eines GPX-Tracks platzieren, nach der Aufnahmezeit jedes Bildes
geotag-title = Orte aus einem GPS-Track
geotag-intro = { $n ->
    [one] Das Bild erhält die Position, die der GPS-Track zur Aufnahmezeit hatte. Die Datei selbst wird nicht geändert.
   *[other] Jedes dieser { $n } Bilder erhält die Position, die der GPS-Track zur Aufnahmezeit hatte. Die Dateien selbst werden nicht geändert.
}
geotag-pick-title = GPX-Tracks
geotag-filter = GPX-Tracks
geotag-no-file = Noch kein Track gewählt.
geotag-pick = GPX-Dateien wählen…
geotag-reading = Track und Aufnahmedaten werden gelesen…
geotag-read-failed = der Track konnte nicht gelesen werden
geotag-track-span = { $points ->
    [one] 1 Punkt, am { $from } (Zeit dieses Computers)
   *[other] { $points } Punkte, vom { $from } bis { $to } (Zeit dieses Computers)
}
geotag-zone = Zeitzone der Bilder
geotag-zone-pictures = Wie die Bilder angeben, sonst die dieses Computers
geotag-clock = Kamerauhr
geotag-clock-right = Richtig
geotag-clock-slow = Nach
geotag-clock-fast = Vor
geotag-by = um
geotag-gap = Höchstens
geotag-gap-hint = von einem Trackpunkt
geotag-replace = Auch vorhandene Orte der Bilder ersetzen
geotag-will-place = { $n ->
    [one] 1 Bild wird platziert.
   *[other] { $n } Bilder werden platziert.
}
geotag-outside = { $n ->
    [one] 1 aufgenommen, als nichts aufgezeichnet wurde
   *[other] { $n } aufgenommen, als nichts aufgezeichnet wurde
}
geotag-kept = { $n ->
    [one] 1 behält seinen Ort
   *[other] { $n } behalten ihren Ort
}
geotag-no-date = { $n ->
    [one] 1 ohne Datum und Uhrzeit
   *[other] { $n } ohne Datum und Uhrzeit
}
geotag-best-zone = { $n ->
    [one] In { $zone } würde 1 platziert.
   *[other] In { $zone } würden { $n } platziert.
}
geotag-use-zone = Übernehmen
geotag-apply = Orte setzen
geotag-apply-show = Setzen und auf der Karte zeigen
geotag-done = { $n ->
    [one] Ort für 1 Bild gesetzt.
   *[other] Ort für { $n } Bilder gesetzt.
}
geotag-map-title = Aus dem Track platziert
geotag-gpx-too-large = { $name } ist zu groß für einen GPS-Track
geotag-no-points = der Track hat keine Punkte mit Zeit

info-persons = Personen
persons-show-boxes = Gesichter auf dem Bild zeigen
persons-no-faces = Auf diesem Bild wurden keine Gesichter gefunden.
persons-unnamed = Person ohne Namen
persons-add-face = Gesicht hinzufügen
persons-add-face-hint = Einen Rahmen um ein Gesicht ziehen, das das Programm übersehen hat
persons-remove-face = Dieses Gesicht entfernen
face-added = Gesicht hinzugefügt
face-removed = Gesicht entfernt

ctx-not-person = Nicht { $name }
ctx-not-this-person = Nicht diese Person
ctx-not-person-hint = Diese Bilder zeigen nicht diese Person: Die Gesichter werden aus der Gruppe genommen, und der dort eingetragene Name wird entfernt
ctx-split-person = Daraus eine neue Person machen
ctx-split-person-hint = Für eine Gruppe aus zwei ähnlich aussehenden Personen: Die Gesichter der ausgewählten Bilder werden zu einer eigenen Person, und die anderen dazu passenden Gesichter folgen
persons-use-name = Dieses Gesicht dieser Person zuordnen
dialog-person = Person
person-name-label = Name
person-name-empty = Geben Sie einen Namen ein.
person-name-taken = Eine andere Person heißt bereits { $name }. Um beide zu einer Person zu machen, ziehen Sie in der Seitenleiste die eine auf die andere.
person-edit = Person bearbeiten…
person-edit-hint = Name, Bildunterschrift und Beschreibung dieser Person
person-remove = Person entfernen
person-remove-hint = Entfernt den Namen von den Bildern und nimmt die Gesichter aus der Personenliste (auf der Seite Personen wieder einblendbar)
person-removed = { $name } entfernt
person-removed-unnamed = Person entfernt
dialog-delete-faces = Alle Gesichtsdaten löschen
delete-faces-question = Alle auf Ihren Bildern gefundenen Gesichter, die Gruppen und die gespeicherten Gesichtsbilder von diesem Computer löschen? Die von Ihnen vergebenen Namen, Ihre Korrekturen und die bei Bildern eingetragenen Namen bleiben erhalten. Die Gesichtssuche wird ausgeschaltet; Sie können sie in den Einstellungen wieder einschalten, dann werden die Bilder erneut durchgesehen.
delete-faces-yes = Gesichtsdaten löschen
delete-faces-done = Gesichtsdaten gelöscht
settings-faces-delete = Alle Gesichtsdaten löschen…
settings-faces-delete-hint = Entfernt die gefundenen Gesichter, ihre Gruppen und die gespeicherten Gesichtsbilder von diesem Computer; Namen und Korrekturen bleiben erhalten
ctx-no-faces = Von der Gesichtserkennung ausnehmen
ctx-no-faces-hint = Gemälde, Plakate, Screenshots von Spielen: Ihre Gesichter werden nicht gesucht und nicht bei den Personen gezeigt
ctx-faces-again = Wieder nach Gesichtern suchen
ctx-faces-again-hint = Hier wird wieder nach Gesichtern gesucht, und sie werden bei den Personen gezeigt
ctx-no-faces-by-folder = Mit { $folder } von der Gesichtserkennung ausgenommen
notice-no-faces = Von der Gesichtserkennung ausgenommen
notice-faces-again = Es wird wieder nach Gesichtern gesucht
settings-faces-excluded = Von der Gesichtserkennung ausgenommen
settings-faces-excluded-none = Nichts ist ausgenommen. Klicken Sie mit der rechten Maustaste auf Bilder oder einen Ordner, um sie auszunehmen (Gemälde, Screenshots von Spielen).
settings-faces-excluded-remove-hint = Hier wieder nach Gesichtern suchen
movie-encode-failed = Der Film konnte nicht erstellt werden: { $error }

## Batch rename
ctx-batch-rename = Bilder umbenennen…
ctx-batch-rename-hint = Text in den Namen der gewählten Bilder suchen und ersetzen, mit Vorschau
folder-batch-rename = Bilder umbenennen…
batch-rename-title = Bilder umbenennen
batch-rename-intro = { $n ->
    [one] Text im Namen eines Bildes suchen und ersetzen. Dateien gleichen Namens (eine Raw-Datei und ihr JPEG) und XMP-Begleitdateien werden mit umbenannt.
   *[other] Text in den Namen von { $count } Bildern suchen und ersetzen. Dateien gleichen Namens (eine Raw-Datei und ihr JPEG) und XMP-Begleitdateien werden mit umbenannt.
}
batch-rename-no-files = Beispielbilder und Bilder des Servers können nicht umbenannt werden.
batch-rename-preset = Vorlage:
batch-rename-preset-none = Keine Vorlage
batch-rename-preset-empty = Noch keine Vorlage gespeichert
batch-rename-preset-name = Name der Vorlage
batch-rename-preset-save = Vorlage speichern
batch-rename-preset-saved = Vorlage { $name } gespeichert
batch-rename-preset-delete = Vorlage löschen
batch-rename-find = Suchen:
batch-rename-replace = Ersetzen durch:
batch-rename-match-case = Groß-/Kleinschreibung beachten
batch-rename-lower-ext = Endungen kleinschreiben (.JPG → .jpg)
batch-rename-jpeg = .jpeg als .jpg schreiben
batch-rename-jpeg-hint = Nur der Name ändert sich: die Datei wird nicht umgewandelt.
batch-rename-will = { $n ->
    [one] Eine Datei umzubenennen
   *[other] { $count } Dateien umzubenennen
}
batch-rename-unchanged = { $n ->
    [one] eine unverändert
   *[other] { $count } unverändert
}
batch-rename-skipped = { $n ->
    [one] eine kann nicht umbenannt werden
   *[other] { $count } können nicht umbenannt werden
}
batch-rename-unchanged-row = unverändert
batch-rename-companion = gleicher Name
batch-rename-sidecar = Begleitdatei
batch-rename-case = nur Schreibweise
batch-rename-nothing = Geben Sie den zu suchenden Text ein oder wählen Sie eine Option für die Endung.
batch-rename-button = Umbenennen
batch-rename-confirm = { $n ->
    [one] Eine Datei umbenennen?
   *[other] { $count } Dateien umbenennen?
}
batch-rename-confirm-safe = Keine Datei wird ersetzt, und Sie können es rückgängig machen.
batch-rename-confirm-skipped = { $n ->
    [one] Eine Datei kann nicht umbenannt werden und behält ihren Namen.
   *[other] { $count } Dateien können nicht umbenannt werden und behalten ihre Namen.
}
batch-rename-back = Zurück
batch-rename-changed = Die Dateien haben sich seit der Vorschau geändert: prüfen Sie die neue Vorschau.
batch-rename-done = { $n ->
    [one] Eine Datei umbenannt
   *[other] { $count } Dateien umbenannt
}
batch-rename-undone = { $n ->
    [one] Eine Datei hat wieder ihren alten Namen
   *[other] { $count } Dateien haben wieder ihre alten Namen
}
rename-preset-no-name = Geben Sie einen Namen für die Vorlage ein.
rename-problem-taken = Dieser Name ist schon vergeben.
rename-problem-duplicate = Eine andere Datei bekäme denselben Namen.
rename-problem-missing = Die Datei ist nicht mehr da.
rename-problem-not-local = Keine Datei auf diesem Computer.
rename-problem-group = Bleibt bei einer Datei gleichen Namens, die nicht umbenannt werden kann.
rename-problem-shared-sidecar = Bleibt: Ihre XMP-Begleitdatei gehört auch zu einer Datei, die nicht umbenannt wird.
rename-problem-split = Bleibt: Die Dateien dieses Namens würden verschiedene Namen bekommen.
rename-problem-notes-there = Die Bibliothek hat Notizen zu einem Bild dieses Namens.
rename-problem-hidden = Ein Name, der mit . oder $ beginnt, würde das Bild in der Bibliothek verbergen.
rename-notes-there = Die Bibliothek hat Notizen zu { $name } (ein Bild, das dort war): Nichts wurde umbenannt.
rename-no-library = Umbenennen braucht eine gespeicherte Bibliothek: Nichts wurde umbenannt.
rename-recover-undecided = Der Eintrag der Bibliothek zu einer Stapelumbenennung ist nicht lesbar, daher bleiben die Umbenennungen in { $path } wie sie sind: Sehen Sie sich beides an, bevor Sie die Datei entfernen.
library-rename-pending = Eine halb abgeschlossene Stapelumbenennung muss zuerst beendet werden: Starten Sie AlbumCraft neu und verschieben Sie dann die Bibliothek.
rename-problem-name-in-use = Andere Dateien haben diesen Namen bereits mit einer anderen Endung.
rename-problem-spaces = Ein Name kann nicht mit einem Leerzeichen beginnen oder enden.
rename-problem-no-stem = Der Name wäre leer.
rename-failed = { $path } konnte nicht umbenannt werden: { $error }
rename-changed = { $name } hat sich seit der Vorschau geändert: bitte erneut ansehen.
rename-stranded = Einige Dateien konnten nicht zurückgesetzt werden: { $list }. Die Liste steht in { $journal }.

## Batch rename: camera numbering
batch-rename-mode-replace = Suchen und ersetzen
batch-rename-mode-camera = Kameranummerierung
batch-camera-label = Kamera:
batch-camera-none = Kamera wählen
batch-camera-edit = Bearbeiten…
batch-camera-new = Neue Kamera…
batch-camera-no-profiles = Legen Sie zuerst eine Kamera an: die Namen, die sie vergibt (wie DSC_####), den Anfang der neuen Namen und den Zyklus.
batch-camera-counter = Zähler: Zyklus { $cycle }, Bild { $frame }
batch-camera-counter-date = Zähler: Zyklus { $cycle }, Bild { $frame } ({ $date })
batch-camera-counter-none = Der Zähler ist noch nicht gesetzt.
batch-camera-learn = Zähler aus diesen Bildern lesen
batch-camera-learned = Gefunden: Zyklus { $cycle }, Bild { $frame }. Umbenannte Namen: { $renamed } · Kameranamen: { $camera } · ausgelassen: { $other }.
batch-camera-learned-nothing = Diese Bilder ergeben keinen Zähler: keines hat einen umbenannten Namen oder ein Datum.
batch-camera-use-counter = Diesen Zähler verwenden
batch-camera-counter-set = Zähler gesetzt: Zyklus { $cycle }, Bild { $frame }.
batch-camera-start = Zyklus des ersten Bildes:
batch-camera-start-auto = Automatisch
batch-camera-start-auto-hint = Den Zyklus wieder aus dem Zähler der Kamera nehmen
batch-camera-from-counter = (aus dem Zähler)
batch-camera-span = Die Bilder reichen von Zyklus { $first } bis { $last }.
batch-camera-checked = Ich habe den Zyklus geprüft
batch-camera-checked-counter = Ich habe den Zähler geprüft
batch-camera-check-first = Prüfen Sie zuerst den Zyklus.
batch-camera-name = Name
batch-camera-make = Hersteller
batch-camera-model = Modell
batch-camera-serial = Seriennummer
batch-camera-from-pictures = Aus den Bildern
batch-camera-patterns = Namen der Kamera
batch-camera-patterns-hint = Die Namen, die die Kamera vergibt, # für jede Ziffer, durch Kommas getrennt: DSC_####, _DSC####
batch-camera-prefix = Neue Namen beginnen mit
batch-camera-cycle-digits = Ziffern des Zyklus
batch-camera-first-cycle = Erster Zyklus
batch-camera-example = Beispiel: { $from } → { $to }
batch-camera-set-counter = Zähler setzen:
batch-camera-cycle = Zyklus
batch-camera-frame = Bild
batch-camera-set = Setzen
batch-camera-clear-counter = Zurücksetzen
batch-camera-save = Kamera speichern
batch-camera-delete = Kamera löschen
batch-camera-confirm-counter = Der Zähler der Kamera steht dann auf Zyklus { $cycle }, Bild { $frame }.
camera-check-pattern = Geben Sie die Namen der Kamera mit einem # für jede Ziffer an, wie DSC_####.
camera-check-digits = Jedes Muster braucht gleich viele #.
camera-check-cycle = Die Zyklusnummer hat 1 bis 4 Ziffern.
camera-check-name = Geben Sie der Kamera einen Namen.
camera-check-same-name = Eine andere Kamera hat diesen Namen.
camera-cycle-too-big = Zyklus { $cycle } braucht mehr Ziffern, als das Profil vorsieht.
camera-doubt-no-counter = Der Zähler dieser Kamera ist noch nicht gesetzt: prüfen Sie den Startzyklus.
camera-doubt-older = Einige Bilder sind älter als der Zähler der Kamera: prüfen Sie den Startzyklus.
camera-doubt-reset = Die Nummer fällt von { $after } auf { $then }: die Nummerierung der Kamera wurde vielleicht zurückgesetzt. Prüfen Sie die Zyklen.
camera-doubt-same-frame = Bild { $frame } ist zweimal da (Kopien in zwei Ordnern oder eine andere Kamera): beide bekommen denselben Zyklus. Prüfen Sie sie.
camera-doubt-bodies = Diese Bilder stammen von mehreren Gehäusen dieses Modells ({ $bodies } Seriennummern), deren Zählungen getrennt sind: geben Sie der Kamera eine Seriennummer oder prüfen Sie die Zyklen.
camera-doubt-no-serial = Bilder ohne die Seriennummer der Kamera: { $pictures }. Prüfen Sie, ob sie von dieser Kamera stammen.
camera-doubt-out-of-order = Umbenannte Bilder, die nach Datum nicht in Reihenfolge sind: { $pictures }. Prüfen Sie den Zähler.
camera-doubt-no-date = Kameranamen ohne Aufnahmedatum, ausgelassen: { $pictures }. Der Zähler ist vielleicht zu niedrig.
camera-doubt-same-second = Kameranamen aus derselben Sekunde wie der höchste umbenannte, ohne Sekundenbruchteil zum Ordnen: { $pictures }. Der Zähler ist vielleicht einen Zyklus zu hoch.
rename-problem-no-number = Der Name folgt nicht dem Muster der Kamera.
rename-problem-other-camera = Mit einer anderen Kamera aufgenommen.
rename-problem-no-date = Kein Aufnahmedatum: sein Platz in der Zählung der Kamera ist unbekannt.
rename-problem-disagree = Die Raw-Datei und ihr JPEG stimmen bei Datum, Kamera oder Seriennummer nicht überein.
batch-rename-intro-camera = { $n ->
    [one] Ein Bild nach der Nummerierung seiner Kamera benennen: ein Präfix, der Zyklus (wie oft der Zähler der Kamera umgelaufen ist) und die Nummer der Kamera. Eine Raw-Datei und ihr JPEG erhalten denselben Namen.
   *[other] { $count } Bilder nach der Nummerierung ihrer Kamera benennen: ein Präfix, der Zyklus (wie oft der Zähler der Kamera umgelaufen ist) und die Nummer der Kamera. Eine Raw-Datei und ihr JPEG erhalten denselben Namen.
}
rename-journal-failed = Die Liste der Umbenennungen konnte nicht gespeichert werden ({ $error }): nichts wurde umbenannt.
rename-recover-unreadable = Die Liste der Umbenennungen { $path } ist nicht lesbar: bitte ansehen, bevor sie gelöscht wird.
rename-recover-kept = Einige unterbrochene Umbenennungen konnten nicht ohne Raten abgeschlossen werden: { $list }. Die Liste ist in { $path }.
rename-recover-missing = { $name } ist nicht mehr dort, wo es zurückgelassen wurde
rename-recover-taken = { $name } ist von einer anderen Datei belegt
rename-recover-twice = { $name } hat mehrere Namen
rename-undo-unknown = Diese Umbenennung ist der Bibliothek nicht bekannt (sie kann nicht mehr rückgängig gemacht werden).
rename-undo-twice = Diese Umbenennung wurde bereits rückgängig gemacht.
rename-undo-undo = Ein Rückgängig kann nicht rückgängig gemacht werden: bitte die Dateien erneut umbenennen.
rename-undo-changed = { $name } hat sich seit der Umbenennung geändert: es bleibt, wie es ist.
rename-undo-gone = { $name } ist nicht mehr in der Bibliothek.
rename-unsafe-disk = dieses Laufwerk kann eine Datei nicht umbenennen, ohne eine andere zu ersetzen ({ $error })
rename-twice = { $name } steht zweimal in der Liste.
rename-not-saved = Die Dateien wurden umbenannt, aber die Bibliothek konnte nicht gespeichert werden ({ $error }): AlbumCraft schließt es beim nächsten Start ab.
batch-rename-undo-sidecars = { $n ->
    [one] Eine XMP-Datei wurde seit der Umbenennung neu geschrieben ({ $names }). Rückgängig benennt sie im jetzigen Zustand zurück.
   *[other] { $n } XMP-Dateien wurden seit der Umbenennung neu geschrieben ({ $names }). Rückgängig benennt sie im jetzigen Zustand zurück.
}

## Stacks
info-stack = Stapel
stack-open = Stapel öffnen
stack-close = Stapel schließen
stack-make-cover = Oben auf den Stapel legen
stack-unstack = Stapel auflösen
stack-unstack-hint = Diese Bilder wieder einzeln zeigen
stack-unstacked = { $n ->
    [one] Stapel aufgelöst
   *[other] { $n } Stapel aufgelöst
}
stack-cover-set = { $name } liegt jetzt oben auf seinem Stapel
rename-stack-too = { $n ->
    [one] Das andere Bild seines Stapels bekommt denselben Namen.
   *[other] Die { $n } anderen Bilder seines Stapels bekommen denselben Namen.
}
menu-open-stacks = Alle Stapel öffnen
menu-close-stacks = Alle Stapel schließen
settings-stacks = Stapel
settings-stacks-by-name = Bilder stapeln, die sich nur in der Endung unterscheiden
settings-stacks-by-name-hint = Eine RAW-Datei und ihr JPEG (DSC_0001.NEF und DSC_0001.JPG) oder ein Foto und sein Live-Photo-Video werden als ein Bild mit einer Anzahl gezeigt. Das JPEG liegt oben.

## Settings › Interface › Monitor colour profile (monitor.rs)
settings-monitor = Farbprofil des Bildschirms
settings-monitor-system = Das Profil des Systems für diesen Bildschirm
settings-monitor-off = Keins (Bilder als sRGB zeigen)
settings-monitor-file = Eine Profildatei
settings-monitor-choose = Datei wählen…
settings-monitor-pick-title = Farbprofil des Bildschirms
settings-monitor-filter = ICC-Profile
settings-monitor-reading = Profil wird gelesen…
settings-monitor-converted = Bilder werden über „{ $name }“ gezeigt.
settings-monitor-same = „{ $name }“ beschreibt sRGB: Bilder werden unverändert gezeigt.
settings-monitor-unusable = Dieses Profil ist nicht verwendbar ({ $why }): Bilder werden als sRGB gezeigt.
settings-monitor-problem = Das Profil konnte nicht gelesen werden: { $why }
settings-monitor-none = Das System gibt kein Profil an: Bilder werden als sRGB gezeigt.
settings-monitor-macos = macOS zeigt jedes Fenster bereits über das Profil des Bildschirms.
settings-monitor-from = Aus { $from }
settings-monitor-again = Neu lesen
settings-monitor-again-hint = Nach einer Änderung des Bildschirmprofils in den Systemeinstellungen
settings-monitor-note = Auf einem Bildschirm mit großem Farbraum wirken Bilder ohne sein Profil zu gesättigt. Das Profil des Hauptbildschirms gilt für alle Bildschirme.

## Print screen: the printer's colours (print_view.rs, printer_colours_ui)
print-colours-driver = Farben: von CUPS an das Treiberprofil „{ $name }“ angepasst (wahrnehmungsorientiert).
print-colours-none = Farben: als sRGB gesendet (der Treiber dieses Druckers hat kein Farbprofil).
print-colours-unknown = Farben: das Treiberprofil konnte nicht gelesen werden ({ $why }).
print-colours-hint = { $n ->
    [one] Der Treiber hat ein Farbprofil.
   *[other] Der Treiber hat { $n } Farbprofile; CUPS verwendet das für die Papiersorte und Qualität, die in den Systemeinstellungen für diesen Drucker gewählt sind.
}

## Named imports (core)
import-name-no-camera = Das für die Namen gewählte Kameraprofil gibt es nicht mehr: Wählen Sie ein anderes.
import-name-no-cameras = Es gibt noch kein Kameraprofil: Legen Sie zuerst eines unter Bilder umbenennen… an.
import-name-no-preset = Es gibt keine Umbenennungsvorlage namens { $name }.
import-name-preset-camera = Die Vorlage { $name } nennt ein Kameraprofil, das es nicht mehr gibt: Ändern Sie die Vorlage.
import-reason-taken = Im Ordner gibt es schon eine Datei mit diesem Namen.
import-reason-twice = Ein anderes Bild bekäme denselben Namen.
import-reason-in-use = Im Ordner gibt es schon Bilder mit diesem Namen, oder ein anderes Bild bekommt ihn auch.
import-reason-notes = Die Bibliothek hat dort Notizen zu einem Bild mit diesem Namen.
import-reason-no-profile = Kein Kameraprofil passt eindeutig: Wählen Sie eines.
import-reason-unknown-profile = Sein Kameraprofil gibt es nicht mehr.
import-reason-unsupported = { $name } kann von dieser Version nicht importiert werden, und das Bild wird nicht davon getrennt.
import-reason-unreadable = { $name } kann auf der Karte nicht gelesen werden.
import-reason-in-library = Die Bibliothek hat diese Bilder schon.
import-reason-imported = Ein früherer Import hat diese Bilder kopiert.
import-reason-partly = Die Bibliothek hat einige dieser Dateien, nicht alle: Kopieren Sie das ganze Bild oder lassen Sie es aus.
import-dest-bad = Das Ziel muss ein vollständiger Ordnerpfad in einem vorhandenen Ordner sein.
import-dest-name = Der Name des Zielordners kann nicht als Text gelesen werden: Wählen Sie einen anderen.
import-dest-parent = { $folder } kann nicht verwendet werden: { $error }
import-dest-unreadable = Der Ordner { $folder } kann nicht gelesen werden: { $error }
import-dest-not-folder = { $folder } ist kein Ordner.
import-dest-overlap = Das Ziel darf nicht im Quellordner liegen und ihn nicht enthalten.
import-name-no-library = Benennen beim Importieren braucht eine gespeicherte Bibliothek.
import-source-bad = Die Quelle muss ein vollständiger Ordnerpfad sein.
import-source-unreadable = { $folder } kann nicht gelesen werden: { $error }
import-source-not-folder = { $folder } ist kein Ordner.
import-files-unknown = Keine Bilder der Quelle: { $files }
import-commit-unreadable = Der Eintrag { $path } kann nicht gelesen werden: Sehen Sie ihn sich an, bevor Sie ihn löschen.
import-busy = Ein anderer Import in diese Bibliothek läuft: Versuchen Sie es erneut, wenn er fertig ist.
import-stale = Seit der Vorschau hat sich etwas geändert (eine Datei, ein Name, der Zähler einer Kamera): Sehen Sie sich die neue Vorschau an.
import-confirm = Prüfen Sie zuerst die Zweifel der Kameranummerierung und bestätigen Sie sie.
import-conflicts = { $n } Bilder können nicht unter den gezeigten Namen kopiert werden: Lassen Sie sie aus oder ändern Sie die Namen.
import-named-truncated = Der Ordner hat mehr Bilder, als ein Import auflistet: Wählen Sie einen kleineren Ordner.
import-nothing = Nichts zu kopieren.
import-dest-unsafe = Kopien können in { $folder } nicht benannt werden, ohne eine Datei zu ersetzen ({ $error }): Wählen Sie einen Ordner auf einem anderen Laufwerk.
import-source-changed = { $name } hat sich seit der Vorschau auf der Karte geändert.
import-source-gone = { $name } kann nicht mehr gelesen werden.
import-copy-failed = { $name } konnte nicht kopiert werden: { $error }
import-verify-failed = Die Kopie von { $name } stimmt nicht mit dem Original überein: Das Laufwerk könnte defekt sein.
import-name-appeared = { $name } ist seit der Vorschau im Ordner aufgetaucht.
import-publish-failed = { $name } konnte seinen Namen nicht bekommen: { $error }
import-commit-failed = Der Import konnte nicht festgehalten werden ({ $error }): Das Bild wurde zurückgenommen.
import-recover-unreadable = Der Eintrag eines Imports in { $path } kann nicht gelesen werden: Sehen Sie ihn sich an, bevor Sie ihn löschen.
import-recover-changed = { $path } hat sich geändert, seit AlbumCraft es angelegt hat: Sehen Sie es sich an, bevor Sie es löschen.
import-recover-unproven = { $path } trägt einen Namen, den ein Import reserviert hat, wurde aber nicht von AlbumCraft angelegt: Sehen Sie es sich an, bevor Sie es löschen.
import-recover-evidence = Der Eintrag { $path } eines Imports kann nicht gelesen werden ({ $error }): seine Kopien bleiben erhalten.
import-library-unreadable = Die Bibliothek konnte während des Imports nicht gelesen werden ({ $error }): die bisher kopierten Bilder bleiben.
import-profile-changed = Die Kamera { $name } wurde während des Imports in einem anderen Fenster oder Programm geändert: die bisher kopierten Bilder bleiben; für den Rest erneut eine Vorschau erstellen.
import-copy-changed = { $name } wurde während des Imports im Ordner geändert, ersetzt oder entfernt: was jetzt dort ist, bleibt.
import-name-claimed = { $name } hat während des Imports Notizen in der Bibliothek bekommen: für den Rest erneut eine Vorschau erstellen.
import-request-reused = Die Anfrage-ID { $id } wurde für einen anderen Import verwendet ({ $transaction }): Verwenden Sie für einen neuen Import eine neue ID.
import-unresolved = Ein früherer Import in diese Bibliothek konnte nicht abgeschlossen werden; es wird nichts importiert, bis diese geprüft sind:
import-recovered = AlbumCraft wurde während dieses Imports beendet; er wurde abgeschlossen, als die Bibliothek wieder geöffnet wurde.
library-import-pending = Ein Import läuft oder wurde mittendrin unterbrochen: Lassen Sie ihn enden (oder starten Sie AlbumCraft neu) und verschieben Sie dann die Bibliothek.

## Named imports (window)
import-names = Namen
import-names-keep = Namen der Karte behalten
import-names-preset = Umbenennungsvorlage
import-names-camera = Kameranummerierung
import-names-replace = Suchen und ersetzen
import-names-each-camera = Die Kamera jedes Bildes
import-names-no-presets = Es ist noch keine Umbenennungsvorlage gespeichert.
import-names-no-cameras = Noch kein Kameraprofil: Legen Sie eines unter Bilder umbenennen… an.
import-names-find = Suchen
import-names-replace-with = Ersetzen durch
import-names-match-case = Groß-/Kleinschreibung beachten
import-names-lower-ext = Endung in Kleinbuchstaben
import-names-jpg = .jpeg als .jpg
import-names-planning = Die Namen werden ermittelt…
import-names-summary = { $n ->
    [one] Ein Bild ({ $files } Dateien) wird unter seinem neuen Namen kopiert.
   *[other] { $n } Bilder ({ $files } Dateien) werden unter ihren neuen Namen kopiert.
}
import-names-example = { $from } → { $to }
import-names-counter = { $camera }: { $before } → { $after }
import-names-dups = { $n ->
    [one] Ein Bild ist schon in der Bibliothek.
   *[other] { $n } Bilder sind schon in der Bibliothek.
}
import-names-held = { $n ->
    [one] Ein Bild kann nicht wie geplant kopiert werden: { $why }
   *[other] { $n } Bilder können nicht wie geplant kopiert werden, zum Beispiel: { $why }
}
import-names-skip = Die anderen kopieren und diese auf der Karte lassen
import-names-doubts = { $camera }: { $doubts }
import-names-confirm = Ich habe die Nummerierung geprüft: Sie stimmt
import-names-no-undo = Ein Import kann nicht rückgängig gemacht werden; sein Beleg listet jede Kopie auf.
import-names-new = Neuer Name: { $name }
import-names-held-one = Bleibt auf der Karte: { $why }
import-named-done = { $n ->
    [one] Ein Bild ({ $files } Dateien) nach { $path } kopiert.
   *[other] { $n } Bilder ({ $files } Dateien) nach { $path } kopiert.
}
import-named-held = { $n ->
    [one] Ein Bild ist auf der Karte geblieben.
   *[other] { $n } Bilder sind auf der Karte geblieben.
}
import-named-failed = Der Import wurde nicht gestartet: { $error }
