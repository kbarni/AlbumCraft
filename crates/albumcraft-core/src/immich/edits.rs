//! Edits of a server's pictures (phase 3 of `immich-integration.md`).
//!
//! AlbumCraft's whole recipe (the `EditOp` list) is kept in the picture's metadata under
//! `albumcraft.edits`: `{ "format": 1, "ops": [...], "immich_edits": "<hash>" }`, so every
//! AlbumCraft signed in to the account sees the same edits. Immich itself knows only crop,
//! rotate and mirror; the recipe's turns and crop are also written as Immich's own edits, so
//! the Immich apps show the picture framed as in AlbumCraft. AlbumCraft always renders from
//! the unedited picture (Immich's thumbnails, previews and originals are unedited unless asked)
//! with its own recipe, so a crop is never applied twice.
//!
//! `immich_edits` is the hash of Immich's edits as AlbumCraft last wrote them. When the sync
//! brings Immich edits with another hash, someone cropped or turned the picture in an Immich
//! app: those replace the recipe's turn, straighten, perspective and crop (`server_edits`).
//!
//! Immich's model, as checked on 3.4.2: at most one of each action; the crop first, in pixels
//! of the picture as shown (its EXIF orientation applied); then the rotation (0, 90, 180, 270,
//! clockwise) and the mirror (`horizontal`: left and right swapped) in their order.

use crate::imaging::EditOp;
use albumcraft_immich::sync::{Edit, Mirror};

/// The metadata key of AlbumCraft's recipe.
pub const KEY: &str = "albumcraft.edits";
/// The recipe's format; a recipe of a newer format is left alone (`Recipe::Newer`).
pub const FORMAT: u64 = 1;
/// The largest recipe sent (Immich takes more; a recipe is a few hundred bytes).
pub const MAX_RECIPE: usize = 1 << 20;

/// One of Immich's edits, with what AlbumCraft needs of it.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// x, y, width, height in pixels of the picture as shown.
    Crop([u32; 4]),
    /// Degrees clockwise: 90, 180 or 270.
    Rotate(u32),
    /// `horizontal` or `vertical`.
    Mirror(String),
}

impl Action {
    fn of(e: &Edit) -> Option<Action> {
        let p = &e.parameters;
        let n = |k: &str| p.get(k).and_then(|v| v.as_u64()).and_then(|v| u32::try_from(v).ok());
        match e.action.as_str() {
            "crop" => Some(Action::Crop([n("x")?, n("y")?, n("width")?, n("height")?])),
            "rotate" => Some(Action::Rotate(n("angle")?)),
            "mirror" => Some(Action::Mirror(p.get("axis")?.as_str()?.to_string())),
            _ => None,
        }
    }

    /// As sent to the server.
    pub fn edit(&self) -> Edit {
        let (action, parameters) = match self {
            Action::Crop([x, y, w, h]) => ("crop", serde_json::json!({ "x": x, "y": y, "width": w, "height": h })),
            Action::Rotate(a) => ("rotate", serde_json::json!({ "angle": a })),
            Action::Mirror(axis) => ("mirror", serde_json::json!({ "axis": axis })),
        };
        Edit { action: action.into(), parameters, ..Default::default() }
    }

    fn text(&self) -> String {
        match self {
            Action::Crop([x, y, w, h]) => format!("crop:{x},{y},{w},{h}"),
            Action::Rotate(a) => format!("rotate:{a}"),
            Action::Mirror(axis) => format!("mirror:{axis}"),
        }
    }
}

/// Immich's edits of a picture in their order (edits of other kinds are left out).
pub fn immich_of(m: &Mirror, asset: &str) -> Vec<Action> {
    let mut v: Vec<&Edit> = m.edits.values().filter(|e| e.asset_id == asset).collect();
    v.sort_by_key(|e| e.sequence);
    v.into_iter().filter_map(Action::of).collect()
}

/// What identifies a list of Immich's edits (the same on every computer).
pub fn hash(list: &[Action]) -> String {
    let text: Vec<String> = list.iter().map(Action::text).collect();
    let h = text.join(";").bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}

