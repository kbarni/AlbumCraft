//! XMP in the window: the notes read from the pictures' XMP after each scan (`xmp_sync`), and
//! "Write notes to XMP" for the selected pictures.

use crate::app::App;
use crate::i18n::tr;
use crate::xmp_sync::{self, Seen};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

impl App {
    /// Read the XMP of the library's pictures that changed since it was last seen, in the
    /// background (after each scan); the batches arrive as `Done::Xmp`.
    pub fn start_xmp_index(&mut self) {
        if let Some(stop) = self.xmp_index.take() {
            stop.store(true, Ordering::Relaxed);
        }
        let files: Vec<crate::geo::FileStamp> = self.photos.iter().filter(|p| !p.is_sample()).map(|p| (p.key.clone(), p.modified, p.bytes)).collect();
        if files.is_empty() {
            return;
        }
        // read again: what was seen with the levels above its tags taken as tags
        self.store.xmp_recovered.retain(|key, _| self.key_index.contains_key(key));
        let seen = xmp_sync::Known {
            complete: self.store.xmp_seen.iter().filter(|(_, s)| !xmp_sync::has_ancestors(&s.notes)).map(|(k, s)| (k.clone(), (s.file, s.sidecar))).collect(),
            recovered: self.store.xmp_recovered.clone(),
            retry: self.store.xmp_seen.iter().filter(|(_, s)| s.retry).map(|(k, _)| k.clone()).collect(),
        };
        let stop = Arc::new(AtomicBool::new(false));
        self.lib.index_xmp(files, seen, stop.clone());
        self.xmp_index = Some(stop);
    }

    /// Apply what the index read: the fields changed in another program since last seen (all
    /// of them, only filling in, the first time).
    pub fn on_xmp(&mut self, batch: Vec<xmp_sync::Read>) {
        let mut changed = 0;
        let mut regions_added = false;
        for read in batch {
            let Some(&id) = self.key_index.get(&read.key) else { continue };
            let notes = read.notes.unwrap_or_default();
            let old = self.store.xmp_seen.get(&read.key).map(|s| s.notes.clone());
            let meta = self.store.meta.entry(read.key.clone()).or_default();
            let edits_before = meta.edits.clone();
            let touched = xmp_sync::apply(meta, &notes, old.as_ref().filter(|_| !read.partial));
            // named face regions: faces of those people (what the user decided about a face wins)
            if !notes.regions.is_empty() {
                let known = self.face_groups.index.clone();
                let empty = crate::faces::FaceIndex::default();
                let index = known.as_deref().unwrap_or(&empty);
                let mut added = false;
                for (name, rect) in &notes.regions {
                    added |= crate::faces::import_face(&mut self.store, index, &read.key, *rect, name);
                }
                regions_added |= added;
            }
            let meta = self.store.meta.entry(read.key.clone()).or_default();
            let edits_changed = meta.edits != edits_before;
            if meta.is_empty() {
                self.store.meta.remove(&read.key);
            }
            // the hierarchy: for every path the XMP has, the first time or when its tags changed
            if old.as_ref().is_none_or(|o| o.tags != notes.tags)
                && let Some(paths) = &notes.tags
            {
                xmp_sync::learn_hierarchy(&mut self.store.tag_parents, paths);
            }
            if touched {
                changed += 1;
                if edits_changed {
                    self.refresh_thumb(id);
                }
            }
            if read.partial {
                self.store.xmp_recovered.insert(read.key, read.file);
                self.dirty |= touched;
                continue;
            }
            self.store.xmp_recovered.remove(&read.key);
            if notes.is_empty() && old.is_none() {
                continue;
            }
            self.store.xmp_seen.insert(read.key, Seen { file: read.file, sidecar: read.sidecar, notes, retry: false });
            self.dirty = true;
        }
        if regions_added {
            self.dirty = true;
            self.people_changed();
        }
        if changed > 0 {
            self.geo.place_rev += 1;
            self.toast(tr!("xmp-read", n = changed));
        }
    }

