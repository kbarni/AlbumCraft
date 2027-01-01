//! Stacks: pictures shown together as one tile (`stacks-plan.md` outside the repo, phase 1).
//!
//! A stack is worked out from the file names at each scan: pictures of one folder whose names
//! differ only in the extension (`DSC_0001.NEF` and `DSC_0001.JPG`, a phone's `IMG_1.HEIC` and
//! its Live Photo `IMG_1.MOV`) are one stack, compared ignoring case. Nothing of that is saved;
//! only what the user changed is (`Store.unstacked`, `Store.stack_covers`), and
//! `Store.no_auto_stacks` turns them off.
//!
//! The cover is the picture shown for the stack: the one the user chose, else by kind: a JPEG,
//! then HEIC / HEIF / AVIF, then other pictures, then a raw file (AlbumCraft shows a raw file
//! through the JPEG preview inside it, so the camera's own JPEG is at least as good), then a
//! video. Notes stay with each picture: a stack only says how they are shown.

use std::collections::{HashMap, HashSet};
use std::path::Path;

/// How good a picture is as the cover of its stack, by its extension: lower first.
pub fn cover_rank(key: &str) -> u8 {
    let ext = Path::new(key).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "jpg" | "jpeg" | "jpe" => 0,
        e if crate::heif::HEIC_EXTENSIONS.contains(&e) || crate::heif::AVIF_EXTENSIONS.contains(&e) => 1,
        e if crate::raw::RAW_EXTENSIONS.contains(&e) => 3,
        e if crate::video::VIDEO_EXTENSIONS.contains(&e) => 4,
        _ => 2,
    }
}

/// How stacks compare the names of files without their extension: in lower case. Batch renaming
/// (`rename::plan`) groups a folder's files by it too, so a stack's files are renamed together.
pub fn name_key(stem: &str) -> String {
    stem.to_lowercase()
}

/// The name two pictures of one stack share: the folder and the name without its extension,
/// in lower case (`name_key`). None for pictures that are never stacked by name (samples, the
/// server's).
pub fn stack_name(key: &str) -> Option<(&str, String)> {
    if key.starts_with(crate::imaging::SAMPLE_PREFIX) || crate::remote::is_remote(key) {
        return None;
    }
    let path = Path::new(key);
    let dir = path.parent()?.to_str()?;
    let stem = path.file_stem()?.to_str()?;
    path.extension()?;
    Some((dir, name_key(stem)))
}

/// What the user changed about the stacks found by name.
#[derive(Clone, Copy, Default)]
pub struct Choices<'a> {
    /// Stacks the user took apart: a stack with any of these pictures is not made.
    pub unstacked: &'a [String],
    /// Pictures the user made the cover of their stack.
    pub covers: &'a [String],
}

/// The stacks among these pictures (`(id, key)`): each one's ids, the cover first, then the
/// others by kind and name. Pictures in no stack are not listed.
pub fn by_name<'a>(pictures: impl IntoIterator<Item = (usize, &'a str)>, choices: Choices) -> Vec<Vec<usize>> {
    let mut found: HashMap<(&str, String), Vec<(usize, &str)>> = HashMap::new();
    for (id, key) in pictures {
        if let Some(name) = stack_name(key) {
            found.entry(name).or_default().push((id, key));
        }
    }
    let unstacked: HashSet<&str> = choices.unstacked.iter().map(String::as_str).collect();
    let covers: HashSet<&str> = choices.covers.iter().map(String::as_str).collect();
    let mut stacks: Vec<Vec<(usize, &str)>> = found
        .into_values()
        .filter(|members| members.len() > 1 && !members.iter().any(|(_, k)| unstacked.contains(k)))
        .collect();
    for members in &mut stacks {
        members.sort_by(|a, b| (!covers.contains(a.1), cover_rank(a.1), a.1).cmp(&(!covers.contains(b.1), cover_rank(b.1), b.1)));
    }
    // the same order at every scan
    stacks.sort_by(|a, b| a[0].1.cmp(b[0].1));
    stacks.into_iter().map(|members| members.into_iter().map(|(id, _)| id).collect()).collect()
}

/// The stacks of the window's list, by picture id.
#[derive(Clone, Debug, Default)]
pub struct Stacks {
    /// Each stack's pictures, the cover first.
    pub list: Vec<Vec<usize>>,
    /// The stack each stacked picture is in (an index of `list`).
    pub of: HashMap<usize, usize>,
}

impl Stacks {
    pub fn new(list: Vec<Vec<usize>>) -> Stacks {
        let of = list.iter().enumerate().flat_map(|(s, ids)| ids.iter().map(move |&id| (id, s))).collect();
        Stacks { list, of }
    }

    /// The pictures of the stack this one is in (the cover first), if it is in one.
    pub fn members(&self, id: usize) -> Option<&[usize]> {
        self.of.get(&id).and_then(|&s| self.list.get(s)).map(Vec::as_slice)
    }

