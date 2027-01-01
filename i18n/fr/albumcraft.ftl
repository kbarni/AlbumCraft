# Texte de l'interface d'AlbumCraft, en français.

language-name = Français

## Shared buttons and words

button-ok = OK
button-cancel = Annuler
button-close = Fermer
button-remove = Retirer
button-save = Enregistrer
add-folder = Ajouter un dossier…
scan-again = Analyser à nouveau

## Settings dialog

settings-title = Paramètres
settings-saved-note = Les modifications sont enregistrées au fur et à mesure.

settings-section-interface = Interface
settings-section-folders = Dossiers
settings-section-editing = Retouche
settings-section-slideshow = Diaporama
settings-section-export = Exportation
settings-section-maps = Cartes
settings-section-storage = Stockage
settings-section-ai = Fonctions d'IA

## Settings > Interface

settings-language = Langue
settings-language-system = Comme le système ({ $language })
settings-language-note = D'autres langues peuvent être ajoutées sous forme de fichiers de traduction ; voir i18n/ dans le code source.
settings-theme = Thème
theme-system = Comme le système
settings-style = Style
style-calm = Sobre
style-bright = Lumineux
settings-style-note = Lumineux ajoute des dégradés et des icônes en couleur.
theme-light = Clair
theme-dark = Sombre

## Dialogs (src/dialogs.rs)

dialog-new-album = Nouvel album
dialog-rename-album = Renommer l'album
dialog-tags = Mots-clés et personnes
dialog-gallery = Galerie web
dialog-movie = Film
dialog-about = À propos d'AlbumCraft
dialog-online-maps = Cartes
dialog-faces = Visages
dialog-print-review = Vérification
dialog-trash = Mettre à la corbeille

new-album-name = Nom de l'album :
new-album-adds = { $n ->
    [one] La photo sélectionnée y sera ajoutée.
   *[other] Les { $n } photos sélectionnées y seront ajoutées.
}
new-album-create = Créer
rename-album-rename = Renommer

tags-people = Personnes :
tags-intro = { $n ->
    [one] Mots-clés de la photo sélectionnée. Les changements s'appliquent tout de suite.
   *[other] Mots-clés des { $n } photos sélectionnées. Les changements s'appliquent tout de suite.
}
tags-type = Tapez un mot-clé, ou plusieurs séparés par des virgules
tags-library = Vos mots-clés (un clic l'ajoute ou le retire) :
tags-none-yet = Pas encore de mots-clés.
tags-chip-remove = { $n ->
    [one] Cliquer pour le retirer ({ $n } photo l'a)
   *[other] Cliquer pour le retirer ({ $n } photos l'ont)
}
tags-chip-some = { $n ->
    [one] Seulement certaines l'ont : cliquer pour le mettre sur toutes ({ $n } photo l'a)
   *[other] Seulement certaines l'ont : cliquer pour le mettre sur toutes ({ $n } photos l'ont)
}
tags-chip-add = { $n ->
    [one] Cliquer pour l'ajouter ({ $n } photo l'a)
   *[other] Cliquer pour l'ajouter ({ $n } photos l'ont)
}
tags-more = +{ $n } autres : tapez pour les trouver
tags-filter = Chercher un mot-clé…
tags-manage = Gérer les mots-clés…
tags-manage-title = Gérer les mots-clés
tags-manage-intro = Choisissez un mot-clé à gauche pour le renommer, le fusionner avec un autre, le ranger sous un autre mot-clé ou le supprimer.
tags-manage-note = Un mot-clé montre aussi les photos des mots-clés rangés sous lui. Les changements s'appliquent tout de suite.
tags-new = Nouveau mot-clé
tags-create = Créer
tags-create-hint = Un mot-clé qu'aucune photo n'a encore, par exemple un groupe sous lequel ranger d'autres mots-clés
tags-count = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}
tags-count-under = { $n ->
    [one] { $n } photo, { $total } avec les mots-clés rangés dessous
   *[other] { $n } photos, { $total } avec les mots-clés rangés dessous
}
tags-name = Nom
tags-rename = Renommer
tags-merge = Fusionner
tags-merge-note = { $tag } existe déjà : les deux deviennent un seul mot-clé.
tags-merge-into = Fusionner avec
tags-merge-hint = Les photos marquées { $tag } reçoivent le mot-clé choisi à la place
tags-choose = Choisir un mot-clé…
tags-under = Rangé sous
tags-top = (premier niveau)
tags-show = Voir les photos
tags-delete = Supprimer le mot-clé
tags-delete-hint = { $n ->
    [one] Le retire de { $n } photo ; les mots-clés rangés dessous remontent
   *[other] Le retire de { $n } photos ; les mots-clés rangés dessous remontent
}
tags-renamed = { $from } renommé en { $to }
tags-merged = { $from } fusionné avec { $to }
tags-moved = { $tag } déplacé
tags-deleted = { $n ->
    [one] { $tag } retiré de { $n } photo
   *[other] { $tag } retiré de { $n } photos
}
button-done = Terminé
info-all-tags = Tous les mots-clés…
info-all-tags-hint = La fenêtre Mots-clés, avec tous les mots-clés de la bibliothèque
menu-manage-tags = Gérer les mots-clés…
bar-tags = Mots-clés
bar-tags-hint = Vos mots-clés : un clic montre les photos d'un mot-clé
tags-add = Ajouter
tags-proposed = Proposés :
tags-proposed-hint = Ajouter ce mot-clé (clic droit : il ne convient pas)
tags-not-this = Pas « { $tag } » : ne plus le proposer ici

gallery-intro = { $n ->
    [one] Une page web avec une photo et vos retouches, lisible dans tout navigateur ou à mettre sur un hébergeur web.
   *[other] Une page web avec { $n } photos et vos retouches, lisible dans tout navigateur ou à mettre sur un hébergeur web.
}
gallery-title = Titre :
gallery-theme = Thème :
gallery-layout = Disposition :
gallery-size = Taille des photos :
gallery-size-medium = Moyenne (1280 pixels, fichiers légers)
gallery-size-large = Grande (2048 pixels, pour les grands écrans)
gallery-captions = Afficher les légendes
gallery-make = Choisir le dossier et créer…



# $fade and $motion are "yes" or "no"
movie-intro = { $n ->
    [one] Une vidéo d'une photo comme dans le diaporama : { $seconds } s
   *[other] Une vidéo de { $n } photos comme dans le diaporama : { $seconds } s chacune
}{ $fade ->
    [yes] , fondus enchaînés
   *[no] {""}
}{ $motion ->
    [yes] , panoramique et zoom
   *[no] {""}
}.
movie-length = Durée : environ { $seconds } s. Modifiez le minutage et les effets dans la barre du diaporama ou dans les Paramètres.
movie-music = Musique
movie-other-music = Autre musique…
movie-add-music = Ajouter une musique…
movie-no-ffmpeg = Cette version d'AlbumCraft a été construite sans prise en charge des vidéos : elle ne peut pas faire de films.
movie-make = Choisir le fichier et créer…
movie-preview = Aperçu en diaporama

# $count is $n written with thousands separators; $size is like "12.5 MB"
trash-question = { $n ->
    [one] Mettre la photo rejetée ({ $size }) à la corbeille ?
   *[other] Mettre les { $count } photos rejetées ({ $size }) à la corbeille ?
}
trash-explain = Les fichiers sont retirés de leurs dossiers. Vous pouvez les récupérer dans la corbeille du système tant qu'elle n'a pas été vidée.
trash-move = Mettre à la corbeille

print-review-remove = Retirer ces photos
print-review-print = Imprimer quand même

about-text = Un organiseur de photos pour l'ordinateur : parcourez vos dossiers de photos, créez des albums, choisissez, rejetez et notez vos photos, corrigez-les et retouchez-les, et lancez des diaporamas.
about-edits = Les retouches ne modifient jamais vos fichiers originaux ; elles sont appliquées quand vous regardez ou exportez une photo.
about-credits = Carte intégrée : Natural Earth (domaine public). Liste des villes : GeoNames (CC BY 4.0). Cartes en ligne : © les contributeurs d'OpenStreetMap (ODbL).

first-start-title = Bienvenue dans AlbumCraft
first-start-intro = Choisissez où sont vos photos et où garder vos notes. Rien n'est lu avant que vous cliquiez sur Commencer, et vous pourrez changer les deux plus tard dans les Paramètres.
first-start-library-there = Ce dossier contient déjà une bibliothèque AlbumCraft. Elle sera ouverte, avec les dossiers et les notes qui y sont enregistrés.
first-start-start = Commencer

online-maps-question = Afficher des cartes détaillées depuis Internet ?
online-maps-what = AlbumCraft peut montrer où vos photos ont été prises. Avec les cartes en ligne, il télécharge des plans d'OpenStreetMap et peut rechercher des adresses quand vous indiquez un lieu.
online-maps-privacy = Vos photos et leurs lieux ne sont jamais envoyés. Les serveurs de cartes voient votre adresse internet, les zones que vous regardez et les lieux que vous recherchez.
online-maps-offline = Sans les cartes en ligne, AlbumCraft utilise sa carte du monde et sa liste de villes intégrées, et ne se connecte pas à Internet.
online-maps-later = Vous pourrez changer cela plus tard sur la carte, ou dans les Paramètres (menu principal) : Cartes.
online-maps-use = Utiliser les cartes en ligne
online-maps-builtin = Carte intégrée seulement
faces-question = Retrouver les personnes sur vos photos ?
faces-what = AlbumCraft peut trouver les visages sur vos photos et les regrouper par personne : vous n'avez plus qu'à nommer chaque groupe.
faces-privacy = Tout se fait sur cet ordinateur : aucune photo ni aucun visage n'est envoyé, et ce qui décrit les visages n'est enregistré ni dans le fichier de la bibliothèque ni dans les copies exportées.
faces-download = Il faut télécharger { $size } (le réseau de reconnaissance des visages) ; la bibliothèque est ensuite analysée en arrière-plan.
faces-later = Vous pourrez changer cela plus tard dans les Paramètres (menu principal) : Fonctions d'IA.
faces-yes = Trouver les visages
faces-not-now = Pas maintenant

## Notices at the bottom of the window

notice-undo = Annuler
notice-show = Afficher dans le dossier
notice-close = Fermer ce message
notice-no-file-manager = Impossible d'ouvrir le gestionnaire de fichiers : { $error }

## Settings dialog sections (src/settings_view.rs)

count-pictures = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}

settings-bar = Barre en bas de la bibliothèque
settings-bar-compact = Compacte : une seule ligne, affichée quand des photos sont sélectionnées
settings-bar-tray = Plateau : miniatures des photos sélectionnées et grands boutons
settings-bar-note = Dans la barre compacte, les boutons perdent leur nom quand la fenêtre est étroite. Quand les boutons ne tiennent pas, la barre défile sur le côté.
settings-scroll = Barre de défilement de la bibliothèque
settings-scroll-position = Position : la place de la poignée est la place dans la bibliothèque
settings-scroll-speed = Vitesse : la poignée reste au milieu ; plus on la tire vers le haut ou le bas, plus la bibliothèque défile vite
settings-scroll-note = La poignée est toujours assez haute pour être saisie. En mode Vitesse, elle revient au milieu quand on la lâche ; la molette et les touches fonctionnent comme d'habitude.
settings-thumb-size = Taille des photos dans la bibliothèque
settings-updates = Mises à jour
settings-updates-at-start = Rechercher des mises à jour au démarrage d'AlbumCraft
settings-updates-note = Ceci est AlbumCraft { $version }. La recherche demande à GitHub la dernière version ; rien d'autre n'est envoyé. S'il y en a une, vous choisissez de l'installer ou non.
settings-updates-check-now = Rechercher maintenant

settings-folders-intro = La bibliothèque montre les photos de ces dossiers et de leurs sous-dossiers, là où elles sont : rien n'est copié ni déplacé. Pour copier des photos d'une carte mémoire ou d'un appareil photo, utilisez Importer.
settings-folders-none = Aucun dossier pour l'instant : des photos d'exemple sont affichées à la place.
settings-folders-rescan-hint = Chercher maintenant les photos nouvelles, modifiées et supprimées
folders-title = Dossiers de la bibliothèque
folders-intro = Choisissez les dossiers et sous-dossiers affichés dans la bibliothèque.
folders-safe = Vos fichiers restent où ils sont : rien n’est copié, déplacé ni supprimé.
folders-reading = Lecture des dossiers…
folders-search = Chercher un dossier
folders-truncated = Il y a trop de dossiers : seuls les 20 000 premiers sont listés.
folders-legend-on = Affiché
folders-legend-partial = Affiché en partie
folders-legend-off = Exclu
folders-summary = { $roots ->
    [one] 1 dossier de bibliothèque
   *[other] { $roots } dossiers de bibliothèque
} · { $out ->
    [0] rien d’exclu
    [one] 1 sous-dossier exclu
   *[other] { $out } sous-dossiers exclus
}
folders-note = Un dossier décoché n’est pas affiché dans la bibliothèque, avec tout ce qu’il contient ; vos notes sur ses photos sont conservées. Les nouveaux sous-dossiers suivent le choix du dossier qui les contient.
folders-reread-hint = Relire les dossiers sur le disque
folders-save = Enregistrer
folders-saved = Les dossiers de la bibliothèque ont été modifiés.
folders-root-on-hint = Décocher pour retirer ce dossier de la bibliothèque
folders-root-off-hint = Cocher pour garder ce dossier dans la bibliothèque
folders-on-hint = Décocher pour exclure ce dossier de la bibliothèque, avec tout ce qu’il contient
folders-off-hint = Cocher pour afficher ce dossier dans la bibliothèque
folders-badge-removed = Retiré
folders-badge-off = Exclu
settings-folders-left-out = { $n ->
    [one] 1 sous-dossier est exclu.
   *[other] { $n } sous-dossiers sont exclus.
}
settings-folders-manage = Choisir les dossiers…
settings-folders-manage-hint = Ajouter des dossiers à la bibliothèque et cocher les sous-dossiers à afficher
hot-title = Dossier surveillé
hot-intro = Un dossier surveillé pour les nouvelles photos, par exemple celui où un appareil relié à l’ordinateur enregistre ses prises : elles apparaissent dans la bibliothèque dès qu’elles sont écrites.
hot-watch = Surveiller le dossier
hot-none = Aucun dossier choisi.
hot-choose = Choisir…
hot-choose-title = Choisir le dossier surveillé
hot-show = Ouvrir chaque nouvelle photo
hot-show-hint = Afficher la photo la plus récente dans la visionneuse dès son arrivée
hot-added-to-library = { $path } a été ajouté à la bibliothèque.
hot-left-out = Ce dossier est exclu de la bibliothèque : cochez-le d’abord dans Choisir les dossiers….
hot-new = { $n ->
    [one] Nouvelle photo : { $name }
   *[other] { $n } nouvelles photos, la dernière { $name }
}

settings-edit-opens = L'onglet Retouche s'ouvre sur
settings-edit-basic = Basique : corrections en un clic et outils
settings-edit-advanced = Avancé : les curseurs
settings-info-panel = Panneau d'infos
settings-info-show = Afficher le panneau d'infos dans l'éditeur (I)

