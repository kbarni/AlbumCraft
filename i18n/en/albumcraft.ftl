# AlbumCraft interface text, English (the reference: every other language has the same keys).
# Syntax: https://projectfluent.org/fluent/guide/  Plurals: { $n -> [one] … *[other] … }

# The language's own name, as shown in Settings > Interface > Language.
language-name = English

## Shared buttons and words

button-ok = OK
button-cancel = Cancel
button-close = Close
button-remove = Remove
button-save = Save
add-folder = Add folder…
scan-again = Scan again

## Settings dialog

settings-title = Settings
settings-saved-note = Changes are saved as you make them.

settings-section-interface = Interface
settings-section-folders = Folders
settings-section-editing = Editing
settings-section-slideshow = Slideshow
settings-section-export = Export
settings-section-maps = Maps
settings-section-storage = Storage
settings-section-ai = AI features

## Settings > Interface

settings-language = Language
settings-language-system = Same as system ({ $language })
settings-language-note = Other languages can be added as translation files; see i18n/ in the source code.
settings-theme = Theme
theme-system = Same as system
settings-style = Style
style-calm = Calm
style-bright = Bright
settings-style-note = Bright adds gradients and colour icons.
theme-light = Light
theme-dark = Dark

## Dialogs (src/dialogs.rs)

dialog-new-album = New album
dialog-rename-album = Rename album
dialog-tags = Tags and people
dialog-gallery = Web gallery
dialog-movie = Movie
dialog-about = About AlbumCraft
dialog-online-maps = Maps
dialog-faces = Faces
dialog-print-review = Review
dialog-trash = Move to the trash

new-album-name = Album name:
new-album-adds = { $n ->
    [one] The selected picture will be added.
   *[other] The { $n } selected pictures will be added.
}
new-album-create = Create
rename-album-rename = Rename

tags-people = People:
tags-intro = { $n ->
    [one] Tags of the selected picture. Changes apply at once.
   *[other] Tags of the { $n } selected pictures. Changes apply at once.
}
tags-type = Type a tag, or several separated by commas
tags-library = Your tags (a click puts one on or takes it off):
tags-none-yet = No tags yet.
tags-chip-remove = { $n ->
    [one] Click to take it off ({ $n } picture has it)
   *[other] Click to take it off ({ $n } pictures have it)
}
tags-chip-some = { $n ->
    [one] Only some of them have it: click to put it on all ({ $n } picture has it)
   *[other] Only some of them have it: click to put it on all ({ $n } pictures have it)
}
tags-chip-add = { $n ->
    [one] Click to add it ({ $n } picture has it)
   *[other] Click to add it ({ $n } pictures have it)
}
tags-more = +{ $n } more: type to find them
tags-filter = Find a tag…
tags-manage = Manage tags…
tags-manage-title = Manage tags
tags-manage-intro = Choose a tag on the left to rename it, merge it into another, put it under another tag or delete it.
tags-manage-note = A tag also shows the pictures of the tags under it. Changes apply at once.
tags-new = New tag
tags-create = Create
tags-create-hint = A tag no picture has yet, for example a group to put other tags under
tags-count = { $n ->
    [one] { $n } picture
   *[other] { $n } pictures
}
tags-count-under = { $n ->
    [one] { $n } picture, { $total } with the tags under it
   *[other] { $n } pictures, { $total } with the tags under it
}
tags-name = Name
tags-rename = Rename
tags-merge = Merge
tags-merge-note = { $tag } exists already: the two become one tag.
tags-merge-into = Merge into
tags-merge-hint = The pictures tagged { $tag } get the chosen tag instead
tags-choose = Choose a tag…
tags-under = Under
tags-top = (top level)
tags-show = Show pictures
tags-delete = Delete tag
tags-delete-hint = { $n ->
    [one] Takes it off { $n } picture; the tags under it move up
   *[other] Takes it off { $n } pictures; the tags under it move up
}
tags-renamed = Renamed { $from } to { $to }
tags-merged = Merged { $from } into { $to }
tags-moved = Moved { $tag }
tags-deleted = { $n ->
    [one] Deleted { $tag } from { $n } picture
   *[other] Deleted { $tag } from { $n } pictures
}
button-done = Done
info-all-tags = All tags…
info-all-tags-hint = The Tags dialog, with every tag of the library
menu-manage-tags = Manage tags…
bar-tags = Tags
bar-tags-hint = Your tags: a click shows a tag's pictures
tags-add = Add
tags-proposed = Proposed:
tags-proposed-hint = Add this tag (right-click: it does not fit)
tags-not-this = Not “{ $tag }”: don't propose it for this

gallery-intro = { $n ->
    [one] A web page with one picture and your edits, viewable in any browser or uploadable to a web host.
   *[other] A web page with { $n } pictures and your edits, viewable in any browser or uploadable to a web host.
}
gallery-title = Title:
gallery-theme = Theme:
gallery-layout = Layout:
gallery-size = Picture size:
gallery-size-medium = Medium (1280 pixels, small files)
gallery-size-large = Large (2048 pixels, for big screens)
gallery-captions = Show captions
gallery-make = Choose folder and make…



# $fade and $motion are "yes" or "no"
movie-intro = { $n ->
    [one] A video of one picture as in the slideshow: { $seconds } s
   *[other] A video of { $n } pictures as in the slideshow: { $seconds } s each
}{ $fade ->
    [yes] , crossfades
   *[no] {""}
}{ $motion ->
    [yes] , pan and zoom
   *[no] {""}
}.
movie-length = About { $seconds } s long. Change the timing and effects in the slideshow's control bar or in Settings.
movie-music = Music
movie-other-music = Other music…
movie-add-music = Add music…
movie-no-ffmpeg = This version of AlbumCraft was built without video support, so it can't make movies.
movie-make = Choose file and make…
movie-preview = Preview as slideshow

# $count is $n written with thousands separators; $size is like "12.5 MB"
trash-question = { $n ->
    [one] Move the rejected picture ({ $size }) to the trash?
   *[other] Move the { $count } rejected pictures ({ $size }) to the trash?
}
trash-explain = The files are removed from their folders. You can get them back from the system's trash until it is emptied.
trash-move = Move to the trash

print-review-remove = Remove These Pictures
print-review-print = Print Anyway

about-text = A desktop photo organizer: browse your picture folders, make albums, pick, reject and rate pictures, fix and touch up photos, and play slideshows.
about-edits = Edits never change your original files; they are applied when you look at or export a picture.
about-credits = Built-in map: Natural Earth (public domain). City list: GeoNames (CC BY 4.0). Online maps: © OpenStreetMap contributors (ODbL).

first-start-title = Welcome to AlbumCraft
first-start-intro = Choose where your pictures are and where to keep your notes. Nothing is read before you press Start, and you can change both later in Settings.
first-start-library-there = There is an AlbumCraft library in this folder already. It will be opened, with the folders and notes saved in it.
first-start-start = Start

online-maps-question = Show detailed maps from the internet?
online-maps-what = AlbumCraft can show where your pictures were taken. With online maps, it downloads street maps from OpenStreetMap and can look up addresses when you set a location.
online-maps-privacy = Your pictures and their locations are never sent. The map servers see your internet address, the areas you look at and the places you search for.
online-maps-offline = Without online maps, AlbumCraft uses its built-in world map and list of cities, and makes no internet connections.
online-maps-later = You can change this later on the map, or in Settings (main menu): Maps.
online-maps-use = Use online maps
online-maps-builtin = Built-in map only
faces-question = Find the people in your pictures?
faces-what = AlbumCraft can find the faces in your pictures and group them by person, so that you only have to name each group.
faces-privacy = This happens on this computer only: no picture or face is sent anywhere, and what describes the faces is kept out of your library file and of the copies you export.
faces-download = It needs a download of { $size } (the face recogniser); the library is then looked at in the background.
faces-later = You can change this later in Settings (main menu): AI features.
faces-yes = Find faces
faces-not-now = Not now

## Notices at the bottom of the window

notice-undo = Undo
notice-show = Show in folder
notice-close = Close this message
notice-no-file-manager = Could not open the file manager: { $error }

## Settings dialog sections (src/settings_view.rs)

count-pictures = { $n ->
    [one] { $n } picture
   *[other] { $n } pictures
}

settings-bar = Bar at the bottom of the library
settings-bar-compact = Compact: one line, shown while pictures are selected
settings-bar-tray = Tray: thumbnails of the selected pictures and large buttons
settings-bar-note = In the compact bar, the buttons lose their names when the window is narrow. When the buttons don't fit, the bar scrolls sideways.
settings-scroll = Scroll bar of the library
settings-scroll-position = Position: the handle's place is the place in the library
settings-scroll-speed = Speed: the handle rests in the middle; the farther you drag it up or down, the faster the library scrolls
settings-scroll-note = The handle is always tall enough to grab. In Speed mode it springs back to the middle when you let go; the mouse wheel and the keys work as usual.
settings-thumb-size = Picture size in the library
settings-updates = Updates
settings-updates-at-start = Check for updates when AlbumCraft starts
settings-updates-note = This is AlbumCraft { $version }. The check asks GitHub for the newest release; nothing else is sent. When there is one, you choose whether to install it.
settings-updates-check-now = Check now

settings-folders-intro = The library shows the pictures in these folders and their subfolders, where they are: nothing is copied or moved. To copy pictures from a memory card or a camera, use Import.
settings-folders-none = No folders yet: sample pictures are shown instead.
settings-folders-rescan-hint = Look for new, changed and removed pictures now
folders-title = Library folders
folders-intro = Choose which folders and subfolders the library shows.
folders-safe = Your files stay where they are: nothing is copied, moved or deleted.
folders-reading = Reading the folders…
folders-search = Find a folder
folders-truncated = There are too many folders: only the first 20 000 are listed.
folders-legend-on = Shown
folders-legend-partial = Partly shown
folders-legend-off = Left out
folders-summary = { $roots ->
    [one] 1 library folder
   *[other] { $roots } library folders
} · { $out ->
    [0] nothing left out
    [one] 1 subfolder left out
   *[other] { $out } subfolders left out
}
folders-note = A cleared folder is not shown in the library, with everything under it; your notes on its pictures are kept. New subfolders follow the choice of the folder they are in.
folders-reread-hint = Read the folders on disk again
folders-save = Save
folders-saved = The library folders were changed.
folders-root-on-hint = Clear to remove this folder from the library
folders-root-off-hint = Tick to keep this folder in the library
folders-on-hint = Clear to leave this folder out of the library, with everything under it
folders-off-hint = Tick to show this folder in the library
folders-badge-removed = Removed
folders-badge-off = Left out
settings-folders-left-out = { $n ->
    [one] 1 subfolder is left out.
   *[other] { $n } subfolders are left out.
}
settings-folders-manage = Choose folders…
settings-folders-manage-hint = Add library folders and tick the subfolders to show
hot-title = Hot folder
hot-intro = A folder watched for new pictures, for example the one where a tethered camera saves its shots: they show in the library as soon as they are written.
hot-watch = Watch the hot folder
hot-none = No folder chosen.
hot-choose = Choose…
hot-choose-title = Choose the hot folder
hot-show = Open each new picture
hot-show-hint = Show the newest picture in the viewer as soon as it arrives
hot-added-to-library = { $path } was added to the library.
hot-left-out = That folder is left out of the library: tick it in Choose folders… first.
hot-new = { $n ->
    [one] New picture: { $name }
   *[other] { $n } new pictures, the last { $name }
}

settings-edit-opens = The Edit tab opens on
settings-edit-basic = Basic: one-click fixes and tools
settings-edit-advanced = Advanced: the sliders
settings-info-panel = Info panel
settings-info-show = Show the info panel in the editor (I)

settings-timing = Timing
settings-next-after = Next picture after
settings-note-paused = Space pauses a slideshow, ← and → step through it.
settings-note-manual = Each picture stays until you move on with → or the buttons. The full-screen viewer (F11) still moves on by itself.
settings-effects = Effects
settings-fade = Crossfade between pictures
settings-motion = Slow pan and zoom
settings-motion-subtle = Subtle
settings-motion-medium = Medium
settings-captions = Show captions
settings-viewer-note = The full-screen viewer (F11 in the editor) always starts without crossfade and pan and zoom.
settings-music = Music
settings-music-play = Play music during slideshows
settings-music-another = Choose another…
settings-music-choose = Choose music…
settings-movies-note = Movies made from pictures use these settings too.

settings-export-note = What the Export view starts with.
settings-export-size = Picture size
settings-export-quality = JPEG quality
settings-export-info = Information in the copies
settings-export-gps = Include where the pictures were taken (GPS)
settings-export-gps-hint = Turn off before sharing pictures if you don't want others to see the location.
settings-export-exif = Include the camera information (EXIF)
settings-export-exif-hint = Camera, lens, exposure and the date taken, copied from the original file. The location follows the setting above.
settings-creator = Creator
settings-creator-hint = Your name
settings-copyright = Copyright
settings-copyright-hint = © Your Name
settings-credit-note = Written into each copy (EXIF), in place of the original's. Emailed copies follow these settings too. The signature or logo is chosen in the Export view.

settings-maps-online = Online maps
settings-maps-use = Use online maps (OpenStreetMap)
settings-maps-note = Detailed street maps and address search. Your pictures and their locations are never sent; the map servers see your internet address, the areas you look at and the places you search for. Off: only the built-in world map and city list, and no internet connections.
settings-maps-tiles = Downloaded map tiles
settings-maps-tiles-after = Map tiles are downloaded again when needed.

settings-notes = Your notes
settings-notes-note = Ratings, captions, tags, edits and albums are kept in one file; your picture files are never changed.
settings-library-change = Change folder…
settings-library-change-hint = Keep the library file in another folder, for example next to your pictures
settings-library-default = Back to the default folder
settings-library-default-hint = Keep the library file in AlbumCraft's own folder again
settings-library-note = In a folder you choose, the file is called albumcraft-library.json. If that folder already holds one, AlbumCraft offers to open it.
settings-library-portable = Keep it in your photo folder and the two stay together: you can move that folder, restore it from a backup or open it on another computer, and AlbumCraft finds the pictures again.
settings-library-moved = The library is now saved in { $path }
settings-library-move-failed = The library could not be moved: { $error }
settings-library-open-failed = That library could not be opened: { $error }
settings-library-opened = Opened the library in { $path }
dialog-library-there = A library is there already
library-there-text =
    That folder already holds an AlbumCraft library:
    { $path }

    Open it instead of the current one?
