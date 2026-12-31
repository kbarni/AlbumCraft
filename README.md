<p align="center"><img src="assets/app-icon/hicolor/128x128/apps/albumcraft.png" width="96" alt=""></p>

<h1 align="center">AlbumCraft</h1>

<p align="center">A fast, simple organizer for your photos and videos, with a non-destructive editor.<br>
Native Rust, for Linux, Windows and macOS. Part of the <i>Craft</i> apps family.<br>
In English, French, German, Spanish, Italian and Portuguese (Brazil).</p>

AlbumCraft is ready for everyday use. Development continues and new features arrive regularly, but what is there works.

**Your originals are safe.** Edits are kept apart from your files and applied only to the copies you export. Files are moved, renamed or deleted only when you ask, and deleted files go to the system's trash.

![The library](docs/screenshots/library.jpg)

## Organize

- **Your folders, as they are.** Point AlbumCraft at your picture folders and it finds every photo and video. They are shown by folder, newest first, in a justified grid, sorted by file name, date taken or rating. Folders can be listed by year or as they are on disk. Large libraries on slow or external disks stay fast, and the library shows at once when the app starts.
- **Every common format:** JPEG, PNG, TIFF, WebP, GIF, BMP, HEIC (iPhone and Mac), AVIF, camera raw files (CR2, CR3, NEF, ARW, DNG, ORF, RW2, RAF, …, shown through the preview the camera embeds) and videos (MP4, MOV, MKV, AVI, WebM, MTS, …). Colour profiles are respected, so wide-gamut pictures look right.
- **Import** from a memory card, a camera or any folder. Pictures are grouped by time, those already in your library are left out, and the rest are copied into a new folder you name. Nothing is ever overwritten. (Adding a folder to the library copies nothing.)
- **Hot folder** for tethered shooting: AlbumCraft watches one folder (*Settings → Folders*) and shows each new picture as soon as the camera program has written it, and can open it in the viewer.
- **Culling:** pick or reject, 1–5 stars, all from the keyboard in the grid and the editor (`P` pick, `X` reject, `U` clear, `0`–`5` stars). Rejected pictures can be sent to the trash in one go.
- **Captions, tags and people.** Tags can be nested (*Nature › Birds*) and renamed, merged or reorganized in the tag manager.
- **Dates:** correct the date taken of one picture or many, shift a whole set when the camera clock was wrong, or give scanned prints just a year or a month.
- **One search box** for everything: words in names and captions, tags, people, albums, folders and places, with suggestions as you type. Places are found by city, region or country, even for pictures that only have a GPS position.
- **Smart search** (optional AI pack, runs on your computer): find pictures by what they show ("beach at sunset"), or ask for *More like this* from any picture. AlbumCraft can also propose tags, learning from your own tags and a built-in vocabulary.
- **Albums**: drag pictures onto one. Select with the mouse, with a box or with the arrow keys.
- **Smart albums**: search or filter, then click the stars in the search box to save the search as an album. It stays up to date by itself: "Grandma, 4 stars or more, 2015 – 2020".
- **File handling:** right-click a folder or a picture to rename it, move it (also to another disk), move it to the trash, open it in another program or give a folder a caption. Undo moves things back. To choose what the library shows, click *Folders* in the top bar: your folders appear as a tree, and you untick the sub-folders to leave out.
- **XMP:** stars, captions, tags, people and dates written by Lightroom, digiKam and other programs are read from XMP sidecars and embedded XMP. AlbumCraft writes its notes back to XMP when you ask it to. Notes from classic `.picasa.ini` files are brought in too (read only).
- **Places**: a map of where your pictures were taken, using the GPS from phones and cameras. Set the location of any picture by searching for a city or an address, by dropping a pin on the map, or from a GPX track recorded on a walk. Show a folder or an album on the map.
- **Info panel** in the editor: camera details, the full EXIF data, a small map and the picture's tags.

## Edit