settings-timing = Minutage
settings-next-after = Photo suivante après
settings-note-paused = Espace met le diaporama en pause, ← et → permettent de naviguer.
settings-note-manual = Chaque photo reste affichée jusqu'à ce que vous passiez à la suivante avec → ou les boutons. Le visionneur plein écran (F11) avance quand même tout seul.
settings-effects = Effets
settings-fade = Fondu enchaîné entre les photos
settings-motion = Panoramique et zoom lents
settings-motion-subtle = Discret
settings-motion-medium = Moyen
settings-captions = Afficher les légendes
settings-viewer-note = Le visionneur plein écran (F11 dans l'éditeur) démarre toujours sans fondu enchaîné ni panoramique et zoom.
settings-music = Musique
settings-music-play = Jouer de la musique pendant les diaporamas
settings-music-another = Choisir une autre…
settings-music-choose = Choisir une musique…
settings-movies-note = Les films faits à partir de photos utilisent aussi ces réglages.

settings-export-note = Ce avec quoi la vue Exportation démarre.
settings-export-size = Taille des photos
settings-export-quality = Qualité JPEG
settings-export-info = Informations dans les copies
settings-export-gps = Inclure le lieu de prise de vue (GPS)
settings-export-gps-hint = Désactivez avant de partager des photos si vous ne voulez pas que d'autres voient le lieu.
settings-export-exif = Inclure les informations de l'appareil (EXIF)
settings-export-exif-hint = Appareil, objectif, exposition et date de prise de vue, copiés depuis le fichier original. Le lieu suit le réglage ci-dessus.
settings-creator = Auteur
settings-creator-hint = Votre nom
settings-copyright = Copyright
settings-copyright-hint = © Votre nom
settings-credit-note = Écrits dans chaque copie (EXIF), à la place de ceux de l'original. Les copies envoyées par e-mail suivent aussi ces réglages. La signature ou le logo se choisit dans la vue Exportation.

settings-maps-online = Cartes en ligne
settings-maps-use = Utiliser les cartes en ligne (OpenStreetMap)
settings-maps-note = Plans détaillés et recherche d'adresses. Vos photos et leurs lieux ne sont jamais envoyés ; les serveurs de cartes voient votre adresse internet, les zones que vous regardez et les lieux que vous recherchez. Désactivé : seulement la carte du monde et la liste de villes intégrées, et aucune connexion à Internet.
settings-maps-tiles = Tuiles de carte téléchargées
settings-maps-tiles-after = Les tuiles de carte sont téléchargées à nouveau quand c'est nécessaire.

settings-notes = Vos notes
settings-notes-note = Les notes, légendes, mots-clés, retouches et albums sont gardés dans un seul fichier ; vos fichiers de photos ne sont jamais modifiés.
settings-library-change = Changer de dossier…
settings-library-change-hint = Garder le fichier de la bibliothèque dans un autre dossier, par exemple à côté de vos photos
settings-library-default = Revenir au dossier par défaut
settings-library-default-hint = Garder de nouveau le fichier de la bibliothèque dans le dossier d'AlbumCraft
settings-library-note = Dans un dossier que vous choisissez, le fichier s'appelle albumcraft-library.json. Si ce dossier en contient déjà un, AlbumCraft propose de l'ouvrir.
settings-library-portable = Gardez-le dans votre dossier de photos et les deux restent ensemble : vous pouvez déplacer ce dossier, le restaurer depuis une sauvegarde ou l'ouvrir sur un autre ordinateur, et AlbumCraft retrouve les photos.
settings-library-moved = La bibliothèque est maintenant enregistrée dans { $path }
settings-library-move-failed = La bibliothèque n'a pas pu être déplacée : { $error }
settings-library-open-failed = Cette bibliothèque n'a pas pu être ouverte : { $error }
settings-library-opened = Bibliothèque ouverte depuis { $path }
dialog-library-there = Une bibliothèque existe déjà
library-there-text =
    Ce dossier contient déjà une bibliothèque AlbumCraft :
    { $path }

    L'ouvrir à la place de la bibliothèque actuelle ?
library-there-current = La bibliothèque actuelle reste telle quelle, dans { $path }.
library-there-open = Ouvrir cette bibliothèque
settings-thumbs = Miniatures
settings-thumbs-after = Les miniatures sont refaites à partir des photos quand c'est nécessaire (plus lent un moment).
cache-on-disk = { $size } sur le disque
cache-measuring = Mesure en cours…
cache-empty = Vider

settings-ai-soon = Pas encore disponible. Prévu :
settings-ai-faces = Visages
settings-ai-faces-text = repérer les visages et les regrouper par personne ; c'est vous qui nommez les groupes. Un téléchargement d'environ 10 à 40 Mo.
settings-ai-search = Recherche intelligente
settings-ai-search-text = trouver des photos en les décrivant (« neige », « gâteau d'anniversaire »). Légère (anglais, environ 100 Mo) ou multilingue (environ 400 Mo).
settings-ai-tags = Suggestions de mots-clés
settings-ai-tags-text = des mots-clés proposés d'après le contenu de la photo.
settings-ai-intro = Repérer les visages, chercher en décrivant une photo, proposer des mots-clés. Tout est calculé sur cet ordinateur : aucune photo, aucun visage ni aucun texte de recherche n'est envoyé nulle part. Les réseaux dont ces fonctions ont besoin ne sont téléchargés que si vous le demandez, depuis les versions publiées d'AlbumCraft.
settings-ai-unavailable = Cette version d'AlbumCraft ne peut pas faire tourner de réseaux : ces fonctions n'y sont pas disponibles.
settings-ai-library-missing = Le fichier { $file } fourni avec AlbumCraft est introuvable à côté du programme, qui ne peut donc pas faire tourner de réseaux : ces fonctions ne sont pas disponibles. Réinstaller AlbumCraft le remet en place.
settings-ai-networks = Réseaux
settings-ai-pack-size = { $size }  ·  licence : { $licence }
settings-ai-remove = Supprimer
settings-ai-enable = Utiliser les fonctions d'IA
settings-ai-enable-hint = Analyse de la bibliothèque en arrière-plan, recherche intelligente, Plus de photos semblables et mots-clés proposés
settings-ai-off-note = Les fonctions d'IA sont désactivées : aucun réseau n'est chargé ni exécuté, et la bibliothèque n'est pas analysée. Les réseaux téléchargés et ce qui a déjà été trouvé restent sur cet ordinateur.
settings-ai-other-kept = { $pack } est toujours sur cet ordinateur ({ $size })
settings-ai-remove-hint = Supprimer les réseaux de cet ordinateur. Ce qui a été trouvé dans vos photos est conservé.
settings-ai-downloaded = Téléchargé
settings-ai-downloading = Téléchargement… (voir la barre en bas)
settings-ai-download = Télécharger
settings-ai-remove-failed = Les réseaux n'ont pas pu être supprimés : { $error }
settings-ai-search-uses = La recherche intelligente utilise
settings-ai-download-task = Téléchargement de { $pack }
settings-ai-analysis = Analyse de la photothèque
settings-ai-analysis-text = Chaque photo est analysée une fois, en arrière-plan, quand AlbumCraft n'a rien d'autre à faire. L'analyse s'arrête à la fermeture d'AlbumCraft et reprend au démarrage suivant.
settings-ai-progress = { $n ->
    [one] { $done } photo analysée sur { $total }
   *[other] { $done } photos analysées sur { $total }
}
settings-ai-progress-paused = { $n ->
    [one] { $done } photo analysée sur { $total } (en pause)
   *[other] { $done } photos analysées sur { $total } (en pause)
}
settings-ai-all-analysed = Toutes les photos sont analysées.
settings-ai-nothing = Rien à analyser : aucun réseau n'est téléchargé.
settings-ai-pause = Mettre l'analyse en pause
settings-faces-enable = Trouver les visages et les regrouper par personne
settings-faces-enable-hint = Les visages sont trouvés par l'analyse en arrière-plan ; le réseau Visages les regroupe par personne
settings-faces-privacy = Les données des visages restent sur cet ordinateur, hors du fichier de la bibliothèque, des fichiers annexes et des copies exportées.
settings-faces-without-pack = Sans le réseau Visages, les visages sont trouvés mais pas regroupés par personne.
settings-faces-count = Visages trouvés : { $faces }. Dans un groupe : { $grouped }. Groupes d'au moins trois visages : { $groups }.

export-size-original = Taille d'origine
export-size-very-large = Très grande (2560 pixels)
export-size-large = Grande (1600 pixels)
export-size-small = Petite, pour l'e-mail (800 pixels)

## Export view (src/export_view.rs)

filter-pictures = Photos
view-back-editor = Éditeur
view-back-library = Bibliothèque
view-back-hint = Retour (Échap)

export-title = Exportation
export-count-all = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}
export-count-some = { $n } sur { $total } photos
export-select-first = Sélectionnez d'abord des photos.
export-logo-unreadable = Le logo { $path } est illisible.
export-task = { $n ->
    [one] Exportation de { $n } photo
   *[other] Exportation de { $n } photos
}
export-save-into = Enregistrer dans
export-choose-folder = Choisir un dossier…
export-choose-folder-hint = Choisir le dossier des copies
export-safe = Rien n'est écrasé ; les originaux ne sont pas modifiés.
export-go = { $n ->
    [one] Exporter { $n } photo
   *[other] Exporter { $n } photos
}
export-dialog-title = Exporter les photos vers…

export-size = Taille
export-size-other = Autre :
export-size-pixels = { " " }pixels
export-size-note = Le plus grand côté. Les photos ne sont jamais agrandies.
export-format = Format
export-format-none = Libre (taille ci-dessous)
export-format-note = Chaque copie est recadrée à cette forme et mise à cette taille. Faites glisser le cadre sur une image pour choisir ce qui est gardé.
export-format-crop = Recadrer à la forme
export-format-fit = Garder l'image entière
export-fit-background = Fond
export-fit-white = Blanc
export-fit-black = Noir
export-fit-custom = Autre couleur
export-fit-margin = Marge
export-fit-margin-hint = La bordure minimale de chaque côté, en pourcentage du petit côté du format
export-fit-note = Chaque copie garde l'image entière, avec la couleur de fond autour, à cette forme et à cette taille.
export-leave-out-or-drag = Faites glisser pour déplacer le cadre ; cliquez pour écarter cette image
format-youtube-video = Vidéo YouTube
format-youtube-thumbnail = Miniature YouTube
format-instagram-portrait = Instagram portrait
format-instagram-square = Instagram carré
format-instagram-landscape = Instagram paysage
format-instagram-story = Story / reel Instagram
format-tiktok = TikTok
format-facebook-post = Publication Facebook
format-x-post = Publication X
format-linkedin-post = Publication LinkedIn
format-pinterest-pin = Épingle Pinterest
format-screen-full-hd = Écran Full HD
format-screen-4k = Écran 4K
export-quality = Qualité JPEG

export-signature = Signature
export-signature-on = Ajouter une signature ou un logo
export-sig-text = Texte
export-sig-logo = Image (logo)
export-logo-other = Autre image…
export-logo-choose = Choisir une image…
export-logo-dialog = Image du logo ou de la signature
export-logo-note = Un PNG à fond transparent donne le meilleur résultat.
export-sig-text-hint = Votre nom, ou © Votre nom
export-sig-position = Position
export-sig-size = Taille
export-sig-size-hint = Par rapport au plus petit côté de la photo
export-sig-opacity = Opacité
export-sig-colour = Couleur
export-sig-shadow = Ombre
export-sig-shadow-hint = Un léger halo pour que le texte reste lisible sur toute photo

export-info = Informations dans les fichiers
export-gps = Lieu de prise de vue (GPS)
export-gps-hint = Désactivez avant de partager des photos si vous ne voulez pas que d'autres voient le lieu.
export-exif = Informations de l'appareil (EXIF)
export-exif-hint = Appareil, objectif, exposition et date de prise de vue, copiés depuis le fichier original.
export-creator = Auteur
export-creator-hint = Votre nom
export-copyright = Copyright
export-copyright-hint = © Votre nom
export-credit-note = Écrits dans chaque copie. La signature, l'auteur et le copyright sont conservés pour la prochaine fois (aussi dans les Paramètres, Exportation).

export-left-out = Exclue : cliquez pour l'exporter aussi
export-leave-out = Cliquez pour exclure cette photo

## Library: top bar, sidebar, grid (src/shell.rs)

nav-all = Toutes les photos
nav-picks = Choisies
nav-timeline = Chronologie
nav-timeline-hint = Toutes les images par mois
timeline-year-only = { $year } · mois inconnu
timeline-no-date = Sans date
timeline-select = Sélectionner ces images
timeline-set-date = Définir la date…
timeline-scrubber-hint = Cliquez ou faites glisser pour aller à un mois ; Maj+glisser pour ne montrer que ces dates
timeline-scrubber-hide = Masquer les dates à côté des photos
timeline-scrubber-show = Afficher les dates à côté des photos
timeline-range = { $from } – { $to }
timeline-range-hint = Seulement les images prises à cette période. Cliquez pour changer les dates.
filter-dates = Dates
filter-dates-hint = Ne montrer que les images prises entre deux dates
dates-title = Prises entre
dates-all = Toutes les dates
dates-none = Aucune image n’a encore de date.
dates-hint = Faites glisser sur les mois ou cliquez sur l’un d’eux ; choisissez une année (Maj ajoute des années). Maj+glisser sur la bande à côté des images fonctionne aussi.
settings-timeline-order = Ordre de la chronologie
timeline-newest-first = Les plus récentes d’abord
timeline-oldest-first = Les plus anciennes d’abord
nav-places = Lieux
nav-places-hint = Vos photos sur une carte
nav-albums = Albums
nav-people = Personnes
nav-folders = Dossiers
nav-tags = Mots-clés
folders-by-year = Par année
folders-as-on-disk = Comme sur le disque
settings-folder-view = Liste des dossiers
people-hint = Indiquez les personnes depuis la barre de sélection.
count-people = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}
people-all = Toutes les personnes
people-unnamed = Personne sans nom
people-more = { $n ->
    [one] Une personne de plus…
   *[other] { $n } personnes de plus…
}
people-page-off = Les visages sont trouvés et regroupés par personne une fois le regroupement des visages activé (Paramètres, menu principal : Fonctions d'IA).
people-page-count = Nommées : { $named }. Pas encore nommées : { $unnamed }. Tapez un nom sous un visage ; un nom déjà donné fait des deux une seule personne.
people-page-analysing = La bibliothèque est encore en cours d'analyse : d'autres visages et personnes vont apparaître.
people-add-name = Ajouter un nom
people-pictures = { $n ->
    [one] 1 photo
   *[other] { $n } photos
}
people-show-pictures = Voir les photos
people-merge-question = { $name } existe déjà. Est-ce la même personne ?
people-merge-yes = Oui, ajouter à { $name }
people-is-it = Est-ce { $name } ?
people-yes = Oui
people-no = Non
people-merged = Ajouté à { $name }
filter-people = Personnes
filter-people-any = Avec ou sans personnes
filter-people-with = Avec des personnes
filter-people-portrait = Une personne
filter-people-group = Trois personnes ou plus
filter-people-none = Sans personne
faces-page-title = Visages de { $name }
count-faces = { $n ->
    [one] 1 visage
   *[other] { $n } visages
}
faces-check = Vérifier les visages
faces-check-hint = Tous les visages de cette personne, pour corriger ceux qui ne sont pas les siens
faces-hide = Masquer
faces-unhide = Afficher à nouveau
faces-hide-hint = Inconnus, passants : tenus hors de la liste des personnes (leurs visages restent regroupés)
faces-show-hidden = Afficher les groupes masqués ({ $n })
faces-same-person = La même personne que { $name } ?
faces-same-person-unnamed = La même personne que celle-ci ?
faces-merge = Oui, une seule personne
faces-move-to = Déplacer vers…
faces-new-person = Une nouvelle personne
faces-unnamed-n = Personne sans nom ({ $n } photos)
faces-not-this-person = { $n ->
    [one] Pas cette personne
   *[other] Pas cette personne (ces { $n } visages)
}
faces-ignore = { $n ->
    [one] Ignorer ce visage
   *[other] Ignorer ces { $n } visages
}
faces-ignore-hint = Un inconnu, une affiche, une statue : tenu hors des groupes
faces-not-a-face = { $n ->
    [one] Pas un visage
   *[other] Pas des visages ({ $n })
}
faces-corrected = { $n ->
    [one] 1 visage corrigé
   *[other] { $n } visages corrigés
}
faces-selected = { $n ->
    [one] 1 visage sélectionné
   *[other] { $n } visages sélectionnés
}
faces-select-all = Tout sélectionner
faces-clear = Effacer
faces-back = Personnes
faces-hint = Cliquez sur des visages pour les sélectionner, clic droit pour en corriger un.
scanning = Recherche des photos…

bar-import = Importer
bar-import-hint = Copier des photos d'une carte mémoire, d'un appareil photo ou d'un dossier dans votre bibliothèque
bar-folders = Dossiers
bar-folders-hint = Les dossiers affichés dans la bibliothèque, là où ils sont (rien n'est copié)
bar-size-hint = Taille des photos
bar-picks-hint = Afficher seulement les photos choisies
bar-hide-rejects = Masquer les photos rejetées

sort-name = Nom du fichier
sort-taken = Date de prise de vue
sort-rating = Note
sort-hint = Ordre des photos : { $order }

filter-any = Toutes
filter-any-no-rejects = Toutes, sans les rejetées
filter-min = { $n }+
filter-min-no-rejects = { $n }+, sans les rejetées
filter-hint = Filtrer par note ; masquer les photos rejetées
filter-any-rating = Toutes les notes
filter-or-more = { $rating } ou plus

album-rename = Renommer…
album-delete = Supprimer l'album
album-show-map = Afficher sur la carte
album-slideshow = Lire en diaporama
album-deleted = L'album « { $name } » a été supprimé. Ses photos sont intactes.

# smart albums: saved searches that stay up to date
smart-new-title = Nouvel album intelligent
smart-rename-title = Renommer l'album intelligent
smart-new-note = Il contient toujours les photos qui correspondent à cette recherche :
smart-save-hint = Enregistrer cette recherche comme album intelligent, qui reste à jour tout seul
smart-text = « { $text } »
smart-no-rejects = Sans les photos rejetées
smart-edit = Modifier la recherche…
smart-edit-hint = Modifier la recherche de cet album intelligent
smart-editing = Modification de la recherche de « { $name } »
smart-update = Mettre à jour
smart-duplicate = Dupliquer
smart-copy-name = { $name } (copie)
smart-to-album = Enregistrer comme album ordinaire
smart-to-album-hint = Un nouvel album avec les photos trouvées maintenant ; il ne change pas tout seul
smart-to-album-done = L'album « { $name } » a été créé
smart-delete = Supprimer l'album intelligent
smart-deleted = L'album intelligent « { $name } » a été supprimé. Ses photos sont intactes.
smart-empty = Aucune photo ne correspond à la recherche de cet album intelligent.
smart-not-here = Un album intelligent cherche dans toute la bibliothèque : cliquez d'abord sur « { $all } » dans la barre latérale.
smart-name-person = Donnez d'abord un nom à cette personne, puis enregistrez la recherche.
smart-no-like = Une recherche de photos semblables ne peut pas être enregistrée comme album intelligent.
smart-nothing = Choisissez d'abord quoi chercher : mots, mots-clés, personnes, lieux, étoiles ou dates.

empty-scanning = Recherche des photos…
empty-no-match = Aucune photo ne correspond à votre recherche ou à votre filtre.
empty-album = Cet album est vide. Sélectionnez des photos et ajoutez-les depuis la barre de sélection.
empty-person = Personne n'est encore indiqué.
empty-picks = Aucune photo choisie pour l'instant. Survolez une photo et cliquez sur son drapeau, ou appuyez sur P.
empty-unreachable = Aucune photo n'a été trouvée dans les dossiers de votre bibliothèque. Si elles sont sur un disque non connecté, connectez-le et analysez à nouveau.
empty-library = Votre bibliothèque est vide. Importez des photos, ou ajoutez un dossier que vous avez déjà.
empty-folders-hint = Les dossiers affichés dans la bibliothèque
empty-import = Importer des photos
empty-import-hint = Copier des photos d'une carte mémoire, d'un appareil photo ou d'un dossier
empty-add = Ajouter un dossier
empty-add-hint = Afficher les photos d'un dossier là où elles sont, sans les copier

folder-play-hint = Lire ce dossier en diaporama
folder-edit-hint = Modifier la légende et la description
folder-map-hint = Afficher ce dossier sur la carte
tile-pick-hint = Choisir (P) : marquer cette photo comme l’une des meilleures. Choisies, dans la barre latérale, les montre toutes.
tile-reject-hint = Rejeter (X) : marquer cette photo comme une photo dont vous ne voulez pas. Rien n’est supprimé : elle est grisée, le filtre peut la masquer et le menu peut mettre les photos rejetées à la corbeille quand vous le décidez. X à nouveau annule.

## Library: menus, bars, tray (src/library_view.rs)

rating-none = Aucune note
rating-stars = { $n ->
    [one] { $n } étoile
   *[other] { $n } étoiles
}
flag-pick = Choisir
flag-unpick = Ne plus choisir
flag-reject = Rejeter
flag-unreject = Ne plus rejeter
flag-rating = Note
album-new = Nouvel album…
menu-copy-edits = Copier les retouches
menu-paste-edits = Coller les retouches
menu-paste-n = { $n ->
    [one] Coller { $n } retouche
   *[other] Coller { $n } retouches
}
copy-edits-select-one = Sélectionnez une seule photo pour copier ses retouches.
menu-import = Importer des photos…
menu-add-folder = Ajouter un dossier à la bibliothèque…
menu-folders = Dossiers de la bibliothèque…
menu-scan = Analyser à nouveau les dossiers
menu-select-all = Tout sélectionner
menu-select-none = Ne rien sélectionner
menu-rotate-left = Pivoter à gauche
menu-rotate-right = Pivoter à droite
menu-trash-rejects = Mettre les photos rejetées à la corbeille…
menu-trash-rejects-hint = Retirer de leurs dossiers les fichiers des photos rejetées, après confirmation
menu-contact-sheet = Planche contact…
menu-contact-sheet-hint = Des pages de petites photos avec un titre et leurs noms de fichier, à imprimer ou à enregistrer en PDF
menu-undo-edits = Annuler toutes les retouches
menu-settings = Paramètres…
menu-about = À propos d'AlbumCraft…
menu-check-updates = Rechercher des mises à jour…
menu-exit = Quitter
edits-removed = { $n ->
    [one] Les retouches de { $n } photo ont été retirées.
   *[other] Les retouches de { $n } photos ont été retirées.
}

status-library = Bibliothèque : { $folders ->
    [one] { $folders } dossier
   *[other] { $folders } dossiers
}, { $pictures ->
    [one] { $pictures } photo
   *[other] { $pictures } photos
}, { $size } sur le disque
status-importing = Importation de { $done } sur { $total }…
status-stop = Arrêter
status-stop-hint = Arrêter après la photo en cours (celles déjà copiées restent)
task-running = { $label }…
task-stopping = { $label } : arrêt en cours…
task-cancel-hint = Arrêter après la photo en cours
status-samples = Photos d'exemple affichées. Utilisez Importer ou Dossiers pour ajouter les vôtres.
status-analysis = Analyse des photos { $done } / { $total }
status-analysis-paused = Analyse des photos en pause ({ $done } / { $total })
status-analysis-pause = Pause
status-analysis-pause-hint = Arrêter l'analyse pour l'instant. Ce qui est fait est conservé ; elle s'arrête aussi à la fermeture d'AlbumCraft et reprend au démarrage suivant.
status-analysis-resume = Reprendre
status-analysis-resume-hint = Continuer d'analyser les photos en arrière-plan

selected-count = { $n ->
    [one] { $n } photo
   *[other] { $count } photos
}
selected-all = { $n ->
    [one] { $pictures } sélectionnée
   *[other] { $pictures } sélectionnées
}
selected-set = { $name } · { $pictures }
fallback-folder = Dossier
fallback-album = Album
tray-nothing = Aucune sélection
tray-click = Cliquez sur des photos pour les sélectionner

output-web = Page web
output-web-tip = Créer une galerie web avec ces photos
output-mail = E-mail
output-mail-tip = De petites copies, jointes à un nouveau message dans votre logiciel de messagerie
output-print = Imprimer
output-print-tip = Imprimer ces photos (Ctrl+P)
output-export = Exporter
output-export-tip = Enregistrer des copies retouchées dans un dossier
output-collage = Collage
output-collage-tip = Créer un collage ou une planche contact
output-movie = Film
output-movie-tip = Créer un film

bar-clear-hint = Effacer la sélection (Échap)
bar-pick-hint = Choisir / ne plus choisir (P) : marquer les photos comme les meilleures. Choisies, dans la barre latérale, les montre toutes.
bar-reject-hint = Rejeter / ne plus rejeter (X) : marquer les photos comme des photos dont vous ne voulez pas. Rien n’est supprimé : elles sont grisées, le filtre peut les masquer et le menu peut mettre les photos rejetées à la corbeille quand vous le décidez. U enlève la marque choisie ou rejetée.
stars-hint = Note de 1 à 5 étoiles (touches 1 à 5 ; 0 l’enlève). Un clic sur la note actuelle l’enlève.
tile-select-hint = Sélectionner cette photo (Ctrl+clic sur des photos ajoute à la sélection, Maj+clic sélectionne une suite, Ctrl+A sélectionne tout)
nav-picks-hint = Les photos que vous avez choisies avec le drapeau (P)
bar-hide-rejects-hint = Ne pas montrer les photos marquées comme rejetées (X). Elles ne sont pas supprimées.
bar-to-album-hint = Ajouter ces photos à un album, ou à un nouvel album. Vous pouvez aussi les glisser sur un album de la barre latérale.
bar-tag-pictures-hint = Mots-clés et personnes : les ajouter à ces photos ou les enlever
app-menu-hint = Menu : dossiers de la bibliothèque, mots-clés, photos rejetées, paramètres (Ctrl+,) et plus
edit-back-hint = Retour à la bibliothèque (Échap)
edit-redo-hint = Rétablir la modification annulée (Ctrl+Maj+Z ou Ctrl+Y)
bar-rotate-left = Pivoter à gauche (Ctrl+[)
bar-rotate-right = Pivoter à droite (Ctrl+])
bar-location = Définir le lieu : où ces photos ont été prises, sur une carte
bar-to-album = Vers un album
bar-clear = Effacer

ctx-open = Ouvrir dans l'éditeur
ctx-slideshow = Lire le diaporama à partir d'ici
ctx-more-like-this = Plus de photos semblables
ctx-more-like-this-hint = Afficher les photos qui ressemblent à celle-ci
ctx-add-to-album = Ajouter à un album
ctx-remove-from-album = Retirer de l'album
ctx-tags = Mots-clés et personnes…
ctx-location = Définir le lieu…
ctx-export = Exporter…
ctx-show-file = Afficher dans le gestionnaire de fichiers
ctx-open-default = Ouvrir avec le programme par défaut
ctx-open-with = Ouvrir avec…
ctx-open-with-menu = Ouvrir avec
ctx-copy-path = Copier le chemin
ctx-rename = Renommer…
ctx-move = Déplacer vers un dossier…
ctx-trash = Mettre à la corbeille…
notice-copied-path = { $n ->
    [one] Chemin copié.
   *[other] { $n } chemins copiés.
}
notice-open-failed = Impossible d'ouvrir le programme : { $error }
folder-select = Sélectionner ce dossier
folder-texts = Légende et description…
folder-open = Ouvrir dans le gestionnaire de fichiers
folder-refresh = Actualiser les miniatures
folder-refresh-hint = Refaire les miniatures de ce dossier à partir des fichiers
folder-refreshing = Les miniatures de { $name } sont refaites.
folder-move = Déplacer vers…
folder-remove = Retirer de la bibliothèque
folder-remove-hint = Les fichiers et vos notes sur eux ne sont pas touchés.
removed-folder = { $path } a été retiré de la bibliothèque. Ses fichiers et vos notes sur eux sont intacts.
dialog-folder-texts = Légende et description
folder-caption-label = Légende (une ligne, sous le nom du dossier) :
folder-description-label = Description (au-dessus des photos du dossier) :
dialog-rename-picture = Renommer la photo
dialog-rename-folder = Renommer le dossier
rename-label = Nouveau nom :
rename-keeps-ext = L'extension .{ $ext } est conservée.
rename-button = Renommer
dialog-move = Déplacer vers un dossier
move-pictures-into = { $n ->
    [one] Déplacer { $name } dans :
   *[other] Déplacer les { $count } photos dans :
}
move-folder-into = Déplacer le dossier { $name } dans :
move-filter = Filtrer les dossiers
move-other = Autre dossier…
move-none = Aucun autre dossier de la bibliothèque ne correspond.
files-renamed = { $from } renommé en { $to }.
folder-trash = Mettre le dossier à la corbeille…
trash-folder-question = { $n ->
    [one] Mettre à la corbeille le dossier { $name } et tout ce qu'il contient (1 photo, { $size }) ?
   *[other] Mettre à la corbeille le dossier { $name } et tout ce qu'il contient ({ $count } photos, { $size }) ?
}
dialog-delete-forever = Supprimer définitivement ?
delete-forever-question = { $n ->
    [one] Cet élément n'a pas pu aller à la corbeille (son disque n'en a pas, par exemple un lecteur réseau). Le supprimer définitivement ? Il ne pourra pas être récupéré.
   *[other] Ces { $n } éléments n'ont pas pu aller à la corbeille (leur disque n'en a pas, par exemple un lecteur réseau). Les supprimer définitivement ? Ils ne pourront pas être récupérés.
}
delete-forever-button = Supprimer définitivement
delete-forever-keep = Les garder
task-move-across = { $n ->
    [one] Déplacement de { $n } élément vers un autre disque
   *[other] Déplacement de { $n } éléments vers un autre disque
}
task-trash-folder = Mise à la corbeille de { $name }
task-delete = { $n ->
    [one] Suppression de { $n } élément
   *[other] Suppression de { $n } éléments
}
moved-across = { $n ->
    [one] { $n } élément déplacé vers un autre disque.
   *[other] { $n } éléments déplacés vers un autre disque.
}
fail-move = Impossible de déplacer les fichiers : erreur inattendue.
fail-delete = Impossible de supprimer les fichiers : erreur inattendue.
files-moved = { $n ->
    [one] { $name } déplacé dans { $folder }.
   *[other] { $count } photos déplacées dans { $folder }.
}
files-more-problems = …et { $n } de plus.
trash-question-chosen = { $n ->
    [one] Mettre cette photo ({ $size }) à la corbeille ?
   *[other] Mettre ces { $count } photos ({ $size }) à la corbeille ?
}

