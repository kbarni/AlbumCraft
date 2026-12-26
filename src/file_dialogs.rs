//! File and folder pickers that never block the event loop (the suite's `craft-dialogs`).
//!
//! A blocking `rfd::FileDialog` runs the platform's modal loop inside winit's event handler; on
//! macOS an event arriving meanwhile (a file dragged over the window, the panel resized) makes
//! winit panic, and the app aborts. Here a picker is only asked for: `App::ask_file` queues it
//! with what to do with the answer (a `FileJob`), `ui` shows it at the end of the frame with the
//! window as its parent, and `logic` runs the `FileJob` on a later frame (`App::file_answers`).

use std::path::PathBuf;
use std::sync::Arc;

use craft_dialogs::{Answer, Dialogs, FileDialog};

use crate::app::App;
use crate::file_actions::Moving;
use crate::i18n::tr;

/// What to do with the file or folder the user picks.
pub enum FileJob {
    /// Export: the folder the copies go to.
    ExportDest,
    /// Export: the picture signed on the copies.
    ExportLogo,
    /// Settings › Storage: keep the library in this folder.
    LibraryLocation,
    /// The Library folders dialog, the library's menu: one more library folder.
    LibraryFolder,
    /// Settings › Folders: the hot folder.
    HotFolder,
    /// Collage: a picture file as the background.
    CollageBackground,
    /// Collage: save these pages as a PDF, or one picture per page.
    CollageSave { pages: Vec<crate::collage::Page>, pdf: bool },
    /// Import: copy from this folder (a card, a camera).
    ImportSource,
    /// Import: copy into a folder under this one.
    ImportDest,
    /// Web gallery of these pictures, in a new folder inside the one picked.
    Gallery { opts: crate::gallery::Options },
    /// Movie of these pictures, at this size.
    Movie { size: (u32, u32) },
    /// Slideshow music.
    Music(MusicFor),
    /// The Move to dialog: move into the folder picked (Other folder…).
    MoveTo,
    /// Locations from a GPS track: the GPX files (several).
    Gpx,
    /// Settings › Interface: the monitor's colour profile (an ICC file).
    MonitorProfile,
    /// Presets: a LUT file, put on the picture of this key only (Apply LUT…), or (None) kept as
    /// a preset (New preset from LUT…).
    Lut { apply_to: Option<String> },
}

/// Whose slideshow music the user picked.
pub enum MusicFor {
    /// The remembered settings (Settings › Slideshow, the movie dialog).
    Saved,
    /// The slideshow playing now; `viewer` as in `slideshow_controls`.
    Playing { viewer: bool },
}

/// The picker queue, with a closure that wakes the window when an answer arrives.
pub fn new_queue(ctx: &eframe::egui::Context) -> Dialogs<FileJob> {
    let ctx = ctx.clone();
    Dialogs::new(Arc::new(move || ctx.request_repaint()))
}

/// The picture types the pickers offer (signature logo, collage background).
pub const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "heic", "heif", "avif"];

impl App {
    /// Ask for a file or folder; `then` runs with the answer on a later frame. While a picker is
    /// open (on macOS Open and Folder panels don't hold the window), another click brings that
    /// one to the front instead of queueing a second.
    pub fn ask_file(&mut self, dialog: FileDialog, then: FileJob) -> bool {
        if self.file_dialogs.is_open() || self.file_dialogs.queued() > 0 || !self.file_export_keys.is_empty() {
            self.file_dialogs.raise();
            return false;
        }
        self.file_dialogs.ask(dialog, then);
        true
    }

    pub(crate) fn ask_file_for_export(&mut self, dialog: FileDialog, then: FileJob, ids: &[usize]) {
        let keys: Option<Vec<_>> = ids.iter().map(|&id| self.photos.get(id).map(|p| p.key.clone())).collect();
        let Some(keys) = keys.filter(|keys| !keys.is_empty()) else {
            self.toast(tr!("export-select-first"));
            return;
        };
        if self.ask_file(dialog, then) {
            self.file_export_keys = keys;
        }
    }

    fn file_export_ids(&mut self) -> Option<Vec<usize>> {
        let mut ids = Vec::with_capacity(self.file_export_keys.len());
        for key in &self.file_export_keys {
            let Some(&id) = self.key_index.get(key) else {
                self.error(tr!("move-missing", path = key.clone()));
                return None;
            };
            ids.push(id);
        }
        (!ids.is_empty()).then_some(ids)
    }

    /// Run what waits for the pickers that have answered. In `logic`, before anything else
    /// looks at the state they change.
    pub(crate) fn file_answers(&mut self) {
        for (then, answer) in self.file_dialogs.take_answers() {
            let export = matches!(then, FileJob::Gallery { .. } | FileJob::Movie { .. });
            match answer {
                Answer::Paths(paths) if matches!(then, FileJob::Gpx) => {
                    if !paths.is_empty() {
                        self.gpx_chosen(paths);
                    }
                }
                Answer::Paths(paths) => {
                    if let Some(path) = paths.into_iter().next() {
                        self.file_chosen(then, path);
                    }
                }
                Answer::Unavailable(why) => self.error(tr!("file-dialog-failed", error = why)),
                Answer::Cancelled | Answer::Message(_) => {}
            }
            if export {
                self.file_export_keys.clear();
            }
        }
    }