Every edit is non-destructive: it is stored in the library and applied when a picture is shown or exported.

- **Basic**: I'm feeling lucky, auto exposure, auto colour, auto contrast and auto straighten. Crop, straighten, red-eye, white balance from a gray point, rotate.
- **Advanced**:
  - geometry: crop to a free or fixed shape, rotate, mirror horizontally or vertically, straighten, vertical and horizontal perspective, with an alignment grid while you adjust;
  - white balance: presets, temperature, tint;
  - tone and colour: exposure, highlights, shadows, blacks, contrast, saturation, vibrance;
  - detail: clarity, sharpening and noise reduction;
  - a live histogram with a clipping warning.
- **Presets**: 17 looks (vivid slide film, soft film, instant print, cross process, lomo, matte, teal & orange, high key, dramatic black & white, sepia, soft focus, …), each with an intensity slider.
- **Effects**: vignette, borders and an instant-print frame, drop shadow, rounded corners, text.
- **Undo** step by step, and go back to any step from the list. Hold **Original** (or `O`) to see the picture without your edits. Copy the edits of one picture and paste them onto many. Compare two pictures side by side.
- **Videos**: play them with sound, step frame by frame, choose the part to keep and the frame used as the thumbnail.

| Editing with the Advanced sliders | Presets | Effects |
|---|---|---|
| ![](docs/screenshots/editor.jpg) | ![](docs/screenshots/presets.jpg) | ![](docs/screenshots/effects.jpg) |

## Share

- **Export** edited copies: any size and JPEG quality, a text or logo signature, creator and copyright, and optionally the camera information, the location and your notes.
- **Collages**: photo pile, mosaic, centre stage, grid, film strip, clothesline, fan, heart / circle / star, multiple exposure. Use a colour, gradient or picture background, and drag pictures to arrange them.
- **Contact sheets**: title, file names, several pages, PDF.
- **Prints**: Windows printing, or CUPS on Linux and macOS. Usual print sizes, or your own in cm or inches.
- **Slideshow**: full screen, with crossfades, slow pan and zoom, music and video clips. The editor also has a full-screen viewer (F11).
- **Email**: small copies attached to a new message in your mail program (Thunderbird, Evolution, KMail, Outlook, Apple Mail).
- **Web gallery**: a self-contained folder with an `index.html`, ready to open or upload anywhere. Choose from eight themes and a grid, column or justified layout. The animated lightbox supports swipe and zoom.
- **Slideshow movie**: an MP4 at 720p or 1080p, with looping music, made inside AlbumCraft with the bundled FFmpeg libraries, so nothing else needs to be installed.

## Immich