## Names of looks, effects and edit steps (src/labels.rs)

look-vivid = Éclatant
look-vivid-tip = Couleurs riches et saturées de film diapositive, avec des noirs profonds
look-soft-film = Film doux
look-soft-film-tip = Film portrait délicat : contraste doux, chaud et flatteur pour la peau
look-polaroid = Instantané
look-polaroid-tip = Tirage d'appareil instantané passé : noirs relevés, hautes lumières chaudes, ombres froides
look-cross-process = Cross-processing
look-cross-process-tip = Hautes lumières jaunes, ombres bleu-vert et contraste marqué
look-lomo = Lomo
look-lomo-tip = Rendu saturé d'appareil jouet, aux coins sombres
look-matte = Mat
look-matte-tip = Noirs plats et délavés, couleurs atténuées
look-teal-orange = Bleu-vert et orange
look-teal-orange-tip = Étalonnage cinéma : ombres bleu-vert, peau et hautes lumières chaudes
look-high-key = High key
look-high-key-tip = Lumineux et aéré, aux ombres ouvertes
look-cool = Froid
look-cool-tip = Une dominante plus froide, plus bleue
look-warm = Chaud
look-warm-tip = Une dominante plus chaude, dorée
look-bw = N & B
look-bw-tip = Noir et blanc classique
look-dramatic-bw = N & B dramatique
look-dramatic-bw-tip = Noir et blanc avec un filtre rouge : ciels sombres, fort contraste local
look-sepia = Sépia
look-sepia-tip = Ton brun de photo ancienne
look-soft-focus = Flou artistique
look-soft-focus-tip = Centre net, bords doux et rêveurs
look-glow = Halo lumineux
look-glow-tip = Un doux halo lumineux
look-film-grain = Grain de film
look-film-grain-tip = Grain façon pellicule
look-focal-bw = N & B focal
look-focal-bw-tip = Couleur au centre, noir et blanc autour
effect-sharpen = Netteté
effect-sepia = Sépia
effect-bw = N & B
effect-warmify = Réchauffer
effect-film-grain = Grain de film
effect-tint = Teinte
effect-saturation = Saturation
effect-soft-focus = Flou artistique
effect-glow = Halo lumineux
effect-filtered-bw = N & B filtré
effect-focal-bw = N & B focal
effect-graduated-tint = Teinte dégradée
op-rotate-right = Pivoter à droite
op-rotate-left = Pivoter à gauche
op-rotate-half = Pivoter de 180°
op-mirror-horizontal = Miroir horizontal
op-mirror-vertical = Miroir vertical
op-crop = Recadrer
op-straighten = Redresser { $angle }°
op-perspective-v = Perspective, verticale { $v }
op-perspective-h = Perspective, horizontale { $h }
op-perspective-both = Perspective { $v } / { $h }
op-redeye = Yeux rouges
op-lucky = Correction auto (chance)
op-auto-contrast = Contraste auto
op-auto-color = Couleur auto
op-tuning = Réglage
op-look = { $look } { $amount } %
op-adjust = Ajustement
op-adjust-parts = Ajustement : { $parts }
adj-wb = balance des blancs
adj-exposure = exposition
adj-highlights = hautes lumières
adj-shadows = ombres
adj-blacks = noirs
adj-contrast = contraste
adj-saturation = saturation
adj-vibrance = éclat
adj-clarity = clarté
adj-sharpen = netteté
adj-noise = réduction du bruit
decor-vignette-light = Vignettage clair
decor-vignette = Vignettage
decor-instant = Cadre d'instantané
decor-border = Bordure
decor-shadow = Ombre portée
decor-rounded = Coins arrondis
decor-text = Texte « { $text } »
wb-as-shot = Tel quel
wb-daylight = Lumière du jour
wb-cloudy = Nuageux
wb-shade = Ombre
wb-tungsten = Tungstène
wb-fluorescent = Fluorescent
wb-flash = Flash
wb-custom = Personnalisé
wb-auto = Auto
gallery-theme-paper = Papier
gallery-theme-night = Nuit
gallery-theme-museum = Musée
gallery-theme-darkroom = Chambre noire
gallery-theme-instant = Instantanés
gallery-theme-ocean = Océan
gallery-theme-vintage = Rétro
gallery-theme-blossom = Pétales
gallery-layout-grid = Grille carrée
gallery-layout-masonry = Colonnes
gallery-layout-rows = Rangées
crop-free = Libre
crop-original = Forme d'origine
crop-square = Carré
crop-4-3 = 4 × 3
crop-3-2 = 3 × 2 (tirage 10 × 15)
crop-16-9 = 16 × 9 (écran large)

## Editor (src/edit_view.rs)

edit-slider-hint =
    { $tip }
    Double-clic pour réinitialiser
edit-loading = La photo est encore en cours de chargement.
edit-straightened = Redressée de { $angle }°.
edit-straightened-perspective = Redressée de { $angle }°, perspective corrigée ({ $vertical }).
edit-already-level = Cette photo semble déjà droite.
edit-no-horizon = Aucun horizon ni aucune ligne verticale nette trouvés pour redresser.
edit-histogram = Histogramme et infos de l'appareil
edit-hist-luma = Gris
edit-hist-luma-hint = Luminosité des pixels
edit-hist-rgb = RVB
edit-hist-rgb-hint = Canaux rouge, vert et bleu
edit-unknown-camera = Appareil inconnu
edit-35mm = (équivalent 35 mm : { $mm } mm)
edit-focal = Focale : { $mm } mm
edit-iso = ISO : { $iso }
edit-no-camera = Aucune information d'appareil dans cette photo
edit-clip-shadows = ombres { $pct } %
edit-clip-highlights = hautes lumières { $pct } %
edit-clipped = Écrêtage : { $parts }
edit-clipped-hint = Part de la photo qui est noir pur ou blanc pur
edit-back = Retour à la bibliothèque
edit-info = Infos
edit-info-hint = Propriétés, lieu et mots-clés (I)
edit-side-by-side-hint = Afficher les photos côte à côte
edit-stacked-hint = Afficher une photo au-dessus de l'autre
edit-focus-hint = Changer la photo sur laquelle porte la retouche (là où vont vos modifications)
edit-compare = Comparer
edit-compare-hint = Cette photo à côté d'une autre, côte à côte
edit-original = Original
edit-original-hint = Maintenir pour voir la photo sans vos retouches (ou maintenir O)
edit-slideshow = Diaporama
edit-fullscreen-hint = Plein écran (F11) : à partir de cette photo, l'une après l'autre, avec de la musique
edit-next = Photo suivante (→)
edit-previous = Photo précédente (←)
edit-position = { $n } sur { $total }
edit-tab-edit = Retouche
edit-tab-presets = Préréglages
edit-tab-effects = Effets
edit-undo = Annuler
edit-undo-hint = Annuler la dernière modification (Ctrl+Z)
edit-redo = Rétablir
edit-list = Retouches de cette photo :
edit-list-none = (aucune — c'est l'original)
edit-step-hint =
    { $label }
    Cliquez pour la modifier