/// The picture's turns and framing as Immich's edits, for a picture of `dims` pixels as
/// shown. Exact for turns and crops; with a straighten or perspective step, the crop is the
/// box through the middles of the edited picture's edges (Immich can't tilt).
pub fn to_immich(ops: &[EditOp], dims: (u32, u32)) -> Vec<Action> {
    let (w, h) = (dims.0.max(1), dims.1.max(1));
    let size = [w as f32, h as f32];
    let mut out = vec![];
    let moved = ops.iter().any(|o| matches!(o, EditOp::Crop(_) | EditOp::Straighten(_) | EditOp::Perspective { .. }));
    if moved {
        let mids = [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)].map(|p| crate::geometry::from_edited(ops, size, p));
        let (x0, x1) = mids.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (y0, y1) = mids.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let px = |f: f32, n: u32| ((f.clamp(0.0, 1.0) * n as f32).round() as u32).min(n);
        let (x, y) = (px(x0, w).min(w - 1), px(y0, h).min(h - 1));
        let (cw, ch) = (px(x1, w).saturating_sub(x).max(1).min(w - x), px(y1, h).saturating_sub(y).max(1).min(h - y));
        if (x, y, cw, ch) != (0, 0, w, h) {
            out.push(Action::Crop([x, y, cw, ch]));
        }
    }
    let turns: i32 = ops.iter().map(|o| if let EditOp::Rotate(n) = o { *n } else { 0 }).sum();
    let turns = turns.rem_euclid(4);
    if turns != 0 {
        out.push(Action::Rotate(turns as u32 * 90));
    }
    out
}

/// Immich's edits as AlbumCraft steps: a turn, then a crop of the turned picture. A mirror
/// has no AlbumCraft step and is left out (it stays on the server).
pub fn from_immich(list: &[Action], dims: (u32, u32)) -> Vec<EditOp> {
    let (w, h) = (dims.0.max(1) as f32, dims.1.max(1) as f32);
    let mut crop = None;
    let mut turns = 0;
    for a in list {
        match a {
            Action::Crop([x, y, cw, ch]) => {
                let r = [*x as f32 / w, *y as f32 / h, (*x + *cw) as f32 / w, (*y + *ch) as f32 / h];
                crop = Some(r.map(|v| v.clamp(0.0, 1.0)));
            }
            Action::Rotate(a) => turns = (*a / 90) as i32 % 4,
            Action::Mirror(_) => {}
        }
    }
    let mut out = vec![];
    if turns != 0 {
        out.push(EditOp::Rotate(if turns == 3 { -1 } else { turns }));
    }
    if let Some(r) = crop.filter(|r| r[2] - r[0] < 0.9999 || r[3] - r[1] < 0.9999) {
        out.push(EditOp::Crop(crate::steps::turn_rect(r, turns)));
    }
    out
}

/// What the picture's metadata holds under `KEY`.
#[derive(Debug, PartialEq)]
pub enum Recipe {
    None,
    Ops { ops: Vec<EditOp>, immich: String },
    /// Written by a newer AlbumCraft (another format), or not readable: left as it is.
    Newer,
}

pub fn recipe_of(m: &Mirror, asset: &str) -> Recipe {
    let Some(v) = m.metadata.get(asset).and_then(|md| md.get(KEY)) else { return Recipe::None };
    if v.get("format").and_then(|f| f.as_u64()) != Some(FORMAT) {
        return Recipe::Newer;
    }
    match v.get("ops").cloned().map(serde_json::from_value::<Vec<EditOp>>) {
        Some(Ok(ops)) => Recipe::Ops { ops, immich: v.get("immich_edits").and_then(|h| h.as_str()).unwrap_or_default().to_string() },
        _ => Recipe::Newer,
    }
}

pub fn recipe_value(ops: &[EditOp], immich: &str) -> serde_json::Value {
    serde_json::json!({ "format": FORMAT, "ops": ops, "immich_edits": immich })
}

/// The picture's edits as the server has them.
#[derive(Debug, PartialEq, Default)]
pub struct ServerEdits {
    pub ops: Vec<EditOp>,
    /// Immich's own edits were changed since AlbumCraft wrote them (in an Immich app).
    pub from_immich: bool,
    /// A recipe AlbumCraft can't read: not shown, never written over.
    pub newer: bool,
}