AlbumCraft can also show the pictures of an [Immich](https://immich.app) server, next to the ones on your computer. Choose *☰ → Connect to Immich…*, enter the server's address, your email and your password.

- **Side by side.** The server gets its own section in the sidebar, *Immich – your name*, with all its pictures, its albums and its months by year. *All pictures* and the Timeline show both libraries. Hide or show the server's pictures from the menu at any time.
- **The same tools.** Server pictures are culled, rated, captioned, tagged, dated, placed, edited, exported and shared like local ones. Ratings, favourites (= picks), captions, tags, dates, places, albums, people's names and trash are sent back to the server, so the Immich apps show them too, and changes made in Immich come back to AlbumCraft. Rejected pictures get the tag `albumcraft/rejected`.
- **Edits** are kept on the server with the picture, so another AlbumCraft finds them. Crops, turns and mirrors are also given to Immich as its own edits. *Publish edited version to Immich* uploads the picture as you edited it, stacked on the original.
- **Send to Immich** (picture or folder menu, or drag onto the server's section): uploads the pictures the server doesn't have yet, with their notes, edits and albums. Pictures already there are skipped. Drag server pictures onto one of your folders to copy them there, with their notes.
- **Works offline.** Changes made while the server can't be reached are kept on your computer and sent when it answers again.

Servers that sign in only through OAuth and several servers at once are not supported yet. Moving, renaming and opening in another program are for local files only.

## Use it from an AI agent (MCP)

`albumcraft --mcp` is a [Model Context Protocol](https://modelcontextprotocol.io) server on stdin/stdout. Its 73 tools let an agent do almost anything the window does:

- search the library, also by tag, place, position or what the pictures show;
- import pictures from a card or a folder;
- read a picture's details;
- flag, rate, caption, tag, date and locate pictures, and manage albums, smart albums and tags;
- apply edits and one-click fixes, and render a preview;
- export, and make web galleries, movies, collages, contact sheets and emails;
- rename and move files and folders, or move them to the trash (only with a confirmation);
- show pictures in the editor or on the map.

```sh
claude mcp add albumcraft -- /path/to/albumcraft --mcp      # Claude Code
```

It works with or without the window open. While AlbumCraft is open, the tools act through the window and changes show at once. Otherwise they change the library file directly.

## Install

Download the build for your system from the [releases](https://github.com/kbarni/AlbumCraft/releases):

- **Windows**: the `.msi` installer, or the portable `-portable.zip` (unpack and run `albumcraft.exe`).
- **Linux**:
  - the `.deb` for Debian 12, Ubuntu 22.04 and newer or compatible distributions (`sudo apt install ./albumcraft-….deb`);
  - the `.rpm` for Fedora (`sudo dnf install ./albumcraft-….rpm`); use DNF to update or remove it;
  - the `.flatpak` (`flatpak install --user albumcraft-….flatpak`);
  - the `.AppImage` (make it executable and run it);
  - the `.tar.gz` (unpack and run `albumcraft`; keep the libraries beside it).
- **macOS** (macOS 13.4 or newer): open the `.dmg` (`macos-arm64` for Apple Silicon, `macos-x86_64` for Intel Macs) and drag `AlbumCraft.app` to Applications. The Intel build has no AI features (smart search, faces, tag proposals): ONNX Runtime is no longer made for Intel Macs.

Everything the app needs comes with it. Video playback and movie export use *FFmpeg*, which is included.

The builds are not signed. On macOS, right-click the app and choose *Open* the first time. On Windows, choose *More info* → *Run anyway*.

AlbumCraft checks for new releases when it starts. RPM installations use DNF to apply updates.

### Fedora (community COPR)

Community-maintained x86_64 Fedora packages are available from the [zvegelj/apps COPR repository](https://copr.fedorainfracloud.org/coprs/zvegelj/apps/):

```sh
sudo dnf copr enable zvegelj/apps
sudo dnf install albumcraft
```

The repository follows stable upstream releases. Updates are available through normal DNF upgrades. These packages are built and maintained outside this project: report packaging problems to the COPR's maintainer, and check that a problem also happens with an official release package before reporting it here.

Unlike the standalone release packages, these builds use Fedora's system FFmpeg, ONNX Runtime and libheif libraries. Fedora leaves the HEVC (H.265) codec out of those libraries, so iPhone HEIC photos and HEVC videos don't open until you add it from [RPM Fusion](https://rpmfusion.org/Configuration) (enable its *free* repository first):

```sh
sudo dnf install libheif-freeworld                    # HEIC photos
sudo dnf swap ffmpeg-free ffmpeg --allowerasing       # HEVC and other videos
```

## Build from source

You need a recent stable Rust (the toolchain file selects `stable`).

```sh
git clone https://github.com/kbarni/AlbumCraft.git
cd AlbumCraft
cargo run --release
```

On Linux, install the development headers first, e.g. on Debian/Ubuntu:

```sh
sudo apt install pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev \
  libxcursor-dev libxrandr-dev libxi-dev libfontconfig1-dev libfreetype-dev libasound2-dev
```

Video support links a build of the FFmpeg libraries for playback and movie export (MPEG-4 and AAC encoders). Build it once with `packaging/ffmpeg/build.sh` (see `packaging/ffmpeg/README.md`), or build without videos: `cargo build --release --no-default-features --features onnx,heif,avif`.

`cargo test` runs the tests. `CLAUDE.md` and `AGENTS.md` describe the code and the rules for contributors (human or AI). `new_features.md` is the plan and its status.

## Where things are kept

- **The library** (notes, edits, albums, settings): `library.json` in the user data folder:
  - `~/.local/share/AlbumCraft` on Linux;
  - `%APPDATA%\AlbumCraft` on Windows;
  - `~/Library/Application Support/AlbumCraft` on macOS.

  You can move it to another folder in *Settings → Storage*. It is saved atomically. An unreadable library is kept aside, never overwritten.
- **Thumbnails**: a cache in the user cache folder (`AlbumCraft/thumbs`), kept under 2 GB. Safe to delete.
- **Map tiles** (online maps only): a cache in the user cache folder (`AlbumCraft/tiles`), kept under 500 MB. Safe to delete.
- **GPS positions** read from your pictures: `AlbumCraft/gps.json` in the same folder. Safe to delete.
- **Immich** (when connected): the server's notes, the changes waiting to be sent and the sign-in token, in `AlbumCraft/immich` in the user data folder. The token is readable only by you; your password is never stored. *Sign out of Immich* removes the token. Previews and originals downloaded from the server are cached in `AlbumCraft/immich` in the user cache folder (originals kept under 2 GB). Safe to delete.
- **Startup and crash reports** are in the user data folder above, even if you moved the library. If the window doesn't open, check the date and version in `startup.log` for the last window error. Panics go to `crash.log`. On Windows, if neither file changed, check Event Viewer → Windows Logs → Application for the exception code and faulting module of `albumcraft.exe`.

## Privacy

AlbumCraft makes no network connections except these:

- **Updates.** When it starts, AlbumCraft asks GitHub whether there is a newer release. Nothing else is sent. When there is one, it offers to download and install it, or to open the release page. Nothing is installed unless you say so. Turn the check off in *Settings → Interface → Updates*, or check by hand from the menu.
- **AI packs.** The packs for smart search and for faces are downloaded from the project's own releases, only when you ask for one in *Settings → AI features*. Pictures and search text never leave your computer.
- **Immich**, if you connect to a server: AlbumCraft talks only to that server. Local pictures are sent to it only when you choose *Send to Immich* or drag them there.
- **Online maps**, if you turn them on. AlbumCraft asks once, at the first start; change it later in *Settings → Maps*. Then, and only while you use the map, it downloads map pictures from OpenStreetMap and sends the places you search for to OpenStreetMap's search service. Your pictures and their locations are never sent. Without online maps, the map and place search use the built-in world map and city list.

**Faces.** Finding and grouping the people in your pictures is off until you say yes (AlbumCraft asks once; change it in *Settings → AI features*). It happens on your computer only. A face is described by a list of numbers (a "vector"); these are biometric data, so they are kept only in the analysis folder (`AlbumCraft/analysis` in the user data folder), never in the library file, XMP sidecars, exported or emailed copies, web galleries or what the MCP server returns. What goes into the library file is what you decided: the names, the boxes you corrected or drew, and the pictures you said are not a person. Small pictures of faces shown in the window are kept in the thumbnail cache (`AlbumCraft/thumbs/faces`). *Settings → AI features → Delete all face data* (or the `delete_face_data` command) removes the faces found, their vectors, the groups and those small pictures, and turns faces off; your names and corrections stay.

The only listening socket is the local control connection the MCP server uses while the window is open. It accepts connections from 127.0.0.1 only and is protected by a token.

## License

AlbumCraft is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option. Bundled third-party material is listed in [NOTICE](NOTICE). Security issues:
see [SECURITY.md](SECURITY.md).

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in
AlbumCraft, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