edit-step-remove = Retirer cette retouche
edit-list-resize = Faites glisser vers le haut ou le bas pour agrandir ou réduire la liste
edit-copy-hint = Copier ces retouches pour les coller sur d'autres photos (Ctrl+Maj+C)
edit-paste-n = Coller { $n }
edit-paste-hint = Ajouter les retouches copiées à cette photo (Ctrl+Maj+V)
edit-basic = Basique
edit-advanced = Avancé
edit-wb-help = Cliquez sur un élément de la photo qui devrait être gris neutre ou blanc.
edit-crop-help = Faites glisser les bords ou les coins du cadre, glissez à l'intérieur pour le déplacer, ou tracez un nouveau cadre. Entrée applique.
edit-crop-shape = Forme
edit-crop-orientation = Orientation
edit-landscape = Paysage
edit-landscape-hint = Plus large que haut
edit-portrait = Portrait
edit-portrait-hint = Plus haut que large
edit-apply = Appliquer
edit-remove-crop = Retirer le recadrage
edit-remove-crop-hint = Afficher de nouveau toute la photo
edit-redeye-help = Tracez un cadre autour des yeux rouges. Seules les pupilles rouges à l'intérieur du cadre sont assombries.
edit-straighten-title = Redresser
edit-straighten-help = Déplacez le curseur jusqu'à ce que l'horizon soit aligné sur la grille.
edit-oneclick = Corrections en un clic
edit-lucky = Je me sens chanceux
edit-lucky-hint = Exposition, balance des blancs, point noir et un peu d'éclat, tout à la fois (puis affinez-les dans Avancé)
edit-auto-exposure = Exposition auto
edit-auto-exposure-hint = Éclaircir ou assombrir pour une exposition équilibrée
edit-auto-colour = Couleur auto
edit-auto-colour-hint = Balance des blancs auto : supprimer une dominante de couleur
edit-auto-contrast = Contraste auto
edit-auto-contrast-hint = Étirer les tons les plus sombres et les plus clairs
edit-auto-straighten = Redressement auto
edit-auto-straighten-hint = Redresser un horizon ou des verticales penchés
edit-tools = Outils
edit-pick-neutral = Point neutre
edit-pick-neutral-hint = Cliquez sur un élément gris pour régler la balance des blancs
edit-sec-wb = BALANCE DES BLANCS
edit-sec-light = LUMIÈRE
edit-sec-colour = COULEUR
edit-sec-detail = DÉTAIL
edit-sec-geometry = GÉOMÉTRIE
edit-wb-pick = Cibler
edit-wb-pick-hint = Cliquez sur un élément gris de la photo
edit-s-temperature = Température
edit-s-temperature-tip = Plus bleu (à gauche) ou plus chaud (à droite)
edit-s-tint = Teinte
edit-s-tint-tip = Plus vert (à gauche) ou plus magenta (à droite)
edit-s-exposure = Exposition
edit-s-exposure-tip = Luminosité globale, en diaphragmes
edit-s-highlights = Hautes lumières
edit-s-highlights-tip = Zones claires : à gauche récupère du détail, à droite éclaircit
edit-s-shadows = Ombres
edit-s-shadows-tip = Zones sombres : à droite les ouvre
edit-s-blacks = Noirs
edit-s-blacks-tip = Point noir : à gauche approfondit, à droite relève
edit-s-contrast = Contraste
edit-s-contrast-tip = Écart entre le sombre et le clair
edit-s-saturation = Saturation
edit-s-saturation-tip = Toutes les couleurs
edit-s-vibrance = Éclat
edit-s-vibrance-tip = Surtout les couleurs ternes ; ménage la peau et les couleurs déjà vives
edit-s-clarity = Clarté
edit-s-clarity-tip = Contraste local dans les tons moyens
edit-s-sharpen = Netteté
edit-s-sharpen-tip = Détails fins plus nets
edit-s-noise = Bruit
edit-s-noise-tip = Réduction du bruit : lisse le grain en gardant les contours
edit-reset-all = Tout réinitialiser
edit-crop-btn = Recadrer…
edit-crop-btn-hint = Choisir la partie de la photo à garder, ou modifier le recadrage
edit-s-straighten-tip = Tourner un peu la photo pour redresser l'horizon (zoome pour masquer les coins)
edit-s-vertical = Vertical
edit-s-vertical-tip = Perspective : à droite élargit le haut, pour redresser les bâtiments qui penchent en arrière quand on photographie d'en bas
edit-s-horizontal = Horizontal
edit-s-horizontal-tip = Perspective : à droite agrandit le côté droit, pour un mur vu en biais
edit-intensity = Intensité
edit-remove-preset = Retirer le préréglage
edit-presets-help = Des rendus pour toute la photo. Cliquez sur l'un d'eux, puis réglez son intensité.
lut-my-presets = Mes préréglages
lut-my-presets-help = Les préréglages créés à partir de fichiers LUT (.cube, ou une image Hald CLUT en .png) apparaissent ici.
lut-apply = Appliquer une LUT…
lut-apply-tip = Appliquer un fichier LUT (.cube ou Hald CLUT .png) à cette image seulement
lut-new = Nouveau préréglage depuis une LUT…
lut-new-tip = Garder un fichier LUT (.cube ou Hald CLUT .png) dans Mes préréglages, pour toutes les images
lut-apply-title = Appliquer une LUT à cette image
lut-new-title = Nouveau préréglage depuis une LUT
lut-filter = Fichiers LUT (.cube, Hald CLUT .png)
lut-preset-added = Préréglage « { $name } » ajouté à Mes préréglages.
lut-preset-removed = Préréglage « { $name } » retiré.
lut-preset-name = Nom
lut-preset-rename = Renommer
lut-preset-remove = Retirer de Mes préréglages
lut-preset-tip = Un préréglage créé à partir d'un fichier LUT. Clic droit pour le renommer ou le retirer.
lut-missing = Le fichier LUT de ce préréglage n'est pas sur cet ordinateur : l'image est affichée sans lui.
lut-no-folder = il n'y a pas de dossier où garder les LUT
lut-too-big = { $file } est trop volumineux pour une LUT.
lut-not-hald = Cette image n'est pas une Hald CLUT.
lut-kind = Seuls les fichiers .cube et les images Hald CLUT (.png) peuvent être lus comme LUT.
lut-unreadable = { $file } ne peut pas être lu comme LUT : { $error }
edit-effects-add = Ajouter sur ou autour de la photo
edit-add-instant = Cadre d'instantané
edit-add-text = Texte
edit-your-text = Votre texte
edit-effects-note = Les effets s'appliquent par-dessus toutes les autres retouches, toujours dans le même ordre : vignettage, coins arrondis, bordure, texte, ombre. Choisissez-en un pour le régler ici.
edit-p-amount = Intensité
edit-p-size = Taille
edit-p-width = Largeur
edit-p-bottom = Bas
edit-p-colour = Couleur
edit-p-darkness = Obscurité
edit-p-background = Fond
edit-p-radius = Rayon
edit-vignette-note = À gauche du milieu, les coins sont éclaircis à la place.
edit-halo = Halo léger (lisible sur toute photo)
edit-font-default = Police intégrée
edit-bold = Gras
edit-italic = Italique
edit-text-box-hint = Faites glisser le texte pour le déplacer ; le coin carré le redimensionne, le coin rond le fait pivoter.
edit-text-level = Remettre le texte droit
edit-remove-effect = Retirer cet effet
edit-caption-hint = Ajoutez une légende !
edit-print-hint = Imprimer cette photo (Ctrl+P)
edit-album = Album
edit-zoom-hint = Zoom (100 % = les pixels réels de la photo)
edit-zoom-slider-hint = Zoom : à gauche = ajusté, au milieu = 1:1, à droite = 400 % (la molette fonctionne aussi ; faites glisser la photo pour zoomer à 100 % et la déplacer)
edit-one-to-one-hint = Taille d'origine (100 %) : un pixel de la photo par pixel d'écran
edit-fit = Ajuster
edit-fit-hint = Ajuster toute la photo à la fenêtre (un double-clic sur une photo zoomée fait pareil)
edit-people = Personnes :
edit-person-remove = Retirer la personne
edit-person-add = ajouter une personne
edit-compare-none = Aucune autre photo dans ce dossier
edit-compare-selected = Sélectionnée
edit-compare-swap-hint = Cliquez pour retoucher plutôt cette photo
edit-view-loading = Chargement…
edit-sharpening = Netteté en cours…
edit-zoom-label = Zoom { $pct } %
edit-unreadable = Cette photo est illisible.
edit-full-unreadable = La photo complète est illisible.
edit-full-loading = Chargement de la photo complète…
edit-draw-box = Faites glisser sur la photo pour tracer un cadre
edit-click-neutral = Cliquez sur un élément qui devrait être gris ou blanc
edit-wb-title = Balance des blancs

## Info panel, search, slideshow bar

info-hide-hint = Masquer ce panneau (I)
info-properties = Propriétés
info-camera = Appareil
info-lens = Objectif
info-taken = Prise le
info-file-date = { $date } (date du fichier)
info-size = Taille
info-megapixels = { $w } × { $h } ({ $mp } Mpx)
info-file = Fichier
info-focal = Focale
info-focal-35 = { $f } mm (35 mm : { $e } mm)
info-aperture = Ouverture
info-exposure = Exposition
info-folder = Dossier
info-sample = Photo d'exemple intégrée
info-edits = Retouches
info-no-exif = Aucune information d'appareil (EXIF) dans cette photo.
info-exif = EXIF détaillées
info-flash = Flash
info-bias = Correction d'exposition
info-program = Programme
info-metering = Mesure
info-distance = Distance
info-colour-space = Espace colorimétrique
info-gps = Position GPS
info-digitized = Numérisée
info-modified = Modifiée
info-software = Logiciel
info-preview = Aperçu de l'appareil
info-preview-hint = { $w } × { $h } pixels, stocké dans le fichier
info-all-exif = Toutes les données EXIF ({ $n } entrées)
info-location = Lieu
info-set-in-app = Défini dans AlbumCraft
info-from-gps = Depuis le GPS de l'appareil
info-modify = Modifier…
info-modify-hint = Déplacer l'épingle, renommer le lieu ou le supprimer
info-show-map-hint = Ouvrir Lieux sur cette photo
info-no-location = Aucun lieu pour l'instant.
info-set-location-hint = Trouver le lieu ou cliquer dessus sur une carte
info-tags = Mots-clés
info-no-tags = Aucun mot-clé pour l'instant.
info-remove-tag = Retirer ce mot-clé
info-add-tag = Ajouter un mot-clé…
info-coords = { $lat }° { $ns }, { $lon }° { $ew }
coord-n = N
coord-s = S
coord-e = E
coord-w = O
info-orient-2 = En miroir
info-orient-3 = À l'envers
info-orient-4 = En miroir, à l'envers
info-orient-5 = En miroir, tournée à gauche
info-orient-6 = Tournée à droite (appareil tenu droit)
info-orient-7 = En miroir, tournée à droite
info-orient-8 = Tournée à gauche (appareil tenu droit)
search-remove-hint = Retirer de la recherche
search-hint = Rechercher mots-clés, lieux, légendes…
search-and = et…
search-clear-hint = Effacer la recherche
search-for = Rechercher « { $text } »
search-kind-tags = Mots-clés
search-like-chip = Comme { $name }
search-looks-like-title = Ressemble à
search-similar-title = Photos semblables
search-still-analysing = (analyse en cours : certaines photos ne sont pas encore classées)
search-show-more = Afficher plus
search-show-more-hint = { $n ->
    [one] Une autre photo correspond moins bien
   *[other] { $count } autres photos correspondent moins bien
}
search-like-no-pack = Pour trouver des photos semblables, téléchargez un pack de recherche dans Paramètres › Fonctions d'IA.
search-failed-because = La recherche intelligente a échoué : { $error }
search-failed = la recherche s'est arrêtée de façon inattendue
search-no-folder = AlbumCraft n'a pas de dossier pour ses données
search-pack-failed = La recherche intelligente n'a pas pu démarrer : { $error }
faces-failed = Impossible de rechercher les visages : { $error }
search-not-analysed = Cette photo n'est pas encore analysée.
music-dialog-title = Musique pour le diaporama
file-dialog-failed = Impossible d’afficher le sélecteur de fichiers : { $error }
filter-music = Musique
ss-previous = Précédente (←)
ss-play-pause = Lecture / pause (Espace)
ss-next = Suivante (→)
ss-seconds = Secondes par photo
ss-interval-off = Désactivé : les photos ne changent qu'avec → ou les boutons (Paramètres, Diaporama)
ss-fade = Fondu
ss-motion = Mouvement
ss-other-music-hint = Choisir un autre fichier de musique
ss-exit-full = Quitter le plein écran (F11 ou Échap)
ss-exit = Quitter (Échap)

## Messages of the window (src/app.rs)

save-failed-prefix = Votre bibliothèque n'a pas pu être enregistrée :
save-failed =
    { $prefix } { $error }
    Vos dernières modifications ne sont pour l'instant que dans cette fenêtre ; AlbumCraft continue d'essayer.
save-ok-again = Votre bibliothèque est de nouveau enregistrée.
lib-unreadable-kept =
    Le fichier de votre bibliothèque n'a pas pu être lu ({ $error }).

    Il a été conservé sous :
    { $backup }

    AlbumCraft a démarré avec une bibliothèque vide. Vos photos elles-mêmes ne sont pas touchées.
lib-unreadable-nosave =
    Le fichier de votre bibliothèque n'a pas pu être lu ({ $error }).

    AlbumCraft a démarré avec une bibliothèque vide et n'enregistrera aucune modification cette fois, pour que le fichier ne soit pas écrasé.
dialog-library = Bibliothèque
crash-title = AlbumCraft s'est fermé de manière inattendue
crash-text =
    AlbumCraft s'est arrêté à cause d'une erreur lors de sa dernière exécution. Les modifications faites dans les toutes dernières secondes peuvent manquer.

    Les détails ont été écrits dans :
    { $log }

    Merci de joindre ce fichier si vous signalez le problème.
picasa-imported =
    { $n ->
        [one] Notes, légendes et retouches importées depuis le fichier .picasa.ini de { $n } dossier.
       *[other] Notes, légendes et retouches importées depuis les fichiers .picasa.ini de { $n } dossiers.
    }
copy-no-edits = Cette photo n'a aucune retouche à copier.
copied-edits =
    { $n ->
        [one] { $n } retouche copiée. Sélectionnez des photos et collez-la (Ctrl+Maj+V).
       *[other] { $n } retouches copiées. Sélectionnez des photos et collez-les (Ctrl+Maj+V).
    }
paste-first = Copiez d'abord les retouches d'une photo (Ctrl+Maj+C).
pasted-edits =
    { $n ->
        [one] Retouches collées sur { $n } photo.
       *[other] Retouches collées sur { $n } photos.
    }
no-pictures-to-show = Il n'y a aucune photo à afficher.
music-error = Pas de musique : { $error }
choose-folder-dialog = Choisissez un dossier de photos
added-to-album =
    { $n ->
        [one] { $n } photo ajoutée à « { $name } ».
       *[other] { $n } photos ajoutées à « { $name } ».
    }
trash-samples = Les photos d'exemple ne peuvent pas être mises à la corbeille.
trash-no-rejects = Aucune photo n'est rejetée. Appuyez sur X pour en rejeter une.
task-trash =
    { $n ->
        [one] Mise de { $n } photo à la corbeille
       *[other] Mise de { $n } photos à la corbeille
    }
task-email =
    { $n ->
        [one] Préparation de { $n } photo pour un e-mail
       *[other] Préparation de { $n } photos pour un e-mail
    }
default-title = Mes photos
gallery-folder-dialog = Créer la galerie web dans…
task-gallery =
    { $n ->
        [one] Création de la galerie web de { $n } photo
       *[other] Création de la galerie web de { $n } photos
    }
movie-save-dialog = Enregistrer le film sous…
filter-mp4 = Vidéo MP4
task-movie = Création du film
scan-truncated = Seules les { $n } premières photos sont affichées : retirez des dossiers de la bibliothèque pour voir les autres.
selection-none = Aucune sélection
selection-one = { $name }     { $date }     { $w }x{ $h } pixels     { $size }
selection-several = { $pictures }     { $a }      { $size } sur le disque
selection-range = { $pictures }     du { $a } au { $b }     { $size } sur le disque

## Collage and contact sheet (src/collage_view.rs)

