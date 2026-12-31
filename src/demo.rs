//! The fixed, private demo state behind `--screenshot` (README pictures and developer checks):
//! sample pictures with a few picks, ratings, an album and, by `ALBUMCRAFT_SHOT_VIEW`, one of
//! the views opened. Nothing here is saved.

use crate::app::*;
use eframe::egui;
use crate::imaging::{self, EditOp};
use crate::library::{self, Album, Flag};

impl App {
    pub(crate) fn demo_setup(&mut self) {
        // A fixed, private demo state for the automatic picture.
        // ALBUMCRAFT_SHOT_DIR=<folder>[:<folder>…]: real pictures instead of the samples
        match std::env::var("ALBUMCRAFT_SHOT_DIR").ok().filter(|d| !d.is_empty()) {
            Some(dirs) => {
                self.store.roots = std::env::split_paths(&dirs).map(|p| p.to_string_lossy().into_owned()).collect();
                let (found, _) = library::scan_roots(&self.store.roots, library::SCAN_LIMIT);
                self.set_library(found, false);
            }
            None => self.set_library(library::sample_folders(), true),
        }
        // ALBUMCRAFT_SHOT_STACKS=open: every stack shown open
        if std::env::var("ALBUMCRAFT_SHOT_STACKS").is_ok_and(|v| v == "open") {
            self.set_all_stacks_open(true);
        }
        // ALBUMCRAFT_SHOT_PICTURE=<part of a file name>: the picture the editor scenes open
        let wanted = std::env::var("ALBUMCRAFT_SHOT_PICTURE").ok().and_then(|n| self.photos.iter().position(|p| p.key.contains(&n)));
        let pick = |default: usize| wanted.unwrap_or(default);
        self.store.albums.push(Album::new("Best of the year", vec![]));
        for (i, p) in [0usize, 3, 10, 17].iter().enumerate() {
            if *p < self.photos.len() {
                let key = self.photos[*p].key.clone();
                let m = self.store.meta.entry(key.clone()).or_default();
                m.flag = Flag::Pick;
                m.rating = [5, 4, 3, 4][i];
                if i < 3 {
                    self.store.albums[0].keys.push(key);
                }
            }
        }
        // one rejected picture, to show the mark
        if let Some(p) = self.photos.get(6) {
            self.store.meta.entry(p.key.clone()).or_default().flag = Flag::Reject;
        }
        // ALBUMCRAFT_SHOT_FOLDERS=tree: the sidebar's folders as on disk, the samples placed
        // under a made-up Pictures folder by year (two of them in a Holidays folder)
        if std::env::var("ALBUMCRAFT_SHOT_FOLDERS").is_ok_and(|v| v == "tree") {
            self.store.folder_view = "tree".into();
            self.store.roots = vec!["/home/me/Pictures".into()];
            for (i, f) in self.folders.iter_mut().enumerate() {
                let year = library::local_year(f.date);
                let middle = if i < 2 { "/Holidays" } else { "" };
                f.path = format!("/home/me/Pictures/{year}{middle}/{}", f.name);
            }
        }
        let shot_view = std::env::var("ALBUMCRAFT_SHOT_VIEW").unwrap_or_default();
        // a caption on two folders, a description on the first
        let paths: Vec<String> = self.folders.iter().take(2).map(|f| f.path.clone()).collect();
        for (path, caption) in paths.iter().zip(["Weekend by the sea", "Hiking with the cousins"]) {
            self.store.folder_captions.insert(path.clone(), caption.into());
        }
        if let Some(path) = paths.first() {
            self.store.folder_notes.insert(path.clone(), "Two sunny days on the coast, before the storm.".into());
            match shot_view.as_str() {
                "foldertexts" => self.edit_folder_texts(&path.clone()),
                "renamefolder" => {
                    let name = self.folders[0].name.clone();
                    self.dialog = Some(Dialog::Rename { path: path.clone(), folder: true, name, error: String::new() });
                }
                "trashfolder" => self.ask_trash_folder(&path.clone()),
                "deleteforever" => {
                    self.dialog = Some(Dialog::DeleteForever { paths: vec!["//nas/photos/2019/Trip".into(), "//nas/photos/2019/IMG_0042.jpg".into()] });
                }
                "batchrename" => self.demo_batch_rename(),
                "batchcamera" | "batchcameraedit" | "batchcameradoubt" => self.demo_batch_camera(&shot_view),
                "movefolder" => {
                    self.dialog = Some(Dialog::MoveTo { what: crate::file_actions::Moving::Folder(path.clone()), filter: String::new(), error: String::new() });
                }
                _ => {}
            }
        }
        if std::env::var("ALBUMCRAFT_SHOT_BAR").is_ok_and(|b| b == "tray") {
            self.store.bar_style = crate::library::BarStyle::Tray;
        }
        if self.photos.len() > 5 {
            let k = self.photos[5].key.clone();
            self.store.meta.entry(k).or_default().people.push("Grandma".into());
            if shot_view == "tray" {
                // a clicked folder: the whole folder in the tray
                self.pick_set(TraySet::Folder(1));
            } else {
                self.selection.extend([1usize, 2, 4]);
            }
        }
        // Developer aid: ALBUMCRAFT_SHOT_VIEW=edit pictures the editor instead of the library.
        if shot_view == "compare" && self.photos.len() > 2 {
            let id = pick(0);
            let k = self.photos[id].key.clone();
            let m = self.store.meta.entry(k).or_default();
            m.edits.push(EditOp::Adjust(crate::develop::Adjust {
                temp: 18.0,
                exposure: 0.3,
                shadows: 30.0,
                contrast: 15.0,
                vibrance: 25.0,
                clarity: 20.0,
                ..Default::default()
            }));
            self.open_editor(id);
            self.edit.compare = CompareMode::TwoPhotos;
            self.edit.tab = Tab::Edit;
            self.edit.advanced = true;
        }
        if shot_view == "import" {
            self.demo_import();
        }
        if shot_view == "print" && self.photos.len() > 5 {
            self.selection = [0usize, 1, 2, 3, 5].into_iter().collect();
            self.store.print.layout = crate::print::PrintLayout::Cm9x13;
            // ALBUMCRAFT_SHOT_SIZES: with sizes added, and one being typed in
            let sizes = std::env::var_os("ALBUMCRAFT_SHOT_SIZES").is_some();
            if sizes {
                self.store.print.add_size(crate::print::PrintSize::cm(3.5, 4.5));
                self.store.print.add_size(crate::print::PrintSize::inches(4.0, 6.0));
            }
            self.open_print();
            if let Some(ps) = self.print.as_mut().filter(|_| sizes) {
                ps.new_size = Some(crate::print::PrintSize::cm(12.5, 17.5));
            }
        }
        if matches!(shot_view.as_str(), "collage" | "sheet") && self.photos.len() > 12 {
            self.selection = (0..12usize).collect();
            if shot_view == "collage" {
                self.store.collage.style = std::env::var("ALBUMCRAFT_SHOT_STYLE").ok().and_then(|s| crate::collage::Style::from_id(&s)).unwrap_or(crate::collage::Style::Pile);
                self.store.collage.border = self.store.collage.style.natural_border();
                self.store.collage.background = crate::collage::Background { kind: crate::collage::BgKind::Gradient, color: [250, 240, 222], color2: [196, 160, 128], ..Default::default() };
            }
            self.open_collage(shot_view == "sheet");
        }
        if shot_view == "props" || shot_view == "proposals" {
            // a temporary folder with one photo carrying camera information
            let dir = std::env::temp_dir().join("albumcraft-props-demo");
            let _ = std::fs::create_dir_all(&dir);
            if crate::exifinfo::write_demo_jpeg(&dir.join("P8184048.JPG")).is_ok() {
                let (found, _) = library::scan_roots(&[dir.to_string_lossy().to_string()], 10);
                self.set_library(found, false);
                if !self.photos.is_empty() {
                    // a place and tags, and every section open, to show the whole panel
                    let key = self.photos[0].key.clone();
                    let m = self.store.meta.entry(key).or_default();
                    m.place = Some(crate::geo::Place::Set { lat: 46.0717, lon: 24.7928, name: "Sighișoara".into() });
                    m.tags = vec!["Travel".into(), "Old town".into()];
                    self.open_editor(0);
                    self.store.info_open = true;
                    self.edit.tag_buf = "o".into();
                    if shot_view == "proposals" {
                        // proposed tags (fixed: the demo picture is not analysed)
                        self.edit.tag_buf.clear();
                        for section in ["properties", "location"] {
                            self.store.info_sections.insert(section.into(), false);
                        }
                        self.props.demo(["Architecture", "Tower", "Town square", "Sightseeing"].iter().map(|t| crate::tag_proposals::Proposal { tag: t.to_string(), score: 0.6 }).collect());
                    }
                }
            }
        }
        if shot_view == "zoom" && self.photos.len() > 25 {
            self.open_editor(25);
            self.edit.zoom = Some(2.0);
        }
        if shot_view == "edit" && self.photos.len() > 2 {
            let k = self.photos[2].key.clone();
            let m = self.store.meta.entry(k).or_default();
            m.caption = "Evening by the water".into();
            m.edits.push(EditOp::Effect(imaging::Effect::Warmify));
            m.edits.push(EditOp::AutoContrast);
            m.edits.push(EditOp::Look { look: crate::looks::Look::Vivid, amount: 0.6 });
            self.open_editor(2);
            self.store.info_open = true;
        }
        if shot_view == "history" && self.photos.len() > 5 {
            // a few slider movements and a look in the Advanced tab, the last one undone
            self.open_editor(5);
            self.edit.advanced = true;
            let mut a = crate::develop::Adjust::default();
            for (exposure, contrast, vibrance) in [(0.35, 0.0, 0.0), (0.35, 18.0, 0.0), (0.35, 18.0, 25.0), (0.5, 18.0, 25.0)] {
                (a.exposure, a.contrast, a.vibrance) = (exposure, contrast, vibrance);
                self.change_edits(5, "", |e| crate::steps::set_adjust(e, a));
            }
            self.change_edits(5, "", |e| crate::steps::set_geometry(e, EditOp::Straighten(1.5)));
            self.change_edits(5, "", |e| crate::steps::set_look(e, Some((crate::looks::Look::Vivid, 0.4))));
            self.undo();
        }
        if shot_view == "effects" && self.photos.len() > 4 {
            let id = pick(4);
            let k = self.photos[id].key.clone();
            let m = self.store.meta.entry(k).or_default();
            m.edits.push(EditOp::Decor(crate::decor::Decor::Border { width: 0.05, bottom: 0.15, color: [250, 248, 242] }));
            m.edits.push(EditOp::Decor(crate::decor::Decor::Text(crate::decor::TextOverlay { text: std::env::var("ALBUMCRAFT_SHOT_TEXT").unwrap_or_else(|_| "Summer 2009".into()), anchor: 7, pos: Some([0.5, 0.9]), angle: -4.0, italic: true, size: 0.07, color: [40, 40, 40], halo: false, ..Default::default() })));
            self.open_editor(id);
            self.edit.tab = Tab::Effects;
            self.edit.decor = Some(crate::steps::Slot::Text(0));
        }
        if shot_view == "slideshow" {
            let list: Vec<usize> = (0..self.photos.len()).collect();
            self.start_slideshow(list, 0);
        }
        if shot_view == "viewer" && self.photos.len() > 2 {
            self.open_editor(2);
            let list = self.edit.list.clone();
            self.start_viewer(list, 2);
        }
        if shot_view == "settings" {
            use crate::settings_view::SettingsSection;
            let wanted = std::env::var("ALBUMCRAFT_SHOT_SECTION").unwrap_or_default().to_lowercase();
            let section = SettingsSection::ALL.into_iter().find(|s| format!("{s:?}").to_lowercase() == wanted).unwrap_or_default();
            if section == SettingsSection::Folders {
                // a hot folder, as for a tethered camera
                self.store.hot_folder = "/home/me/Pictures/Tethered".into();
                self.store.hot_folder_on = true;
                self.store.hot_folder_show = true;
            }
            self.open_settings(section);
        }
        if shot_view == "export" {
            self.store.export_creator = "Ana Pérez".into();
            self.store.export_copyright = "© 2026 Ana Pérez".into();
            self.store.export_signature = crate::export::Signature { on: true, text: "© Ana Pérez".into(), ..Default::default() };
            self.open_export(vec![0, 1, 2, 3, 4, 5]);
            if let Some(e) = self.export.as_mut() {
                e.skip.insert(4);
                e.dest = "/home/ana/Pictures/Exports".into();
                // ALBUMCRAFT_SHOT_FORMAT=<id>: a platform's format chosen (`export::FORMATS`)
                e.format = std::env::var("ALBUMCRAFT_SHOT_FORMAT").ok().and_then(|f| crate::export::Format::by_id(&f));
                // ALBUMCRAFT_SHOT_FIT=<percent>: the whole picture in it, with that margin
                if let Some(m) = std::env::var("ALBUMCRAFT_SHOT_FIT").ok().and_then(|m| m.parse::<f32>().ok()) {
                    self.store.export_fit = true;
                    self.store.export_padding.margin = m / 100.0;
                }
            }
        }
        if shot_view == "gallery" {
            self.selection = (0..self.photos.len().min(8)).collect();
            self.store.gallery.theme = crate::gallery::Theme::Instant;
            self.open_gallery_dialog();
        }
        if shot_view == "movie" {
            self.selection = [0usize, 1, 2, 3].into_iter().collect();
            self.dialog = Some(Dialog::Movie { hd: true });
        }
        if shot_view == "presets" && self.photos.len() > 3 {
            let id = pick(3);
            let k = self.photos[id].key.clone();
            // two presets made from LUTs, kept in memory only (ALBUMCRAFT_SHOT_LUT=1: the picture uses one)
            for (lut_id, name) in [("d0", "Warm fade"), ("d1", "Bleach bypass")] {
                if let Some(lut) = demo_lut(lut_id == "d1") {
                    crate::luts::keep(lut_id, lut);
                    crate::commands::add_lut_preset(&mut self.store, lut_id, name);
                }
            }
            let look = if std::env::var_os("ALBUMCRAFT_SHOT_LUT").is_some() { crate::looks::Look::Lut { id: "d0".into(), name: "Warm fade".into() } } else { crate::looks::Look::Polaroid };
            self.store.meta.entry(k).or_default().edits.push(EditOp::Look { look, amount: 0.8 });
            self.open_editor(id);
            self.edit.tab = Tab::Presets;
        }
        if matches!(shot_view.as_str(), "map" | "place" | "pin" | "mapscope") {
            // ALBUMCRAFT_SHOT_ONLINE=1: show the online map (the screenshot saves nothing)
            if std::env::var_os("ALBUMCRAFT_SHOT_ONLINE").is_some() {
                self.store.online_maps = Some(true);
            }
            // sample pictures spread over a few places, several at each
            let spots = [(44.8378, -0.5792), (48.8566, 2.3522), (43.2965, 5.3698), (41.9028, 12.4964), (51.5072, -0.1276), (40.4168, -3.7038), (52.52, 13.405), (45.764, 4.8357)];
            for id in 0..self.photos.len().min(28) {
                let (lat, lon) = spots[id % spots.len()];
                let jitter = (id / spots.len()) as f64 * 0.01;
                let k = self.photos[id].key.clone();
                self.store.meta.entry(k).or_default().place = crate::geo::LatLon::new(lat + jitter, lon + jitter).map(|at| crate::geo::Place::set(at, ""));
            }
            if shot_view == "map" {
                self.open_places();
            } else if shot_view == "mapscope" {
                // one folder on the map
                if let Some(f) = self.folders.first().cloned() {
                    self.show_set_on_map(f.name.clone(), &f.photos);
                }
            } else {
                let n = self.photos.len();
                self.start_placing((28..n.min(31)).collect());
                if shot_view == "pin" {
                    if let Some(at) = crate::geo::LatLon::new(44.8412, -0.5695) {
                        self.set_pin(at, None);
                    }
                } else {
                    self.type_map_search("bord");
                }
            }
        }
        if shot_view == "looks" || shot_view == "similar" {
            // smart search with a fixed ranking: "sea" typed (the pictures tagged Sea match it
            // word for word, those that look like it follow), or the pictures like the first
            let tagged = [0usize, 2, 4];
            for &id in &tagged {
                if let Some(p) = self.photos.get(id) {
                    self.store.meta.entry(p.key.clone()).or_default().tags = vec!["Sea".into()];
                }
            }
            let ranked = [1usize, 5, 7, 3, 8, 12, 6, 20, 15, 22];
            let hits: Vec<crate::smart_search::Hit> =
                ranked.iter().enumerate().filter_map(|(i, &id)| self.photos.get(id).map(|p| crate::smart_search::Hit { key: p.key.clone(), score: 0.31 - i as f32 * 0.012 })).collect();
            let query = if shot_view == "looks" {
                self.search = "sea".into();
                crate::smart_search::Query::Text("sea".into())
            } else {
                let key = self.photos.first().map(|p| p.key.clone()).unwrap_or_default();
                self.search_terms = vec![SearchTerm::Like(key.clone())];
                crate::smart_search::Query::Like(key)
            };
            self.smart.demo("search-light", query, hits, 6);
            self.analysis = crate::analysis::Progress { done: 1240, total: 18300, paused: false };
        }
        if shot_view == "search" {
            // places in Scotland and Spain, a few tags, "sc" typed, one tag already chosen
            let spots = [(56.4907, -4.2026), (55.9533, -3.1883), (57.4778, -4.2247), (43.3614, -5.8593), (43.4623, -3.8100)];
            let tags = ["Sea", "Castle", "Scenery", "Beach", "Hiking", "Old town"];
            for id in 0..self.photos.len().min(25) {
                let (lat, lon) = spots[id % spots.len()];
                let k = self.photos[id].key.clone();
                let m = self.store.meta.entry(k).or_default();
                m.place = crate::geo::LatLon::new(lat, lon).map(|at| crate::geo::Place::set(at, ""));
                m.tags = vec![tags[id % tags.len()].into(), tags[(id / 2) % tags.len()].into()];
            }
            self.search_terms = vec![SearchTerm::Tag("Sea".into())];
            self.search = "sc".into();
            self.search_popup = true;
        }
        if shot_view == "geometry" && self.photos.len() > 5 {
            let k = self.photos[5].key.clone();
            let m = self.store.meta.entry(k).or_default();
            m.edits.push(EditOp::Straighten(2.5));
            m.edits.push(EditOp::Perspective { vertical: 0.6, horizontal: 0.0 });
            self.open_editor(5);
            self.edit.advanced = true;
            // the grid shown while the geometry sliders move
            self.edit.grid_until = f64::MAX;
        }
        if shot_view == "crop" && self.photos.len() > 5 {
            self.open_editor(5);
            self.edit.aspect = CropAspect::ThreeTwo;
            self.start_crop();
        }
        if shot_view == "rescan" && self.photos.len() > 12 {
            // a scan that finds one folder less while a picture is open and others are selected:
            // the editor stays on the same picture, the selection on the same pictures
            self.open_editor(12);
            self.selection.extend([10usize, 11, 2]);
            let key = |app: &App, id: usize| app.photos.get(id).map(|p| p.key.clone());
            let (open, chosen): (_, Vec<_>) = (key(self, 12), [10usize, 11].iter().map(|&id| key(self, id)).collect());
            let gone = self.folders.first().map(|f| f.path.clone()).unwrap_or_default();
            let rest: Vec<_> = library::sample_folders().into_iter().filter(|(path, _)| *path != gone).collect();
            self.set_library(rest, true);
            let kept: Vec<_> = self.selection.iter().map(|&id| key(self, id)).collect();
            let ok = self.view == View::Edit && key(self, self.edit.id) == open && kept.len() == 3 && chosen.iter().all(|k| kept.contains(k));
            eprintln!("rescan check: {}", if ok { "kept" } else { "LOST" });
        }
        if shot_view == "scroll" {
            // large pictures, scrolled to the last one: rows above the window are skipped
            self.store.thumb_size = 256.0;
            self.scroll_to_photo = self.photos.len().checked_sub(1);
        }
        if shot_view == "notices" {
            // a running task, a result, an offer to undo and an error
            let _ = self.start_task("Exporting 24 picture(s)");
            if let Some(t) = self.tasks.last_mut() {
                (t.done, t.total) = (9, 24);
            }
            self.notices.push(Notice { text: "The web gallery is ready:\n/home/me/Pictures/Summer by the sea/index.html".into(), error: false, born: 0.0, life: None, action: Some(NoticeAction::Show("/home/me/Pictures".into())) });
            self.notices.push(Notice { text: "Deleted the album \"Best of the year\". Its pictures are untouched.".into(), error: false, born: 0.0, life: None, action: Some(NoticeAction::Undo(Undo::Edits(vec![]))) });
            self.error("Your library could not be saved: no space left on the disk.\nYour latest changes are only in this window for now; AlbumCraft keeps trying.");
        }
        if shot_view == "dialog" {
            self.dialog = Some(Dialog::NewAlbum { name: "Best of 2009".into(), server: false });
        }
        if shot_view == "recrop" && self.photos.len() > 5 {
            // a picture adjusted, cropped and turned: the sliders keep their values and the crop
            // tool shows the whole picture with its box
            let k = self.photos[5].key.clone();
            let m = self.store.meta.entry(k).or_default();
            m.edits.push(EditOp::Adjust(crate::develop::Adjust { exposure: 0.4, contrast: 20.0, ..Default::default() }));
            m.edits.push(EditOp::Crop([0.2, 0.15, 0.8, 0.75]));
            m.edits.push(EditOp::Look { look: crate::looks::Look::Vivid, amount: 0.7 });
            self.open_editor(5);
            self.edit.advanced = true;
            let kept = crate::steps::adjust_of(&self.edits(5)).exposure == 0.4;
            self.start_crop();
            eprintln!("recrop check: {}", if kept && self.edit.sel == Some([0.2, 0.15, 0.8, 0.75]) { "kept" } else { "LOST" });
        }
        if shot_view == "sort" {
            // highest rating first in every folder: the first folder's picks lead it
            self.store.sort = library::Sort::Rating;
            let rating = |app: &App, id: usize| app.meta(id).map(|m| m.rating).unwrap_or(0);
            let groups = self.groups();
            let ok = groups.iter().all(|(_, ids)| ids.windows(2).all(|w| rating(self, w[0]) >= rating(self, w[1])))
                && groups.first().and_then(|(_, ids)| ids.first()).is_some_and(|&id| rating(self, id) == 5);
            eprintln!("sort check: {}", if ok { "ok" } else { "WRONG" });
        }
        if shot_view == "folderdates" {
            // Mountain walk's pictures taken over three days in 2010, one with a camera clock
            // never set (1970): the folder shows the range, comes first and is listed in 2010
            let mountain = self.folders.iter().position(|f| f.name == "Mountain walk");
            if let Some(fi) = mountain {
                let start = 1_281_600_000; // Aug 12, 2010
                for (k, &id) in self.folders[fi].photos.clone().iter().enumerate() {
                    let t = if k == 0 { 86_400 } else { start + (k as i64 % 3) * 86_400 };
                    self.taken.insert(id, t);
                    // known shape too, so the header reading doesn't bring the real dates back
                    if let Some(dims) = self.photos.get(id).and_then(|p| self.lib.source_dims(&p.key)) {
                        self.real_dims.insert(id, dims);
                    }
                }
                self.taken_rev += 1;
            }
            let first = self.groups().first().and_then(|(h, _)| h.folder());
            let ok = mountain.is_some() && first == mountain && mountain.is_some_and(|fi| self.folder_year(fi) == 2010);
            eprintln!("folder dates check: {}", if ok { "ok" } else { "WRONG" });
        }
        if shot_view == "timeline" || shot_view == "dates" {
            // ALBUMCRAFT_SHOT_SCRUBBER=hidden: the scrubber hidden, only its button shown
            self.store.scrubber_hidden = std::env::var("ALBUMCRAFT_SHOT_SCRUBBER").is_ok_and(|v| v == "hidden");
            // the samples spread over a few months of 2019 and 2018, one scanned print known only
            // to the year 1978 and one without a usable date: months newest first, then 1978, then
            // No date
            let n = self.photos.len();
            let base = 1_546_300_800; // Jan 1, 2019
            for id in 0..n {
                let t = match id % 7 {
                    6 => 86_400,
                    k => base + (k as i64 - 2) * 31 * 86_400 + id as i64 * 3600,
                };
                self.taken.insert(id, t);
                if let Some(dims) = self.photos.get(id).and_then(|p| self.lib.source_dims(&p.key)) {
                    self.real_dims.insert(id, dims);
                }
            }
            if let Some(p) = self.photos.get(n.saturating_sub(1)) {
                self.store.meta.entry(p.key.clone()).or_default().taken = crate::taken::parse("1978").ok();
            }
            self.taken_rev += 1;
            self.list_rev += 1;
            self.source = Source::Timeline;
            let heads: Vec<Head> = self.groups().iter().map(|(h, _)| *h).collect();
            let months: Vec<(i32, u8)> = heads.iter().filter_map(|h| if let Head::Month { year, month } = h { Some((*year, *month)) } else { None }).collect();
            let ok = months.windows(2).all(|w| w[0] > w[1]) && heads.last() == Some(&Head::Undated) && heads.contains(&Head::YearOnly(1978));
            eprintln!("timeline check: {} {heads:?}", if ok { "ok" } else { "WRONG" });
            if shot_view == "dates" {
                // February to March 2019 chosen in the Dates popup (kept open): only those months
                let range = (crate::timeline::month_index(2019, 2), crate::timeline::month_index(2019, 3));
                self.filter.dates = Some(range);
                self.scrub.show_popup = true;
                let heads: Vec<Head> = self.groups().iter().map(|(h, _)| *h).collect();
                let ok = heads == vec![Head::Month { year: 2019, month: 3 }, Head::Month { year: 2019, month: 2 }]
                    && self.date_counts().len() == 7
                    && crate::timeline::range_title(range) == "February 2019 – March 2019"
                    && crate::timeline::range_short(range) == "Feb 2019 – Mar 2019";
                eprintln!("dates check: {} {heads:?}", if ok { "ok" } else { "WRONG" });
            }
        }
        if matches!(shot_view.as_str(), "smart" | "smart-new" | "smart-edit") {
            // a smart album shown; one being named; the search of one being changed
            let tags = ["Sea", "Beach", "Sunset"];
            for id in 0..self.photos.len() {
                let k = self.photos[id].key.clone();
                self.store.meta.entry(k).or_default().tags = vec![tags[id % tags.len()].into()];
            }
            use crate::smart_albums::{SavedSearch, Term};
            let id = self.store.add_smart_album("Days at the sea", SavedSearch { terms: vec![Term::Tag("Sea".into())], hide_rejects: true, ..Default::default() });
            self.store.add_smart_album("Best portraits", SavedSearch { min_rating: 4, ..Default::default() });
            self.selection.clear();
            self.list_rev += 1;
            match shot_view.as_str() {
                "smart" => self.show_smart(id),
                "smart-edit" => self.edit_smart(id),
                _ => {
                    self.search_terms = vec![SearchTerm::Tag("Sunset".into())];
                    self.filter.picks = true;
                    self.ask_smart_album();
                }
            }
        }
        if shot_view == "cached" {
            // the catalogue cache is shown until the first scan's result, never after it
            let folders = library::sample_folders();
            let first = folders.first().and_then(|(_, files)| files.first()).map(|f| f.0.clone()).unwrap_or_default();
            let known = vec![(first.clone(), crate::catalogue::Details { dims: Some((40, 30)), taken: Some(7), secs: None })];
            self.store.roots = vec!["/demo".into()];
            let _ = self.tx.send(library::Done::Cached(folders.clone(), known.clone()));
            self.process_results();
            let shown = self.key_index.get(&first).copied();
            let ok_before = shown.is_some_and(|id| self.taken.get(&id) == Some(&7) && self.real_dims.get(&id) == Some(&(40, 30)));
            let _ = self.tx.send(library::Done::Scan(folders[1..].to_vec(), false, vec![]));
            let _ = self.tx.send(library::Done::Cached(folders, known));
            self.process_results();
            let ok_after = !self.key_index.contains_key(&first) && self.scanned;
            self.store.roots.clear();
            eprintln!("cache check: {}", if ok_before && ok_after { "ok" } else { "WRONG" });
        }
        if shot_view == "trash" {
            self.dialog = Some(Dialog::Trash { keys: vec!["/home/me/Pictures/a.jpg".into(); 14], bytes: 61_000_000, rejects: true });
        }
        if shot_view == "open" && self.photos.len() > 12 {
            // several pictures selected, one opened: the editor steps through those, and the
            // selection is still there after stepping
            self.selection = [3usize, 7, 12].into_iter().collect();
            self.open_editor(7);
            let list = self.edit.list.clone();
            self.set_edit_photo(12);
            let ok = list == [3, 7, 12] && self.selection.len() == 3;
            eprintln!("open check: {}", if ok { "kept" } else { "LOST" });
        }
        if shot_view == "analysis" || shot_view == "packs" {
            // the background analysis under way, as the status bar and Settings show it
            self.analysis = crate::analysis::Progress { done: 1240, total: 18300, paused: std::env::var("ALBUMCRAFT_SHOT_PAUSED").is_ok() };
        }
        if shot_view == "packs" {
            // Settings › AI features with packs to download (sample entries: no pack is published yet)
            use crate::ai::models::{ModelFile, Pack};
            let pack = |id: &str, title: &str, about: &str, licence: &str, size: u64| Pack {
                id: id.into(),
                title: title.into(),
                about: about.into(),
                licence: licence.into(),
                version: 1,
                release: "models-1".into(),
                files: vec![ModelFile { name: format!("{id}.onnx"), size, sha256: "0".repeat(64) }],
                search: None,
                faces: None,
            };
            // the search packs as built in (their search section makes them a choice of one)
            let search = |id: &str, title: &str, about: &str, licence: &str, size: u64| crate::ai::models::manifest().pack(id).cloned().unwrap_or_else(|| pack(id, title, about, licence, size));
            // faces on, with a folder and a picture left out of face detection
            self.store.faces_enabled = Some(true);
            self.store.faces_excluded = vec!["/home/me/Pictures/Museum of Fine Arts".into(), "/home/me/Pictures/Screenshots/game-01.png".into()];
            self.packs = vec![
                crate::analysis::PackState { pack: crate::faces::pack().cloned().unwrap_or_else(|| pack("faces", "Faces", "Finds faces and groups them by person; you name the groups.", "Apache 2.0", 9 << 20)), installed: true },
                crate::analysis::PackState { pack: search("search-light", "Smart search: Light", "Find pictures by describing them, in English.", "MIT", 218 << 20), installed: false },
                crate::analysis::PackState { pack: search("search-multilingual", "Smart search: Multilingual", "Find pictures by describing them, in your language.", "Apache 2.0", 511 << 20), installed: false },
            ];
            self.packs_at = f64::INFINITY;
            // ALBUMCRAFT_SHOT_AI_OFF=1: the AI features turned off
            self.store.ai_enabled = std::env::var("ALBUMCRAFT_SHOT_AI_OFF").is_err();
            if !self.store.ai_enabled {
                self.analysis = Default::default();
            }
            self.dialog = Some(Dialog::Settings { section: crate::settings_view::SettingsSection::Ai });
        }
        // the Date taken dialog for three pictures: a month alone (a scanned print), or every
        // date moved by the first one's (`dateshift`)
        if matches!(shot_view.as_str(), "date" | "dateshift") {
            use crate::date_view::{DateDialog, DateMode};
            let keys: Vec<String> = self.photos.iter().take(3).map(|p| p.key.clone()).collect();
            let at = crate::taken::seconds(&crate::taken::parse("2019-06-02T09:14:00").unwrap_or_default()).unwrap_or(0);
            let mut st = DateDialog { keys, mode: DateMode::Set, year: "1978".into(), month: 7, day: String::new(), time: String::new(), reference: None, error: String::new() };
            if shot_view == "dateshift" {
                st.reference = st.keys.first().map(|k| (k.clone(), at));
                st.mode = DateMode::Shift;
                (st.year, st.month, st.day, st.time) = ("2019".into(), 6, "3".into(), "10:14".into());
            } else {
                st.reference = st.keys.first().map(|k| (k.clone(), at));
            }
            self.dialog = Some(Dialog::DateTaken(st));
        }
        if shot_view == "geotag" {
            let keys: Vec<String> = self.photos.iter().take(10).map(|p| p.key.clone()).collect();
            self.dialog = Some(Dialog::Geotag(Box::new(crate::geotag_view::GeotagDialog::demo(keys))));
        }
        if matches!(shot_view.as_str(), "tags" | "managetags" | "tagged") {
            // tags on the samples, two near-duplicates (Church / Cathedral) and a small hierarchy
            let sets: [&[&str]; 6] = [&["Sea", "Sunset"], &["Beach", "Sea"], &["Mountains"], &["Church"], &["Cathedral", "Old town"], &["Garden", "Flowers"]];
            for (i, p) in self.photos.iter().enumerate() {
                let tags = sets[i % sets.len()];
                self.store.meta.entry(p.key.clone()).or_default().tags = tags.iter().map(|t| t.to_string()).collect();
            }
            for group in ["Nature", "Buildings"] {
                let _ = crate::tags::create(&mut self.store, group, None);
            }
            for (tag, parent) in [("Sea", "Nature"), ("Mountains", "Nature"), ("Garden", "Nature"), ("Flowers", "Garden"), ("Church", "Buildings")] {
                let _ = crate::tags::set_parent(&mut self.store, tag, Some(parent));
            }
            self.list_rev += 1;
            match shot_view.as_str() {
                // three pictures selected: some tags on all, some on a few
                "tags" => self.dialog = Some(Dialog::Tag { tags: String::new(), people: String::new() }),
                // Cathedral chosen, "Church" typed as its new name: the merge it would be
                "managetags" => self.dialog = Some(Dialog::ManageTags(crate::tags_view::ManageTags { selected: Some("Cathedral".into()), name: "Church".into(), ..Default::default() })),
                // the pictures of a parent tag (and of the tags under it)
                _ => self.search_terms = vec![SearchTerm::Tag("Nature".into())],
            }
        }
        if shot_view == "folders" {
            // the Library folders dialog over a made-up disk (nothing is read)
            let list: Vec<(String, usize)> = [
                ("/home/me/Pictures", 26), ("/home/me/Pictures/Holidays/Italy", 312), ("/home/me/Pictures/Holidays/Spain", 174),
                ("/home/me/Pictures/Family", 562), ("/home/me/Pictures/Screenshots", 200), ("/home/me/Desktop", 25),
                ("/home/me/Downloads/Photos", 84), ("/home/me/Downloads/Temp", 36),
            ]
            .iter()
            .map(|(p, n)| (p.to_string(), *n))
            .collect();
            let roots: Vec<String> = ["/home/me/Pictures", "/home/me/Desktop", "/home/me/Downloads"].map(String::from).to_vec();
            let excluded: Vec<String> = ["/home/me/Pictures/Screenshots", "/home/me/Downloads/Temp"].map(String::from).to_vec();
            let expanded = ["/home/me/Pictures", "/home/me/Pictures/Holidays", "/home/me/Downloads"].map(String::from).into_iter().collect();
            self.dialog = Some(Dialog::Folders(Box::new(crate::folders_view::FoldersDialog {
                roots,
                removed: Default::default(),
                excluded,
                list,
                reading: false,
                truncated: false,
                expanded,
                filter: String::new(),
                from_settings: false,
            })));
        }
        if shot_view == "immich" {
            // the sign-in dialog, filled in (nothing is sent)
            self.open_immich_dialog();
            if let Some(Dialog::Immich(f)) = &mut self.dialog {
                f.address = "https://demo.immich.app".into();
                f.email = "demo@immich.app".into();
                f.password = "demo".into();
            }
        }
        if shot_view == "firststart" {
            self.dialog = Some(Dialog::FirstStart(crate::first_start::FirstStart {
                roots: ["/home/me/Pictures", "/media/me/Photos/Family"].map(String::from).to_vec(),
                folder: Some("/home/me/Pictures".into()),
                there: std::env::var_os("ALBUMCRAFT_SHOT_THERE").is_some(),
            }));
        }
        if shot_view == "maps" {
            self.dialog = Some(Dialog::OnlineMaps);
        }
        if shot_view == "faces" {
            self.dialog = Some(Dialog::Faces);
        }
        if shot_view == "update" {
            self.offer_demo_update();
        }
    }
}

