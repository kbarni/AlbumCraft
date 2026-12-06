//! The Library folders dialog (`Dialog::Folders`): the library folders as a tree of the folders
//! on disk, each with a checkbox. A cleared box leaves the folder out of the library with
//! everything under it (`Store.excluded`); a cleared library folder is removed from the library
//! (`Store.roots`). Nothing changes until Save, which scans once.
//!
//! The tree first shows the folders of the last scan, then every folder on disk once
//! `Library::list_folders` answers (`Done::FolderList`), left-out ones included.

use crate::app::*;
use crate::folder_tree::Node;
use crate::i18n::tr;
use crate::icons;
use crate::theme::t;
use eframe::egui::{self, RichText};
use std::collections::HashSet;
use std::path::Path;

/// What the checkbox of a folder shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    /// Shown, with everything under it.
    On,
    /// Shown, with some folder under it left out.
    Partial,
    /// Left out (or, for a library folder, to be removed).
    Off,
}

pub struct FoldersDialog {
    /// The library folders, in their order, those to be removed included.
    pub roots: Vec<String>,
    /// Library folders whose box was cleared: removed at Save.
    pub removed: HashSet<String>,
    pub excluded: Vec<String>,
    /// Every folder holding pictures (path, pictures in it), from the last scan until the list
    /// of the folders on disk comes.
    pub list: Vec<(String, usize)>,
    /// Waiting for `Done::FolderList`.
    pub reading: bool,
    /// The list stopped at its limit.
    pub truncated: bool,
    pub expanded: HashSet<String>,
    pub filter: String,
    /// Opened from Settings: go back there when closed.
    pub from_settings: bool,
}

impl FoldersDialog {
    /// The state of the folder at `path`.
    pub fn check(&self, path: &str) -> Check {
        if self.removed.contains(path) || crate::library::is_excluded(Path::new(path), &self.excluded) {
            Check::Off
        } else if self.excluded.iter().any(|e| Path::new(e).starts_with(path)) {
            Check::Partial
        } else {
            Check::On
        }
    }

    fn is_root(&self, path: &str) -> bool {
        self.roots.iter().any(|r| r == path)
    }

    /// Clear the box: leave the folder out with everything under it (a library folder: remove it).
    pub fn leave_out(&mut self, path: &str) {
        self.excluded.retain(|e| !Path::new(e).starts_with(path));
        if self.is_root(path) {
            self.removed.insert(path.to_string());
        } else {
            self.excluded.push(path.to_string());
        }
    }

    /// Tick the box: show the folder with everything under it. Under a left-out folder, what is
    /// left out instead is everything of that folder beside the way down to this one (its own
    /// pictures are then shown: a folder is left out with all it holds, or not).
    pub fn show(&mut self, tree: &[Node], path: &str) {
        self.removed.remove(path);
        self.excluded.retain(|e| !Path::new(e).starts_with(path));
        let Some(i) = self.excluded.iter().position(|e| Path::new(path).starts_with(e)) else { return };
        let outer = self.excluded.remove(i);
        let mut node = find(tree, &outer);
        while let Some(n) = node.filter(|n| n.path != path) {
            let next = n.children.iter().find(|c| Path::new(path).starts_with(&c.path));
            for c in &n.children {
                if next.is_none_or(|x| x.path != c.path) {
                    self.excluded.push(c.path.clone());
                }
            }
            node = next;
        }
    }

    /// The library folders and left-out folders to keep: none under a removed folder, and only
    /// left-out folders inside one kept.
    pub fn result(&self) -> (Vec<String>, Vec<String>) {
        let roots: Vec<String> = self.roots.iter().filter(|r| !self.removed.contains(*r)).cloned().collect();
        let mut excluded: Vec<String> = vec![];
        for e in &self.excluded {
            let p = Path::new(e);
            if roots.iter().any(|r| p.starts_with(r) && p != Path::new(r)) && !excluded.contains(e) {
                excluded.push(e.clone());
            }
        }
        (roots, excluded)
    }

    /// Add a library folder (picked while the dialog is open), with `Store::add_root`'s checks.
    pub fn add_root(&mut self, path: &str) -> Result<(), String> {
        let mut s = crate::library::Store { roots: self.roots.clone(), excluded: self.excluded.clone(), ..Default::default() };
        s.add_root(path)?;
        self.removed.retain(|r| s.roots.contains(r));
        self.roots = s.roots;
        self.expanded.insert(path.to_string());
        Ok(())
    }