cstyle-pile = Tas de photos
cstyle-pile-tip = Des photos éparpillées, comme des tirages jetés sur une table
cstyle-mosaic = Mosaïque
cstyle-mosaic-tip = Des photos de tailles différentes remplissent la page
cstyle-frame = Photo centrale
cstyle-frame-tip = Une mosaïque autour d'une grande photo au milieu
cstyle-grid = Grille
cstyle-grid-tip = Des lignes et des colonnes régulières
cstyle-film = Pellicule
cstyle-film-tip = Des photos sur des bandes de pellicule
cstyle-clothesline = Corde à linge
cstyle-clothesline-tip = Des photos instantanées pincées sur des cordes
cstyle-fan = Éventail
cstyle-fan-tip = Étalées comme un jeu de cartes
cstyle-shape = Forme
cstyle-shape-tip = Un cœur, un cercle ou une étoile fait de photos
cstyle-blend = Exposition multiple
cstyle-blend-tip = Les photos vues les unes à travers les autres (idéal avec 2 à 4)
cstyle-sheet = Planche contact
cstyle-sheet-tip = Des pages de petites photos avec un titre et leurs noms de fichier
shape-heart = Cœur
shape-circle = Cercle
shape-star = Étoile
fmt-a4 = A4
fmt-a3 = A3
fmt-letter = Lettre US
fmt-10x15 = 10 x 15 cm
fmt-13x18 = 13 x 18 cm
fmt-20x30 = 20 x 30 cm
fmt-square = Carré
fmt-wide = Écran (16:9)
grad-vertical = De haut en bas
grad-diagonal = Diagonale
grad-radial = Depuis le centre
collage-need-sheet = Sélectionnez d'abord les photos de la planche contact.
collage-need-two = Sélectionnez au moins deux photos pour créer un collage.
collage-unreadable = Cette photo n'a pas pu être lue.
collage-new-layout = Nouvelle disposition
collage-new-layout-hint = Autres positions, rotations et tailles
collage-shuffle = Mélanger
collage-shuffle-hint = Mettre les photos dans un ordre aléatoire
collage-spacing = Espace entre les photos
border-none = Aucune
border-white = Blanche
border-instant = Instantané
collage-frame-text = Texte sur les cadres
cap-none = Aucun
cap-caption = Légende
collage-shadows = Ombres
bg-gradient = Dégradé
bg-picture = Image
collage-to = à
collage-use-selected = Utiliser la photo sélectionnée
collage-use-selected-hint = Cliquez d'abord sur une photo du collage
collage-choose-file = Choisir un fichier…
collage-no-bg = Aucune image choisie pour l'instant
collage-bg-dialog = Image d'arrière-plan
collage-page = Page
collage-size = Taille de l'image
collage-px = { $px } pixels
collage-centre = Mettre au milieu
collage-put-back = Remettre
collage-put-back-hint = Annuler les déplacements de cette photo
collage-leave-out = Exclure
collage-leave-out-hint = Retirer cette photo du collage (Suppr)
collage-title = Titre
collage-no-title = Sans titre
collage-no-subtitle = Pas de deuxième ligne
collage-header = Titre sur la première page
collage-under = Sous chaque photo
collage-date = Date
collage-pictures = Photos
collage-page-numbers = Numéros de page
collage-sending = Envoi de la page { $page } sur { $total } à l'imprimante…
collage-count-pages =
    { $pictures }, { $pages ->
        [one] { $pages } page
       *[other] { $pages } pages
    }
collage-no-printer = Aucune imprimante disponible
collage-save-pdf = Enregistrer en PDF…
collage-save-picture = Enregistrer l'image…
collage-save-picture-hint = Enregistrer le collage en image JPEG ou PNG
collage-file-sheet = Planche contact
collage-file-collage = Collage
collage-save-pdf-title = Enregistrer en PDF
collage-save-picture-title = Enregistrer le collage en image
filter-pdf = Document PDF
filter-jpeg = Image JPEG
filter-png = Image PNG
collage-saving-sheet = Enregistrement de la planche contact…
collage-saving = Enregistrement du collage…
task-save-collage = Enregistrement du collage
collage-printed =
    { $n ->
        [one] { $n } page envoyée à { $printer }.
       *[other] { $n } pages envoyées à { $printer }.
    }
collage-print-failed = L'impression ne s'est pas terminée : { $error }
collage-hint-swap = Faites glisser une photo sur une autre pour les échanger. Cliquez sur une photo pour la sélectionner (Suppr l'exclut).
collage-hint-free = Faites glisser une photo pour la déplacer, faites défiler dessus pour la faire tourner. Cliquez sur une photo pour la sélectionner (Suppr l'exclut).
collage-page-of = Page { $page } sur { $total }

## Places map (src/map_view.rs)

map-search-still = Recherche des positions GPS de vos photos en cours : réessayez dans un instant.
map-none-located =
    { $n ->
        [one] Cette photo n'a pas encore de lieu. Sélectionnez-la et cliquez sur { $icon } (Définir le lieu) dans la barre de sélection pour la placer.
       *[other] Aucune de ces { $n } photos n'a encore de lieu. Sélectionnez-les et cliquez sur { $icon } (Définir le lieu) dans la barre de sélection pour les placer.
    }
map-location-set =
    { $n ->
        [one] Lieu défini pour { $n } photo.
       *[other] Lieu défini pour { $n } photos.
    }
map-location-removed =
    { $n ->
        [one] Lieu retiré de { $n } photo.
       *[other] Lieu retiré de { $n } photos.
    }
map-nothing-online = Rien trouvé en ligne.
map-set-location = Définir le lieu
map-sub-scope =
    { $n } sur { $total ->
        [one] { $total } photo
       *[other] { $total } photos
    } avec un lieu
map-sub-indexing = { $n } avec un lieu · recherche des positions GPS…
map-sub-all =
    { $n ->
        [one] { $n } photo avec un lieu
       *[other] { $n } photos avec un lieu
    }
map-title-scope = Lieux · { $title }
map-show-whole = Afficher toute la bibliothèque
map-online = Carte en ligne
map-builtin = Carte intégrée
map-online-tip = OpenStreetMap est affiché. Cliquez pour utiliser seulement la carte intégrée (aucune connexion à Internet).
map-builtin-tip = La carte du monde intégrée est affichée. Cliquez pour afficher les cartes détaillées d'OpenStreetMap (télécharge des images de carte depuis Internet).
map-show-all = Tout afficher
map-show-all-hint = Zoomer pour montrer toutes les photos sur la carte
map-search-online-hint = Rechercher un lieu ou une adresse
map-search-builtin-hint = Rechercher une ville ou des coordonnées
map-no-city-builtin = Aucune ville de ce nom dans la liste intégrée.
map-no-city-hint = Aucune ville de ce nom. Essayez des coordonnées, comme 44,84, -0,58.
map-cities = VILLES
map-cities-builtin = VILLES (LISTE INTÉGRÉE)
map-searching = Recherche en ligne…
map-places-osm = LIEUX ET ADRESSES (OPENSTREETMAP)
map-search-addresses = Rechercher des adresses en ligne   (Entrée)
map-where = Où ont-elles été prises ?
map-where-help = Recherchez un lieu ci-dessus, ou cliquez sur la carte pour poser une épingle. Vous pourrez ensuite la faire glisser.
map-name-hint = Nom du lieu (facultatif)
map-drag-pin = Faites glisser l'épingle pour l'ajuster.
map-drag-pin-offline = Faites glisser l'épingle pour l'ajuster. Les cartes en ligne montrent les rues.
map-set-n =
    { $n ->
        [one] Définir le lieu de { $n } photo
       *[other] Définir le lieu de { $n } photos
    }
map-remove-location = Retirer le lieu
map-remove-location-hint = Ces photos n'auront aucun lieu, même si l'appareil en avait enregistré un (les fichiers ne sont pas modifiés)
map-close-hint = Fermer (Échap)
map-change-location = Modifier le lieu…
map-select-in-library = Sélectionner dans la bibliothèque
map-select-in-library-hint = Sélectionner ces photos dans la bibliothèque
map-show-hint = Afficher sur la carte
map-preparing = Préparation de la carte…
map-hover = { $pictures } · { $place }
map-credit-builtin = Carte intégrée : Natural Earth · GeoNames
map-problem = { $problem }. La carte intégrée est affichée.
map-empty-indexing = Recherche des positions GPS de vos photos…
map-empty =
    Aucune photo avec un lieu pour l'instant.

    Les photos des téléphones et des appareils GPS apparaissent ici toutes seules. Pour placer les autres, sélectionnez-les et cliquez sur { $icon } (Définir le lieu) dans la barre de sélection.

## Import (src/import_view.rs)

import-subtitle = Copier des photos dans votre bibliothèque
import-from = Depuis
import-choose = Choisir…
import-refresh-hint = Chercher à nouveau les cartes et les disques, et relire le dossier
import-hide-dups = Masquer les { $n } déjà dans la bibliothèque
import-dups-hint = Photos au même contenu qu'une photo de votre bibliothèque, même sous un autre nom
import-uncheck-all = Tout décocher
import-check-all = Tout cocher
import-copy-into = Copier dans
import-another-folder = Un autre dossier…
import-name-hint = Nom du nouveau dossier, p. ex. Été en Espagne
import-checked = { $chosen } sur { $shown } cochées. Rien n'est écrasé ; les originaux ne sont pas modifiés.
import-go =
    { $n ->
        [one] Importer { $n } photo
       *[other] Importer { $n } photos
    }
import-dest-dialog = Placer le nouveau dossier dans…
import-from-dialog = Importer des photos depuis…
import-pick-dest = Choisissez où placer le nouveau dossier.
import-running = Une importation est encore en cours : attendez qu'elle se termine (voir la barre d'état).
import-started =
    { $n ->
        [one] Importation de { $n } photo dans { $path }…
       *[other] Importation de { $n } photos dans { $path }…
    }
import-listing-in = Recherche des photos dans { $from }…
import-none-in = Aucune photo dans { $path }.
import-choose-another = Choisir un autre dossier…
import-heading = Importer depuis une carte mémoire, un appareil photo ou un dossier
import-copy-note = Les photos sont copiées dans un nouveau dossier de votre bibliothèque. Les originaux ne sont pas modifiés.
import-no-cards = Aucune carte mémoire ni aucun appareil photo trouvé. Branchez-en un et cliquez sur { $icon } ci-dessus.
import-instead = Pour afficher des photos là où elles sont déjà, sans les copier :
import-add-instead = ajoutez plutôt un dossier à la bibliothèque
import-all-dups =
    { $n ->
        [one] La photo est déjà dans votre bibliothèque.
       *[other] Les { $n } photos sont toutes déjà dans votre bibliothèque.
    }
import-show-anyway = Les afficher quand même
import-truncated = Seules les { $n } premières photos sont listées.
import-group-hint = Cocher ou décocher tout ce groupe
import-in-library = Dans la bibliothèque
import-click-preview = Cliquez sur une photo pour la voir ici
import-this = Importer cette photo
import-this-hint = Espace
import-already = déjà dans votre bibliothèque

## Print (src/print_view.rs)

print-select-first = Sélectionnez d'abord les photos que vous voulez imprimer.
print-page-layout = Mise en page
print-layout-full = Pleine page
print-size-add = Ajouter un format…
print-size-usual = Formats courants
print-size-own = Ou le vôtre :
print-size-add-own = Ajouter ce format
print-size-remove = Retirer ce format
print-size-too-large = Plus grand que le papier : imprimé aussi grand que possible.
print-shrink = Réduire pour ajuster
print-shrink-hint = La photo entière est imprimée, avec du blanc là où les formes diffèrent
print-crop = Rogner pour ajuster
print-crop-hint = La photo remplit le format d'impression ; les bords qui dépassent sont coupés
print-options = Options de bordure et de texte
print-border = Bordure
print-no-border = Pas de bordure
print-thin-line = Fin trait noir
print-white-border = Bordure blanche
print-text-under = Texte sous chaque photo
print-no-text = Pas de texte
print-printer = Imprimante
print-no-printer-found = Aucune imprimante trouvée
print-setup = Réglages de l'imprimante…
print-setup-hint = Format du papier, orientation et réglages propres à l'imprimante
print-paper = Papier
print-default = Par défaut de l'imprimante
print-no-answer = Aucune imprimante n'a répondu — une page A4 est affichée
print-paper-describe = { $dpi } ppp, { $w } x { $h } po ({ $orientation })
print-copies = Copies par photo
print-copies-n =
    { $n ->
        [one] { $n } copie
       *[other] { $n } copies
    }
print-counts =
    { $pictures }, { $prints ->
        [one] { $prints } tirage
       *[other] { $prints } tirages
    }
print-cancel = Annuler  { $icon }
print-go = Imprimer  { $icon }
print-review = Vérifier
print-review-hint = Vérifier que chaque photo a assez de pixels pour sa taille d'impression
print-none-left = Il ne reste aucune photo à imprimer.
print-job-printed =
    { $n ->
        [one] { $n } page envoyée à { $printer }.
       *[other] { $n } pages envoyées à { $printer }.
    }
print-preview = Aperçu
print-ready = Toutes vos photos sont prêtes à être imprimées.
print-too-small = Certaines de vos photos sont trop petites pour être bien imprimées.  Vous pouvez retirer ces photos, les imprimer quand même, ou annuler et changer le format d'impression.
print-quality-best = Qualité optimale ({ $ppi } pixels/pouce)
print-quality-good = Bonne qualité ({ $ppi } pixels/pouce)
print-quality-bad = Mauvaise qualité ({ $ppi } pixels/pouce)

## Results of background work (src/backend.rs)

backend-no-data-dir = Aucun dossier pour les données de l'application n'a été trouvé.
backend-cache-fail = Le cache n'a pas pu être vidé ({ $error })
backend-save-both = Un autre AlbumCraft avait modifié les mêmes notes. Les vôtres sont enregistrées ; la bibliothèque telle que l'autre l'a laissée est gardée dans { $path }
fail-export = Exportation impossible : erreur inattendue.
fail-trash = Impossible de mettre les photos à la corbeille : erreur inattendue.
fail-email = Impossible de préparer l'e-mail : erreur inattendue.
fail-gallery = Impossible de créer la galerie web : erreur inattendue.
fail-movie = Impossible de créer le film : erreur inattendue
fail-collage = Impossible d'enregistrer le collage : erreur inattendue.
fail-download = Le téléchargement s'est arrêté : erreur inattendue.
analysis-no-data-dir = Aucun dossier pour les données de l'application n'a été trouvé.
analysis-stopped = L'analyse des photos a été arrêtée : elle a échoué { $n } fois de suite ({ $error }). Elle sera tentée à nouveau au prochain démarrage d'AlbumCraft.
pack-nothing-downloaded = Rien n'a été téléchargé : { $error }.
pack-downloaded = { $pack } est téléchargé ({ $size }).
pack-download-stopped = Le téléchargement de { $pack } a été arrêté. Le relancer reprend là où il en était.
pack-download-failed = { $pack } n'a pas pu être téléchargé. { $error }
export-nothing = Rien n'a été exporté : { $error }.
export-result =
    { $ok } sur { $total ->
        [one] { $total } photo exportée
       *[other] { $total } photos exportées
    } vers { $path }
export-stopped = L'exportation a été arrêtée avant la fin.
export-failed-list = Non exportées :
export-more = … et { $n } autres
gallery-ready =
    La galerie web est prête :
    { $path }
gallery-left-out =
    { $n ->
        [one] { $n } photo n'a pas pu être lue et a été laissée de côté.
       *[other] { $n } photos n'ont pas pu être lues et ont été laissées de côté.
    }
gallery-stopped = La galerie web n'a pas été créée : arrêt demandé.
gallery-failed = Impossible de créer la galerie web : { $error }
movie-ready =
    Le film est prêt :
    { $path }
movie-stopped = Le film n'a pas été créé : arrêt demandé.
movie-symlink = La destination { $path } est un lien symbolique. Choisissez un autre fichier.
movie-adjusted-exists = Avec .mp4, le fichier { $path } existe déjà. Sélectionnez ce fichier .mp4 pour confirmer son remplacement, ou choisissez un autre nom.
movie-failed = Impossible de créer le film : { $error }
collage-saved-many =
    { $n } images enregistrées, la première est :
    { $path }
collage-saved =
    Enregistré :
    { $path }
collage-save-failed = Impossible d'enregistrer le collage : { $error }
import-unexpected = L'importation s'est arrêtée de manière inattendue.
import-summary =
    { $n ->
        [one] { $n } photo importée dans { $path }.
       *[other] { $n } photos importées dans { $path }.
    }
import-already-there =
    { $n ->
        [one] { $n } était déjà là.
       *[other] { $n } étaient déjà là.
    }
import-was-stopped = L'importation a été arrêtée avant la fin.
import-failed-count = { $n } n'ont pas pu être copiées :

## Dates, numbers and sizes (applied to the core crate by src/i18n.rs)

locale-months-short = janv., févr., mars, avr., mai, juin, juil., août, sept., oct., nov., déc.
locale-months-long = janvier, février, mars, avril, mai, juin, juillet, août, septembre, octobre, novembre, décembre
locale-date = { $day } { $month } { $year }
locale-decimal = ,
locale-group = { " " }
locale-unit-kb = Ko
locale-unit-mb = Mo
locale-unit-gb = Go

## Messages made by the core crate (src/msg.rs in the core; each has its English at the place that makes it)

import-name-empty = Saisissez un nom pour le nouveau dossier.
import-name-chars = Un nom de dossier ne peut pas contenir / \ : * ? " < > |
import-name-long = Ce nom de dossier est trop long.
import-drive = Disque { $letter } :
import-mkdir-fail = Le dossier { $path } n'a pas pu être créé : { $error }
import-too-many = trop de fichiers portent ce nom
import-appeared = un fichier de ce nom est apparu pendant la copie
export-logo-bad = le logo { $path } est illisible ({ $error })
export-unreadable = la photo n'a pas pu être lue
gallery-too-many = trop de galeries portent ce nom ici
gallery-none-read = aucune des photos n'a pu être lue
movie-no-pictures = aucune photo
root-already = Ce dossier est déjà dans la bibliothèque.
root-inside = Ce dossier est déjà dans la bibliothèque, dans { $outer }.
root-excluded = Ce dossier est dans { $folder }, qui est exclu de la bibliothèque.
exclude-is-root = C’est un dossier de la bibliothèque : retirez-le plutôt.
exclude-outside = Ce dossier n’est dans aucun dossier de la bibliothèque.
tag-empty-name = Un mot-clé a besoin d'un nom.
tag-no-comma = Un mot-clé ne peut pas contenir de virgule.
tag-not-found = Il n'y a pas de mot-clé { $tag }.
tag-into-own-child = { $tag } est rangé sous { $from } : sortez-le d'abord.
tag-under-itself = Un mot-clé ne peut pas être rangé sous lui-même ni sous un mot-clé rangé sous lui.
tag-exists = Le mot-clé { $tag } existe déjà.
library-folder-unreachable = le dossier de la bibliothèque, { $folder }, est inaccessible
library-not-a-folder = { $folder } n'est pas un dossier.
library-none-there = Il n'y a pas de bibliothèque dans { $path }.
library-changed-unusable = { $path } a été modifié par un autre programme et n'est plus lisible : il n'a pas été écrasé.
exclude-already = Ce dossier est déjà exclu.
name-empty = Tapez un nom.
name-bad-char = Un nom ne peut pas contenir { $char }.
name-dot = Un nom ne peut pas finir par un point.
name-long = Ce nom est trop long.
move-no-parent = { $path } n'a pas de dossier.
move-no-name = { $path } n'a pas de nom.
move-sample = Les photos d'exemple ne peuvent être ni déplacées ni renommées.
move-missing = { $path } n'est plus là.
move-into-itself = Un dossier ne peut pas être déplacé dans lui-même.
move-no-folder = Le dossier { $path } n'existe pas.
move-taken = { $name } existe déjà à cet endroit.
move-failed = Impossible de déplacer { $path } : { $error }
move-outside = { $path } n'est pas dans la bibliothèque : choisissez un dossier à l'intérieur d'un dossier de la bibliothèque.
move-stopped = Arrêté : { $path } n'a pas été déplacé.
move-original-left = { $to } a été copié, mais l'original { $path } n'a pas pu être supprimé ({ $error }) : les deux sont là maintenant.
deleted-for-good = { $n ->
    [one] { $n } élément supprimé définitivement.
   *[other] { $n } éléments supprimés définitivement.
}
deleted-stopped = Arrêté avant la fin.
online-tile-bad = une tuile de carte n'a pas pu être lue : { $error }
online-map-down = Carte en ligne inaccessible ({ $error })
online-search-down = La recherche en ligne est inaccessible ({ $error }).
online-search-odd = Réponse inattendue de la recherche en ligne : { $error }
collage-nothing = il n'y a rien à enregistrer
collage-extension = enregistrez en .pdf, .png ou .jpg
collage-page-fail = une page n'a pas pu être dessinée
geo-near = Près de { $name }
mail-no-pictures = aucune photo à joindre
mail-copies-fail = Impossible de faire les copies pour l'e-mail : { $error }
mail-stopped = L'e-mail n'a pas été préparé : arrêt demandé.
mail-none-read = Impossible de faire les copies pour l'e-mail : aucune des photos n'a pu être lue.
mail-left-out =
    { $n ->
        [one] { $n } photo n'a pas pu être lue et a été laissée de côté.
       *[other] { $n } photos n'ont pas pu être lues et ont été laissées de côté.
    }
mail-opened =
    Un nouveau message avec { $n ->
        [one] { $n } photo
       *[other] { $n } photos
    } est ouvert dans votre logiciel de messagerie.{ $left_out }
mail-asked =
    Votre logiciel de messagerie a reçu la demande d'un nouveau message avec { $n ->
        [one] { $n } photo
       *[other] { $n } photos
    }. Si elles ne sont pas jointes, joignez-les depuis :
    { $path }{ $left_out }
