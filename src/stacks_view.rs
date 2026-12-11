//! Stacks in the window (`stacks.rs` in core, `stacks-plan.md` outside the repo): a closed stack
//! is one tile with a badge counting its pictures; a click on the badge (or S) opens it, and its
//! pictures follow the cover in the grid. Notes go to the tile acted on; moving, renaming,
//! trashing, albums and sending to the server take the whole stack (`with_stacks`).

use crate::app::{App, Undo};
use crate::i18n::tr;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

impl App {
    /// Work the stacks out again (after a scan, or when the user's choices or the setting
    /// changed); open stacks whose cover is gone are forgotten.
    pub fn rebuild_stacks(&mut self) {
        self.stacks = self.store.stacks_of(&self.photos);
        let covers: std::collections::HashSet<&str> = self.stacks.list.iter().filter_map(|s| self.photos.get(s[0])).map(|p| p.key.as_str()).collect();
        self.open_stacks.retain(|k| covers.contains(k.as_str()));
        self.stacks_rev += 1;
    }

    /// These pictures with the rest of their stacks: what file and album actions take.
    pub fn with_stacks(&self, ids: &[usize]) -> Vec<usize> {
        self.stacks.with_members(ids)
    }

    /// How many pictures are in this picture's stack (None: in none).
    pub fn stack_size(&self, id: usize) -> Option<usize> {
        self.stacks.members(id).map(<[usize]>::len)
    }

    /// The stack of this picture is shown open.
    pub fn stack_is_open(&self, id: usize) -> bool {
        self.stacks.members(id).and_then(|m| self.photos.get(m[0])).is_some_and(|p| self.open_stacks.contains(&p.key))
    }

    /// Open or close the stacks of these pictures (all open when any is closed).
    pub fn toggle_stacks(&mut self, ids: &[usize]) {
        let covers: Vec<String> = ids.iter().filter_map(|&id| self.stacks.members(id)).filter_map(|m| self.photos.get(m[0])).map(|p| p.key.clone()).collect();
        if covers.is_empty() {
            return;
        }
        let open = covers.iter().any(|k| !self.open_stacks.contains(k));
        for k in covers {
            if open {
                self.open_stacks.insert(k);
            } else {
                self.open_stacks.remove(&k);
            }
        }
        self.stacks_rev += 1;
    }

    /// Open or close every stack.
    pub fn set_all_stacks_open(&mut self, open: bool) {
        if open {
            self.open_stacks = self.stacks.list.iter().filter_map(|s| self.photos.get(s[0])).map(|p| p.key.clone()).collect();
        } else {
            self.open_stacks.clear();
        }
        self.stacks_rev += 1;
    }

    /// Take the stacks of these pictures apart (with Undo).
    pub fn unstack(&mut self, ids: &[usize]) {
        let keys: Vec<String> = ids.iter().filter_map(|&id| self.stacks.members(id)).filter_map(|m| self.photos.get(m[0])).map(|p| p.key.clone()).collect();
        if keys.is_empty() {
            return;
        }
        let before = Undo::Stacks { unstacked: self.store.unstacked.clone(), covers: self.store.stack_covers.clone() };
        let n = keys.len();
        for k in keys {
            if !self.store.unstacked.contains(&k) {
                self.store.unstacked.push(k);
            }
        }
        self.stacks_changed();
        self.undoable(tr!("stack-unstacked", n = n), before);
    }

    /// Show this picture on top of its stack (with Undo).
    pub fn make_cover(&mut self, id: usize) {
        let Some(members) = self.stacks.members(id).map(<[usize]>::to_vec) else { return };
        if members[0] == id {
            return;
        }
        let before = Undo::Stacks { unstacked: self.store.unstacked.clone(), covers: self.store.stack_covers.clone() };
        let keys: Vec<&str> = members.iter().filter_map(|&m| self.photos.get(m)).map(|p| p.key.as_str()).collect();
        let open = self.photos.get(members[0]).is_some_and(|p| self.open_stacks.contains(&p.key));
        self.store.stack_covers.retain(|k| !keys.contains(&k.as_str()));
        let key = self.photos[id].key.clone();
        self.store.stack_covers.push(key.clone());
        if open {
            self.open_stacks.insert(key);
        }
        self.stacks_changed();
        let name = self.photos[id].name.clone();
        self.undoable(tr!("stack-cover-set", name = name), before);
    }

    /// The user's stack choices changed: saved, and the grid shows them.
    pub fn stacks_changed(&mut self) {
        self.dirty = true;
        self.rebuild_stacks();
    }

    /// The picture menu's stack entries (only for a picture in a stack).
    pub fn stack_menu(&mut self, ui: &mut egui::Ui, id: usize, tray: &[usize]) {
        if self.stack_size(id).is_none() {
            return;
        }
        ui.separator();
        let label = if self.stack_is_open(id) { tr!("stack-close") } else { tr!("stack-open") };
        if ui.button(label).clicked() {
            self.toggle_stacks(tray);
            ui.close();
        }
        if self.stack_is_open(id) && self.stacks.members(id).is_some_and(|m| m[0] != id) && ui.button(tr!("stack-make-cover")).clicked() {
            self.make_cover(id);
            ui.close();
        }
        if ui.button(tr!("stack-unstack")).on_hover_text(tr!("stack-unstack-hint")).clicked() {
            self.unstack(tray);
            ui.close();
        }
    }
}

/// A stack's mark on a tile: two offset cards and how many pictures, in a dark pill whose bottom
/// right corner is `corner`; brighter while the stack is open. Returns the pill.
pub fn paint_stack_badge(p: &egui::Painter, corner: Pos2, n: usize, open: bool, hovered: bool) -> Rect {
    let font = egui::FontId::proportional(11.0);
    let galley = p.layout_no_wrap(n.to_string(), font, Color32::WHITE);
    let h = 18.0;
    let card = egui::vec2(8.0, 7.0);
    let w = 6.0 + card.x + 3.0 + 4.0 + galley.size().x + 6.0;
    let rect = Rect::from_min_max(Pos2::new(corner.x - w, corner.y - h), corner);
    let fill = match (open, hovered) {
        (_, true) => Color32::from_black_alpha(200),
        (true, _) => crate::theme::t().accent,
        _ => Color32::from_black_alpha(150),
    };
    p.rect_filled(rect, h / 2.0, fill);
    let back = Rect::from_min_size(Pos2::new(rect.left() + 9.0, rect.center().y - card.y / 2.0 - 2.0), card);
    let front = back.translate(egui::vec2(-3.0, 3.0));
    p.rect_stroke(back, 1.5, Stroke::new(1.2, Color32::WHITE), egui::StrokeKind::Inside);
    p.rect_filled(front, 1.5, fill);
    p.rect_stroke(front, 1.5, Stroke::new(1.2, Color32::WHITE), egui::StrokeKind::Inside);
    p.galley(Pos2::new(back.right() + 4.0, rect.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
    rect
}
