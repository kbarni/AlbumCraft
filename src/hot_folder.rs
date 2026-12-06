//! The hot folder (`Store.hot_folder`, Settings › Folders): a folder of the library watched for
//! new pictures, such as the one a tethered camera saves into. `Library::watch_folder` looks at
//! it every 1.5 s; new pictures (once their file stops growing) come as `Done::HotFolder` with
//! that folder scanned again, and only that part of the library is replaced. With
//! `Store.hot_folder_show`, the newest is opened in the viewer.

use crate::app::*;
use crate::i18n::tr;
use crate::library::ScannedFolder;
use std::path::Path;

impl App {
    /// The hot folder is inside a library folder and not left out.
    fn hot_folder_in_library(&self, folder: &str) -> bool {
        let p = Path::new(folder);
        self.store.roots.iter().any(|r| p.starts_with(r)) && !crate::library::is_excluded(p, &self.store.excluded)
    }

    /// Start (or stop) watching the hot folder as the settings say: after each change of the
    /// folders (`rescan`) and of the hot folder's settings.
    pub(crate) fn watch_hot_folder(&self) {
        let folder = &self.store.hot_folder;
        let on = self.shot.is_none() && self.store.hot_folder_on && !folder.is_empty() && self.hot_folder_in_library(folder);
        self.lib.watch_folder(on.then(|| folder.clone()), self.store.excluded.clone());
    }

    /// The folder picked as the hot folder: a folder outside the library is added to it first.
    pub(crate) fn set_hot_folder(&mut self, dir: &str) {
        if !self.store.roots.iter().any(|r| Path::new(dir).starts_with(r)) {
            if let Err(e) = self.store.add_root(dir) {
                self.toast(e);
                return;
            }
            self.toast(tr!("hot-added-to-library", path = dir));
        } else if crate::library::is_excluded(Path::new(dir), &self.store.excluded) {
            self.toast(tr!("hot-left-out"));
            return;
        }
        self.store.hot_folder = dir.to_string();
        self.store.hot_folder_on = true;
        self.dirty = true;
        // a scan, so that what is there already is shown; it starts the watching too
        self.rescan();
    }

    /// Pick the hot folder.
    pub(crate) fn choose_hot_folder(&mut self) {
        let mut dialog = craft_dialogs::FileDialog::folder().title(tr!("hot-choose-title"));
        if let Some(start) = Some(&self.store.hot_folder).filter(|f| !f.is_empty()).or(self.store.roots.first()) {
            dialog = dialog.directory(start);
        }
        self.ask_file(dialog, crate::file_dialogs::FileJob::HotFolder);
    }

    /// New pictures in the hot folder: that part of the library is replaced by `found`.
    pub(crate) fn hot_pictures(&mut self, folder: &str, found: Vec<ScannedFolder>, new: Vec<String>) {
        // an answer of a watching since stopped, or a scan on its way that will bring them
        if folder != self.store.hot_folder || !self.store.hot_folder_on || !self.hot_folder_in_library(folder) || self.scanning {
            return;
        }
        let p = Path::new(folder);
        let mut all: Vec<ScannedFolder> = self.found_of(false).into_iter().filter(|(path, _)| !Path::new(path).starts_with(p)).collect();
        all.extend(found);
        all.extend(self.found_of(true));
        self.set_library(all, false);
        self.catalogue_dirty = true;
        let newest = new.iter().filter_map(|k| self.key_index.get(k).copied()).max_by_key(|&id| (self.photos[id].modified, id));
        let Some(id) = newest else { return };
        if self.store.hot_folder_show && self.dialog.is_none() {
            self.open_editor(id);
        } else {
            let name = crate::files::name_of(&self.photos[id].key);
            self.toast(tr!("hot-new", n = new.len(), name = name));
        }
    }
}