mail-open-fail =
    Impossible d'ouvrir votre logiciel de messagerie ({ $error }).
    Les petites copies de { $n ->
        [one] { $n } photo
       *[other] { $n } photos
    } se trouvent dans :
    { $path }
    Joignez-les à votre message.{ $left_out }
mail-too-many = trop de photos
mail-no-mapi = aucun logiciel de messagerie (mapi32.dll : { $error })
mail-no-attach = le logiciel de messagerie n'accepte pas les pièces jointes (pas de MAPISendMailW)
mail-refused = le logiciel de messagerie a refusé le message (erreur MAPI { $code })
mail-open-mail = impossible d'ouvrir Mail : { $error }
mail-open-mail-short = impossible d'ouvrir Mail
mail-no-xdg = xdg-email (de xdg-utils) n'est pas installé
mail-xdg-fail = impossible de lancer xdg-email : { $error }
gallery-html-lang = fr
gallery-count = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}
gallery-close = Fermer
gallery-prev = Précédente
gallery-next = Suivante
gallery-zoom = Zoomer
sheet-count = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}

# Tag proposals: the built-in vocabulary (core vocabulary.rs). Short tag names, capitalised.
tag-beach = Plage
tag-sea = Mer
tag-coast = Côte
tag-island = Île
tag-harbour = Port
tag-lake = Lac
tag-river = Rivière
tag-waterfall = Cascade
tag-mountain = Montagne
tag-hills = Collines
tag-valley = Vallée
tag-forest = Forêt
tag-countryside = Campagne
tag-field = Champs
tag-vineyard = Vignoble
tag-desert = Désert
tag-glacier = Glacier
tag-volcano = Volcan
tag-cave = Grotte
tag-park = Parc
tag-garden = Jardin
tag-city = Ville
tag-skyline = Panorama urbain
tag-street = Rue
tag-old-town = Vieille ville
tag-village = Village
tag-market = Marché
tag-square = Place
tag-home = À la maison
tag-kitchen = Cuisine
tag-restaurant = Restaurant
tag-cafe = Café
tag-bar = Bar
tag-hotel = Hôtel
tag-office = Bureau
tag-school = École
tag-museum = Musée
tag-stadium = Stade
tag-airport = Aéroport
tag-station = Gare
tag-road = Route
tag-campsite = Camping
tag-farm = Ferme
tag-zoo = Zoo
tag-aquarium = Aquarium
tag-underwater = Sous l'eau
tag-sky = Ciel
tag-architecture = Architecture
tag-church = Église
tag-cathedral = Cathédrale
tag-temple = Temple
tag-mosque = Mosquée
tag-castle = Château fort
tag-palace = Palais
tag-ruins = Ruines
tag-monument = Monument
tag-statue = Statue
tag-tower = Tour
tag-lighthouse = Phare
tag-bridge = Pont
tag-house = Maison
tag-interior = Intérieur
tag-stairs = Escaliers
tag-window = Fenêtre
tag-door = Porte
tag-snow = Neige
tag-ice = Glace
tag-rain = Pluie
tag-fog = Brouillard
tag-storm = Orage
tag-rainbow = Arc-en-ciel
tag-clouds = Nuages
tag-sunset = Coucher de soleil
tag-sunrise = Lever de soleil
tag-night = Nuit
tag-northern-lights = Aurore boréale
tag-stars = Ciel étoilé
tag-moon = Lune
tag-autumn = Automne
tag-spring = Printemps
tag-summer = Été
tag-winter = Hiver
tag-flowers = Fleurs
tag-tree = Arbres
tag-leaves = Feuilles
tag-mushroom = Champignons
tag-rocks = Rochers
tag-sand = Sable
tag-portrait = Portrait
tag-selfie = Selfie
tag-group = Photo de groupe
tag-family = Famille
tag-couple = Couple
tag-baby = Bébé
tag-children = Enfants
tag-friends = Amis
tag-crowd = Foule
tag-wedding = Mariage
tag-birthday = Anniversaire
tag-christmas = Noël
tag-easter = Pâques
tag-halloween = Halloween
tag-new-year = Nouvel An
tag-fireworks = Feu d'artifice
tag-party = Fête
tag-concert = Concert
tag-festival = Festival
tag-parade = Défilé
tag-graduation = Remise de diplômes
tag-picnic = Pique-nique
tag-barbecue = Barbecue
tag-dinner = Dîner
tag-ceremony = Cérémonie
tag-performance = Spectacle
tag-dance = Danse
tag-travel = Voyage
tag-hiking = Randonnée
tag-climbing = Escalade
tag-skiing = Ski
tag-snowboard = Snowboard
tag-sailing = Voile
tag-surfing = Surf
tag-swimming = Natation
tag-diving = Plongée
tag-kayak = Kayak
tag-fishing = Pêche
tag-cycling = Vélo
tag-running = Course à pied
tag-football = Football
tag-tennis = Tennis
tag-golf = Golf
tag-basketball = Basket
tag-horse-riding = Équitation
tag-sport = Sport
tag-camping = Camping sauvage
tag-gardening = Jardinage
tag-cooking = Cuisiner
tag-reading = Lecture
tag-music = Musique
tag-games = Jeux
tag-sightseeing = Tourisme
tag-road-trip = Road trip
tag-animals = Animaux
tag-dog = Chien
tag-cat = Chat
tag-bird = Oiseau
tag-horse = Cheval
tag-cow = Vaches
tag-sheep = Moutons
tag-goat = Chèvre
tag-pig = Cochon
tag-chicken = Poules
tag-duck = Canards
tag-fish = Poissons
tag-insect = Insectes
tag-butterfly = Papillon
tag-rabbit = Lapin
tag-deer = Cerf
tag-wildlife = Animaux sauvages
tag-whale = Baleine
tag-seal = Phoque
tag-elephant = Éléphant
tag-food = Nourriture
tag-meal = Repas
tag-breakfast = Petit-déjeuner
tag-cake = Gâteau
tag-dessert = Dessert
tag-bread = Pain
tag-fruit = Fruits
tag-vegetables = Légumes
tag-seafood = Fruits de mer
tag-pizza = Pizza
tag-coffee = Tasse de café
tag-wine = Vin
tag-beer = Bière
tag-drinks = Boissons
tag-car = Voiture
tag-vintage-car = Voiture ancienne
tag-motorbike = Moto
tag-bicycle = Bicyclette
tag-bus = Bus
tag-train = Train
tag-tram = Tramway
tag-plane = Avion
tag-boat = Bateau
tag-ship = Navire
tag-truck = Camion
tag-tractor = Tracteur
tag-toys = Jouets
tag-books = Livres
tag-art = Art
tag-street-art = Street art
tag-sculpture = Sculpture
tag-instrument = Instrument de musique
tag-computer = Ordinateur
tag-phone = Téléphone
tag-clock = Horloge
tag-black-and-white = Noir et blanc
tag-macro = Gros plan
tag-aerial = Vue aérienne
tag-panorama = Panorama
tag-landscape = Paysage
tag-silhouette = Silhouette
tag-reflection = Reflet
tag-long-exposure = Pose longue
tag-golden-hour = Heure dorée
tag-backlight = Contre-jour
tag-minimalist = Minimaliste
tag-abstract = Abstrait
tag-vintage = Rétro
tag-lights = Lumières de la ville
tag-screenshot = Capture d'écran
tag-document = Document
tag-receipt = Ticket de caisse
tag-whiteboard = Tableau blanc
tag-map = Carte
tag-sign = Panneau
tag-ticket = Billet

## The check for a newer release and its prompt (src/updates.rs)
update-available = { $app } { $version } est disponible, avec les dernières nouveautés et corrections.
update-versions = v{ $from } vers { $to }
update-by = par { $developer }
update-whats-new = Nouveautés
update-badge = Mise à jour
update-and-restart = Mettre à jour et redémarrer
update-restart = Redémarrer pour mettre à jour
update-save-and-update = Enregistrer et mettre à jour
update-download = Télécharger
update-later = Plus tard
update-dismiss = Ignorer
update-close = Fermer
update-ok = OK
update-check-again = Vérifier à nouveau
update-saving = Enregistrement de votre travail...
update-downloading = Téléchargement et installation de la mise à jour…
update-checking = Recherche de mises à jour…
update-installing = Installation de la mise à jour…
update-ready-windows = Mise à jour prête. Fermez { $app } pour l'installer.
update-ready = La mise à jour est installée. Fermez { $app } pour terminer ; il redémarre tout seul.
update-updated = { $app } a été mis à jour en { $version }.
update-install-failed = La mise à jour n'a pas pu être installée : { $reason }
update-failed = La mise à jour a échoué de façon inattendue.
update-stopped = La mise à jour s'est arrêtée de façon inattendue.
update-check-failed = Impossible de rechercher des mises à jour.
update-all-releases = Toutes les versions sont sur { $url }
update-up-to-date = { $app } { $version } est la dernière version disponible.
update-managed = { $app } { $version } suit la version choisie dans le lanceur et ne se met donc pas à jour lui-même.
update-manual = Ce type d'installation ne peut pas se mettre à jour tout seul. Téléchargez la nouvelle version.
update-start-failed = Impossible de lancer la mise à jour ({ $error })
update-wait-for-work = Attendez la fin du travail en cours (export, import…) ; la mise à jour redémarre l'application.

## Videos (video_view.rs)
# the text the Immich server read in a picture (OCR)
info-text-found = Texte lu
# pictures and albums others share with the account on the Immich server
immich-shared-by = Partagé par { $name }
immich-album-view-only = « { $name } » est partagé avec vous par { $owner } en lecture seule : seule cette personne peut le modifier.
immich-shared-local-hint = Photo de quelqu’un d’autre : seul son propriétaire peut la modifier sur le serveur. Vos notes et retouches restent sur cet ordinateur.
immich-trash-not-yours = { $n } de ces photos sont partagées par quelqu’un d’autre : seul leur propriétaire peut les supprimer.
info-shared-by = Partagé par
info-length = Durée
video-panel = Vidéo
video-details = { $width } × { $height } · { $fps } im/s · { $codec }
video-no-sound = Sans son
video-part = Partie lue
video-plays = De { $from } à { $to }
video-set-start = Début ici
video-set-start-hint = La vidéo commence à l’image affichée ([)
video-set-end = Fin ici
video-set-end-hint = La vidéo s’arrête à l’image affichée (])
video-whole = Lire toute la vidéo
video-thumbnail = Vignette
video-use-frame = Utiliser cette image
video-use-frame-hint = La bibliothèque montre l’image affichée pour cette vidéo
video-default-frame = Image par défaut
video-keys = Espace lit et met en pause, [ et ] fixent le début et la fin, la virgule et le point avancent d’une image, M coupe et remet le son.
video-play = Lire (Espace)
video-pause = Pause (Espace)
video-sound-on = Son
video-sound-off = Muet
video-sound-hint = Couper ou remettre le son (M)
video-unreadable = Cette vidéo ne peut pas être lue.

## Immich server
immich-title = Se connecter à un serveur Immich
immich-intro = AlbumCraft affiche les photos du serveur avec leurs notes, favoris, légendes, étiquettes, personnes et albums. Ce que vous modifiez ici est renvoyé au serveur, et les applications Immich l'affichent aussi.
immich-address = Adresse du serveur
immich-email = E-mail
immich-password = Mot de passe
immich-sign-in = Se connecter
immich-signing-in = Connexion…
immich-bad-address = Cette adresse ne peut pas être utilisée : { $why }
immich-unreachable = Le serveur est injoignable : { $error }
immich-wrong-login = L'e-mail ou le mot de passe est incorrect.
immich-no-password = Ce serveur ne se connecte que par OAuth, ce qu'AlbumCraft ne sait pas encore faire.
immich-too-old = Immich { $version } n'est pas pris en charge : mettez le serveur à jour vers la dernière version d'Immich.
immich-failed = Immich : { $error }
immich-trashed = { $n ->
        [one] 1 photo mise dans la corbeille du serveur.
       *[other] { $n } photos mises dans la corbeille du serveur.
    }
immich-waiting = { $n ->
        [one] 1 modification en attente
       *[other] { $n } modifications en attente
    }
immich-waiting-hint = Des modifications faites ici que le serveur n'a pas encore reçues. Elles sont gardées sur cet ordinateur et envoyées dès que le serveur répond.
immich-refused = Le serveur a refusé une modification ({ $what }) : { $error }
immich-edits-taken = { $n ->
        [one] Un recadrage ou une rotation faits dans Immich ont été repris dans les retouches d'une photo.
       *[other] Des recadrages ou rotations faits dans Immich ont été repris dans les retouches de { $n } photos.
    }
immich-recipe-too-large = les retouches sont trop volumineuses pour être gardées sur le serveur
ctx-publish-edited = Publier la version retouchée dans Immich
ctx-publish-edited-hint = Envoyer la photo telle que retouchée ici, empilée sur l'originale, pour que les applications Immich l'affichent avec toutes ses retouches. Utilise de la place sur le serveur ; publier à nouveau la remplace.
task-publish = { $n ->
        [one] Publication d'une photo retouchée
       *[other] Publication de { $n } photos retouchées
    }
immich-published = { $n ->
        [one] 1 photo retouchée publiée sur le serveur.
       *[other] { $n } photos retouchées publiées sur le serveur.
    }
ctx-send-immich = Envoyer vers Immich
folder-send-immich = Envoyer le dossier vers Immich
ctx-send-immich-hint = Envoyer au serveur Immich les photos qu'il n'a pas encore, avec leurs notes, légendes, étiquettes, retouches et albums. Les fichiers d'ici ne sont pas modifiés.
task-send = { $n ->
        [one] Envoi d'une photo vers Immich
       *[other] Envoi de { $n } photos vers Immich
    }
immich-sent = Envoyées au serveur : { $uploaded }. Déjà présentes : { $already }.
immich-send-was-stopped = Arrêté avant la fin : envoyez à nouveau pour envoyer le reste.
task-copy-from-server = { $n ->
        [one] Copie d'une photo depuis Immich
       *[other] Copie de { $n } photos depuis Immich
    }
drop-to-album = { $n ->
        [one] Mettre 1 photo dans { $name }
       *[other] Mettre { $n } photos dans { $name }
    }
drop-send-immich = { $n ->
        [one] Envoyer 1 photo vers Immich
       *[other] Envoyer { $n } photos vers Immich
    }