library-there-current = The current library stays as it is, in { $path }.
library-there-open = Open that library
settings-thumbs = Thumbnails
settings-thumbs-after = Thumbnails are made again from the pictures when needed (slower for a while).
cache-on-disk = { $size } on disk
cache-measuring = Measuring…
cache-empty = Empty

settings-ai-soon = Not available yet. Planned:
settings-ai-faces = Faces
settings-ai-faces-text = find faces and group them by person; you name the groups. A download of about 10 to 40 MB.
settings-ai-search = Smart search
settings-ai-search-text = find pictures by describing them ("snow", "birthday cake"). Light (English, about 100 MB) or Multilingual (about 400 MB).
settings-ai-tags = Tag suggestions
settings-ai-tags-text = tags proposed from what is in the picture.
settings-ai-intro = Finding faces, searching by describing a picture, proposing tags. Everything is computed on this computer: no picture, face or search text is sent anywhere. The networks these features need are downloaded only when you ask, from AlbumCraft's own releases.
settings-ai-unavailable = This build of AlbumCraft cannot run networks: these features are not available in it.
settings-ai-library-missing = The file { $file } that comes with AlbumCraft was not found beside the program, so it cannot run networks: these features are not available. Installing AlbumCraft again puts it back.
settings-ai-networks = Networks
# $size is like "12.5 MB"
settings-ai-pack-size = { $size }  ·  licence: { $licence }
settings-ai-remove = Remove
settings-ai-enable = Use the AI features
settings-ai-enable-hint = Background analysis of the library, smart search, More like this and tag proposals
settings-ai-off-note = The AI features are off: no network is loaded or run, and the library is not analysed. Downloaded networks and what was already found stay on this computer.
settings-ai-other-kept = { $pack } is still on this computer ({ $size })
settings-ai-remove-hint = Remove the networks from this computer. What was found in your pictures is kept.
settings-ai-downloaded = Downloaded
settings-ai-downloading = Downloading… (see the bar at the bottom)
settings-ai-download = Download
settings-ai-remove-failed = The networks could not be removed: { $error }
settings-ai-search-uses = Smart search uses
settings-ai-download-task = Downloading { $pack }
settings-ai-analysis = Analysis of the library
settings-ai-analysis-text = Each picture is analysed once, in the background, while AlbumCraft has nothing else to do. It stops when AlbumCraft closes and carries on at the next start.
# $done and $total are numbers with thousands separators; $n is the total
settings-ai-progress = { $n ->
    [one] { $done } of { $total } picture analysed
   *[other] { $done } of { $total } pictures analysed
}
settings-ai-progress-paused = { $n ->
    [one] { $done } of { $total } picture analysed (paused)
   *[other] { $done } of { $total } pictures analysed (paused)
}
settings-ai-all-analysed = Every picture is analysed.
settings-ai-nothing = Nothing to analyse: no network is downloaded.
settings-ai-pause = Pause the analysis
settings-faces-enable = Find faces and group them by person
settings-faces-enable-hint = Faces are found by the background analysis; the Faces network groups them by person
settings-faces-privacy = Face data stays on this computer, out of the library file, sidecars and exported copies.
settings-faces-without-pack = Without the Faces network, faces are found but not grouped by person.
settings-faces-count = Faces found: { $faces }. In a group: { $grouped }. Groups of three faces or more: { $groups }.

export-size-original = Original size
export-size-very-large = Very large (2560 pixels)
export-size-large = Large (1600 pixels)
export-size-small = Small, for email (800 pixels)

## Export view (src/export_view.rs)

filter-pictures = Pictures
view-back-editor = Editor
view-back-library = Library
view-back-hint = Go back (Esc)

export-title = Export
export-count-all = { $n ->
    [one] { $n } picture
   *[other] { $n } pictures
}
export-count-some = { $n } of { $total } pictures
export-select-first = Select some pictures first.
export-logo-unreadable = The logo { $path } can't be read.
export-task = { $n ->
    [one] Exporting { $n } picture
   *[other] Exporting { $n } pictures
}
export-save-into = Save into
export-choose-folder = Choose a folder…
export-choose-folder-hint = Choose the folder for the copies
export-safe = Nothing is overwritten; the originals are not changed.
export-go = { $n ->
    [one] Export { $n } picture
   *[other] Export { $n } pictures
}
export-dialog-title = Export pictures to…

export-size = Size
export-size-other = Other:
export-size-pixels = { " " }pixels
export-size-note = The longest side. Pictures are never made larger than they are.
export-format = Format
export-format-none = Free (size below)
export-format-note = Each copy is cropped to this shape and sized for it. Drag the frame on a picture to choose what is kept.
export-format-crop = Crop to the shape
export-format-fit = Fit the whole picture
export-fit-background = Background
export-fit-white = White
export-fit-black = Black
export-fit-custom = Another colour
export-fit-margin = Margin
export-fit-margin-hint = The least border on every side, in percent of the format's shorter side
export-fit-note = Each copy keeps the whole picture, with the background colour around it in this shape and size.
export-leave-out-or-drag = Drag to move the frame; click to leave this picture out
format-youtube-video = YouTube video
format-youtube-thumbnail = YouTube thumbnail
format-instagram-portrait = Instagram portrait
format-instagram-square = Instagram square
format-instagram-landscape = Instagram landscape
format-instagram-story = Instagram story / reel
format-tiktok = TikTok
format-facebook-post = Facebook post
format-x-post = X post
format-linkedin-post = LinkedIn post
format-pinterest-pin = Pinterest pin
format-screen-full-hd = Full HD screen
format-screen-4k = 4K screen
export-quality = JPEG quality

export-signature = Signature
export-signature-on = Add a signature or a logo
export-sig-text = Text
export-sig-logo = Picture (logo)
export-logo-other = Other picture…
export-logo-choose = Choose a picture…
export-logo-dialog = Logo or signature picture
export-logo-note = A PNG with a transparent background works best.
export-sig-text-hint = Your name, or © Your Name
export-sig-position = Position
export-sig-size = Size
export-sig-size-hint = Compared with the picture's shorter side
export-sig-opacity = Opacity
export-sig-colour = Colour
export-sig-shadow = Shadow
export-sig-shadow-hint = A soft halo so the text reads on any picture

export-info = Information in the files
export-gps = Where the pictures were taken (GPS)
export-gps-hint = Turn off before sharing pictures if you don't want others to see the location.
export-exif = Camera information (EXIF)
export-exif-hint = Camera, lens, exposure and the date taken, copied from the original file.
export-creator = Creator
export-creator-hint = Your name
export-copyright = Copyright
export-copyright-hint = © Your Name
export-credit-note = Written into each copy. The signature, creator and copyright are kept for next time (also in Settings, Export).

export-left-out = Left out: click to export it too
export-leave-out = Click to leave this picture out

## Library: top bar, sidebar, grid (src/shell.rs)

nav-all = All pictures
nav-picks = Picks
nav-timeline = Timeline
nav-timeline-hint = Every picture by month
timeline-year-only = { $year } · month unknown
timeline-no-date = No date
timeline-select = Select these pictures
timeline-set-date = Set date…
timeline-scrubber-hint = Click or drag to go to a month; Shift+drag to show only those dates
timeline-scrubber-hide = Hide the dates beside the pictures
timeline-scrubber-show = Show the dates beside the pictures
timeline-range = { $from } – { $to }
timeline-range-hint = Only pictures taken then. Click to change the dates.
filter-dates = Dates
filter-dates-hint = Show only the pictures taken between two dates
dates-title = Taken between
dates-all = All dates
dates-none = No picture has a date yet.
dates-hint = Drag across the months or click one; pick a year (Shift adds years). Shift+drag on the strip beside the pictures works too.
settings-timeline-order = Timeline order
timeline-newest-first = Newest first
timeline-oldest-first = Oldest first
nav-places = Places
nav-places-hint = Your pictures on a map
nav-albums = Albums
nav-people = People
nav-folders = Folders
nav-tags = Tags
folders-by-year = By year
folders-as-on-disk = As on disk
settings-folder-view = Folder list
people-hint = Tag people from the selection bar.
count-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
people-all = All people
people-unnamed = Unnamed person
people-more = { $n ->
    [one] One more person…
   *[other] { $n } more people…
}
people-page-off = Faces are found and grouped by person once face grouping is turned on (Settings, main menu: AI features).
people-page-count = Named: { $named }. Not named yet: { $unnamed }. Type a name under a face; a name already given makes the two one person.
people-page-analysing = The library is still being analysed: more faces and people will appear.
people-add-name = Add a name
people-pictures = { $n ->
    [one] 1 picture
   *[other] { $n } pictures
}
people-show-pictures = Show pictures
people-merge-question = { $name } is someone already. The same person?
people-merge-yes = Yes, add to { $name }
people-is-it = Is it { $name }?
people-yes = Yes
people-no = No
people-merged = Added to { $name }
filter-people = People
filter-people-any = With or without people
filter-people-with = With people
filter-people-portrait = One person
filter-people-group = Three people or more
filter-people-none = No people
faces-page-title = Faces of { $name }
count-faces = { $n ->
    [one] 1 face
   *[other] { $n } faces
}
faces-check = Check faces
faces-check-hint = All the faces of this person, to correct those that are not theirs
faces-hide = Hide
faces-unhide = Show again
faces-hide-hint = Strangers, passers-by: kept out of the list of people (their faces stay grouped)
faces-show-hidden = Show the hidden groups ({ $n })
faces-same-person = Same person as { $name }?
faces-same-person-unnamed = Same person as this one?
faces-merge = Yes, one person
faces-move-to = Move to…
faces-new-person = A new person
faces-unnamed-n = Unnamed person ({ $n } pictures)
faces-not-this-person = { $n ->
    [one] Not this person
   *[other] Not this person (these { $n } faces)
}
faces-ignore = { $n ->
    [one] Ignore this face
   *[other] Ignore these { $n } faces
}
faces-ignore-hint = A stranger, a poster, a statue: left out of the groups
faces-not-a-face = { $n ->
    [one] Not a face
   *[other] Not faces ({ $n })
}
faces-corrected = { $n ->
    [one] 1 face corrected
   *[other] { $n } faces corrected
}
faces-selected = { $n ->
    [one] 1 face selected
   *[other] { $n } faces selected
}
faces-select-all = Select all
faces-clear = Clear
faces-back = People
faces-hint = Click faces to select them, right-click to correct one.
scanning = Looking for pictures…

bar-import = Import
bar-import-hint = Copy pictures from a memory card, a camera or a folder into your library
bar-folders = Folders
bar-folders-hint = The folders shown in the library, where they are (nothing is copied)
bar-size-hint = Picture size
bar-picks-hint = Show only picks
bar-hide-rejects = Hide rejected pictures

sort-name = File name
sort-taken = Date taken
sort-rating = Rating
sort-hint = Order of the pictures: { $order }

filter-any = Any
filter-any-no-rejects = Any, no rejects
filter-min = { $n }+
filter-min-no-rejects = { $n }+, no rejects
filter-hint = Filter by rating; hide rejected pictures
filter-any-rating = Any rating
filter-or-more = { $rating } or more

album-rename = Rename…
album-delete = Delete album
album-show-map = Show on map
album-slideshow = Play as slideshow
album-deleted = Deleted the album "{ $name }". Its pictures are untouched.

# smart albums: saved searches that stay up to date
smart-new-title = New smart album
smart-rename-title = Rename smart album
smart-new-note = It always holds the pictures that match this search:
smart-save-hint = Save this search as a smart album, which stays up to date by itself
smart-text = “{ $text }”
smart-no-rejects = No rejects
smart-edit = Edit search…
smart-edit-hint = Change this smart album's search
smart-editing = Editing the search of “{ $name }”
smart-update = Update
smart-duplicate = Duplicate
smart-copy-name = { $name } (copy)
smart-to-album = Save as an ordinary album
smart-to-album-hint = A new album with the pictures found now; it does not change by itself
smart-to-album-done = Made the album “{ $name }”
smart-delete = Delete smart album
smart-deleted = Deleted the smart album “{ $name }”. Its pictures are untouched.
smart-empty = No picture matches this smart album's search.
smart-not-here = A smart album searches the whole library: click “{ $all }” in the sidebar first.
smart-name-person = Give this person a name first, then save the search.
smart-no-like = A search for similar pictures can't be saved as a smart album.
smart-nothing = Choose what to look for first: words, tags, people, places, stars or dates.

empty-scanning = Looking for pictures…
empty-no-match = Nothing matches your search or filter.
empty-album = This album is empty. Select pictures and add them from the selection bar.
empty-person = Nobody tagged yet.
empty-picks = No picks yet. Hover a picture and click its flag, or press P.
empty-unreachable = No pictures were found in your library's folders. If they are on a disk that is not connected, connect it and scan again.
empty-library = Your library is empty. Import pictures, or add a folder you already have.
empty-folders-hint = The folders shown in the library
empty-import = Import pictures
empty-import-hint = Copy pictures from a memory card, a camera or a folder
empty-add = Add a folder
empty-add-hint = Show the pictures of a folder where they are, without copying them

folder-play-hint = Play this folder as a slideshow
folder-edit-hint = Edit caption and description
folder-map-hint = Show this folder on the map
tile-pick-hint = Pick (P): mark this picture as one of the best. Picks, in the sidebar, shows them all.
tile-reject-hint = Reject (X): mark this picture as one you don't want. Nothing is deleted: it is dimmed, the filter can hide it, and the menu can move rejected pictures to the trash when you choose. X again takes it back.

## Library: menus, bars, tray (src/library_view.rs)