impl App {
    /// For screenshots: `ALBUMCRAFT_SHOT_RCLICK=x,y` right-clicks there (window points) after
    /// the window has settled, to show a context menu; `ALBUMCRAFT_SHOT_HOVER=x,y` then rests
    /// the pointer on a menu entry (opens a submenu).
    /// Also outside `--screenshot` (the variable is a developer's aid), counting frames itself.
    pub fn demo_input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        static FRAMES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        if std::env::var_os("ALBUMCRAFT_SHOT_RCLICK").is_none() {
            return;
        }
        let frames = FRAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if frames < 200 {
            ctx.request_repaint();
        }
        let at = |name: &str| -> Option<egui::Pos2> {
            let v = std::env::var(name).ok()?;
            let (x, y) = v.split_once(',')?;
            Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?))
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() };
        if let Some(pos) = at("ALBUMCRAFT_SHOT_RCLICK") {
            match frames {
                60 => raw.events.push(egui::Event::PointerMoved(pos)),
                62 => raw.events.push(button(pos, true)),
                63 => raw.events.push(button(pos, false)),
                _ => {}
            }
        }
        if let Some(pos) = at("ALBUMCRAFT_SHOT_HOVER")
            && frames >= 70
        {
            raw.events.push(egui::Event::PointerMoved(pos));
        }
    }
}