drop-copy-here = { $n ->
        [one] Copier 1 photo d'Immich dans { $folder }
       *[other] Copier { $n } photos d'Immich dans { $folder }
    }
immich-copied = Copiées du serveur dans { $folder } : { $copied }. Déjà là : { $already }.
immich-copy-was-stopped = Arrêté avant la fin : copiez à nouveau pour copier le reste.
immich-no-original = l'original n'a pas pu être téléchargé
immich-not-signed-in = Connectez-vous d'abord au serveur Immich.
immich-send-stopped = { $n } non envoyées : { $error }
immich-notes-unreadable = Les notes gardées pour ce serveur sont illisibles ({ $error }) ; elles ont été laissées telles quelles.
immich-not-here = Indisponible pour les photos d'un serveur Immich.
immich-switch-hint = Les photos de { $server }
immich-section = Immich – { $name }
immich-all-pictures = Toutes les photos du serveur
immich-new-album = Nouvel album sur le serveur
immich-sync-now = Lire les changements maintenant
immich-empty = Pas encore de photos sur le serveur.
immich-album-local-left = { $n ->
    [one] 1 photo de cet ordinateur a été laissée de côté : un album du serveur ne contient que ses photos. Envoyez-la d'abord au serveur.
   *[other] { $n } photos de cet ordinateur ont été laissées de côté : un album du serveur ne contient que ses photos. Envoyez-les d'abord au serveur.
}
immich-syncing = Immich : lecture des changements…
immich-up-to-date = Immich : à jour
immich-offline = Immich : hors ligne
immich-signed-out = Immich : déconnecté
immich-reading-tags = Lecture des étiquettes { $done } / { $total }
immich-search-failed = La recherche intelligente du serveur a échoué : { $error }
immich-person-hide-hint = Retirer cette personne de la liste des personnes, aussi sur le serveur (un inconnu). Ses visages restent sur le serveur.
immich-person-from-server = Immich
immich-person-from-server-hint = Visages trouvés et regroupés par le serveur Immich
immich-person-name-empty = Il faut un nom.
immich-person-hidden = une personne masquée
menu-immich-connect = Se connecter à Immich…
menu-immich-sign-out = Se déconnecter d'Immich
menu-immich-show = Afficher les photos du serveur
menu-immich-hide = Masquer les photos du serveur
# XMP (xmp_view.rs, backend.rs, settings_view.rs)
ctx-write-xmp = Écrire les notes en XMP
ctx-write-xmp-hint = Mettre la note, la légende, les tags, les personnes et les retouches dans le XMP des photos, pour les autres logiciels photo
settings-xmp-title = XMP
settings-xmp-intro = À chaque analyse des dossiers, AlbumCraft lit les notes que d'autres logiciels photo gardent en XMP, dans la photo ou dans un fichier annexe à côté. Écrire les notes en XMP, dans le menu d'une photo, y met les notes d'AlbumCraft.
settings-xmp-embedded = Modifier le XMP à l'intérieur des fichiers photo
settings-xmp-embedded-hint = Quand une photo contient déjà du XMP (JPEG, PNG), y écrire les notes. Désactivé : elles vont dans un fichier annexe (photo.jpg.xmp) et le fichier photo n'est pas modifié.
xmp-read = { $n ->
        [one] Notes d'une photo reprises de son XMP
       *[other] Notes de { $n } photos reprises de leur XMP
    }
xmp-read-failures = Impossible de lire le XMP de { $n } images. Les notes de la bibliothèque ont été conservées.
xmp-write-unverified = Le XMP de { $n } images a été écrit, mais les modifications n’ont pas pu être vérifiées. Relancez l’analyse pour vérifier le XMP enregistré.
xmp-task = { $n ->
        [one] Écriture du XMP d'une photo
       *[other] Écriture du XMP de { $n } photos
    }
xmp-result =
    Notes écrites dans le XMP de { $ok } sur { $total ->
        [one] { $total } photo
       *[other] { $total } photos
    } ({ $sidecars } dans des fichiers annexes, { $inside } dans les photos)
xmp-stopped = L'écriture a été arrêtée avant la fin.
xmp-failed-list = Non écrites :
fail-xmp = Impossible d'écrire le XMP : erreur inattendue.
settings-export-notes = Inclure les notes (XMP)
settings-export-notes-hint = La note, la légende, les tags et les personnes, dans le XMP de la copie, pour les autres logiciels photo et les sites web. Le lieu suit le réglage ci-dessus.
export-notes = Notes (XMP)
export-notes-hint = La note, la légende, les tags et les personnes, dans le XMP de la copie.
settings-export-original-colours = Garder l'espace colorimétrique de l'original
export-original-colours = Espace colorimétrique d'origine
export-original-colours-hint = Les copies d'images Display P3 ou Adobe RGB gardent leurs couleurs et leur profil, pour l'impression ou la retouche ailleurs. Décoché : chaque copie est en sRGB, que tous les écrans et sites web affichent correctement. Les copies envoyées par e-mail sont toujours en sRGB.

# folder_dates.rs: a folder's pictures were taken from one date to another
folder-dates = { $first } – { $last }

## Date taken (src/date_view.rs; taken-* are made by the core crate's taken.rs)

ctx-date = Date de prise de vue…
info-date-hint = Modifier la date de prise de vue…
date-title = Date de prise de vue
date-intro = { $n ->
    [one] Quand cette photo a été prise. Le fichier lui-même n'est pas modifié.
   *[other] Quand ces { $n } photos ont été prises. Les fichiers eux-mêmes ne sont pas modifiés.
}
date-mode-set = La même date pour toutes
date-mode-shift = Décaler toutes les dates d'autant (l'horloge de l'appareil était fausse)
date-shift-intro = Saisissez la vraie date et l'heure de { $name } (actuellement { $date }) : les autres sont décalées d'autant.
date-shift-by = Décale chaque photo de { $by }
date-shift-none = aucun changement
date-shift-years = { $n ->
    [one] { $n } an
   *[other] { $n } ans
}
date-shift-days = { $n ->
    [one] { $n } jour
   *[other] { $n } jours
}
date-unknown-parts = Laissez le mois, le jour ou l'heure vides si vous ne les connaissez pas.
date-year = Année
date-month = Mois
date-day = Jour
date-time = Heure
date-time-hint = si connue
date-unknown = Inconnu
date-apply = Définir la date
date-reset = Utiliser la date du fichier
date-reset-hint = Oublier la date définie dans AlbumCraft et reprendre celle du fichier
date-bad-year = Saisissez une année, par exemple 1978.
date-bad-day = Ce jour n'existe pas.
date-bad-time = Écrivez l'heure sous la forme 10:30.
date-shift-needs-day = Pour décaler les dates, il faut le jour exact.
date-changed = { $n ->
    [one] Date modifiée pour 1 photo.
   *[other] Date modifiée pour { $n } photos.
}
date-left-alone = { $left ->
    [one] 1 photo sans date exacte est restée telle quelle.
   *[other] { $left } photos sans date exacte sont restées telles quelles.
}
date-month-year = { $month } { $year }
taken-bad-date = { $text } n'est pas une date (écrivez-la 1978, 1978-07, 1978-07-14 ou 1978-07-14T10:30)
taken-bad-year = l'année doit être entre { $first } et { $last }

# Locations from a GPS track (geotag_view.rs; core geotag.rs)
ctx-geotag = Lieux d'après une trace GPS…
ctx-geotag-hint = Placer les photos le long d'une trace GPX, selon l'heure de chaque prise de vue
geotag-title = Lieux d'après une trace GPS
geotag-intro = { $n ->
    [one] La photo reçoit la position qu'avait la trace GPS au moment de la prise de vue. Le fichier lui-même n'est pas modifié.
   *[other] Chacune de ces { $n } photos reçoit la position qu'avait la trace GPS au moment de la prise de vue. Les fichiers eux-mêmes ne sont pas modifiés.
}
geotag-pick-title = Traces GPX
geotag-filter = Traces GPX
geotag-no-file = Aucune trace choisie.
geotag-pick = Choisir des fichiers GPX…
geotag-reading = Lecture de la trace et des dates des photos…
geotag-read-failed = la trace n'a pas pu être lue
geotag-track-span = { $points ->
    [one] 1 point, le { $from } (heure de cet ordinateur)
   *[other] { $points } points, du { $from } au { $to } (heure de cet ordinateur)
}
geotag-zone = Fuseau horaire des photos
geotag-zone-pictures = Celui des photos, sinon celui de cet ordinateur
geotag-clock = Horloge de l'appareil
geotag-clock-right = Juste
geotag-clock-slow = En retard
geotag-clock-fast = En avance
geotag-by = de
geotag-gap = Au plus
geotag-gap-hint = d'un point de la trace
geotag-replace = Remplacer aussi les lieux que les photos ont déjà
geotag-will-place = { $n ->
    [one] 1 photo sera placée.
   *[other] { $n } photos seront placées.
}
geotag-outside = { $n ->
    [one] 1 prise quand rien n'était enregistré
   *[other] { $n } prises quand rien n'était enregistré
}
geotag-kept = { $n ->
    [one] 1 garde son lieu
   *[other] { $n } gardent leur lieu
}
geotag-no-date = { $n ->
    [one] 1 sans date ni heure
   *[other] { $n } sans date ni heure
}
geotag-best-zone = { $n ->
    [one] En { $zone }, 1 serait placée.
   *[other] En { $zone }, { $n } seraient placées.
}
geotag-use-zone = L'utiliser
geotag-apply = Définir les lieux
geotag-apply-show = Définir et voir sur la carte
geotag-done = { $n ->
    [one] Lieu défini pour 1 photo.
   *[other] Lieu défini pour { $n } photos.
}
geotag-map-title = Placées d'après la trace
geotag-gpx-too-large = { $name } est trop gros pour être une trace GPS
geotag-no-points = la trace n'a aucun point daté

info-persons = Personnes
persons-show-boxes = Afficher les visages sur la photo
persons-no-faces = Aucun visage trouvé sur cette photo.
persons-unnamed = Personne sans nom
persons-add-face = Ajouter un visage
persons-add-face-hint = Tracez un cadre autour d'un visage que le programme n'a pas vu
persons-remove-face = Retirer ce visage
face-added = Visage ajouté
face-removed = Visage retiré

ctx-not-person = Pas { $name }
ctx-not-this-person = Pas cette personne
ctx-not-person-hint = Ces photos ne montrent pas cette personne : les visages sont retirés du groupe et le nom saisi sur ces photos est supprimé
ctx-split-person = En faire une nouvelle personne
ctx-split-person-hint = Pour un groupe qui mélange deux personnes qui se ressemblent : les visages des photos sélectionnées deviennent une personne à part, et les autres visages qui leur correspondent suivent
persons-use-name = Attribuer ce visage à cette personne
dialog-person = Personne
person-name-label = Nom
person-name-empty = Saisissez un nom.
person-name-taken = Une autre personne s'appelle déjà { $name }. Pour n'en faire qu'une, faites glisser l'une sur l'autre dans la barre latérale.
person-edit = Modifier la personne…
person-edit-hint = Nom, légende et description de cette personne
person-remove = Supprimer la personne
person-remove-hint = Retire le nom des photos et sort ses visages de la liste des personnes (ils peuvent être réaffichés depuis la page Personnes)
person-removed = { $name } supprimé(e)
person-removed-unnamed = Personne supprimée
dialog-delete-faces = Supprimer toutes les données des visages
delete-faces-question = Supprimer de cet ordinateur tous les visages trouvés sur vos photos, les groupes et les images de visages enregistrées ? Les noms que vous avez donnés, vos corrections et les noms saisis sur les photos sont conservés. La recherche des visages est désactivée ; vous pourrez la réactiver dans les Paramètres, et les photos seront à nouveau analysées.
delete-faces-yes = Supprimer les données des visages
delete-faces-done = Données des visages supprimées
settings-faces-delete = Supprimer toutes les données des visages…
settings-faces-delete-hint = Supprime de cet ordinateur les visages trouvés, leurs groupes et les images de visages enregistrées ; les noms et les corrections sont conservés
ctx-no-faces = Exclure de la détection des visages
ctx-no-faces-hint = Tableaux, affiches, captures d'écran de jeux : leurs visages ne sont pas recherchés ni montrés avec les personnes
ctx-faces-again = Rechercher à nouveau les visages
ctx-faces-again-hint = Les visages sont de nouveau recherchés ici et montrés avec les personnes
ctx-no-faces-by-folder = Exclu de la détection des visages avec { $folder }
notice-no-faces = Exclu de la détection des visages
notice-faces-again = Les visages sont de nouveau recherchés
settings-faces-excluded = Exclus de la détection des visages
settings-faces-excluded-none = Rien n'est exclu. Faites un clic droit sur des photos ou un dossier pour les exclure (tableaux, captures d'écran de jeux).
settings-faces-excluded-remove-hint = Rechercher à nouveau les visages ici
movie-encode-failed = Le film n'a pas pu être fait : { $error }

## Batch rename
ctx-batch-rename = Renommer les images…
ctx-batch-rename-hint = Rechercher et remplacer du texte dans les noms des images choisies, avec un aperçu
folder-batch-rename = Renommer les images…
batch-rename-title = Renommer les images
batch-rename-intro = { $n ->
    [one] Rechercher du texte dans le nom d'une image et le remplacer. Les fichiers du même nom (un fichier raw et son JPEG) et les fichiers XMP annexes sont renommés avec elle.
   *[other] Rechercher du texte dans les noms de { $count } images et le remplacer. Les fichiers du même nom (un fichier raw et son JPEG) et les fichiers XMP annexes sont renommés avec elles.
}
batch-rename-no-files = Les images d'exemple et celles du serveur ne peuvent pas être renommées.
batch-rename-preset = Préréglage :
batch-rename-preset-none = Aucun préréglage
batch-rename-preset-empty = Aucun préréglage enregistré
batch-rename-preset-name = Nom du préréglage
batch-rename-preset-save = Enregistrer le préréglage
batch-rename-preset-saved = Préréglage { $name } enregistré
batch-rename-preset-delete = Supprimer le préréglage
batch-rename-find = Rechercher :
batch-rename-replace = Remplacer par :
batch-rename-match-case = Respecter la casse
batch-rename-lower-ext = Extensions en minuscules (.JPG → .jpg)
batch-rename-jpeg = Écrire .jpeg comme .jpg
batch-rename-jpeg-hint = Seul le nom change : le fichier n'est pas converti.
batch-rename-will = { $n ->
    [one] Un fichier à renommer
   *[other] { $count } fichiers à renommer
}
batch-rename-unchanged = { $n ->
    [one] un inchangé
   *[other] { $count } inchangés
}
batch-rename-skipped = { $n ->
    [one] un ne peut pas être renommé
   *[other] { $count } ne peuvent pas être renommés
}
batch-rename-unchanged-row = inchangé
batch-rename-companion = même nom
batch-rename-sidecar = fichier annexe
batch-rename-case = casse seulement
batch-rename-nothing = Tapez le texte à rechercher, ou choisissez une option d'extension.
batch-rename-button = Renommer
batch-rename-confirm = { $n ->
    [one] Renommer un fichier ?
   *[other] Renommer { $count } fichiers ?
}
batch-rename-confirm-safe = Aucun fichier n'est remplacé, et vous pouvez annuler.
batch-rename-confirm-skipped = { $n ->
    [one] Un fichier ne peut pas être renommé et garde son nom.
   *[other] { $count } fichiers ne peuvent pas être renommés et gardent leur nom.
}
batch-rename-back = Retour
batch-rename-changed = Les fichiers ont changé depuis l'aperçu : vérifiez le nouvel aperçu.
batch-rename-done = { $n ->
    [one] Un fichier renommé
   *[other] { $count } fichiers renommés
}
batch-rename-undone = { $n ->
    [one] Un fichier a retrouvé son ancien nom
   *[other] { $count } fichiers ont retrouvé leur ancien nom
}
rename-preset-no-name = Tapez un nom pour le préréglage.
rename-problem-taken = Ce nom est déjà pris.
rename-problem-duplicate = Un autre fichier recevrait le même nom.
rename-problem-missing = Le fichier n'est plus là.
rename-problem-not-local = Pas un fichier de cet ordinateur.
rename-problem-group = Reste avec un fichier du même nom qui ne peut pas être renommé.
rename-problem-shared-sidecar = Reste : son fichier XMP appartient aussi à un fichier qui n'est pas renommé.
rename-problem-split = Reste : les fichiers de ce nom recevraient des noms différents.
rename-problem-notes-there = La bibliothèque garde des notes pour une image de ce nom.
rename-problem-hidden = Un nom commençant par . ou $ cacherait l'image de la bibliothèque.
rename-notes-there = La bibliothèque garde des notes pour { $name } (une image qui était là) : rien n'a été renommé.
rename-no-library = Renommer demande une bibliothèque enregistrée : rien n'a été renommé.
rename-recover-undecided = La trace d'un renommage par lot dans la bibliothèque est illisible, donc les renommages de { $path } restent tels quels : examinez les deux avant de le supprimer.
library-rename-pending = Un renommage par lot arrêté en cours doit d'abord être terminé : relancez AlbumCraft, puis déplacez la bibliothèque.
rename-problem-name-in-use = D'autres fichiers ont déjà ce nom avec une autre extension.
rename-problem-spaces = Un nom ne peut pas commencer ou finir par une espace.
rename-problem-no-stem = Le nom serait vide.
rename-failed = Impossible de renommer { $path } : { $error }
rename-changed = { $name } a changé depuis l'aperçu : regardez à nouveau.
rename-stranded = Certains fichiers n'ont pas pu être remis : { $list }. La liste est dans { $journal }.