    /// These pictures with the other pictures of their stacks (each once, in order: a picture,
    /// then the rest of its stack).
    pub fn with_members(&self, ids: &[usize]) -> Vec<usize> {
        let mut seen = HashSet::new();
        let mut out = vec![];
        for &id in ids {
            let all = self.members(id).map(<[usize]>::to_vec).unwrap_or_else(|| vec![id]);
            for m in std::iter::once(id).chain(all) {
                if seen.insert(m) {
                    out.push(m);
                }
            }
        }
        out
    }

    /// A list of pictures as the grid shows it: a closed stack (`open` false for its cover) is
    /// one tile, its cover when the list has it, else the first of its pictures the list has
    /// (a search that found only the raw file shows the raw file); an open stack's pictures
    /// follow each other, the cover first, where the first of them was.
    pub fn collapse(&self, ids: &[usize], open: &dyn Fn(usize) -> bool) -> Vec<usize> {
        if self.list.is_empty() {
            return ids.to_vec();
        }
        let present: HashSet<usize> = ids.iter().copied().filter(|id| self.of.contains_key(id)).collect();
        let mut placed = HashSet::new();
        let mut out = Vec::with_capacity(ids.len());
        for &id in ids {
            let Some(&s) = self.of.get(&id) else {
                out.push(id);
                continue;
            };
            if !placed.insert(s) {
                continue;
            }
            let members = &self.list[s];
            if open(members[0]) {
                out.extend(members.iter().copied().filter(|m| present.contains(m)));
            } else if present.contains(&members[0]) {
                out.push(members[0]);
            } else {
                out.push(id);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stacks(keys: &[&str], choices: Choices) -> Vec<Vec<&'static str>> {
        let leaked: Vec<&'static str> = keys.iter().map(|k| &*Box::leak(k.to_string().into_boxed_str())).collect();
        by_name(leaked.iter().copied().enumerate(), choices).into_iter().map(|s| s.into_iter().map(|id| leaked[id]).collect()).collect()
    }

    #[test]
    fn a_raw_file_and_its_jpeg_are_one_stack_with_the_jpeg_on_top() {
        let found = stacks(&["/p/DSC_1.NEF", "/p/DSC_1.JPG", "/p/DSC_2.NEF", "/p/other.jpg"], Choices::default());
        assert_eq!(found, vec![vec!["/p/DSC_1.JPG", "/p/DSC_1.NEF"]]);
    }

    #[test]
    fn names_are_compared_ignoring_case_and_only_within_a_folder() {
        let found = stacks(&["/p/img_7.heic", "/p/IMG_7.MOV", "/q/IMG_7.JPG", "/p/IMG_7.CR3"], Choices::default());
        assert_eq!(found, vec![vec!["/p/img_7.heic", "/p/IMG_7.CR3", "/p/IMG_7.MOV"]]);
    }

    #[test]
    fn samples_and_server_pictures_are_not_stacked_by_name() {
        let server = format!("{}c/2024-01/a.jpg", crate::remote::PREFIX);
        let server2 = format!("{}c/2024-01/a.nef", crate::remote::PREFIX);
        let sample = format!("{}a.jpg", crate::imaging::SAMPLE_PREFIX);
        let sample2 = format!("{}a.png", crate::imaging::SAMPLE_PREFIX);
        assert!(stacks(&[&server, &server2, &sample, &sample2], Choices::default()).is_empty());
    }

    #[test]
    fn the_users_choices_win() {
        let keys = ["/p/a.jpg", "/p/a.nef", "/p/b.jpg", "/p/b.nef"];
        let covers = vec!["/p/a.nef".to_string()];
        let unstacked = vec!["/p/b.jpg".to_string()];
        let found = stacks(&keys, Choices { unstacked: &unstacked, covers: &covers });
        assert_eq!(found, vec![vec!["/p/a.nef", "/p/a.jpg"]]);
    }

    #[test]
    fn a_closed_stack_is_one_tile_and_an_open_one_follows_its_cover() {
        // 0 cover, 1 raw; 2 alone; 3 cover, 4 raw
        let s = Stacks::new(vec![vec![0, 1], vec![3, 4]]);
        assert_eq!(s.collapse(&[1, 0, 2, 4, 3], &|_| false), vec![0, 2, 3]);
        assert_eq!(s.collapse(&[1, 0, 2, 4, 3], &|c| c == 3), vec![0, 2, 3, 4]);
        // only the raw file matched: it is the tile
        assert_eq!(s.collapse(&[1, 2], &|_| false), vec![1, 2]);
        assert_eq!(s.with_members(&[1, 2]), vec![1, 0, 2]);
        assert_eq!(s.members(4), Some(&[3, 4][..]));
        assert_eq!(s.members(2), None);
    }
}
