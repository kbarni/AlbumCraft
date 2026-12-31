#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod graphics;
mod app;
mod backend;
mod immich_library;
mod immich_view;
mod basemap;
mod batch_rename_view;
mod demo;
mod dialogs;
mod date_view;
mod display;
mod edit_view;
mod export_view;
mod face_boxes;
mod faces_view;
mod file_actions;
mod file_dialogs;
mod first_start;
mod folder_dates;
mod folder_tree;
mod folders_view;
mod hot_folder;
mod geotag_view;
mod icons;
mod import_view;
mod import_naming_view;
mod collage_view;
#[cfg(any(target_os = "linux", target_os = "dragonfly", target_os = "freebsd", target_os = "netbsd", target_os = "openbsd"))]
mod colord;
mod color_icons;
mod info_panel;
mod labels;
mod library_view;
mod looks_like;
mod lut_presets;
mod proposals;
mod map_view;
mod monitor;
mod online;
mod open_with;
mod print;
mod print_view;
mod search_box;
mod server_people;
mod settings_view;
mod shell;
mod slides;
mod slideshow_view;
mod smart_albums_view;
mod stacks_view;
mod tags_view;
mod theme;
mod timeline;
mod updates;
mod player;
mod video_view;
mod xmp_view;

// Everything without a window lives in the albumcraft-core and albumcraft-edit crates. Their
// modules are used here under the same names (`crate::library`, `crate::imaging`, …).
// `online`, `print` and `slides` above add the window's parts (map tiles as textures, printers,
// music) to the core modules of the same name.
pub use albumcraft_core::{ai, analysis, auto, camera_numbers, catalogue, cms, collage, commands, control, decor, develop, exifinfo, export, face_groups, faces, files, fonts, framing, gallery, geometry, geo, geotag, imaging, immich, import, import_plan, import_tx, library, locale, looks, lut, luts, mail, mcp, movie, msg, raw, remote, rename, rename_tx, smart_albums, smart_search, stacks, tag_proposals, tags, taken, steps, thumbcache, video, xmp, xmp_sync};

use std::path::PathBuf;

/// The gecko app icon (original artwork, `assets/app-icon/albumcraft-1024.png`), as PNGs.
pub const ICON_64: &[u8] = include_bytes!("../assets/app-icon/hicolor/64x64/apps/albumcraft.png");
const ICON_256: &[u8] = include_bytes!("../assets/app-icon/hicolor/256x256/apps/albumcraft.png");

fn window_icon() -> eframe::egui::IconData {
    match image::load_from_memory(ICON_256) {
        Ok(img) => {
            let img = img.to_rgba8();
            eframe::egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() }
        }
        Err(_) => eframe::egui::IconData::default(),
    }
}

/// Reverse-DNS id of the Linux desktop file, AppStream metadata and Flatpak.
pub const APP_ID: &str = "io.github.kbarni.albumcraft";

/// Where panics are written down (release builds have no console on Windows).
pub fn crash_log_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("AlbumCraft").join("crash.log"))
}

/// Marker left by a panic on the main thread (the app then closes); the next start tells the user.
pub fn crash_marker_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("AlbumCraft").join("crashed"))
}

/// Window setup can return an error without panicking. On Windows there is usually no
/// console to see it in. Keep just the last failure, separate from the panic log.
fn log_window_error(stage: &str, error: &eframe::Error) {
    let Some(dir) = dirs::data_dir() else { return };
    let message = error.to_string();
    // winit prefixes OS errors with the absolute path and line on the build machine.
    let detail = message.split_once("os error at ")
        .and_then(|(_, location)| location.split_once(": "))
        .map_or(message.as_str(), |(_, cause)| cause);
    let detail: String = detail.chars().take(2048).collect();
    let when = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC");
    let entry = format!("{when} AlbumCraft {} ({stage})\n{detail}\n", env!("CARGO_PKG_VERSION"));
    let _ = library::write_library(&dir.join("AlbumCraft").join("startup.log"), entry.as_bytes());
}

/// Log every panic (with a backtrace) to crash.log before the default handling. Background
/// workers recover from theirs; a panic on the main thread ends the program, so it also leaves
/// a marker for the next start.
fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        if let Some(path) = crash_log_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            // keep the log small: start over (keeping one old copy) past 1 MB
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > 1 << 20) {
                let _ = std::fs::rename(&path, path.with_extension("old.log"));
            }
            let when = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
            let backtrace = std::backtrace::Backtrace::force_capture();
            let entry = format!("--- {when} AlbumCraft {} (thread {thread})\n{info}\n{backtrace}\n", env!("CARGO_PKG_VERSION"));
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                use std::io::Write;
                let _ = f.write_all(entry.as_bytes());
            }
        }
        if thread == "main"
            && let Some(marker) = crash_marker_path() {
                let _ = std::fs::write(marker, b"");
            }
        default(info);
    }));
}

fn main() -> eframe::Result<()> {
    install_panic_hook();
    // started by an update's restart helper: finish installing it, start the new copy, exit
    if let Some(done) = updates::finish_update() {
        if let Err(e) = done {
            eprintln!("AlbumCraft update helper failed: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if std::env::args().skip(1).any(|a| a == "--version") {
        println!("AlbumCraft {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    // the installed fonts, read on a thread of their own, for the editor's text (also in --mcp)
    fonts::install();
    // the LUTs brought in, found by id when a picture with a LUT look is drawn (also in --mcp)
    albumcraft_core::luts::install();
    if std::env::args().skip(1).any(|a| a == "--mcp") {
        // MCP server on stdin/stdout; no window
        let code = match mcp::Config::default_paths() {
            Ok(cfg) => match mcp::serve(std::io::stdin().lock(), std::io::stdout().lock(), &cfg) {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("albumcraft --mcp: {e}");
                    1
                }
            },
            Err(e) => {
                eprintln!("albumcraft --mcp: {e}");
                1
            }
        };
        std::process::exit(code);
    }
    i18n::init();
    let trace = std::env::var_os("ALBUMCRAFT_TRACE").is_some();
    if trace {
        eprintln!("start");
    }
    let mut screenshot: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--screenshot" {
            screenshot = args.next().map(PathBuf::from);
        } else if let Some(v) = a.strip_prefix("--screenshot=") {
            screenshot = Some(PathBuf::from(v));
        }
    }

    // ALBUMCRAFT_SHOT_SIZE=900x560: the window's size (to check layouts, with --screenshot)
    let size = std::env::var("ALBUMCRAFT_SHOT_SIZE")
        .ok()
        .and_then(|v| v.split_once('x').and_then(|(w, h)| Some([w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?])))
        .unwrap_or([1280.0, 800.0]);
    let mut options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("AlbumCraft")
            // Wayland and X11 match the window to io.github.kbarni.albumcraft.desktop (its icon)
            .with_app_id(APP_ID)
            .with_inner_size(size)
            .with_min_inner_size([size[0].min(900.0), size[1].min(560.0)])
            .with_icon(window_icon()),
        ..Default::default()
    };
    display::use_x11_if_wayland_is_gone(&mut options, trace);
    graphics::skip_indirect_validation(&mut options);
    graphics::prefer_dx12_on_windows(&mut options, trace);
    let mut stage = "window setup";
    let result = eframe::run_native(
        "AlbumCraft",
        options,
        Box::new(|cc| {
            if trace {
                eprintln!("creating app");
            }
            let app = app::App::new(cc, screenshot);
            stage = "window event loop";
            Ok(Box::new(app))
        }),
    );
    result.inspect_err(|error| log_window_error(stage, error))
}