    fn file_chosen(&mut self, then: FileJob, path: PathBuf) {
        let text = path.to_string_lossy().into_owned();
        match then {
            FileJob::ExportDest => {
                if let Some(st) = self.export.as_mut() {
                    st.dest = text;
                }
            }
            FileJob::ExportLogo => {
                self.store.export_signature.logo = Some(text);
                self.dirty = true;
            }
            // not while the library must not be saved (Settings shows the button disabled then)
            FileJob::LibraryLocation if self.persist => {
                if !self.first_start_location(&path) {
                    self.relocate_library(Some(path));
                }
            }
            FileJob::LibraryLocation => {}
            FileJob::HotFolder => self.set_hot_folder(&text),
            FileJob::LibraryFolder => {
                if !self.add_folder_to_dialog(&text) && !self.add_folder_to_first_start(&text) {
                    self.add_library_folder_at(&text);
                }
            }
            FileJob::CollageBackground => self.set_collage_bg(text),
            FileJob::CollageSave { pages, pdf } => self.collage_save_to(pages, pdf, path),
            FileJob::ImportSource => {
                if self.import.is_some() {
                    self.set_import_source(path);
                }
            }
            FileJob::ImportDest => self.set_import_dest(text),
            FileJob::Gallery { opts } => {
                if let Some(ids) = self.file_export_ids() {
                    self.make_gallery_in(ids, opts, path);
                }
            }
            FileJob::Movie { size } => {
                if let Some(ids) = self.file_export_ids() {
                    self.make_movie_to(ids, size, path);
                }
            }
            FileJob::Music(MusicFor::Saved) => {
                let s = &mut self.store.slideshow;
                s.music = Some(text);
                s.music_on = true;
                self.dirty = true;
            }
            FileJob::Music(MusicFor::Playing { viewer }) => {
                let Some(show) = self.slide.as_mut() else { return };
                show.settings.music = Some(text);
                show.settings.music_on = true;
                self.slide_settings_changed(viewer, true);
            }
            FileJob::Gpx => self.gpx_chosen(vec![path]),
            FileJob::Lut { apply_to } => self.lib.import_lut(path, apply_to),
            FileJob::MonitorProfile => self.set_monitor_profile(crate::library::MonitorProfile::File(text)),
            FileJob::MoveTo => {
                let Some(crate::app::Dialog::MoveTo { what, .. }) = &self.dialog else { return };
                let sources = match what {
                    Moving::Pictures(keys) => keys.clone(),
                    Moving::Folder(f) => vec![f.clone()],
                };
                match self.move_into(&sources, &text) {
                    Ok(()) => self.dialog = None,
                    Err(e) => {
                        if let Some(crate::app::Dialog::MoveTo { error, .. }) = &mut self.dialog {
                            *error = e;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let context = eframe::CreationContext::_new_kittest(eframe::egui::Context::default());
        App::new(&context, Some(PathBuf::from("unused.png")))
    }

    fn key(folder: &str, name: &str) -> String {
        std::path::Path::new(folder).join(format!("{name}.jpg")).to_string_lossy().into_owned()
    }

    fn catalogue(names: &[&str]) -> Vec<crate::library::ScannedFolder> {
        vec![("pictures".into(), names.iter().map(|name| (key("pictures", name), 1, 1)).collect())]
    }

    #[test]
    fn pending_gallery_does_not_export_a_replacement_picture() {
        let mut app = app();
        app.set_library(catalogue(&["selected"]), true);
        let options = crate::gallery::Options::new("Test gallery".into(), &Default::default());
        app.make_gallery(vec![0], options);
        app.set_library(catalogue(&["replacement"]), true);

        app.file_dialogs.set_override(Some(Box::new(|_| Answer::Paths(vec![PathBuf::from("unused-gallery-folder")]))));
        app.file_dialogs.show_pending::<eframe::Frame>(None);
        app.file_answers();

        assert!(app.tasks.is_empty());
        assert!(app.file_export_keys.is_empty());
        assert!(!app.notices.is_empty());
    }

    #[test]
    fn pending_movie_retains_order_after_rescan_and_moves() {
        let mut app = app();
        app.set_library(catalogue(&["first", "second"]), true);
        let first = app.key_index[&key("pictures", "first")];
        let second = app.key_index[&key("pictures", "second")];
        app.make_movie(vec![second, first], (640, 480));
        app.set_library(catalogue(&["new", "first", "second"]), true);
        app.paths_moved(&[("pictures".into(), "renamed".into())]);
        app.paths_moved(&[(key("renamed", "second"), key("renamed", "last"))]);
        assert_eq!(app.file_export_ids(), Some(vec![app.key_index[&key("renamed", "last")], app.key_index[&key("renamed", "first")]]));

        app.file_dialogs.set_override(Some(Box::new(|_| Answer::Cancelled)));
        app.file_dialogs.show_pending::<eframe::Frame>(None);
        app.file_answers();
        assert!(app.file_export_keys.is_empty());
        assert!(app.tasks.is_empty());
    }

    #[test]
    fn pending_movie_does_not_export_a_partial_selection() {
        let mut app = app();
        app.set_library(catalogue(&["first", "second"]), true);
        app.make_movie(vec![0, 1], (640, 480));
        app.set_library(catalogue(&["second"]), true);

        app.file_dialogs.set_override(Some(Box::new(|_| Answer::Paths(vec![PathBuf::from("unused-movie.mp4")]))));
        app.file_dialogs.show_pending::<eframe::Frame>(None);
        app.file_answers();
        assert!(app.tasks.is_empty());
        assert!(app.file_export_keys.is_empty());
    }
}