    /// Write the notes of these pictures into their XMP, as a task (only when the user asks).
    pub fn write_xmp(&mut self, ids: &[usize]) {
        let jobs: Vec<(String, crate::xmp::XmpNotes)> = ids
            .iter()
            .filter_map(|&id| self.photos.get(id))
            .filter(|p| !p.is_sample())
            .map(|p| (p.key.clone(), crate::commands::xmp_notes_of(&self.store, self.face_groups.index.as_deref(), &p.key)))
            .collect();
        if jobs.is_empty() {
            return;
        }
        let task = self.start_task(tr!("xmp-task", n = jobs.len()));
        self.lib.write_xmp(task, jobs, self.store.xmp_embedded);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use crate::{catalogue, export, library, xmp};
    use eframe::egui;
    use std::{fs, path::Path, process::Command, time::{Duration, Instant}};

    #[test]
    fn failed_xmp_survives_gui_autosave_and_restart() {
        const PROFILE: &str = "ALBUMCRAFT_XMP_GUI_TEST_PROFILE";
        if let Some(profile) = std::env::var_os(PROFILE) {
            exercise_autosave(Path::new(&profile));
            return;
        }
        let dir = std::env::temp_dir().join(format!("albumcraft-xmp-gui-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "xmp_view::tests::failed_xmp_survives_gui_autosave_and_restart", "--nocapture"])
            .env(PROFILE, &dir)
            .env("XDG_DATA_HOME", dir.join("data"))
            .env("XDG_CACHE_HOME", dir.join("cache"))
            .env("XDG_CONFIG_HOME", dir.join("config"))
            .output()
            .unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    }

    fn exercise_autosave(dir: &Path) {
        let path = library::store_path().unwrap();
        assert!(path.starts_with(dir));
        let photos = dir.join("photos");
        fs::create_dir(&photos).unwrap();
        let photo = |name| export::export_one("sample://2", &[], &photos, name, &Default::default(), &Default::default(), None).unwrap();
        let protected = photo("a-protected");
        let control = photo("b-control");
        let key = protected.to_str().unwrap();
        let other = control.to_str().unwrap();
        let notes = xmp::XmpNotes { rating: Some(5), caption: Some("Family picnic".into()), tags: Some(vec![vec!["Summer".into()]]), ..Default::default() };
        let (xmp::Written::Sidecar(side), seen) = xmp_sync::write(key, &notes, false).unwrap() else { panic!("expected a sidecar") };
        let (_, old_control) = xmp_sync::write(other, &notes, false).unwrap();
        let seen = seen.unwrap();
        let old_control = old_control.unwrap();
        let mut store = library::Store {
            roots: vec![photos.to_str().unwrap().into()],
            online_maps: Some(false),
            check_updates: false,
            ..Default::default()
        };
        let mut expected = library::Meta::default();
        xmp_sync::apply(&mut expected, &seen.notes, None);
        store.meta.insert(key.into(), expected.clone());
        store.meta.insert(other.into(), expected.clone());
        store.xmp_seen.insert(key.into(), seen.clone());
        store.xmp_seen.insert(other.into(), old_control);
        store.save_to(&path).unwrap();
        fs::write(side, [0xff, 0xfe]).unwrap();
        // This valid update travels in the very same index batch and triggers a real GUI autosave.
        let corrected = xmp::XmpNotes { caption: Some("Corrected caption".into()), ..notes };
        xmp_sync::write(other, &corrected, false).unwrap();

        let open = || App::new(&eframe::CreationContext::_new_kittest(egui::Context::default()), None);
        let mut app = open();
        let ctx = app.ctx.clone();
        let mut frame = eframe::Frame::_new_kittest();
        let start = Instant::now();
        let mut time = 40.0;
        loop {
            ctx.begin_pass(egui::RawInput { time: Some(time), ..Default::default() });
            eframe::App::logic(&mut app, &ctx, &mut frame);
            ctx.end_pass().textures_delta.clear();
            let saved = library::Store::load_from(&path);
            if matches!(saved, library::Loaded::Store(s) if s.meta.get(other).is_some_and(|m| m.caption == "Corrected caption"))
                && catalogue::path().as_deref().and_then(catalogue::load_from).is_some()
            {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(90), "the app did not autosave the library and catalogue");
            std::thread::sleep(Duration::from_millis(10));
            time += 0.01;
        }
        drop(app);
        let restarted = open();
        assert_eq!(restarted.store.meta.get(key), Some(&expected));
        assert_eq!(restarted.store.xmp_seen.get(key), Some(&seen));
    }
}