/// The recipe, with Immich's own edits taken in when they changed since it was written.
pub fn server_edits(m: &Mirror, asset: &str, dims: Option<(u32, u32)>) -> ServerEdits {
    let list = immich_of(m, asset);
    let h = hash(&list);
    match recipe_of(m, asset) {
        Recipe::Newer => ServerEdits { newer: true, ..Default::default() },
        Recipe::Ops { ops, immich } if immich == h => ServerEdits { ops, ..Default::default() },
        Recipe::None if list.is_empty() => ServerEdits::default(),
        recipe => {
            let Some(dims) = dims else {
                // the size unknown: the crop can't be read; the recipe as it is
                let ops = if let Recipe::Ops { ops, .. } = recipe { ops } else { vec![] };
                return ServerEdits { ops, ..Default::default() };
            };
            let mut ops = from_immich(&list, dims);
            if let Recipe::Ops { ops: mine, .. } = recipe {
                // the rest of the recipe after the new framing (a red-eye fix was placed on
                // the old one: it goes)
                ops.extend(mine.into_iter().filter(|o| !matches!(o, EditOp::Rotate(_) | EditOp::Straighten(_) | EditOp::Perspective { .. } | EditOp::Crop(_) | EditOp::Redeye(_))));
            }
            ServerEdits { ops, from_immich: !list.is_empty() || matches!(recipe_of(m, asset), Recipe::Ops { .. }), newer: false }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &[f32; 4], b: &[f32; 4]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 2e-3)
    }

    #[test]
    fn turns_and_crops_go_both_ways() {
        let dims = (4000, 3000);
        // the left half, turned right: Immich crops the left half, then turns it
        let ops = vec![EditOp::Rotate(1), EditOp::Crop(crate::steps::turn_rect([0.0, 0.0, 0.5, 1.0], 1))];
        let list = to_immich(&ops, dims);
        assert_eq!(list, vec![Action::Crop([0, 0, 2000, 3000]), Action::Rotate(90)]);
        let back = from_immich(&list, dims);
        assert!(matches!(back[0], EditOp::Rotate(1)));
        let (EditOp::Crop(a), EditOp::Crop(b)) = (&back[1], &ops[1]) else { panic!("{back:?}") };
        assert!(close(a, b), "{a:?} {b:?}");
        // a turn alone, a quarter left
        assert_eq!(to_immich(&[EditOp::Rotate(-1)], dims), vec![Action::Rotate(270)]);
        assert_eq!(from_immich(&[Action::Rotate(270)], dims), vec![EditOp::Rotate(-1)]);
        // colour steps only: nothing for Immich
        assert!(to_immich(&[EditOp::Lucky], dims).is_empty());
        // a crop of the whole picture is none
        assert!(to_immich(&[EditOp::Crop([0.0, 0.0, 1.0, 1.0])], dims).is_empty());
        // a straightened picture: a box inside the picture, smaller than the whole
        let s = to_immich(&[EditOp::Straighten(5.0)], dims);
        let [Action::Crop([x, y, w, h])] = s.as_slice() else { panic!("{s:?}") };
        assert!(*x > 0 && *y > 0 && x + w <= 4000 && y + h <= 3000, "{s:?}");
    }

    fn mirror_with(recipe: Option<serde_json::Value>, edits: &[Action]) -> Mirror {
        let mut m = Mirror::default();
        if let Some(v) = recipe {
            m.metadata.entry("a".into()).or_default().insert(KEY.into(), v);
        }
        for (i, a) in edits.iter().enumerate() {
            let mut e = a.edit();
            e.id = format!("e{i}");
            e.asset_id = "a".into();
            e.sequence = i as i64;
            m.edits.insert(e.id.clone(), e);
        }
        m
    }

    #[test]
    fn a_crop_made_in_immich_is_taken_in() {
        let dims = Some((1000, 500));
        let mine = vec![EditOp::Rotate(1), EditOp::Straighten(2.0), EditOp::Lucky];
        let written = to_immich(&mine, (1000, 500));
        // as AlbumCraft wrote it: the recipe
        let m = mirror_with(Some(recipe_value(&mine, &hash(&written))), &written);
        assert_eq!(server_edits(&m, "a", dims), ServerEdits { ops: mine.clone(), ..Default::default() });
        // cropped again in Immich: the new framing, the colour steps kept
        let theirs = vec![Action::Crop([0, 0, 500, 500])];
        let m = mirror_with(Some(recipe_value(&mine, &hash(&written))), &theirs);
        let s = server_edits(&m, "a", dims);
        assert!(s.from_immich);
        assert!(matches!(s.ops.as_slice(), [EditOp::Crop(_), EditOp::Lucky]), "{:?}", s.ops);
        // Immich's edits alone
        let m = mirror_with(None, &[Action::Rotate(180), Action::Mirror("horizontal".into())]);
        assert_eq!(server_edits(&m, "a", dims).ops, vec![EditOp::Rotate(2)]);
        // nothing at all
        assert_eq!(server_edits(&mirror_with(None, &[]), "a", dims), ServerEdits::default());
        // a newer format is left alone
        let m = mirror_with(Some(serde_json::json!({ "format": 2, "ops": "?" })), &[]);
        assert!(server_edits(&m, "a", dims).newer);
        // all of Immich's edits removed there: the recipe's framing goes too
        let m = mirror_with(Some(recipe_value(&mine, &hash(&written))), &[]);
        assert_eq!(server_edits(&m, "a", dims).ops, vec![EditOp::Lucky]);
    }
}