    /// Open the folders where something is left out, so the user sees it.
    fn expand_to_excluded(&mut self) {
        for e in &self.excluded {
            let mut p = Path::new(e).parent();
            while let Some(dir) = p {
                let s = dir.to_string_lossy().into_owned();
                let top = self.roots.contains(&s);
                self.expanded.insert(s);
                if top {
                    break;
                }
                p = dir.parent();
            }
        }
    }
}

fn find<'a>(nodes: &'a [Node], path: &str) -> Option<&'a Node> {
    for n in nodes {
        if n.path == path {
            return Some(n);
        }
        if Path::new(path).starts_with(&n.path)
            && let Some(f) = find(&n.children, path)
        {
            return Some(f);
        }
    }
    None
}

/// The folder or something under it has `filter` in its name.
fn matches(n: &Node, filter: &str) -> bool {
    filter.is_empty() || n.name.to_lowercase().contains(filter) || n.children.iter().any(|c| matches(c, filter))
}

/// How many folders below the library folders are left out (and shown in the tree).
fn left_out_count(st: &FoldersDialog) -> usize {
    st.result().1.len()
}

impl App {
    /// Open the Library folders dialog; `from_settings`: go back to Settings › Folders after.
    pub fn open_folders(&mut self, from_settings: bool) {
        let list = self.folders.iter().filter(|f| !crate::remote::is_remote(&f.path)).map(|f| (f.path.clone(), f.photos.len())).collect();
        let mut st = FoldersDialog {
            roots: self.store.roots.iter().filter(|r| !crate::remote::is_remote(r)).cloned().collect(),
            removed: HashSet::new(),
            excluded: self.store.excluded.clone(),
            list,
            reading: true,
            truncated: false,
            expanded: HashSet::new(),
            filter: String::new(),
            from_settings,
        };
        st.expand_to_excluded();
        self.lib.list_folders(st.roots.clone());
        self.dialog = Some(Dialog::Folders(Box::new(st)));
    }

    /// The folders on disk arrived (`Done::FolderList`).
    pub(crate) fn folder_list(&mut self, list: Vec<(String, usize)>, truncated: bool) {
        if let Some(Dialog::Folders(st)) = &mut self.dialog {
            st.list = list;
            st.reading = false;
            st.truncated = truncated;
        }
    }