impl App {
    /// `ALBUMCRAFT_SHOT_VIEW=batchrename`: the Batch rename dialog over a made-up camera folder
    /// (no disk: the folder's listing is given), with a saved preset, raw / JPEG pairs, both
    /// kinds of sidecar and one name already taken.
    fn demo_batch_rename(&mut self) {
        use crate::rename::{Entry, Rule, Snapshot};
        let dir = std::path::Path::new("/photos/2024 Nikon Z6");
        let names = [
            "DSC_8331.JPG", "DSC_8332.JPG", "DSC_8332.NEF", "DSC_8332.NEF.xmp", "DSC_8333.JPG", "DSC_8333.NEF", "DSC_8333.xmp", "DSC_8334.JPEG", "DSC_8335.JPG",
            "DZZ3018335.jpg",
        ];
        let mut snap = Snapshot::default();
        let entries = names.iter().map(|n| Entry { name: n.to_string(), is_file: true, len: 1, modified: 1, id: 0 }).collect();
        snap.dirs.insert(dir.to_string_lossy().into_owned(), entries);
        let keys: Vec<String> = ["DSC_8331.JPG", "DSC_8332.JPG", "DSC_8333.JPG", "DSC_8334.JPEG", "DSC_8335.JPG"].iter().map(|n| dir.join(n).to_string_lossy().into_owned()).collect();
        let rule = Rule { find: "DSC_".into(), replace: "DZZ301".into(), ignore_case: false, lowercase_extension: true, jpeg_to_jpg: true, camera: None };
        let _ = crate::rename::save_preset(&mut self.store.rename_presets, "Nikon Z6 (2nd cycle)", &rule);
        let mut st = crate::batch_rename_view::BatchRename::new(keys, snap, rule);
        st.preset_name = "Nikon Z6 (2nd cycle)".into();
        self.dialog = Some(Dialog::BatchRename(Box::new(st)));
    }