rating-none = No rating
rating-stars = { $n ->
    [one] { $n } star
   *[other] { $n } stars
}
flag-pick = Pick
flag-unpick = Unpick
flag-reject = Reject
flag-unreject = Unreject
flag-rating = Rating
album-new = New album…
menu-copy-edits = Copy edits
menu-paste-edits = Paste edits
menu-paste-n = { $n ->
    [one] Paste { $n } edit
   *[other] Paste { $n } edits
}
copy-edits-select-one = Select one picture to copy its edits.
menu-import = Import pictures…
menu-add-folder = Add folder to library…
menu-folders = Library folders…
menu-scan = Scan folders again
menu-select-all = Select all
menu-select-none = Select none
menu-rotate-left = Rotate left
menu-rotate-right = Rotate right
menu-trash-rejects = Move rejected pictures to the trash…
menu-trash-rejects-hint = Remove the files of the rejected pictures from their folders, after a confirmation
menu-contact-sheet = Contact sheet…
menu-contact-sheet-hint = Pages of small pictures with a title and their file names, to print or save as PDF
menu-undo-edits = Undo all edits
menu-settings = Settings…
menu-about = About AlbumCraft…
menu-check-updates = Check for Updates…
menu-exit = Exit
edits-removed = { $n ->
    [one] Removed the edits of { $n } picture.
   *[other] Removed the edits of { $n } pictures.
}

status-library = Library: { $folders ->
    [one] { $folders } folder
   *[other] { $folders } folders
}, { $pictures ->
    [one] { $pictures } picture
   *[other] { $pictures } pictures
}, { $size } on disk
status-importing = Importing { $done } of { $total }…
status-stop = Stop
status-stop-hint = Stop after the current picture (the ones copied stay)
task-running = { $label }…
task-stopping = { $label }: stopping…
task-cancel-hint = Stop after the current picture
status-samples = Showing sample pictures. Use Import or Folders to bring in your own.
status-analysis = Analysing pictures { $done } / { $total }
status-analysis-paused = Analysis of the pictures paused ({ $done } / { $total })
status-analysis-pause = Pause
status-analysis-pause-hint = Stop analysing for now. What is done is kept; it also stops when AlbumCraft closes and carries on at the next start.
status-analysis-resume = Resume
status-analysis-resume-hint = Carry on analysing the pictures in the background

selected-count = { $n ->
    [one] { $n } picture
   *[other] { $count } pictures
}
# $n only matters in other languages (agreement of "selected")
selected-all = { $n ->
    [one] { $pictures } selected
   *[other] { $pictures } selected
}
selected-set = { $name } · { $pictures }
fallback-folder = Folder
fallback-album = Album
tray-nothing = Nothing selected
tray-click = Click pictures to select them

output-web = Web page
output-web-tip = Make a web gallery of these pictures
output-mail = Email
output-mail-tip = Small copies, attached to a new message in your mail program
output-print = Print
output-print-tip = Print these pictures (Ctrl+P)
output-export = Export
output-export-tip = Save edited copies to a folder
output-collage = Collage
output-collage-tip = Make a collage or a contact sheet
output-movie = Movie
output-movie-tip = Make a movie

bar-clear-hint = Clear the selection (Esc)
bar-pick-hint = Pick / unpick (P): mark the pictures as the best ones. Picks, in the sidebar, shows them all.
bar-reject-hint = Reject / unreject (X): mark the pictures as ones you don't want. Nothing is deleted: they are dimmed, the filter can hide them, and the menu can move rejected pictures to the trash when you choose. U clears the pick or reject mark.
stars-hint = Rating from 1 to 5 stars (keys 1–5; 0 removes it). A click on the current rating removes it.
tile-select-hint = Select this picture (Ctrl+click on pictures adds to the selection, Shift+click selects a range, Ctrl+A selects all)
nav-picks-hint = The pictures you picked with the flag (P)
bar-hide-rejects-hint = Leave out the pictures marked as rejected (X). They are not deleted.
bar-to-album-hint = Add these pictures to an album, or to a new one. You can also drag them onto an album in the sidebar.
bar-tag-pictures-hint = Tags and people: add them to these pictures or remove them
app-menu-hint = Menu: library folders, tags, rejected pictures, settings (Ctrl+,) and more
edit-back-hint = Back to the library (Esc)
edit-redo-hint = Bring back the change you took back (Ctrl+Shift+Z or Ctrl+Y)
bar-rotate-left = Rotate left (Ctrl+[)
bar-rotate-right = Rotate right (Ctrl+])
bar-location = Set location: where these pictures were taken, on a map
bar-to-album = To album
bar-clear = Clear