    pub(crate) fn folders_dialog(&mut self, ctx: &egui::Context, mut st: Box<FoldersDialog>) {
        let mut close = false;
        let mut save = false;
        let mut add = false;
        let mut reread = false;
        let screen = ctx.content_rect().size();
        let size = egui::vec2((screen.x - 80.0).clamp(440.0, 760.0), (screen.y - 330.0).clamp(160.0, 460.0));
        let refs: Vec<(&str, usize)> = st.list.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        let tree = crate::folder_tree::build(&st.roots, &refs);
        // folders not under a library folder (a server's months) are not part of this
        let tree: Vec<Node> = tree.into_iter().filter(|n| st.is_root(&n.path)).collect();
        #[allow(deprecated)]
        let modal = egui::Modal::new(egui::Id::new("library-folders")).show(ctx, |ui| {
            ui.set_width(size.x);
            ui.heading(tr!("folders-title"));
            ui.label(RichText::new(tr!("folders-intro")).color(t().text_weak));
            ui.add_space(6.0);
            egui::Frame::new().fill(t().surface).stroke(egui::Stroke::new(1.0, t().border)).corner_radius(6.0).inner_margin(8.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(format!("{}  {}", icons::INFO, tr!("folders-safe")));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::ADD, tr!("add-folder")), 13.5))).clicked() {
                    add = true;
                }
                if st.reading {
                    ui.spinner();
                    ui.label(RichText::new(tr!("folders-reading")).color(t().text_weak));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::TextEdit::singleline(&mut st.filter).hint_text(format!("{}  {}", icons::SEARCH, tr!("folders-search"))).desired_width(200.0));
                });
            });
            ui.add_space(6.0);
            // a fixed size: inside a modal, scroll areas would grow without end
            egui::Frame::new().stroke(egui::Stroke::new(1.0, t().border)).corner_radius(6.0).inner_margin(4.0).show(ui, |ui| {
                ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(size);
                    egui::ScrollArea::vertical().max_height(size.y).auto_shrink([false, false]).show(ui, |ui| {
                        if tree.is_empty() {
                            ui.add_space(12.0);
                            ui.label(RichText::new(tr!("settings-folders-none")).color(t().text_weak));
                        }
                        let filter = st.filter.trim().to_lowercase();
                        let mut toggled: Option<(String, bool)> = None;
                        for n in &tree {
                            rows(ui, &mut st, n, 0, &filter, &mut toggled);
                        }
                        match toggled {
                            Some((path, true)) => st.show(&tree, &path),
                            Some((path, false)) => st.leave_out(&path),
                            None => {}
                        }
                    });
                });
            });
            if st.truncated {
                ui.label(RichText::new(tr!("folders-truncated")).color(t().bad));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_enabled(false, egui::Checkbox::new(&mut true, tr!("folders-legend-on")));
                ui.add_space(8.0);
                ui.add_enabled(false, egui::Checkbox::new(&mut true, tr!("folders-legend-partial")).indeterminate(true));
                ui.add_space(8.0);
                ui.add_enabled(false, egui::Checkbox::new(&mut false, tr!("folders-legend-off")));
            });
            let (roots, _) = st.result();
            ui.label(tr!("folders-summary", roots = roots.len(), out = left_out_count(&st)));
            ui.add_space(4.0);
            ui.separator();
            ui.label(RichText::new(tr!("folders-note")).size(12.5).color(t().text_weak));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(format!("{} {}", icons::REFRESH, tr!("scan-again"))).on_hover_text(tr!("folders-reread-hint")).clicked() {
                    reread = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new(tr!("folders-save")).strong()).clicked() {
                        save = true;
                    }
                    if ui.button(tr!("button-cancel")).clicked() {
                        close = true;
                    }
                });
            });
        });
        if add {
            self.add_library_folder();
        }
        if reread {
            st.reading = true;
            self.lib.list_folders(st.roots.clone());
        }
        if save {
            self.save_folders(&st);
            close = true;
        }
        let back = st.from_settings;
        if self.dialog.is_none() && !close && !modal.should_close() {
            self.dialog = Some(Dialog::Folders(st));
        } else if back && self.dialog.is_none() {
            self.open_settings(crate::settings_view::SettingsSection::Folders);
        }
    }

    /// Keep the dialog's choice: one scan, and Undo puts the folders back as they were.
    fn save_folders(&mut self, st: &FoldersDialog) {
        let (roots, excluded) = st.result();
        // a server's pictures stay where they are
        let remote: Vec<String> = self.store.roots.iter().filter(|r| crate::remote::is_remote(r)).cloned().collect();
        let roots: Vec<String> = roots.into_iter().chain(remote).collect();
        if roots == self.store.roots && excluded == self.store.excluded {
            return;
        }
        let before = (std::mem::replace(&mut self.store.roots, roots), std::mem::replace(&mut self.store.excluded, excluded));
        self.dirty = true;
        self.selection.clear();
        self.tray_set = None;
        self.list_pick = None;
        self.rescan();
        self.undoable(tr!("folders-saved"), Undo::Folders { roots: before.0, excluded: before.1 });
    }

    /// A folder picked to add, while the dialog is open: added to the dialog only.
    pub(crate) fn add_folder_to_dialog(&mut self, dir: &str) -> bool {
        let Some(Dialog::Folders(st)) = &mut self.dialog else { return false };
        match st.add_root(dir) {
            Ok(()) => {
                st.reading = true;
                let roots = st.roots.clone();
                self.lib.list_folders(roots);
            }
            Err(e) => self.toast(e),
        }
        true
    }
}