    /// `ALBUMCRAFT_SHOT_VIEW=batchcamera`: the Batch rename dialog naming a made-up card by a
    /// camera's numbering: a counter at cycle 1, frame 9990, the camera's count going round
    /// (DSC_9999 → DSC_0001), a raw / JPEG pair, a picture of another camera and one without a
    /// date (no disk: the folder's listing and the EXIF facts are given).
    /// `batchcameraedit`: the camera's editor; `batchcameradoubt`: a counter not set yet, so
    /// the cycle must be checked.
    fn demo_batch_camera(&mut self, view: &str) {
        use crate::camera_numbers::{Counter, Facts, Profile};
        use crate::rename::{Entry, Rule, Snapshot};
        let dir = std::path::Path::new("/photos/2024-05 Card");
        let names = ["DSC_9998.JPG", "DSC_9999.JPG", "DSC_9999.NEF", "DSC_9999.NEF.xmp", "DSC_0001.JPG", "DSC_0002.JPG", "DSC_0003.JPG", "IMG_0101.JPG"];
        let mut snap = Snapshot::default();
        let entries = names.iter().map(|n| Entry { name: n.to_string(), is_file: true, len: 1, modified: 1, id: 0 }).collect();
        snap.dirs.insert(dir.to_string_lossy().into_owned(), entries);
        let picked = ["DSC_9998.JPG", "DSC_9999.JPG", "DSC_0001.JPG", "DSC_0002.JPG", "DSC_0003.JPG", "IMG_0101.JPG"];
        let keys: Vec<String> = picked.iter().map(|n| dir.join(n).to_string_lossy().into_owned()).collect();
        let z6 = |minute: i64| Facts { make: Some("NIKON CORPORATION".into()), model: Some("NIKON Z 6".into()), subsec: None, serial: Some("3012345".into()), taken: Some(1_714_550_400 + minute * 60) };
        let mut facts = std::collections::HashMap::new();
        for (i, k) in keys.iter().enumerate() {
            let f = match picked[i] {
                "IMG_0101.JPG" => Facts { make: Some("Canon".into()), model: Some("Canon EOS R6".into()), serial: None, subsec: None, taken: Some(1_714_550_400) },
                "DSC_0003.JPG" => Facts { taken: None, ..z6(0) },
                _ => z6(i as i64),
            };
            facts.insert(k.clone(), f);
        }
        let profile = Profile {
            name: "Nikon Z6".into(),
            make: "NIKON CORPORATION".into(),
            model: "NIKON Z 6".into(),
            serial: "3012345".into(),
            patterns: vec!["DSC_####".into(), "_DSC####".into()],
            prefix: "DZZ30".into(),
            ..Default::default()
        };
        let Ok(id) = crate::camera_numbers::save(&mut self.store.camera_profiles, profile) else { return };
        if view != "batchcameradoubt" {
            crate::camera_numbers::set_counter(&mut self.store.camera_profiles, id, Some(Counter { cycle: 1, frame: 9990, taken: Some(1_714_000_000) }), "set");
        }
        let rule = Rule { lowercase_extension: true, camera: Some(id), ..Default::default() };
        let mut st = crate::batch_rename_view::BatchRename::new(keys, snap, rule);
        st.facts = Some(facts);
        if view == "batchcameraedit"
            && let Some(p) = self.store.camera_profiles.iter().find(|p| p.id == id)
        {
            st.edit_camera(p.clone());
        }
        self.dialog = Some(Dialog::BatchRename(Box::new(st)));
    }
}

/// A made-up LUT for the screenshots: a warm, faded look, or a bleach bypass (less colour, more
/// contrast), as a 17³ `.cube` table.
fn demo_lut(bleach: bool) -> Option<crate::lut::Lut> {
    let n = 17;
    let mut text = format!("LUT_3D_SIZE {n}\n");
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                let c = [r, g, b].map(|v| v as f32 / (n - 1) as f32);
                let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                let out = if bleach {
                    c.map(|v| {
                        let m = v + (y - v) * 0.6;
                        (0.5 + (m - 0.5) * 1.3).clamp(0.0, 1.0)
                    })
                } else {
                    [0.08 + c[0] * 0.9, 0.06 + c[1] * 0.86, 0.1 + c[2] * 0.72]
                };
                text.push_str(&format!("{:.4} {:.4} {:.4}\n", out[0], out[1], out[2]));
            }
        }
    }
    crate::lut::Lut::parse_cube(&text).ok().map(|(l, _)| l)
}