ctx-open = Open in editor
ctx-slideshow = View slideshow from here
ctx-more-like-this = More like this
ctx-more-like-this-hint = Show the pictures that look like this one
ctx-add-to-album = Add to album
ctx-remove-from-album = Remove from album
ctx-tags = Tags and people…
ctx-location = Set location…
ctx-export = Export…
ctx-show-file = Show in file manager
ctx-open-default = Open in default program
ctx-open-with = Open with…
ctx-open-with-menu = Open with
ctx-copy-path = Copy path
ctx-rename = Rename…
ctx-move = Move to folder…
ctx-trash = Move to the trash…
notice-copied-path = { $n ->
    [one] Copied the path.
   *[other] Copied { $n } paths.
}
notice-open-failed = Could not open the program: { $error }
folder-select = Select this folder
folder-texts = Caption and description…
folder-open = Open in file manager
folder-refresh = Refresh thumbnails
folder-refresh-hint = Make this folder's thumbnails again from the files
folder-refreshing = Making the thumbnails of { $name } again.
folder-move = Move to…
folder-remove = Remove from library
folder-remove-hint = The files and your notes on them are not touched.
removed-folder = Took { $path } out of the library. Its files and your notes on them are untouched.
dialog-folder-texts = Caption and description
folder-caption-label = Caption (one line, shown under the folder's name):
folder-description-label = Description (shown above the folder's pictures):
dialog-rename-picture = Rename picture
dialog-rename-folder = Rename folder
rename-label = New name:
rename-keeps-ext = The extension .{ $ext } stays.
rename-button = Rename
dialog-move = Move to folder
move-pictures-into = { $n ->
    [one] Move { $name } into:
   *[other] Move the { $count } pictures into:
}
move-folder-into = Move the folder { $name } into:
move-filter = Filter folders
move-other = Other folder…
move-none = No other folder of the library matches.
files-renamed = Renamed { $from } to { $to }.
folder-trash = Move folder to the trash…
trash-folder-question = { $n ->
    [one] Move the folder { $name } and everything in it (1 picture, { $size }) to the trash?
   *[other] Move the folder { $name } and everything in it ({ $count } pictures, { $size }) to the trash?
}
dialog-delete-forever = Delete for good?
delete-forever-question = { $n ->
    [one] This item could not go to the trash (its disk has none, for example a network drive). Delete it for good? It can't be brought back.
   *[other] These { $n } items could not go to the trash (their disk has none, for example a network drive). Delete them for good? They can't be brought back.
}
delete-forever-button = Delete for good
delete-forever-keep = Keep them
task-move-across = { $n ->
    [one] Moving { $n } item to another disk
   *[other] Moving { $n } items to another disk
}
task-trash-folder = Moving { $name } to the trash
task-delete = { $n ->
    [one] Deleting { $n } item
   *[other] Deleting { $n } items
}
moved-across = { $n ->
    [one] Moved { $n } item to another disk.
   *[other] Moved { $n } items to another disk.
}
fail-move = Could not move the files: unexpected error.
fail-delete = Could not delete the files: unexpected error.
files-moved = { $n ->
    [one] Moved { $name } to { $folder }.
   *[other] Moved { $count } pictures to { $folder }.
}
files-more-problems = …and { $n } more.
trash-question-chosen = { $n ->
    [one] Move this picture ({ $size }) to the trash?
   *[other] Move these { $count } pictures ({ $size }) to the trash?
}

## Names of looks, effects and edit steps (src/labels.rs)

look-vivid = Vivid
look-vivid-tip = Rich, saturated slide-film colours with deep blacks
look-soft-film = Soft film
look-soft-film-tip = Gentle portrait film: soft contrast, warm and kind to skin
look-polaroid = Instant
look-polaroid-tip = Faded instant-camera print: lifted blacks, warm highlights, cool shadows
look-cross-process = Cross process
look-cross-process-tip = Yellow highlights, blue-green shadows and punchy contrast
look-lomo = Lomo
look-lomo-tip = Saturated toy-camera look with dark corners
look-matte = Matte
look-matte-tip = Flat, faded blacks and muted colours
look-teal-orange = Teal & orange
look-teal-orange-tip = Cinema grade: teal shadows, warm skin and highlights
look-high-key = High key
look-high-key-tip = Bright and airy, with open shadows
look-cool = Cool
look-cool-tip = A cooler, bluer cast
look-warm = Warm
look-warm-tip = A warmer, golden cast
look-bw = B & W
look-bw-tip = Classic black and white
look-dramatic-bw = Dramatic B & W
look-dramatic-bw-tip = Black and white through a red filter: dark skies, strong local contrast
look-sepia = Sepia
look-sepia-tip = Old-photo brown tone
look-soft-focus = Soft focus
look-soft-focus-tip = Sharp centre, dreamy soft edges
look-glow = Glow
look-glow-tip = A soft luminous glow
look-film-grain = Film grain
look-film-grain-tip = Film-like grain
look-focal-bw = Focal B & W
look-focal-bw-tip = Colour in the middle, black and white around it
effect-sharpen = Sharpen
effect-sepia = Sepia
effect-bw = B & W
effect-warmify = Warmify
effect-film-grain = Film Grain
effect-tint = Tint
effect-saturation = Saturation
effect-soft-focus = Soft Focus
effect-glow = Glow
effect-filtered-bw = Filtered B & W
effect-focal-bw = Focal B & W
effect-graduated-tint = Graduated Tint
op-rotate-right = Rotate right
op-rotate-left = Rotate left
op-rotate-half = Rotate 180°
op-mirror-horizontal = Mirror horizontally
op-mirror-vertical = Mirror vertically
op-crop = Crop
op-straighten = Straighten { $angle }°
op-perspective-v = Perspective, vertical { $v }
op-perspective-h = Perspective, horizontal { $h }
op-perspective-both = Perspective { $v } / { $h }
op-redeye = Redeye
op-lucky = Auto fix (lucky)
op-auto-contrast = Auto Contrast
op-auto-color = Auto Color
op-tuning = Tuning
op-look = { $look } { $amount } %
op-adjust = Adjust
op-adjust-parts = Adjust: { $parts }
adj-wb = white balance
adj-exposure = exposure
adj-highlights = highlights
adj-shadows = shadows
adj-blacks = blacks
adj-contrast = contrast
adj-saturation = saturation
adj-vibrance = vibrance
adj-clarity = clarity
adj-sharpen = sharpen
adj-noise = noise reduction
decor-vignette-light = Light vignette
decor-vignette = Vignette
decor-instant = Instant-print frame
decor-border = Border
decor-shadow = Drop shadow
decor-rounded = Rounded corners
decor-text = Text "{ $text }"
wb-as-shot = As shot
wb-daylight = Daylight
wb-cloudy = Cloudy
wb-shade = Shade
wb-tungsten = Tungsten
wb-fluorescent = Fluorescent
wb-flash = Flash
wb-custom = Custom
wb-auto = Auto
gallery-theme-paper = Paper
gallery-theme-night = Night
gallery-theme-museum = Museum
gallery-theme-darkroom = Darkroom
gallery-theme-instant = Instant photos
gallery-theme-ocean = Ocean
gallery-theme-vintage = Vintage
gallery-theme-blossom = Blossom
gallery-layout-grid = Square grid
gallery-layout-masonry = Columns
gallery-layout-rows = Rows
crop-free = Free
crop-original = Original shape
crop-square = Square
crop-4-3 = 4 × 3
crop-3-2 = 3 × 2 (10 × 15 print)
crop-16-9 = 16 × 9 (wide screen)

## Editor (src/edit_view.rs)

edit-slider-hint =
    { $tip }
    Double-click to reset
edit-loading = The picture is still loading.
edit-straightened = Straightened by { $angle }°.
edit-straightened-perspective = Straightened by { $angle }°, perspective corrected ({ $vertical }).
edit-already-level = This picture already looks level.
edit-no-horizon = No clear horizon or vertical lines found to straighten by.
edit-histogram = Histogram and camera info
edit-hist-luma = Gray
edit-hist-luma-hint = Brightness of the pixels
edit-hist-rgb = RGB
edit-hist-rgb-hint = Red, green and blue channels
edit-unknown-camera = Unknown camera
edit-35mm = (35mm equivalent: { $mm }mm)
edit-focal = Focal Length: { $mm }mm
edit-iso = ISO: { $iso }
edit-no-camera = No camera information in this picture
edit-clip-shadows = shadows { $pct } %
edit-clip-highlights = highlights { $pct } %
edit-clipped = Clipped: { $parts }
edit-clipped-hint = Share of the picture that is pure black or pure white
edit-back = Back to Library
edit-info = Info
edit-info-hint = Properties, location and tags (I)
edit-side-by-side-hint = Show the pictures side by side
edit-stacked-hint = Show one picture above the other
edit-focus-hint = Change the picture the focus is on (where your edits go)
edit-compare = Compare
edit-compare-hint = This picture next to another one, side by side
edit-original = Original
edit-original-hint = Hold to see the picture without your edits (or hold O)
edit-slideshow = Slideshow
edit-fullscreen-hint = Full screen (F11): from this picture on, one after the other, with music
edit-next = Next picture (→)
edit-previous = Previous picture (←)
edit-position = { $n } of { $total }
edit-tab-edit = Edit
edit-tab-presets = Presets
edit-tab-effects = Effects
edit-undo = Undo
edit-undo-hint = Take back the last change (Ctrl+Z)
edit-redo = Redo
edit-list = Edits on this picture:
edit-list-none = (none — this is the original)
edit-step-hint =
    { $label }
    Click to change it
edit-step-remove = Remove this step
edit-list-resize = Drag up or down to make the list taller or shorter
edit-copy-hint = Copy these edits to paste them on other pictures (Ctrl+Shift+C)
edit-paste-n = Paste { $n }
edit-paste-hint = Add the copied edits to this picture (Ctrl+Shift+V)
edit-basic = Basic
edit-advanced = Advanced
edit-wb-help = Click something in the picture that should be neutral gray or white.
edit-crop-help = Drag the box's edges or corners, drag inside it to move it, or draw a new box. Enter applies.
edit-crop-shape = Shape
edit-crop-orientation = Orientation
edit-landscape = Landscape
edit-landscape-hint = Wider than tall
edit-portrait = Portrait
edit-portrait-hint = Taller than wide
edit-apply = Apply
edit-remove-crop = Remove crop
edit-remove-crop-hint = Show the whole picture again
edit-redeye-help = Drag a box around the red eyes. Only red pupils inside the box are darkened.
edit-straighten-title = Straighten
edit-straighten-help = Move the slider until the horizon lines up with the grid.
edit-oneclick = One-click fixes
edit-lucky = I'm feeling lucky
edit-lucky-hint = Exposure, white balance, black point and a little vibrance, all at once (then fine-tune them in Advanced)
edit-auto-exposure = Auto exposure
edit-auto-exposure-hint = Brighten or darken to a balanced exposure
edit-auto-colour = Auto colour
edit-auto-colour-hint = Auto white balance: remove a colour cast
edit-auto-contrast = Auto contrast
edit-auto-contrast-hint = Stretch the darkest and brightest tones
edit-auto-straighten = Auto straighten
edit-auto-straighten-hint = Level a tilted horizon or verticals
edit-tools = Tools
edit-pick-neutral = Pick neutral
edit-pick-neutral-hint = Click something gray to set the white balance
edit-sec-wb = WHITE BALANCE
edit-sec-light = LIGHT
edit-sec-colour = COLOUR
edit-sec-detail = DETAIL
edit-sec-geometry = GEOMETRY
edit-wb-pick = Pick
edit-wb-pick-hint = Click something gray in the picture
edit-s-temperature = Temperature
edit-s-temperature-tip = Bluer (left) or warmer (right)
edit-s-tint = Tint
edit-s-tint-tip = Greener (left) or more magenta (right)
edit-s-exposure = Exposure
edit-s-exposure-tip = Overall brightness, in stops
edit-s-highlights = Highlights
edit-s-highlights-tip = Bright areas: left recovers detail, right brightens
edit-s-shadows = Shadows
edit-s-shadows-tip = Dark areas: right opens them up
edit-s-blacks = Blacks
edit-s-blacks-tip = Black point: left deepens, right lifts
edit-s-contrast = Contrast
edit-s-contrast-tip = Difference between dark and bright
edit-s-saturation = Saturation
edit-s-saturation-tip = All colours
edit-s-vibrance = Vibrance
edit-s-vibrance-tip = Mostly the dull colours; spares skin and already vivid ones
edit-s-clarity = Clarity
edit-s-clarity-tip = Local contrast in the midtones
edit-s-sharpen = Sharpen
edit-s-sharpen-tip = Crisper fine detail
edit-s-noise = Noise
edit-s-noise-tip = Noise reduction: smooths grain while keeping edges
edit-reset-all = Reset all
edit-crop-btn = Crop…
edit-crop-btn-hint = Choose what part of the picture to keep, or change the crop
edit-s-straighten-tip = Turn the picture a little to level the horizon (zooms in to hide the corners)
edit-s-vertical = Vertical
edit-s-vertical-tip = Perspective: right widens the top, to stand up buildings that lean back when shot from below
edit-s-horizontal = Horizontal
edit-s-horizontal-tip = Perspective: right makes the right side taller, for a wall seen at an angle
edit-intensity = Intensity
edit-remove-preset = Remove preset
edit-presets-help = Looks for the whole picture. Click one, then set its intensity.
lut-my-presets = My presets
lut-my-presets-help = Presets made from LUT files (.cube, or a Hald CLUT picture in .png) appear here.
lut-apply = Apply LUT…
lut-apply-tip = Put a LUT file (.cube or Hald CLUT .png) on this picture only
lut-new = New preset from LUT…
lut-new-tip = Keep a LUT file (.cube or Hald CLUT .png) under My presets, for any picture
lut-apply-title = Apply a LUT to this picture
lut-new-title = New preset from a LUT
lut-filter = LUT files (.cube, Hald CLUT .png)
lut-preset-added = Preset “{ $name }” added to My presets.
lut-preset-removed = Preset “{ $name }” removed.
lut-preset-name = Name
lut-preset-rename = Rename
lut-preset-remove = Remove from My presets
lut-preset-tip = A preset made from a LUT file. Right-click to rename or remove it.
lut-missing = The LUT file of this preset is not on this computer: the picture is shown without it.
lut-no-folder = there is no folder to keep LUTs in
lut-too-big = { $file } is too large for a LUT.
lut-not-hald = This picture is not a Hald CLUT.
lut-kind = Only .cube files and Hald CLUT pictures (.png) can be read as LUTs.
lut-unreadable = { $file } can't be read as a LUT: { $error }
edit-effects-add = Add on or around the picture
edit-add-instant = Instant frame
edit-add-text = Text
edit-your-text = Your text
edit-effects-note = Effects go on top of every other edit, always in the same order: vignette, rounded corners, border, text, shadow. Choose one to adjust it here.
edit-p-amount = Amount
edit-p-size = Size
edit-p-width = Width
edit-p-bottom = Bottom
edit-p-colour = Colour
edit-p-darkness = Darkness
edit-p-background = Background
edit-p-radius = Radius
edit-vignette-note = Left of the middle lightens the corners instead.
edit-halo = Soft halo (readable on any picture)
edit-font-default = Built-in font
edit-bold = Bold
edit-italic = Italic
edit-text-box-hint = Drag the text to move it; the square corner resizes it, the round one turns it.
edit-text-level = Level the text
edit-remove-effect = Remove this effect
edit-caption-hint = Make a caption!
edit-print-hint = Print this picture (Ctrl+P)
edit-album = Album
edit-zoom-hint = Zoom (100 % = the photo's real pixels)
edit-zoom-slider-hint = Zoom: left = fit, middle = 1:1, right = 400 % (mouse wheel works too; drag the picture to zoom to 100 % and move it)
edit-one-to-one-hint = Original size (100 %): one photo pixel per screen pixel
edit-fit = Fit
edit-fit-hint = Fit the whole picture in the window (double-click a zoomed picture does the same)
edit-people = People:
edit-person-remove = Remove person
edit-person-add = add person
edit-compare-none = No other picture in this folder
edit-compare-selected = Selected
edit-compare-swap-hint = Click to edit this picture instead
edit-view-loading = Loading…
edit-sharpening = Sharpening…
edit-zoom-label = Zoom { $pct } %
edit-unreadable = This picture can't be read.
edit-full-unreadable = The full picture can't be read.
edit-full-loading = Loading full picture…
edit-draw-box = Drag on the picture to draw a box
edit-click-neutral = Click something that should be gray or white
edit-wb-title = White balance

## Info panel, search, slideshow bar

info-hide-hint = Hide this panel (I)
info-properties = Properties
info-camera = Camera
info-lens = Lens
info-taken = Taken on
info-file-date = { $date } (file date)
info-size = Size
info-megapixels = { $w } × { $h } ({ $mp } MP)
info-file = File
info-focal = Focal length
info-focal-35 = { $f } mm (35 mm: { $e } mm)
info-aperture = Aperture
info-exposure = Exposure
info-folder = Folder
info-sample = Built-in sample picture
info-edits = Edits
info-no-exif = No camera information (EXIF) in this picture.
info-exif = Extended EXIF
info-flash = Flash
info-bias = Exposure bias
info-program = Program
info-metering = Metering
info-distance = Distance
info-colour-space = Colour space
info-gps = GPS position
info-digitized = Digitized
info-modified = Modified
info-software = Software
info-preview = Camera preview
info-preview-hint = { $w } × { $h } pixels, stored in the file
info-all-exif = All EXIF data ({ $n } entries)
info-location = Location
info-set-in-app = Set in AlbumCraft
info-from-gps = From the camera's GPS
info-modify = Modify…
info-modify-hint = Move the pin, rename the place or remove it
info-show-map-hint = Open Places on this picture
info-no-location = No location yet.
info-set-location-hint = Find the place or click it on a map
info-tags = Tags
info-no-tags = No tags yet.
info-remove-tag = Remove this tag
info-add-tag = Add a tag…
info-coords = { $lat }° { $ns }, { $lon }° { $ew }
coord-n = N
coord-s = S
coord-e = E
coord-w = W
info-orient-2 = Mirrored
info-orient-3 = Upside down
info-orient-4 = Mirrored, upside down
info-orient-5 = Mirrored, turned left
info-orient-6 = Turned right (camera held upright)
info-orient-7 = Mirrored, turned right
info-orient-8 = Turned left (camera held upright)
search-remove-hint = Remove from the search
search-hint = Search tags, places, captions…
search-and = and…
search-clear-hint = Clear the search
search-for = Search for “{ $text }”
search-kind-tags = Tags
search-like-chip = Like { $name }
search-looks-like-title = Looks like
search-similar-title = Pictures like this one
search-still-analysing = (analysis still running: some pictures are not ranked yet)
search-show-more = Show more
search-show-more-hint = { $n ->
    [one] One more picture matches less well
   *[other] { $count } more pictures match less well
}
search-like-no-pack = To find similar pictures, download a search pack in Settings › AI features.
search-failed-because = Smart search failed: { $error }
search-failed = the search stopped unexpectedly
search-no-folder = AlbumCraft has no folder for its data
search-pack-failed = Smart search could not start: { $error }
faces-failed = Faces could not be looked for: { $error }
search-not-analysed = This picture is not analysed yet.
music-dialog-title = Music for the slideshow
file-dialog-failed = Could not show the file picker: { $error }
filter-music = Music
ss-previous = Previous (←)
ss-play-pause = Play / pause (Space)
ss-next = Next (→)
ss-seconds = Seconds per picture
ss-interval-off = Off: pictures change only with → or the buttons (Settings, Slideshow)
ss-fade = Fade
ss-motion = Motion
ss-other-music-hint = Choose another music file
ss-exit-full = Exit full screen (F11 or Esc)
ss-exit = Exit (Esc)

## Messages of the window (src/app.rs)

save-failed-prefix = Your library could not be saved:
save-failed =
    { $prefix } { $error }
    Your latest changes are only in this window for now; AlbumCraft keeps trying.
save-ok-again = Your library is saved again.
lib-unreadable-kept =
    Your library file could not be read ({ $error }).

    It was kept as:
    { $backup }

    AlbumCraft started with an empty library. Your pictures themselves are not affected.
lib-unreadable-nosave =
    Your library file could not be read ({ $error }).

    AlbumCraft started with an empty library and won't save any changes this time, so that the file is not overwritten.
dialog-library = Library
crash-title = AlbumCraft closed unexpectedly
crash-text =
    AlbumCraft stopped because of an error the last time it ran. Changes made in the last few seconds before that may be missing.

    Details were written to:
    { $log }

    Please include that file when reporting the problem.
picasa-imported =
    { $n ->
        [one] Brought in stars, captions and edits from the .picasa.ini file of { $n } folder.
       *[other] Brought in stars, captions and edits from the .picasa.ini files of { $n } folders.
    }
copy-no-edits = This picture has no edits to copy.
copied-edits =
    { $n ->
        [one] Copied { $n } edit. Select pictures and paste them (Ctrl+Shift+V).
       *[other] Copied { $n } edits. Select pictures and paste them (Ctrl+Shift+V).
    }
paste-first = Copy the edits of a picture first (Ctrl+Shift+C).
pasted-edits =
    { $n ->
        [one] Pasted the edits onto { $n } picture.
       *[other] Pasted the edits onto { $n } pictures.
    }
no-pictures-to-show = There are no pictures to show.
music-error = No music: { $error }
choose-folder-dialog = Choose a folder of pictures
added-to-album =
    { $n ->
        [one] Added { $n } picture to "{ $name }".
       *[other] Added { $n } pictures to "{ $name }".
    }
trash-samples = Sample pictures can't be moved to the trash.
trash-no-rejects = No picture is rejected. Press X to reject one.
task-trash =
    { $n ->
        [one] Moving { $n } picture to the trash
       *[other] Moving { $n } pictures to the trash
    }
task-email =
    { $n ->
        [one] Preparing { $n } picture for an email
       *[other] Preparing { $n } pictures for an email
    }
default-title = My pictures
gallery-folder-dialog = Make the web gallery in…
task-gallery =
    { $n ->
        [one] Making the web gallery of { $n } picture
       *[other] Making the web gallery of { $n } pictures
    }
movie-save-dialog = Save the movie as…
filter-mp4 = MP4 video
task-movie = Making the movie
scan-truncated = Only the first { $n } pictures are shown: remove some folders from the library to see the rest.
selection-none = No Selection
selection-one = { $name }     { $date }     { $w }x{ $h } pixels     { $size }
selection-several = { $pictures }     { $a }      { $size } on disk
selection-range = { $pictures }     { $a } to { $b }     { $size } on disk

## Collage and contact sheet (src/collage_view.rs)

cstyle-pile = Photo pile
cstyle-pile-tip = Scattered pictures, like prints thrown on a table
cstyle-mosaic = Mosaic
cstyle-mosaic-tip = Pictures of different sizes fill the page
cstyle-frame = Centre stage
cstyle-frame-tip = A mosaic around one big picture in the middle
cstyle-grid = Grid
cstyle-grid-tip = Regular rows and columns
cstyle-film = Film strip
cstyle-film-tip = Pictures on strips of film
cstyle-clothesline = Clothesline
cstyle-clothesline-tip = Instant pictures pegged on lines
cstyle-fan = Fan
cstyle-fan-tip = Spread out like a hand of cards
cstyle-shape = Shape
cstyle-shape-tip = A heart, circle or star made of pictures
cstyle-blend = Multiple exposure
cstyle-blend-tip = The pictures shown through each other (best with 2 to 4)
cstyle-sheet = Contact sheet
cstyle-sheet-tip = Pages of small pictures with a title and their file names
shape-heart = Heart
shape-circle = Circle
shape-star = Star
fmt-a4 = A4
fmt-a3 = A3
fmt-letter = Letter
fmt-10x15 = 10 x 15 cm
fmt-13x18 = 13 x 18 cm
fmt-20x30 = 20 x 30 cm
fmt-square = Square
fmt-wide = Screen (16:9)
grad-vertical = Top to bottom
grad-diagonal = Diagonal
grad-radial = From the centre
collage-need-sheet = Select the pictures for the contact sheet first.
collage-need-two = Select at least two pictures to make a collage.
collage-unreadable = That picture could not be read.
collage-new-layout = New layout
collage-new-layout-hint = Other positions, turns and sizes
collage-shuffle = Shuffle
collage-shuffle-hint = Put the pictures in a random order
collage-spacing = Space between pictures
border-none = None
border-white = White
border-instant = Instant
collage-frame-text = Text on the frames
cap-none = None
cap-caption = Caption
collage-shadows = Shadows
bg-gradient = Gradient
bg-picture = Picture
collage-to = to
collage-use-selected = Use the selected picture
collage-use-selected-hint = Click a picture of the collage first
collage-choose-file = Choose a file…
collage-no-bg = No picture chosen yet
collage-bg-dialog = Background picture
collage-page = Page
collage-size = Picture size
collage-px = { $px } pixels
collage-centre = Put in the middle
collage-put-back = Put back
collage-put-back-hint = Undo the moves of this picture
collage-leave-out = Leave out
collage-leave-out-hint = Take this picture out of the collage (Delete)
collage-title = Title
collage-no-title = No title
collage-no-subtitle = No second line
collage-header = Title on the first page
collage-under = Under each picture
collage-date = Date
collage-pictures = Pictures
collage-page-numbers = Page numbers
collage-sending = Sending page { $page } of { $total } to the printer…
collage-count-pages =
    { $pictures }, { $pages ->
        [one] { $pages } page
       *[other] { $pages } pages
    }
collage-no-printer = No printer is available
collage-save-pdf = Save as PDF…
collage-save-picture = Save picture…
collage-save-picture-hint = Save the collage as a JPEG or PNG picture
collage-file-sheet = Contact sheet
collage-file-collage = Collage
collage-save-pdf-title = Save as PDF
collage-save-picture-title = Save the collage as a picture
filter-pdf = PDF document
filter-jpeg = JPEG picture
filter-png = PNG picture
collage-saving-sheet = Saving the contact sheet…
collage-saving = Saving the collage…
task-save-collage = Saving the collage
collage-printed =
    { $n ->
        [one] Sent { $n } page to { $printer }.
       *[other] Sent { $n } pages to { $printer }.
    }
collage-print-failed = Printing didn't finish: { $error }
collage-hint-swap = Drag a picture onto another to swap them. Click one to select it (Delete leaves it out).
collage-hint-free = Drag a picture to move it, scroll over it to turn it. Click one to select it (Delete leaves it out).
collage-page-of = Page { $page } of { $total }

## Places map (src/map_view.rs)

map-search-still = Still looking for GPS positions in your pictures: try again in a moment.
map-none-located =
    { $n ->
        [one] This picture has no location yet. Select it and click { $icon } (Set location) in the selection bar to place it.
       *[other] None of these { $n } pictures has a location yet. Select them and click { $icon } (Set location) in the selection bar to place them.
    }
map-location-set =
    { $n ->
        [one] Location set for { $n } picture.
       *[other] Location set for { $n } pictures.
    }
map-location-removed =
    { $n ->
        [one] Location removed from { $n } picture.
       *[other] Location removed from { $n } pictures.
    }
map-nothing-online = Nothing found online.
map-set-location = Set location
map-sub-scope =
    { $n } of { $total ->
        [one] { $total } picture
       *[other] { $total } pictures
    } with a location
map-sub-indexing = { $n } with a location · looking for GPS positions…
map-sub-all =
    { $n ->
        [one] { $n } picture with a location
       *[other] { $n } pictures with a location
    }
map-title-scope = Places · { $title }
map-show-whole = Show the whole library
map-online = Online map
map-builtin = Built-in map
map-online-tip = Showing OpenStreetMap. Click to use the built-in map only (no internet connections).
map-builtin-tip = Showing the built-in world map. Click to show detailed maps from OpenStreetMap (downloads map pictures from the internet).
map-show-all = Show all
map-show-all-hint = Zoom to show every picture on the map
map-search-online-hint = Search a place or address
map-search-builtin-hint = Search a city or coordinates
map-no-city-builtin = No city by that name in the built-in list.
map-no-city-hint = No city by that name. Try coordinates, like 44.84, -0.58.
map-cities = CITIES
map-cities-builtin = CITIES (BUILT-IN LIST)
map-searching = Searching online…
map-places-osm = PLACES AND ADDRESSES (OPENSTREETMAP)
map-search-addresses = Search addresses online   (Enter)
map-where = Where were these taken?
map-where-help = Search for a place above, or click on the map to drop a pin. You can drag the pin afterwards.
map-name-hint = Name of the place (optional)
map-drag-pin = Drag the pin to adjust it.
map-drag-pin-offline = Drag the pin to adjust it. Online maps show streets.
map-set-n =
    { $n ->
        [one] Set location for { $n } picture
       *[other] Set location for { $n } pictures
    }
map-remove-location = Remove location
map-remove-location-hint = These pictures will have no location, even if the camera stored one (the files are not changed)
map-close-hint = Close (Esc)
map-change-location = Change location…
map-select-in-library = Select in library
map-select-in-library-hint = Select these pictures in the library
map-show-hint = Show on the map
map-preparing = Preparing the map…
map-hover = { $pictures } · { $place }
map-credit-builtin = Built-in map: Natural Earth · GeoNames
map-problem = { $problem }. Showing the built-in map.
map-empty-indexing = Looking for GPS positions in your pictures…
map-empty =
    No pictures with a location yet.

    Pictures from phones and GPS cameras show up here by themselves. To place others, select them and click { $icon } (Set location) in the selection bar.

## Import (src/import_view.rs)

import-subtitle = Copy pictures into your library
import-from = From
import-choose = Choose…
import-refresh-hint = Look for cards and drives again, and read the folder again
import-hide-dups = Hide the { $n } already in the library
import-dups-hint = Pictures with the same content as one in your library, even under another name
import-uncheck-all = Uncheck all
import-check-all = Check all
import-copy-into = Copy into
import-another-folder = Another folder…
import-name-hint = New folder name, e.g. Summer in Spain
import-checked = { $chosen } of { $shown } checked. Nothing is overwritten; the originals are not changed.
import-go =
    { $n ->
        [one] Import { $n } picture
       *[other] Import { $n } pictures
    }
import-dest-dialog = Put the new folder in…
import-from-dialog = Import pictures from…
import-pick-dest = Choose where to put the new folder.
import-running = An import is still running: wait for it to finish (see the status bar).
import-started =
    { $n ->
        [one] Importing { $n } picture into { $path }…
       *[other] Importing { $n } pictures into { $path }…
    }
import-listing-in = Looking for pictures in { $from }…
import-none-in = No pictures in { $path }.
import-choose-another = Choose another folder…
import-heading = Import from a memory card, a camera or a folder
import-copy-note = The pictures are copied into a new folder of your library. The originals are not changed.
import-no-cards = No memory card or camera found. Plug one in and click { $icon } above.
import-instead = To show pictures where they already are, without copying them:
import-add-instead = add a folder to the library instead
import-all-dups =
    { $n ->
        [one] The picture is already in your library.
       *[other] All { $n } pictures are already in your library.
    }
import-show-anyway = Show them anyway
import-truncated = Only the first { $n } pictures are listed.
import-group-hint = Check or uncheck this whole group
import-in-library = In the library
import-click-preview = Click a picture to see it here
import-this = Import this picture
import-this-hint = Space
import-already = already in your library

## Print (src/print_view.rs)

print-select-first = Select the pictures you want to print first.
print-page-layout = Page Layout
print-layout-full = Full Page
print-size-add = Add a size…
print-size-usual = Usual sizes
print-size-own = Or your own:
print-size-add-own = Add this size
print-size-remove = Remove this size
print-size-too-large = Larger than the paper: printed as big as fits.
print-shrink = Shrink to Fit
print-shrink-hint = The whole picture is printed, with white space where the shapes differ
print-crop = Crop to Fit
print-crop-hint = The picture fills the print size; edges that don't fit are cut off
print-options = Border and Text Options
print-border = Border
print-no-border = No border
print-thin-line = Thin black line
print-white-border = White border
print-text-under = Text under each picture
print-no-text = No text
print-printer = Printer
print-no-printer-found = No printer found
print-setup = Printer Setup…
print-setup-hint = Paper size, orientation and the printer's own settings
print-paper = Paper
print-default = Printer default
print-no-answer = No printer answered — showing an A4 page
print-paper-describe = { $dpi } dpi, { $w } x { $h } in ({ $orientation })
print-copies = Copies per picture
print-copies-n =
    { $n ->
        [one] { $n } copy
       *[other] { $n } copies
    }
print-counts =
    { $pictures }, { $prints ->
        [one] { $prints } print
       *[other] { $prints } prints
    }
print-cancel = Cancel  { $icon }
print-go = Print  { $icon }
print-review = Review
print-review-hint = Check that each picture has enough pixels for its print size
print-none-left = There are no pictures left to print.
print-job-printed =
    { $n ->
        [one] Sent { $n } page to { $printer }.
       *[other] Sent { $n } pages to { $printer }.
    }
print-preview = Preview
print-ready = All of your pictures are ready to print.
print-too-small = Some of your pictures are too small to print well.  You can remove these pictures, print them anyway, or cancel and change the print size.
print-quality-best = Best quality ({ $ppi } pixels/inch)
print-quality-good = Good quality ({ $ppi } pixels/inch)
print-quality-bad = Bad quality ({ $ppi } pixels/inch)

## Results of background work (src/backend.rs)

backend-no-data-dir = No folder for application data was found.
backend-cache-fail = The cache could not be emptied ({ $error })
backend-save-both = Another AlbumCraft had changed the same notes. Yours are saved; the library as the other one left it is kept in { $path }
fail-export = Could not export: unexpected error.
fail-trash = Could not move the pictures to the trash: unexpected error.
fail-email = Could not prepare the email: unexpected error.
fail-gallery = Could not make the web gallery: unexpected error.
fail-movie = Could not make the movie: unexpected error
fail-collage = Could not save the collage: unexpected error.
fail-download = The download stopped: unexpected error.
analysis-no-data-dir = No folder for application data was found.
analysis-stopped = The analysis of the pictures was stopped: it failed { $n } times in a row ({ $error }). It will be tried again the next time AlbumCraft starts.
pack-nothing-downloaded = Nothing was downloaded: { $error }.
pack-downloaded = { $pack } is downloaded ({ $size }).
pack-download-stopped = The download of { $pack } was stopped. Starting it again continues where it was.
pack-download-failed = { $pack } could not be downloaded. { $error }
export-nothing = Nothing was exported: { $error }.
export-result =
    Exported { $ok } of { $total ->
        [one] { $total } picture
       *[other] { $total } pictures
    } to { $path }
export-stopped = The export was stopped before the end.
export-failed-list = Not exported:
export-more = … and { $n } more
gallery-ready =
    The web gallery is ready:
    { $path }
gallery-left-out =
    { $n ->
        [one] { $n } picture could not be read and was left out.
       *[other] { $n } pictures could not be read and were left out.
    }
gallery-stopped = The web gallery was not made: stopped.
gallery-failed = Could not make the web gallery: { $error }
movie-ready =
    The movie is ready:
    { $path }
movie-stopped = The movie was not made: stopped.
movie-symlink = The movie destination { $path } is a symbolic link. Choose a different file.
movie-adjusted-exists = Adding .mp4 gives { $path }, which already exists. Choose the exact .mp4 file to confirm replacement, or choose another name.
movie-failed = Could not make the movie: { $error }
collage-saved-many =
    Saved { $n } pictures, the first one is:
    { $path }
collage-saved =
    Saved:
    { $path }
collage-save-failed = Could not save the collage: { $error }
import-unexpected = The import stopped unexpectedly.
import-summary =
    { $n ->
        [one] Imported { $n } picture into { $path }.
       *[other] Imported { $n } pictures into { $path }.
    }
import-already-there =
    { $n ->
        [one] { $n } was already there.
       *[other] { $n } were already there.
    }
import-was-stopped = The import was stopped before the end.
import-failed-count = { $n } could not be copied:

## Dates, numbers and sizes (applied to the core crate by src/i18n.rs)

locale-months-short = Jan, Feb, Mar, Apr, May, Jun, Jul, Aug, Sep, Oct, Nov, Dec
locale-months-long = January, February, March, April, May, June, July, August, September, October, November, December
# how a date reads; $month is the short name
locale-date = { $month } { $day }, { $year }
locale-decimal = .
locale-group = ,
locale-unit-kb = KB
locale-unit-mb = MB
locale-unit-gb = GB

## Messages made by the core crate (src/msg.rs in the core; each has its English at the place that makes it)

import-name-empty = Type a name for the new folder.
import-name-chars = A folder name can't contain / \ : * ? " < > |
import-name-long = That folder name is too long.
import-drive = Drive { $letter }:
import-mkdir-fail = The folder { $path } could not be made: { $error }
import-too-many = too many files with this name
import-appeared = a file with this name appeared during the copy
export-logo-bad = the logo { $path } can't be read ({ $error })
export-unreadable = the picture could not be read
gallery-too-many = too many galleries with this name here
gallery-none-read = none of the pictures could be read
movie-no-pictures = no pictures
root-already = That folder is already in the library.
root-inside = That folder is already in the library, as part of { $outer }.
root-excluded = That folder is inside { $folder }, which is left out of the library.
exclude-is-root = That is a library folder: remove it instead.
exclude-outside = That folder is not inside a library folder.
tag-empty-name = A tag needs a name.
tag-no-comma = A tag can't contain a comma.
tag-not-found = There is no tag { $tag }.
tag-into-own-child = { $tag } is under { $from }: move it out first.
tag-under-itself = A tag can't go under itself or a tag under it.
tag-exists = There is a tag { $tag } already.
library-folder-unreachable = the folder of the library, { $folder }, can't be reached
library-not-a-folder = { $folder } is not a folder.
library-none-there = There is no library in { $path }.
library-changed-unusable = { $path } was changed by another program and can't be read any more: it was not written over.
exclude-already = That folder is already left out.
name-empty = Type a name.
name-bad-char = A name can't contain { $char }.
name-dot = A name can't end with a dot.
name-long = That name is too long.
move-no-parent = { $path } has no folder.
move-no-name = { $path } has no name.
move-sample = Sample pictures can't be moved or renamed.
move-missing = { $path } is not there any more.
move-into-itself = A folder can't be moved into itself.
move-no-folder = The folder { $path } doesn't exist.
move-taken = { $name } already exists there.
move-failed = Could not move { $path }: { $error }
move-outside = { $path } is not in the library: choose a folder inside a library folder.
move-stopped = Stopped: { $path } was not moved.
move-original-left = { $to } was copied, but the original { $path } could not be removed ({ $error }): both are there now.
deleted-for-good = { $n ->
    [one] Deleted { $n } item for good.
   *[other] Deleted { $n } items for good.
}
deleted-stopped = Stopped before the end.
online-tile-bad = a map tile could not be read: { $error }
online-map-down = Online map not reachable ({ $error })
online-search-down = The online search is not reachable ({ $error }).
online-search-odd = Unexpected answer from the online search: { $error }
collage-nothing = there is nothing to save
collage-extension = save as .pdf, .png or .jpg
collage-page-fail = a page could not be drawn
geo-near = Near { $name }
mail-no-pictures = no pictures to attach
mail-copies-fail = Could not make the copies for the email: { $error }
mail-stopped = The email was not prepared: stopped.
mail-none-read = Could not make the copies for the email: none of the pictures could be read.
mail-left-out =
    { $n ->
        [one] { $n } picture could not be read and was left out.
       *[other] { $n } pictures could not be read and were left out.
    }
mail-opened =
    A new message with { $n ->
        [one] { $n } picture
       *[other] { $n } pictures
    } is open in your mail program.{ $left_out }
mail-asked =
    Your mail program was asked for a new message with { $n ->
        [one] { $n } picture
       *[other] { $n } pictures
    }. If they are not attached, attach them from:
    { $path }{ $left_out }
mail-open-fail =
    Could not open your mail program ({ $error }).
    The small copies of { $n ->
        [one] { $n } picture
       *[other] { $n } pictures
    } are in:
    { $path }
    Attach them to your message.{ $left_out }
mail-too-many = too many pictures
mail-no-mapi = no mail program (mapi32.dll: { $error })
mail-no-attach = the mail program does not take attachments (no MAPISendMailW)
mail-refused = the mail program refused the message (MAPI error { $code })
mail-open-mail = could not open Mail: { $error }
mail-open-mail-short = could not open Mail
mail-no-xdg = xdg-email (from xdg-utils) is not installed
mail-xdg-fail = could not start xdg-email: { $error }
gallery-html-lang = en
gallery-count = { $n ->
    [one] { $n } picture
   *[other] { $n } pictures
}
gallery-close = Close
gallery-prev = Previous
gallery-next = Next
gallery-zoom = Zoom
sheet-count = { $n ->
    [one] { $n } picture
   *[other] { $n } pictures
}

# Tag proposals: the built-in vocabulary (core vocabulary.rs). Short tag names, capitalised.
tag-beach = Beach
tag-sea = Sea
tag-coast = Coast
tag-island = Island
tag-harbour = Harbour
tag-lake = Lake
tag-river = River
tag-waterfall = Waterfall
tag-mountain = Mountains
tag-hills = Hills
tag-valley = Valley
tag-forest = Forest
tag-countryside = Countryside
tag-field = Fields
tag-vineyard = Vineyard
tag-desert = Desert
tag-glacier = Glacier
tag-volcano = Volcano
tag-cave = Cave
tag-park = Park
tag-garden = Garden
tag-city = City
tag-skyline = Skyline
tag-street = Street
tag-old-town = Old town
tag-village = Village
tag-market = Market
tag-square = Town square
tag-home = At home
tag-kitchen = Kitchen
tag-restaurant = Restaurant
tag-cafe = Café
tag-bar = Bar
tag-hotel = Hotel
tag-office = Office
tag-school = School
tag-museum = Museum
tag-stadium = Stadium
tag-airport = Airport
tag-station = Train station
tag-road = Road
tag-campsite = Camping
tag-farm = Farm
tag-zoo = Zoo
tag-aquarium = Aquarium
tag-underwater = Underwater
tag-sky = Sky
tag-architecture = Architecture
tag-church = Church
tag-cathedral = Cathedral
tag-temple = Temple
tag-mosque = Mosque
tag-castle = Castle
tag-palace = Palace
tag-ruins = Ruins
tag-monument = Monument
tag-statue = Statue
tag-tower = Tower
tag-lighthouse = Lighthouse
tag-bridge = Bridge
tag-house = House
tag-interior = Interior
tag-stairs = Stairs
tag-window = Window
tag-door = Door
tag-snow = Snow
tag-ice = Ice
tag-rain = Rain
tag-fog = Fog
tag-storm = Storm
tag-rainbow = Rainbow
tag-clouds = Clouds
tag-sunset = Sunset
tag-sunrise = Sunrise
tag-night = Night
tag-northern-lights = Northern lights
tag-stars = Starry sky
tag-moon = Moon
tag-autumn = Autumn
tag-spring = Spring
tag-summer = Summer
tag-winter = Winter
tag-flowers = Flowers
tag-tree = Trees
tag-leaves = Leaves
tag-mushroom = Mushrooms
tag-rocks = Rocks
tag-sand = Sand
tag-portrait = Portrait
tag-selfie = Selfie
tag-group = Group photo
tag-family = Family
tag-couple = Couple
tag-baby = Baby
tag-children = Children
tag-friends = Friends
tag-crowd = Crowd
tag-wedding = Wedding
tag-birthday = Birthday
tag-christmas = Christmas
tag-easter = Easter
tag-halloween = Halloween
tag-new-year = New Year
tag-fireworks = Fireworks
tag-party = Party
tag-concert = Concert
tag-festival = Festival
tag-parade = Parade
tag-graduation = Graduation
tag-picnic = Picnic
tag-barbecue = Barbecue
tag-dinner = Dinner
tag-ceremony = Ceremony
tag-performance = Show
tag-dance = Dance
tag-travel = Travel
tag-hiking = Hiking
tag-climbing = Climbing
tag-skiing = Skiing
tag-snowboard = Snowboarding
tag-sailing = Sailing
tag-surfing = Surfing
tag-swimming = Swimming
tag-diving = Diving
tag-kayak = Kayaking
tag-fishing = Fishing
tag-cycling = Cycling
tag-running = Running
tag-football = Football
tag-tennis = Tennis
tag-golf = Golf
tag-basketball = Basketball
tag-horse-riding = Horse riding
tag-sport = Sport
tag-camping = Camping trip
tag-gardening = Gardening
tag-cooking = Cooking
tag-reading = Reading
tag-music = Music
tag-games = Games
tag-sightseeing = Sightseeing
tag-road-trip = Road trip
tag-animals = Animals
tag-dog = Dog
tag-cat = Cat
tag-bird = Bird
tag-horse = Horse
tag-cow = Cows
tag-sheep = Sheep
tag-goat = Goat
tag-pig = Pig
tag-chicken = Chickens
tag-duck = Ducks
tag-fish = Fish
tag-insect = Insects
tag-butterfly = Butterfly
tag-rabbit = Rabbit
tag-deer = Deer
tag-wildlife = Wildlife
tag-whale = Whale
tag-seal = Seal
tag-elephant = Elephant
tag-food = Food
tag-meal = Meal
tag-breakfast = Breakfast
tag-cake = Cake
tag-dessert = Dessert
tag-bread = Bread
tag-fruit = Fruit
tag-vegetables = Vegetables
tag-seafood = Seafood
tag-pizza = Pizza
tag-coffee = Coffee
tag-wine = Wine
tag-beer = Beer
tag-drinks = Drinks
tag-car = Car
tag-vintage-car = Vintage car
tag-motorbike = Motorbike
tag-bicycle = Bicycle
tag-bus = Bus
tag-train = Train
tag-tram = Tram
tag-plane = Aeroplane
tag-boat = Boat
tag-ship = Ship
tag-truck = Truck
tag-tractor = Tractor
tag-toys = Toys
tag-books = Books
tag-art = Art
tag-street-art = Street art
tag-sculpture = Sculpture
tag-instrument = Musical instrument
tag-computer = Computer
tag-phone = Phone
tag-clock = Clock
tag-black-and-white = Black and white
tag-macro = Close-up
tag-aerial = Aerial view
tag-panorama = Panorama
tag-landscape = Landscape
tag-silhouette = Silhouette
tag-reflection = Reflection
tag-long-exposure = Long exposure
tag-golden-hour = Golden hour
tag-backlight = Backlight
tag-minimalist = Minimalist
tag-abstract = Abstract
tag-vintage = Vintage
tag-lights = City lights
tag-screenshot = Screenshot
tag-document = Document
tag-receipt = Receipt
tag-whiteboard = Whiteboard
tag-map = Map
tag-sign = Sign
tag-ticket = Ticket

## The check for a newer release and its prompt (src/updates.rs)
update-available = { $app } { $version } is available with the latest features and bug fixes.
update-versions = v{ $from } to { $to }
update-by = by { $developer }
update-whats-new = What's new
update-badge = Update
update-and-restart = Update and Restart
update-restart = Restart to Update
update-save-and-update = Save and Update
update-download = Download
update-later = Later
update-dismiss = Dismiss
update-close = Close
update-ok = OK
update-check-again = Check Again
update-saving = Saving your work...
update-downloading = Downloading and installing update…
update-checking = Checking for updates…
update-installing = Installing update…
update-ready-windows = Update ready. Close { $app } to install it.
update-ready = The update is installed. Close { $app } to finish; it restarts by itself.
update-updated = { $app } updated to { $version }.
update-install-failed = The update could not be installed: { $reason }
update-failed = The update failed unexpectedly.
update-stopped = The update stopped unexpectedly.
update-check-failed = Could not check for updates.
update-all-releases = All releases are listed at { $url }
update-up-to-date = { $app } { $version } is the newest version available.
update-managed = { $app } { $version } follows the version chosen in the launcher, so it does not update itself.
update-manual = Cannot auto-update this installation type. Please download manually.
update-start-failed = Couldn't start the update ({ $error })
update-wait-for-work = Wait for the work in progress (export, import…) to finish; the update restarts the app.

## Videos (video_view.rs)
# the text the Immich server read in a picture (OCR)
info-text-found = Text found
# pictures and albums others share with the account on the Immich server
immich-shared-by = Shared by { $name }
immich-album-view-only = “{ $name }” is shared with you by { $owner } to look at: only they can change it.
immich-shared-local-hint = Someone else’s picture: only they can change it on the server. Your notes and edits stay on this computer.
immich-trash-not-yours = { $n } of these pictures are shared by someone else: only their owner can delete them.
info-shared-by = Shared by
info-length = Length
video-panel = Video
video-details = { $width } × { $height } · { $fps } fps · { $codec }
video-no-sound = No sound
video-part = Part played
video-plays = From { $from } to { $to }
video-set-start = Start here
video-set-start-hint = The video starts playing at the frame shown ([)
video-set-end = End here
video-set-end-hint = The video stops playing at the frame shown (])
video-whole = Play the whole video
video-thumbnail = Thumbnail
video-use-frame = Use this frame
video-use-frame-hint = The library shows the frame shown for this video
video-default-frame = Default frame
video-keys = Space plays and pauses, [ and ] set the start and the end, comma and full stop step one frame, M turns the sound off and on.
video-play = Play (Space)
video-pause = Pause (Space)
video-sound-on = Sound
video-sound-off = Muted
video-sound-hint = Turn the sound off or on (M)
video-unreadable = This video can't be played.

## Immich server
immich-title = Connect to an Immich server
immich-intro = AlbumCraft shows the server's pictures with their ratings, favourites, captions, tags, people and albums. What you change here is sent back to the server, so the Immich apps show it too.
immich-address = Server address
immich-email = Email
immich-password = Password
immich-sign-in = Sign in
immich-signing-in = Signing in…
immich-bad-address = This address can't be used: { $why }
immich-unreachable = The server can't be reached: { $error }
immich-wrong-login = The email or password is wrong.
immich-no-password = This server signs in through OAuth only, which AlbumCraft can't do yet.
immich-too-old = Immich { $version } is not supported: update the server to the latest Immich.
immich-failed = Immich: { $error }
immich-trashed = { $n ->
        [one] Moved 1 picture to the server's trash.
       *[other] Moved { $n } pictures to the server's trash.
    }
immich-waiting = { $n ->
        [one] 1 change waiting
       *[other] { $n } changes waiting
    }
immich-waiting-hint = Changes made here that the server has not received yet. They are kept on this computer and sent as soon as the server answers.
immich-refused = The server refused a change ({ $what }): { $error }
immich-edits-taken = { $n ->
        [one] A crop or turn made in Immich was taken into the edits of 1 picture.
       *[other] Crops or turns made in Immich were taken into the edits of { $n } pictures.
    }
immich-recipe-too-large = the edits are too large to keep on the server
ctx-publish-edited = Publish edited version to Immich
ctx-publish-edited-hint = Upload the picture as edited here, stacked on the original, so Immich's apps show it with all its edits. Uses space on the server; publishing again replaces it.
task-publish = { $n ->
        [one] Publishing 1 edited picture
       *[other] Publishing { $n } edited pictures
    }
immich-published = { $n ->
        [one] Published 1 edited picture to the server.
       *[other] Published { $n } edited pictures to the server.
    }
ctx-send-immich = Send to Immich
folder-send-immich = Send folder to Immich
ctx-send-immich-hint = Upload to the Immich server the pictures it doesn't have yet, with their ratings, captions, tags, edits and albums. The files here are not changed.
task-send = { $n ->
        [one] Sending 1 picture to Immich
       *[other] Sending { $n } pictures to Immich
    }
immich-sent = Sent to the server: { $uploaded }. Already there: { $already }.
immich-send-was-stopped = Stopped before the end: send again to send the rest.
task-copy-from-server = { $n ->
        [one] Copying 1 picture from Immich
       *[other] Copying { $n } pictures from Immich
    }
drop-to-album = { $n ->
        [one] Put 1 picture in { $name }
       *[other] Put { $n } pictures in { $name }
    }
drop-send-immich = { $n ->
        [one] Send 1 picture to Immich
       *[other] Send { $n } pictures to Immich
    }
drop-copy-here = { $n ->
        [one] Copy 1 picture from Immich into { $folder }
       *[other] Copy { $n } pictures from Immich into { $folder }
    }
immich-copied = Copied from the server into { $folder }: { $copied }. Already there: { $already }.
immich-copy-was-stopped = Stopped before the end: copy again to copy the rest.
immich-no-original = the original could not be downloaded
immich-not-signed-in = Sign in to the Immich server first.
immich-send-stopped = { $n } not sent: { $error }
immich-notes-unreadable = The notes kept for this server can't be read ({ $error }); they were left as they are.
immich-not-here = Not available for the pictures of an Immich server.
immich-switch-hint = The pictures of { $server }
immich-section = Immich – { $name }
immich-all-pictures = All server pictures
immich-new-album = New album on the server
immich-sync-now = Read changes now
immich-empty = No pictures on the server yet.
immich-album-local-left = { $n ->
    [one] 1 picture of this computer was left out: an album of the server holds only its pictures. Send it to the server first.
   *[other] { $n } pictures of this computer were left out: an album of the server holds only its pictures. Send them to the server first.
}
immich-syncing = Immich: reading changes…
immich-up-to-date = Immich: up to date
immich-offline = Immich: offline
immich-signed-out = Immich: signed out
immich-reading-tags = Reading tags { $done } / { $total }
immich-search-failed = The server's smart search failed: { $error }
immich-person-hide-hint = Keep this person out of the People list, on the server too (a stranger). Their faces stay on the server.
immich-person-from-server = Immich
immich-person-from-server-hint = Faces found and grouped by the Immich server
immich-person-name-empty = A name is needed.
immich-person-hidden = a person hidden
menu-immich-connect = Connect to Immich…
menu-immich-sign-out = Sign out of Immich
menu-immich-show = Show the server's pictures
menu-immich-hide = Hide the server's pictures
# XMP (xmp_view.rs, backend.rs, settings_view.rs)
ctx-write-xmp = Write notes to XMP
ctx-write-xmp-hint = Put the rating, caption, tags, people and edits in the pictures' XMP, for other photo programs
settings-xmp-title = XMP
settings-xmp-intro = At each scan, AlbumCraft reads the notes other photo programs keep in XMP, inside the picture or in a sidecar file next to it. Write notes to XMP, in a picture's menu, puts AlbumCraft's notes there.
settings-xmp-embedded = Change the XMP inside picture files
settings-xmp-embedded-hint = When a picture already has XMP inside (JPEG, PNG), write the notes there. Off: they go into a sidecar file (photo.jpg.xmp) and the picture file is not changed.
xmp-read = { $n ->
        [one] Notes of one picture brought in from its XMP
       *[other] Notes of { $n } pictures brought in from their XMP
    }
xmp-read-failures = XMP could not be read for { $n } pictures. Existing library notes were preserved.
xmp-write-unverified = XMP was written for { $n } pictures whose changes could not be verified. Scan again to check the saved XMP.
xmp-task = { $n ->
        [one] Writing the XMP of one picture
       *[other] Writing the XMP of { $n } pictures
    }
xmp-result =
    Notes written to the XMP of { $ok } of { $total ->
        [one] { $total } picture
       *[other] { $total } pictures
    } ({ $sidecars } in sidecar files, { $inside } inside the pictures)
xmp-stopped = The writing was stopped before the end.
xmp-failed-list = Not written:
fail-xmp = Could not write the XMP: unexpected error.
settings-export-notes = Include the notes (XMP)
settings-export-notes-hint = The rating, caption, tags and people, in the copy's XMP, for other photo programs and websites. The location follows the setting above.
export-notes = Notes (XMP)
export-notes-hint = The rating, caption, tags and people, in the copy's XMP.
settings-export-original-colours = Keep the original's colour space
export-original-colours = Original colour space
export-original-colours-hint = Copies of Display P3 or Adobe RGB pictures keep their colours and profile, for printing or editing elsewhere. Off: every copy is sRGB, which every screen and website shows right. Emailed copies are always sRGB.

# folder_dates.rs: a folder's pictures were taken from one date to another
folder-dates = { $first } – { $last }

## Date taken (src/date_view.rs; taken-* are made by the core crate's taken.rs)

ctx-date = Date taken…
info-date-hint = Change the date taken…
date-title = Date taken
date-intro = { $n ->
    [one] When this picture was taken. The file itself is not changed.
   *[other] When these { $n } pictures were taken. The files themselves are not changed.
}
date-mode-set = The same date for all
date-mode-shift = Move every date by the same amount (the camera's clock was off)
date-shift-intro = Type the real date and time of { $name } (now { $date }): the others move by the same amount.
date-shift-by = Moves every picture by { $by }
date-shift-none = no change
date-shift-years = { $n ->
    [one] { $n } year
   *[other] { $n } years
}
date-shift-days = { $n ->
    [one] { $n } day
   *[other] { $n } days
}
date-unknown-parts = Leave the month, day or time empty when you don't know them.
date-year = Year
date-month = Month
date-day = Day
date-time = Time
date-time-hint = if known
date-unknown = Not known
date-apply = Set date
date-reset = Use the file's date
date-reset-hint = Forget the date set in AlbumCraft and use the one in the file again
date-bad-year = Type a year, such as 1978.
date-bad-day = That day does not exist.
date-bad-time = Write the time as 10:30.
date-shift-needs-day = Moving the dates needs the exact day.
date-changed = { $n ->
    [one] Date changed for 1 picture.
   *[other] Date changed for { $n } pictures.
}
date-left-alone = { $left ->
    [one] 1 picture without an exact date was left as it was.
   *[other] { $left } pictures without an exact date were left as they were.
}
date-month-year = { $month } { $year }
taken-bad-date = { $text } is not a date (write it as 1978, 1978-07, 1978-07-14 or 1978-07-14T10:30)
taken-bad-year = the year must be between { $first } and { $last }

# Locations from a GPS track (geotag_view.rs; core geotag.rs)
ctx-geotag = Locations from a GPS track…
ctx-geotag-hint = Place the pictures along a GPX track log, by the time each was taken
geotag-title = Locations from a GPS track
geotag-intro = { $n ->
    [one] The picture gets the position the GPS track had when it was taken. The file itself is not changed.
   *[other] Each of these { $n } pictures gets the position the GPS track had when it was taken. The files themselves are not changed.
}
geotag-pick-title = GPX track logs
geotag-filter = GPX track logs
geotag-no-file = No track chosen yet.
geotag-pick = Choose GPX files…
geotag-reading = Reading the track and the pictures' dates…
geotag-read-failed = the track could not be read
geotag-track-span = { $points ->
    [one] 1 point, at { $from } (this computer's time)
   *[other] { $points } points, from { $from } to { $to } (this computer's time)
}
geotag-zone = Pictures' time zone
geotag-zone-pictures = As the pictures say, else this computer's
geotag-clock = Camera clock
geotag-clock-right = Right
geotag-clock-slow = Slow
geotag-clock-fast = Fast
geotag-by = by
geotag-gap = At most
geotag-gap-hint = from a track point
geotag-replace = Also replace the locations pictures already have
geotag-will-place = { $n ->
    [one] 1 picture will be placed.
   *[other] { $n } pictures will be placed.
}
geotag-outside = { $n ->
    [one] 1 taken when nothing was logged
   *[other] { $n } taken when nothing was logged
}
geotag-kept = { $n ->
    [one] 1 keeps its location
   *[other] { $n } keep their location
}
geotag-no-date = { $n ->
    [one] 1 without a date and time
   *[other] { $n } without a date and time
}
geotag-best-zone = { $n ->
    [one] In { $zone }, 1 would be placed.
   *[other] In { $zone }, { $n } would be placed.
}
geotag-use-zone = Use it
geotag-apply = Set locations
geotag-apply-show = Set and show on map
geotag-done = { $n ->
    [one] Location set for 1 picture.
   *[other] Location set for { $n } pictures.
}
geotag-map-title = Placed from the track
geotag-gpx-too-large = { $name } is too large to be a track log
geotag-no-points = the track log has no timed points

info-persons = People
persons-show-boxes = Show faces on the picture
persons-no-faces = No faces found in this picture.
persons-unnamed = Unnamed person
persons-add-face = Add a face
persons-add-face-hint = Draw a box around a face the program missed
persons-remove-face = Remove this face
face-added = Face added
face-removed = Face removed

ctx-not-person = Not { $name }
ctx-not-this-person = Not this person
ctx-not-person-hint = These pictures are not of this person: the faces are taken out of the group and the name typed on them is removed
ctx-split-person = Make a new person of these
ctx-split-person-hint = For a group of two look-alikes: the faces of the selected pictures become a person of their own, and the other faces that match them follow
persons-use-name = Put this face with this person

dialog-person = Person
person-name-label = Name
person-name-empty = Type a name.
person-name-taken = Another person is already called { $name }. To make them one person, drag one onto the other in the sidebar.
person-edit = Edit person…
person-edit-hint = Name, caption and description of this person
person-remove = Remove person
person-remove-hint = Takes the name off the pictures and keeps the faces out of the list of people (they can be shown again from the People page)
person-removed = { $name } removed
person-removed-unnamed = Person removed

dialog-delete-faces = Delete all face data
delete-faces-question = Delete every face found in your pictures, the groups and the saved face pictures from this computer? The names you gave, your corrections and the names typed on pictures stay. Finding faces is turned off; you can turn it on again in Settings, and the pictures will be looked at again.
delete-faces-yes = Delete face data
delete-faces-done = Face data deleted
settings-faces-delete = Delete all face data…
settings-faces-delete-hint = Removes the faces found, their groups and the saved face pictures from this computer; names and corrections stay
ctx-no-faces = Leave out of face detection
ctx-no-faces-hint = Paintings, posters, screenshots of games: their faces are not looked for, and not shown with the people
ctx-faces-again = Look for faces again
ctx-faces-again-hint = Faces are looked for here again and shown with the people
ctx-no-faces-by-folder = Left out of face detection with { $folder }
notice-no-faces = Left out of face detection
notice-faces-again = Faces are looked for again
settings-faces-excluded = Left out of face detection
settings-faces-excluded-none = Nothing is left out. Right-click pictures or a folder to leave them out (paintings, screenshots of games).
settings-faces-excluded-remove-hint = Look for faces here again
movie-encode-failed = The movie could not be made: { $error }

## Batch rename
ctx-batch-rename = Rename pictures…
ctx-batch-rename-hint = Find and replace text in the names of the selected pictures, with a preview
folder-batch-rename = Rename pictures…
batch-rename-title = Rename pictures
batch-rename-intro = { $n ->
    [one] Find text in the name of one picture and replace it. Files of the same name (a raw file and its JPEG) and XMP sidecars are renamed with it.
   *[other] Find text in the names of { $count } pictures and replace it. Files of the same name (a raw file and its JPEG) and XMP sidecars are renamed with them.
}
batch-rename-no-files = Sample pictures and server pictures can't be renamed.
batch-rename-preset = Preset:
batch-rename-preset-none = No preset
batch-rename-preset-empty = No preset saved yet
batch-rename-preset-name = Preset name
batch-rename-preset-save = Save preset
batch-rename-preset-saved = Preset { $name } saved
batch-rename-preset-delete = Delete preset
batch-rename-find = Find:
batch-rename-replace = Replace with:
batch-rename-match-case = Match case
batch-rename-lower-ext = Lower-case extensions (.JPG → .jpg)
batch-rename-jpeg = Write .jpeg as .jpg
batch-rename-jpeg-hint = Only the name changes: the file is not converted.
batch-rename-will = { $n ->
    [one] One file to rename
   *[other] { $count } files to rename
}
batch-rename-unchanged = { $n ->
    [one] one unchanged
   *[other] { $count } unchanged
}
batch-rename-skipped = { $n ->
    [one] one can't be renamed
   *[other] { $count } can't be renamed
}
batch-rename-unchanged-row = unchanged
batch-rename-companion = same name
batch-rename-sidecar = sidecar
batch-rename-case = letter case only
batch-rename-nothing = Type the text to find, or choose an extension option.
batch-rename-button = Rename
batch-rename-confirm = { $n ->
    [one] Rename one file?
   *[other] Rename { $count } files?
}
batch-rename-confirm-safe = No file is replaced, and you can undo it.
batch-rename-confirm-skipped = { $n ->
    [one] One file can't be renamed and keeps its name.
   *[other] { $count } files can't be renamed and keep their names.
}
batch-rename-back = Back
batch-rename-changed = The files changed since the preview: check the new preview.
batch-rename-done = { $n ->
    [one] Renamed one file
   *[other] Renamed { $count } files
}
batch-rename-undone = { $n ->
    [one] One file has its old name again
   *[other] { $count } files have their old names again
}
rename-preset-no-name = Type a name for the preset.
rename-problem-taken = That name is already taken.
rename-problem-duplicate = Another file would get the same name.
rename-problem-missing = The file is not there any more.
rename-problem-not-local = Not a file on this computer.
rename-problem-group = Stays with a file of the same name that can't be renamed.
rename-problem-shared-sidecar = Stays: its XMP sidecar also belongs to a file that is not renamed.
rename-problem-split = Stays: the files of this name would get different names.
rename-problem-notes-there = The library keeps notes for a picture of that name.
rename-problem-hidden = A name starting with . or $ would hide the picture from the library.
rename-notes-there = The library keeps notes for { $name } (a picture once there): nothing was renamed.
rename-no-library = Renaming needs a library that is saved: nothing was renamed.
rename-recover-undecided = The library's record of a batch rename can't be read, so the renames in { $path } are left as they are: look at both before removing it.
library-rename-pending = A batch rename stopped half way must be finished first: start AlbumCraft again, then move the library.
rename-problem-name-in-use = Other files already have that name with another extension.
rename-problem-spaces = A name can't start or end with a space.
rename-problem-no-stem = The name would be empty.
rename-failed = Could not rename { $path }: { $error }
rename-changed = { $name } changed since the preview: look again.
rename-stranded = Some files could not be put back: { $list }. The list is in { $journal }.

## Batch rename: camera numbering
batch-rename-mode-replace = Find and replace
batch-rename-mode-camera = Camera numbering
batch-camera-label = Camera:
batch-camera-none = Choose a camera
batch-camera-edit = Edit…
batch-camera-new = New camera…
batch-camera-no-profiles = Make a camera first: the names it gives (like DSC_####), how the new names start, and the cycle.
batch-camera-counter = Counter: cycle { $cycle }, frame { $frame }
batch-camera-counter-date = Counter: cycle { $cycle }, frame { $frame } ({ $date })
batch-camera-counter-none = The counter is not set yet.
batch-camera-learn = Read the counter from these pictures
batch-camera-learned = Found: cycle { $cycle }, frame { $frame }. Renamed names: { $renamed } · camera names: { $camera } · left out: { $other }.
batch-camera-learned-nothing = These pictures give no counter: none has a renamed name or a date.
batch-camera-use-counter = Use this counter
batch-camera-counter-set = Counter set: cycle { $cycle }, frame { $frame }.
batch-camera-start = Cycle of the first picture:
batch-camera-start-auto = Automatic
batch-camera-start-auto-hint = Take the cycle from the camera's counter again
batch-camera-from-counter = (from the counter)
batch-camera-span = The pictures go from cycle { $first } to { $last }.
batch-camera-checked = I checked the cycle
batch-camera-checked-counter = I checked the counter
batch-camera-check-first = Check the cycle first.
batch-camera-name = Name
batch-camera-make = Make
batch-camera-model = Model
batch-camera-serial = Serial number
batch-camera-from-pictures = From the pictures
batch-camera-patterns = Camera's names
batch-camera-patterns-hint = The names the camera gives, # for each digit, separated by commas: DSC_####, _DSC####
batch-camera-prefix = New names start with
batch-camera-cycle-digits = Cycle digits
batch-camera-first-cycle = First cycle
batch-camera-example = Example: { $from } → { $to }
batch-camera-set-counter = Set the counter:
batch-camera-cycle = cycle
batch-camera-frame = frame
batch-camera-set = Set
batch-camera-clear-counter = Clear
batch-camera-save = Save camera
batch-camera-delete = Delete camera
batch-camera-confirm-counter = The camera's counter will then be at cycle { $cycle }, frame { $frame }.
camera-check-pattern = Give the camera's names with a # for each digit, like DSC_####.
camera-check-digits = Every pattern needs the same number of #.
camera-check-cycle = The cycle number has 1 to 4 digits.
camera-check-name = Give the camera a name.
camera-check-same-name = Another camera has that name.
camera-cycle-too-big = Cycle { $cycle } needs more digits than the profile gives.
camera-doubt-no-counter = This camera's counter is not set yet: check the starting cycle.
camera-doubt-older = Some pictures are older than the camera's counter: check the starting cycle.
camera-doubt-reset = The number falls from { $after } to { $then }: the camera's numbering may have been reset. Check the cycles.
camera-doubt-same-frame = Frame { $frame } is there twice (copies in two folders, or another camera): both get the same cycle. Check them.
camera-doubt-bodies = These pictures come from several camera bodies of this model ({ $bodies } serial numbers), whose counts are apart: give the camera a serial number, or check the cycles.
camera-doubt-no-serial = Pictures that don't give the camera's serial number: { $pictures }. Check they come from this camera.
camera-doubt-out-of-order = Renamed pictures out of order by date: { $pictures }. Check the counter.
camera-doubt-no-date = Camera names without a date taken, left out: { $pictures }. The counter may be too low.
camera-doubt-same-second = Camera names taken in the same second as the highest renamed one, without the fraction of a second to order them: { $pictures }. The counter may be one cycle too high.
rename-problem-no-number = The name doesn't follow the camera's pattern.
rename-problem-other-camera = Taken with another camera.
rename-problem-no-date = No date taken: its place in the camera's count is not known.
rename-problem-disagree = The raw file and its JPEG don't agree on the date, the camera or its serial number.
batch-rename-intro-camera = { $n ->
    [one] Name one picture by its camera's numbering: a prefix, the cycle (how many times the camera's counter went round) and the camera's own number. A raw file and its JPEG get the same name.
   *[other] Name { $count } pictures by their camera's numbering: a prefix, the cycle (how many times the camera's counter went round) and the camera's own number. A raw file and its JPEG get the same name.
}
rename-journal-failed = Could not keep the list of renames ({ $error }): nothing was renamed.
rename-recover-unreadable = The list of renames { $path } can't be read: look at it before removing it.
rename-recover-kept = Some renames stopped half way could not be finished without guessing: { $list }. The list is in { $path }.
rename-recover-missing = { $name } is not where it was left
rename-recover-taken = { $name } is taken by another file
rename-recover-twice = { $name } is under several names
rename-undo-unknown = This rename is not known to the library (it can't be undone any more).
rename-undo-twice = This rename was undone already.
rename-undo-undo = An Undo can't be undone: rename the files again instead.
rename-undo-changed = { $name } changed since it was renamed: it is left as it is.
rename-undo-gone = { $name } is not in the library any more.
rename-unsafe-disk = this disk can't rename a file without the risk of replacing another one ({ $error })
rename-twice = { $name } is listed twice.
rename-not-saved = The files were renamed but the library could not be saved ({ $error }): AlbumCraft finishes it when it starts again.
batch-rename-undo-sidecars = { $n ->
    [one] An XMP sidecar was written since the rename ({ $names }). Undo puts it back as it is now.
   *[other] { $n } XMP sidecars were written since the rename ({ $names }). Undo puts them back as they are now.
}

## Stacks
info-stack = Stack
stack-open = Open stack
stack-close = Close stack
stack-make-cover = Show on top of the stack
stack-unstack = Unstack
stack-unstack-hint = Show these pictures as separate pictures again
stack-unstacked = { $n ->
    [one] Stack taken apart
   *[other] { $n } stacks taken apart
}
stack-cover-set = { $name } is now on top of its stack
rename-stack-too = { $n ->
    [one] The other picture of its stack gets the same name.
   *[other] The { $n } other pictures of its stack get the same name.
}
menu-open-stacks = Open all stacks
menu-close-stacks = Close all stacks
settings-stacks = Stacks
settings-stacks-by-name = Stack pictures that differ only in their extension
settings-stacks-by-name-hint = A raw file and its JPEG (DSC_0001.NEF and DSC_0001.JPG), or a photo and its Live Photo video, are shown as one picture with a count. The JPEG is shown on top.

## Settings › Interface › Monitor colour profile (monitor.rs)
settings-monitor = Monitor colour profile
settings-monitor-system = The system's profile for this monitor
settings-monitor-off = None (show pictures as sRGB)
settings-monitor-file = A profile file
settings-monitor-choose = Choose file…
settings-monitor-pick-title = Monitor colour profile
settings-monitor-filter = ICC profiles
settings-monitor-reading = Reading the profile…
settings-monitor-converted = Pictures are shown through “{ $name }”.
settings-monitor-same = “{ $name }” describes sRGB: pictures are shown as they are.
settings-monitor-unusable = This profile can't be used ({ $why }): pictures are shown as sRGB.
settings-monitor-problem = The profile could not be read: { $why }
settings-monitor-none = The system gives no profile: pictures are shown as sRGB.
settings-monitor-macos = macOS already shows every window through the display's profile.
settings-monitor-from = From { $from }
settings-monitor-again = Read again
settings-monitor-again-hint = After changing the monitor's profile in the system's settings
settings-monitor-note = On a wide-gamut screen, pictures look too saturated without the monitor's profile. The main display's profile is used on every monitor.

## Print screen: the printer's colours (print_view.rs, printer_colours_ui)
print-colours-driver = Colours: fitted by CUPS to the driver's profile “{ $name }” (perceptual).
print-colours-none = Colours: sent as sRGB (this printer's driver has no colour profile).
print-colours-unknown = Colours: the driver's profile could not be read ({ $why }).
print-colours-hint = { $n ->
    [one] The driver has one colour profile.
   *[other] The driver has { $n } colour profiles; CUPS uses the one for the paper type and quality set for this printer in the system's settings.
}

## Named imports (core)
import-name-no-camera = The camera profile chosen for the names is not there any more: choose another one.
import-name-no-cameras = There is no camera profile yet: make one in Rename pictures… first.
import-name-no-preset = There is no rename preset named { $name }.
import-name-preset-camera = The preset { $name } names a camera profile that is not there any more: change the preset.
import-reason-taken = A file of that name is in the folder already.
import-reason-twice = Another picture would get the same name.
import-reason-in-use = Pictures of that name are in the folder already, or another picture gets it too.
import-reason-notes = The library keeps notes for a picture of that name there.
import-reason-no-profile = No camera profile fits without doubt: choose one.
import-reason-unknown-profile = Its camera profile is not there any more.
import-reason-unsupported = { $name } can't be imported by this version, and the picture is not split from it.
import-reason-unreadable = { $name } can't be read on the card.
import-reason-in-library = The library has these pictures already.
import-reason-imported = An earlier import copied these pictures.
import-reason-partly = The library has some of these files, not all: copy the whole picture, or leave it.
import-dest-bad = The destination must be a full folder path in an existing folder.
import-dest-name = The destination folder's name can't be read as text: choose another one.
import-dest-parent = { $folder } can't be used: { $error }
import-dest-unreadable = The folder { $folder } can't be read: { $error }
import-dest-not-folder = { $folder } is not a folder.
import-dest-overlap = The destination can't be inside the folder imported from, or hold it.
import-name-no-library = Naming while importing needs a library that is saved.
import-source-bad = The source must be a full folder path.
import-source-unreadable = { $folder } can't be read: { $error }
import-source-not-folder = { $folder } is not a folder.
import-files-unknown = Not pictures of the source: { $files }
import-commit-unreadable = The record { $path } can't be read: look at it before removing it.
import-busy = Another import into this library is running: try again when it ends.
import-stale = Something changed since the preview (a file, a name, a camera's counter): look at the new preview.
import-confirm = Check the camera numbering's doubts and confirm them first.
import-conflicts = { $n } pictures can't be copied under the names shown: leave them out, or change the names.
import-named-truncated = The folder has more pictures than one import lists: choose a smaller folder.
import-nothing = Nothing to copy.
import-dest-unsafe = Copies can't be named in { $folder } without the risk of replacing a file ({ $error }): choose a folder on another disk.
import-source-changed = { $name } changed on the card since the preview.
import-source-gone = { $name } can't be read any more.
import-copy-failed = { $name } could not be copied: { $error }
import-verify-failed = The copy of { $name } is not the same as the original: the disk may be failing.
import-name-appeared = { $name } appeared in the folder since the preview.
import-publish-failed = { $name } could not be given its name: { $error }
import-commit-failed = The import could not be recorded ({ $error }): the picture was taken back.
import-recover-unreadable = The record of an import in { $path } can't be read: look at it before removing it.
import-recover-changed = { $path } changed since AlbumCraft made it: look at it before removing it.
import-recover-unproven = { $path } is at a name an import reserved, but AlbumCraft did not make it: look at it before removing it.
import-recover-evidence = The record { $path } of an import can't be read ({ $error }): its copies are kept.
import-library-unreadable = The library could not be read during the import ({ $error }): the pictures copied so far stay.
import-profile-changed = The camera { $name } was changed in another window or program during the import: the pictures copied so far stay; preview again to import the rest.
import-copy-changed = { $name } was changed, replaced or removed in the folder while it was being imported: what is there now stays.
import-name-claimed = { $name } got notes in the library during the import: preview again to import the rest.
import-request-reused = The request id { $id } was used for another import ({ $transaction }): use a new id for a new import.
import-unresolved = An earlier import into this library could not be finished; nothing is imported until these are looked at:
import-recovered = AlbumCraft stopped during this import; it was finished when the library was opened again.
library-import-pending = An import is under way or stopped half way: let it end (or start AlbumCraft again), then move the library.

## Named imports (window)
import-names = Names
import-names-keep = Keep the card's names
import-names-preset = Rename preset
import-names-camera = Camera numbering
import-names-replace = Find and replace
import-names-each-camera = Each picture's own camera
import-names-no-presets = No rename preset is saved yet.
import-names-no-cameras = No camera profile yet: make one in Rename pictures…
import-names-find = Find
import-names-replace-with = Replace with
import-names-match-case = Match case
import-names-lower-ext = Lower-case extension
import-names-jpg = .jpeg as .jpg
import-names-planning = Working out the names…
import-names-summary = { $n ->
    [one] One picture ({ $files } files) will be copied under its new name.
   *[other] { $n } pictures ({ $files } files) will be copied under their new names.
}
import-names-example = { $from } → { $to }
import-names-counter = { $camera }: { $before } → { $after }
import-names-dups = { $n ->
    [one] One picture is in the library already.
   *[other] { $n } pictures are in the library already.
}
import-names-held = { $n ->
    [one] One picture can't be copied as planned: { $why }
   *[other] { $n } pictures can't be copied as planned, for example: { $why }
}
import-names-skip = Copy the others and leave those on the card
import-names-doubts = { $camera }: { $doubts }
import-names-confirm = I checked the numbering: it is right
import-names-no-undo = An import can't be undone; its receipt lists every copy.
import-names-new = New name: { $name }
import-names-held-one = Stays on the card: { $why }
import-named-done = { $n ->
    [one] One picture ({ $files } files) copied into { $path }.
   *[other] { $n } pictures ({ $files } files) copied into { $path }.
}
import-named-held = { $n ->
    [one] One picture stayed on the card.
   *[other] { $n } pictures stayed on the card.
}
import-named-failed = The import did not start: { $error }