/// The rows of `n` and, when open, of the folders under it.
fn rows(ui: &mut egui::Ui, st: &mut FoldersDialog, n: &Node, depth: usize, filter: &str, toggled: &mut Option<(String, bool)>) {
    if !matches(n, filter) {
        return;
    }
    let check = st.check(&n.path);
    let root = depth == 0;
    let open = !n.children.is_empty() && (!filter.is_empty() || st.expanded.contains(&n.path));
    let row = ui.horizontal(|ui| {
        ui.add_space(depth as f32 * 22.0);
        if n.children.is_empty() {
            ui.add_space(22.0);
        } else {
            let arrow = if open { icons::EXPAND_MORE } else { icons::CHEVRON_RIGHT };
            if ui.add(egui::Button::new(arrow).frame(false).min_size(egui::vec2(18.0, 18.0))).clicked() && filter.is_empty() {
                if open {
                    st.expanded.remove(&n.path);
                } else {
                    st.expanded.insert(n.path.clone());
                }
            }
        }
        let mut on = check != Check::Off;
        let hint = match (check, root) {
            (Check::Off, true) => tr!("folders-root-off-hint"),
            (Check::Off, false) => tr!("folders-off-hint"),
            (_, true) => tr!("folders-root-on-hint"),
            _ => tr!("folders-on-hint"),
        };
        if ui.add(egui::Checkbox::without_text(&mut on).indeterminate(check == Check::Partial)).on_hover_text(hint).clicked() {
            // a half-ticked box shows everything, like any other tick
            *toggled = Some((n.path.clone(), check != Check::On));
        }
        let weak = check == Check::Off;
        let color = if weak { t().text_weak } else { t().text };
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}  {}", icons::FOLDER, n.name)).color(color).strong());
                if weak {
                    let badge = if root { tr!("folders-badge-removed") } else { tr!("folders-badge-off") };
                    egui::Frame::new().fill(t().surface_hover).corner_radius(8.0).inner_margin(egui::Margin::symmetric(6, 1)).show(ui, |ui| {
                        ui.label(RichText::new(badge).size(11.5).color(t().text_weak));
                    });
                }
            });
            if root {
                ui.label(RichText::new(n.path.as_str()).size(11.5).color(t().text_weak));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(8.0);
            ui.label(RichText::new(crate::app::fmt_count(n.total)).color(color));
        });
    });
    row.response.context_menu(|ui| {
        if ui.button(format!("{} {}", icons::FOLDER, tr!("folder-open"))).clicked() {
            let _ = crate::library_view::open_with_system(Path::new(&n.path));
            ui.close();
        }
        if ui.button(tr!("ctx-copy-path")).clicked() {
            ui.ctx().copy_text(n.path.clone());
            ui.close();
        }
    });
    if open {
        for c in &n.children {
            rows(ui, st, c, depth + 1, filter, toggled);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dialog(roots: &[&str], excluded: &[&str]) -> FoldersDialog {
        FoldersDialog {
            roots: roots.iter().map(|s| s.to_string()).collect(),
            removed: HashSet::new(),
            excluded: excluded.iter().map(|s| s.to_string()).collect(),
            list: vec![],
            reading: false,
            truncated: false,
            expanded: HashSet::new(),
            filter: String::new(),
            from_settings: false,
        }
    }

    fn tree(st: &FoldersDialog, folders: &[&str]) -> Vec<Node> {
        let list: Vec<(&str, usize)> = folders.iter().map(|p| (*p, 1)).collect();
        crate::folder_tree::build(&st.roots, &list)
    }

    #[cfg(unix)]
    #[test]
    fn boxes_follow_left_out_folders() {
        let st = dialog(&["/p"], &["/p/shots"]);
        assert_eq!(st.check("/p"), Check::Partial);
        assert_eq!(st.check("/p/shots"), Check::Off);
        assert_eq!(st.check("/p/shots/old"), Check::Off);
        assert_eq!(st.check("/p/trip"), Check::On);
        // a name that only starts the same is another folder
        assert_eq!(st.check("/p/shotsX"), Check::On);
    }

    #[cfg(unix)]
    #[test]
    fn leaving_out_replaces_what_is_under_it() {
        let mut st = dialog(&["/p"], &["/p/a/b"]);
        st.leave_out("/p/a");
        assert_eq!(st.excluded, vec!["/p/a"]);
        st.leave_out("/p");
        assert!(st.excluded.is_empty());
        assert!(st.removed.contains("/p"));
        assert_eq!(st.result(), (vec![], vec![]));
    }

    #[cfg(unix)]
    #[test]
    fn showing_a_folder_inside_a_left_out_one_leaves_out_its_neighbours() {
        let mut st = dialog(&["/p"], &["/p/a"]);
        let t = tree(&st, &["/p/a/x/1", "/p/a/x/2", "/p/a/y", "/p/b"]);
        st.show(&t, "/p/a/x/1");
        let mut e = st.excluded.clone();
        e.sort();
        assert_eq!(e, vec!["/p/a/x/2", "/p/a/y"]);
        assert_eq!(st.check("/p/a/x/1"), Check::On);
        assert_eq!(st.check("/p/a"), Check::Partial);
        // ticking the half-ticked folder shows everything again
        st.show(&t, "/p/a");
        assert!(st.excluded.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn result_keeps_only_folders_inside_kept_roots() {
        let mut st = dialog(&["/p", "/q"], &["/p/a", "/q/b"]);
        st.leave_out("/q");
        assert_eq!(st.result(), (vec!["/p".to_string()], vec!["/p/a".to_string()]));
        // ticked again: shown with everything
        let t = tree(&st, &["/q/b"]);
        st.show(&t, "/q");
        assert_eq!(st.result(), (vec!["/p".to_string(), "/q".to_string()], vec!["/p/a".to_string()]));
    }

    #[cfg(unix)]
    #[test]
    fn adding_a_folder_around_others_takes_their_place() {
        let mut st = dialog(&["/p/a", "/q"], &[]);
        st.removed.insert("/p/a".into());
        st.add_root("/p").unwrap();
        assert_eq!(st.roots, vec!["/q", "/p"]);
        assert!(st.removed.is_empty());
        assert!(st.add_root("/q/sub").is_err());
    }
}