## Batch rename: camera numbering
batch-rename-mode-replace = Rechercher et remplacer
batch-rename-mode-camera = Numérotation de l'appareil
batch-camera-label = Appareil :
batch-camera-none = Choisir un appareil
batch-camera-edit = Modifier…
batch-camera-new = Nouvel appareil…
batch-camera-no-profiles = Créez d'abord un appareil : les noms qu'il donne (comme DSC_####), le début des nouveaux noms et le cycle.
batch-camera-counter = Compteur : cycle { $cycle }, vue { $frame }
batch-camera-counter-date = Compteur : cycle { $cycle }, vue { $frame } ({ $date })
batch-camera-counter-none = Le compteur n'est pas encore réglé.
batch-camera-learn = Lire le compteur dans ces images
batch-camera-learned = Trouvé : cycle { $cycle }, vue { $frame }. Noms renommés : { $renamed } · noms de l'appareil : { $camera } · laissés de côté : { $other }.
batch-camera-learned-nothing = Ces images ne donnent aucun compteur : aucune n'a de nom renommé ni de date.
batch-camera-use-counter = Utiliser ce compteur
batch-camera-counter-set = Compteur réglé : cycle { $cycle }, vue { $frame }.
batch-camera-start = Cycle de la première image :
batch-camera-start-auto = Automatique
batch-camera-start-auto-hint = Reprendre le cycle du compteur de l'appareil
batch-camera-from-counter = (d'après le compteur)
batch-camera-span = Les images vont du cycle { $first } au { $last }.
batch-camera-checked = J'ai vérifié le cycle
batch-camera-checked-counter = J'ai vérifié le compteur
batch-camera-check-first = Vérifiez d'abord le cycle.
batch-camera-name = Nom
batch-camera-make = Marque
batch-camera-model = Modèle
batch-camera-serial = Numéro de série
batch-camera-from-pictures = D'après les images
batch-camera-patterns = Noms de l'appareil
batch-camera-patterns-hint = Les noms que donne l'appareil, # pour chaque chiffre, séparés par des virgules : DSC_####, _DSC####
batch-camera-prefix = Les nouveaux noms commencent par
batch-camera-cycle-digits = Chiffres du cycle
batch-camera-first-cycle = Premier cycle
batch-camera-example = Exemple : { $from } → { $to }
batch-camera-set-counter = Régler le compteur :
batch-camera-cycle = cycle
batch-camera-frame = vue
batch-camera-set = Régler
batch-camera-clear-counter = Effacer
batch-camera-save = Enregistrer l'appareil
batch-camera-delete = Supprimer l'appareil
batch-camera-confirm-counter = Le compteur de l'appareil sera alors au cycle { $cycle }, vue { $frame }.
camera-check-pattern = Donnez les noms de l'appareil avec un # pour chaque chiffre, comme DSC_####.
camera-check-digits = Chaque modèle doit avoir le même nombre de #.
camera-check-cycle = Le numéro de cycle a de 1 à 4 chiffres.
camera-check-name = Donnez un nom à l'appareil.
camera-check-same-name = Un autre appareil porte ce nom.
camera-cycle-too-big = Le cycle { $cycle } demande plus de chiffres que le profil n'en donne.
camera-doubt-no-counter = Le compteur de cet appareil n'est pas encore réglé : vérifiez le cycle de départ.
camera-doubt-older = Certaines images sont plus anciennes que le compteur de l'appareil : vérifiez le cycle de départ.
camera-doubt-reset = Le numéro passe de { $after } à { $then } : la numérotation de l'appareil a peut-être été remise à zéro. Vérifiez les cycles.
camera-doubt-same-frame = La vue { $frame } est là deux fois (copies dans deux dossiers, ou un autre appareil) : les deux reçoivent le même cycle. Vérifiez-les.
camera-doubt-bodies = Ces images viennent de plusieurs boîtiers de ce modèle ({ $bodies } numéros de série), dont les comptes sont distincts : donnez un numéro de série à l'appareil, ou vérifiez les cycles.
camera-doubt-no-serial = Images sans le numéro de série de l'appareil : { $pictures }. Vérifiez qu'elles viennent de cet appareil.
camera-doubt-out-of-order = Images renommées dans le désordre par date : { $pictures }. Vérifiez le compteur.
camera-doubt-no-date = Noms de l'appareil sans date de prise de vue, laissés de côté : { $pictures }. Le compteur est peut-être trop bas.
camera-doubt-same-second = Noms de l'appareil pris dans la même seconde que le plus haut renommé, sans fraction de seconde pour les ordonner : { $pictures }. Le compteur est peut-être d'un cycle trop haut.
rename-problem-no-number = Le nom ne suit pas le modèle de l'appareil.
rename-problem-other-camera = Prise avec un autre appareil.
rename-problem-no-date = Pas de date de prise de vue : sa place dans le compte de l'appareil est inconnue.
rename-problem-disagree = Le fichier raw et son JPEG ne s'accordent pas sur la date, l'appareil ou son numéro de série.
batch-rename-intro-camera = { $n ->
    [one] Nommer une image d'après la numérotation de son appareil : un préfixe, le cycle (combien de fois le compteur de l'appareil a fait le tour) et le numéro de l'appareil. Un fichier raw et son JPEG reçoivent le même nom.
   *[other] Nommer { $count } images d'après la numérotation de leur appareil : un préfixe, le cycle (combien de fois le compteur de l'appareil a fait le tour) et le numéro de l'appareil. Un fichier raw et son JPEG reçoivent le même nom.
}
rename-journal-failed = Impossible de garder la liste des renommages ({ $error }) : rien n'a été renommé.
rename-recover-unreadable = La liste de renommages { $path } est illisible : examinez-la avant de la supprimer.
rename-recover-kept = Des renommages interrompus n'ont pas pu être terminés sans deviner : { $list }. La liste est dans { $path }.
rename-recover-missing = { $name } n'est plus là où il avait été laissé
rename-recover-taken = { $name } est pris par un autre fichier
rename-recover-twice = { $name } porte plusieurs noms
rename-undo-unknown = Ce renommage n'est pas connu de la bibliothèque (il ne peut plus être annulé).
rename-undo-twice = Ce renommage a déjà été annulé.
rename-undo-undo = Une annulation ne peut pas être annulée : renommez de nouveau les fichiers.
rename-undo-changed = { $name } a changé depuis le renommage : il est laissé tel quel.
rename-undo-gone = { $name } n'est plus dans la bibliothèque.
rename-unsafe-disk = ce disque ne peut pas renommer un fichier sans risquer d'en remplacer un autre ({ $error })
rename-twice = { $name } figure deux fois dans la liste.
rename-not-saved = Les fichiers ont été renommés mais la bibliothèque n'a pas pu être enregistrée ({ $error }) : AlbumCraft termine au prochain démarrage.
batch-rename-undo-sidecars = { $n ->
    [one] Un fichier XMP a été réécrit depuis le renommage ({ $names }). Annuler le remet tel qu'il est maintenant.
   *[other] { $n } fichiers XMP ont été réécrits depuis le renommage ({ $names }). Annuler les remet tels qu'ils sont maintenant.
}

## Stacks
info-stack = Pile
stack-open = Ouvrir la pile
stack-close = Fermer la pile
stack-make-cover = Mettre en haut de la pile
stack-unstack = Défaire la pile
stack-unstack-hint = Afficher de nouveau ces photos séparément
stack-unstacked = { $n ->
    [one] Pile défaite
   *[other] { $n } piles défaites
}
stack-cover-set = { $name } est maintenant en haut de sa pile
rename-stack-too = { $n ->
    [one] L'autre photo de sa pile prend le même nom.
   *[other] Les { $n } autres photos de sa pile prennent le même nom.
}
menu-open-stacks = Ouvrir toutes les piles
menu-close-stacks = Fermer toutes les piles
settings-stacks = Piles
settings-stacks-by-name = Empiler les photos dont seule l'extension diffère
settings-stacks-by-name-hint = Un fichier RAW et son JPEG (DSC_0001.NEF et DSC_0001.JPG), ou une photo et sa vidéo Live Photo, sont affichés comme une seule photo avec un nombre. Le JPEG est affiché en haut.

## Settings › Interface › Monitor colour profile (monitor.rs)
settings-monitor = Profil de couleur de l'écran
settings-monitor-system = Le profil donné par le système pour cet écran
settings-monitor-off = Aucun (images affichées en sRGB)
settings-monitor-file = Un fichier de profil
settings-monitor-choose = Choisir un fichier…
settings-monitor-pick-title = Profil de couleur de l'écran
settings-monitor-filter = Profils ICC
settings-monitor-reading = Lecture du profil…
settings-monitor-converted = Les images sont affichées à travers « { $name } ».
settings-monitor-same = « { $name } » décrit le sRGB : les images sont affichées telles quelles.
settings-monitor-unusable = Ce profil est inutilisable ({ $why }) : les images sont affichées en sRGB.
settings-monitor-problem = Le profil n'a pas pu être lu : { $why }
settings-monitor-none = Le système ne donne aucun profil : les images sont affichées en sRGB.
settings-monitor-macos = macOS affiche déjà chaque fenêtre à travers le profil de l'écran.
settings-monitor-from = Depuis { $from }
settings-monitor-again = Relire
settings-monitor-again-hint = Après avoir changé le profil de l'écran dans les réglages du système
settings-monitor-note = Sur un écran à gamut étendu, les images paraissent trop saturées sans le profil de l'écran. Le profil de l'écran principal sert pour tous les écrans.

## Print screen: the printer's colours (print_view.rs, printer_colours_ui)
print-colours-driver = Couleurs : ajustées par CUPS au profil du pilote « { $name } » (perceptif).
print-colours-none = Couleurs : envoyées en sRGB (le pilote de cette imprimante n'a pas de profil de couleur).
print-colours-unknown = Couleurs : le profil du pilote n'a pas pu être lu ({ $why }).
print-colours-hint = { $n ->
    [one] Le pilote a un profil de couleur.
   *[other] Le pilote a { $n } profils de couleur ; CUPS utilise celui du type de papier et de la qualité réglés pour cette imprimante dans les paramètres du système.
}

## Named imports (core)
import-name-no-camera = Le profil d'appareil choisi pour les noms n'existe plus : choisissez-en un autre.
import-name-no-cameras = Il n'y a pas encore de profil d'appareil : créez-en un d'abord dans Renommer les images…
import-name-no-preset = Il n'y a pas de préréglage de renommage nommé { $name }.
import-name-preset-camera = Le préréglage { $name } désigne un profil d'appareil qui n'existe plus : modifiez le préréglage.
import-reason-taken = Un fichier de ce nom est déjà dans le dossier.
import-reason-twice = Une autre image recevrait le même nom.
import-reason-in-use = Des images de ce nom sont déjà dans le dossier, ou une autre image le reçoit aussi.
import-reason-notes = La bibliothèque garde des notes pour une image de ce nom à cet endroit.
import-reason-no-profile = Aucun profil d'appareil ne convient sans doute possible : choisissez-en un.
import-reason-unknown-profile = Son profil d'appareil n'existe plus.
import-reason-unsupported = { $name } ne peut pas être importé par cette version, et l'image n'en est pas séparée.
import-reason-unreadable = { $name } ne peut pas être lu sur la carte.
import-reason-in-library = La bibliothèque a déjà ces images.
import-reason-imported = Une importation précédente a copié ces images.
import-reason-partly = La bibliothèque a certains de ces fichiers, pas tous : copiez l'image entière, ou laissez-la.
import-dest-bad = La destination doit être le chemin complet d'un dossier dans un dossier existant.
import-dest-name = Le nom du dossier de destination ne peut pas être lu comme du texte : choisissez-en un autre.
import-dest-parent = { $folder } ne peut pas être utilisé : { $error }
import-dest-unreadable = Le dossier { $folder } ne peut pas être lu : { $error }
import-dest-not-folder = { $folder } n'est pas un dossier.
import-dest-overlap = La destination ne peut pas être dans le dossier importé, ni le contenir.
import-name-no-library = Nommer pendant l'importation nécessite une bibliothèque enregistrée.
import-source-bad = La source doit être le chemin complet d'un dossier.
import-source-unreadable = { $folder } ne peut pas être lu : { $error }
import-source-not-folder = { $folder } n'est pas un dossier.
import-files-unknown = Pas des images de la source : { $files }
import-commit-unreadable = L'enregistrement { $path } ne peut pas être lu : examinez-le avant de le supprimer.
import-busy = Une autre importation dans cette bibliothèque est en cours : réessayez quand elle sera finie.
import-stale = Quelque chose a changé depuis l'aperçu (un fichier, un nom, le compteur d'un appareil) : regardez le nouvel aperçu.
import-confirm = Vérifiez d'abord les doutes de la numérotation d'appareil et confirmez-les.
import-conflicts = { $n } images ne peuvent pas être copiées sous les noms affichés : laissez-les de côté, ou changez les noms.
import-named-truncated = Le dossier contient plus d'images qu'une importation n'en liste : choisissez un dossier plus petit.
import-nothing = Rien à copier.
import-dest-unsafe = Les copies ne peuvent pas être nommées dans { $folder } sans risquer de remplacer un fichier ({ $error }) : choisissez un dossier sur un autre disque.
import-source-changed = { $name } a changé sur la carte depuis l'aperçu.
import-source-gone = { $name } ne peut plus être lu.
import-copy-failed = { $name } n'a pas pu être copié : { $error }
import-verify-failed = La copie de { $name } n'est pas identique à l'original : le disque est peut-être défaillant.
import-name-appeared = { $name } est apparu dans le dossier depuis l'aperçu.
import-publish-failed = { $name } n'a pas pu recevoir son nom : { $error }
import-commit-failed = L'importation n'a pas pu être enregistrée ({ $error }) : l'image a été retirée.
import-recover-unreadable = L'enregistrement d'une importation dans { $path } ne peut pas être lu : examinez-le avant de le supprimer.
import-recover-changed = { $path } a changé depuis qu'AlbumCraft l'a créé : examinez-le avant de le supprimer.
import-recover-unproven = { $path } porte un nom réservé par une importation, mais AlbumCraft ne l'a pas créé : examinez-le avant de le supprimer.
import-recover-evidence = L'enregistrement { $path } d'une importation est illisible ({ $error }) : ses copies sont conservées.
import-library-unreadable = La bibliothèque n'a pas pu être lue pendant l'importation ({ $error }) : les photos déjà copiées restent.
import-profile-changed = L'appareil { $name } a été modifié dans une autre fenêtre ou un autre programme pendant l'importation : les photos déjà copiées restent ; prévisualisez à nouveau pour importer le reste.
import-copy-changed = { $name } a été modifié, remplacé ou supprimé dans le dossier pendant l'importation : ce qui s'y trouve maintenant reste.
import-name-claimed = { $name } a reçu des notes dans la bibliothèque pendant l'importation : prévisualisez à nouveau pour importer le reste.
import-request-reused = L'identifiant de requête { $id } a servi à une autre importation ({ $transaction }) : utilisez un nouvel identifiant pour une nouvelle importation.
import-unresolved = Une importation précédente dans cette bibliothèque n'a pas pu être terminée ; rien n'est importé tant que ceci n'a pas été examiné :
import-recovered = AlbumCraft s'est arrêté pendant cette importation ; elle a été terminée à la réouverture de la bibliothèque.
library-import-pending = Une importation est en cours ou s'est arrêtée à mi-chemin : laissez-la finir (ou relancez AlbumCraft), puis déplacez la bibliothèque.

## Named imports (window)
import-names = Noms
import-names-keep = Garder les noms de la carte
import-names-preset = Préréglage de renommage
import-names-camera = Numérotation d'appareil
import-names-replace = Rechercher et remplacer
import-names-each-camera = L'appareil de chaque image
import-names-no-presets = Aucun préréglage de renommage n'est encore enregistré.
import-names-no-cameras = Pas encore de profil d'appareil : créez-en un dans Renommer les images…
import-names-find = Rechercher
import-names-replace-with = Remplacer par
import-names-match-case = Respecter la casse
import-names-lower-ext = Extension en minuscules
import-names-jpg = .jpeg en .jpg
import-names-planning = Calcul des noms…
import-names-summary = { $n ->
    [one] Une image ({ $files } fichiers) sera copiée sous son nouveau nom.
   *[other] { $n } images ({ $files } fichiers) seront copiées sous leurs nouveaux noms.
}
import-names-example = { $from } → { $to }
import-names-counter = { $camera } : { $before } → { $after }
import-names-dups = { $n ->
    [one] Une image est déjà dans la bibliothèque.
   *[other] { $n } images sont déjà dans la bibliothèque.
}
import-names-held = { $n ->
    [one] Une image ne peut pas être copiée comme prévu : { $why }
   *[other] { $n } images ne peuvent pas être copiées comme prévu, par exemple : { $why }
}
import-names-skip = Copier les autres et laisser celles-ci sur la carte
import-names-doubts = { $camera } : { $doubts }
import-names-confirm = J'ai vérifié la numérotation : elle est juste
import-names-no-undo = Une importation ne peut pas être annulée ; son reçu liste chaque copie.
import-names-new = Nouveau nom : { $name }
import-names-held-one = Reste sur la carte : { $why }
import-named-done = { $n ->
    [one] Une image ({ $files } fichiers) copiée dans { $path }.
   *[other] { $n } images ({ $files } fichiers) copiées dans { $path }.
}
import-named-held = { $n ->
    [one] Une image est restée sur la carte.
   *[other] { $n } images sont restées sur la carte.
}
import-named-failed = L'importation n'a pas commencé : { $error }
