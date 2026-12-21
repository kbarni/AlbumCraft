//! Colour lookup tables (LUTs): a preset look made elsewhere, read from a `.cube` file (a 3D
//! table, a 1D table, or a 1D "shaper" before a 3D one) or a Hald CLUT picture, and applied to
//! the picture's sRGB values with tetrahedral interpolation.
//!
//! This crate reads no files: the program keeps the tables (`set_lut_resolver`) and a picture's
//! edits name one by its id (`looks::Look::Lut`). A table that can't be found is left out.

use image::RgbaImage;
use rayon::prelude::*;
use std::sync::Arc;

/// The largest 3D table read (144 = a Hald CLUT of level 12: 36 MB in memory).
pub const MAX_3D: usize = 144;
/// The largest 1D table read.
pub const MAX_1D: usize = 65536;

#[derive(Clone, Debug, PartialEq)]
pub struct Lut {
    /// Per channel curve applied first (`LUT_1D_SIZE`), with its input range.
    shaper: Option<Table1d>,
    /// The 3D table (`LUT_3D_SIZE`): `size`³ colours, red changing fastest.
    cube: Option<Table3d>,
}

#[derive(Clone, Debug, PartialEq)]
struct Table1d {
    values: Vec<[f32; 3]>,
    min: [f32; 3],
    max: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
struct Table3d {
    size: usize,
    values: Vec<[f32; 3]>,
    min: [f32; 3],
    max: [f32; 3],
}

type LutResolver = Box<dyn Fn(&str) -> Option<Arc<Lut>> + Send + Sync>;
static RESOLVER: std::sync::OnceLock<LutResolver> = std::sync::OnceLock::new();

/// How a LUT is found by its id: this crate reads no files, so the program that keeps them says.
/// Set once; without it every LUT look is left out.
pub fn set_lut_resolver(f: impl Fn(&str) -> Option<Arc<Lut>> + Send + Sync + 'static) {
    let _ = RESOLVER.set(Box::new(f));
}

/// The LUT of this id, when the program has it.
pub fn resolve(id: &str) -> Option<Arc<Lut>> {
    RESOLVER.get().and_then(|r| r(id))
}

/// An id the program may give a LUT: 1 to 64 lower-case hex digits (so it is safe as a file name).
pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn parse_floats<const N: usize>(words: &[&str]) -> Option<[f32; N]> {
    if words.len() != N {
        return None;
    }
    let mut out = [0.0; N];
    for (o, w) in out.iter_mut().zip(words) {
        let v: f32 = w.parse().ok()?;
        if !v.is_finite() {
            return None;
        }
        *o = v;
    }
    Some(out)
}

fn check_range(min: [f32; 3], max: [f32; 3]) -> Result<(), String> {
    if (0..3).all(|k| max[k] > min[k]) { Ok(()) } else { Err("the input range is empty".into()) }
}

impl Lut {
    /// Read a `.cube` file's text. The title, if any, is given back for the preset's name.
    pub fn parse_cube(text: &str) -> Result<(Lut, Option<String>), String> {
        let mut title = None;
        let (mut size1, mut size3) = (0usize, 0usize);
        let (mut min1, mut max1) = ([0.0f32; 3], [1.0f32; 3]);
        let (mut min3, mut max3) = ([0.0f32; 3], [1.0f32; 3]);
        let mut data: Vec<[f32; 3]> = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            let Some(first) = words.first() else { continue };
            let bad = || format!("line {}: can't read \"{}\"", n + 1, line.chars().take(40).collect::<String>());
            if first.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+' || c == '.') {
                let v = parse_floats::<3>(&words).ok_or_else(bad)?;
                if data.len() >= size1 + size3 {
                    return Err(format!("line {}: more values than the table's size", n + 1));
                }
                data.push(v);
                continue;
            }
            if !data.is_empty() {
                return Err(format!("line {}: a keyword after the table's values", n + 1));
            }
            match first.to_ascii_uppercase().as_str() {
                "TITLE" => {
                    let t = line[first.len()..].trim().trim_matches('"').trim();
                    if !t.is_empty() {
                        title = Some(t.chars().take(80).collect());
                    }
                }
                "LUT_3D_SIZE" => {
                    let s: usize = words.get(1).and_then(|w| w.parse().ok()).ok_or_else(bad)?;
                    if !(2..=MAX_3D).contains(&s) {
                        return Err(format!("a 3D table of size {s} (2 to {MAX_3D} are read)"));
                    }
                    size3 = s * s * s;
                }
                "LUT_1D_SIZE" => {
                    let s: usize = words.get(1).and_then(|w| w.parse().ok()).ok_or_else(bad)?;
                    if !(2..=MAX_1D).contains(&s) {
                        return Err(format!("a 1D table of size {s} (2 to {MAX_1D} are read)"));
                    }
                    size1 = s;
                }
                "DOMAIN_MIN" => {
                    min1 = parse_floats::<3>(&words[1..]).ok_or_else(bad)?;
                    min3 = min1;
                }
                "DOMAIN_MAX" => {
                    max1 = parse_floats::<3>(&words[1..]).ok_or_else(bad)?;
                    max3 = max1;
                }
                "LUT_1D_INPUT_RANGE" => {
                    let [a, b] = parse_floats::<2>(&words[1..]).ok_or_else(bad)?;
                    (min1, max1) = ([a; 3], [b; 3]);
                }
                "LUT_3D_INPUT_RANGE" => {
                    let [a, b] = parse_floats::<2>(&words[1..]).ok_or_else(bad)?;
                    (min3, max3) = ([a; 3], [b; 3]);
                }
                // other keywords (LUT_IN_VIDEO_RANGE, comments of other programs) change nothing here
                _ => {}
            }
        }
        if size1 == 0 && size3 == 0 {
            return Err("no LUT_3D_SIZE or LUT_1D_SIZE".into());
        }
        if data.len() != size1 + size3 {
            return Err(format!("{} values for a table of {}", data.len(), size1 + size3));
        }
        let mut lut = Lut { shaper: None, cube: None };
        if size1 > 0 {
            check_range(min1, max1)?;
            lut.shaper = Some(Table1d { values: data[..size1].to_vec(), min: min1, max: max1 });
        }
        if size3 > 0 {
            check_range(min3, max3)?;
            let size = (1..=MAX_3D).find(|s| s * s * s == size3).unwrap_or(2);
            lut.cube = Some(Table3d { size, values: data[size1..].to_vec(), min: min3, max: max3 });
        }
        Ok((lut, title))
    }

    /// A Hald CLUT picture: N³ pixels (a square of side L³ for a cube of side L²), read row by
    /// row with red changing fastest. Values 0…1.
    pub fn from_hald(width: u32, height: u32, pixels: &[[f32; 3]]) -> Result<Lut, String> {
        let count = (width as usize).saturating_mul(height as usize);
        if count != pixels.len() {
            return Err("the picture's size and pixels disagree".into());
        }
        let Some(size) = (2..=MAX_3D).find(|s| s * s * s == count) else {
            return Err(format!("a {width} × {height} picture is not a Hald CLUT (its pixels must be a cube: 512 × 512, 1728 × 1728…)"));
        };
        if pixels.iter().flatten().any(|v| !v.is_finite()) {
            return Err("the picture has values that are not numbers".into());
        }
        Ok(Lut { shaper: None, cube: Some(Table3d { size, values: pixels.to_vec(), min: [0.0; 3], max: [1.0; 3] }) })
    }

    /// The 3D table's side (0 for a 1D table alone).
    pub fn size(&self) -> usize {
        self.cube.as_ref().map_or(0, |c| c.size)
    }

    /// Where each 8-bit value of each channel falls in the 3D table: the cell and the fraction
    /// inside it, after the shaper. Without a 3D table, the shaper's output itself (`.1`).
    fn plan(&self) -> [[(u32, f32); 256]; 3] {
        let mut out = [[(0u32, 0.0f32); 256]; 3];
        for (k, ch) in out.iter_mut().enumerate() {
            for (v, slot) in ch.iter_mut().enumerate() {
                let mut x = v as f32 / 255.0;
                if let Some(s) = &self.shaper {
                    x = sample_1d(s, k, x);
                }
                *slot = match &self.cube {
                    Some(c) => {
                        let t = ((x - c.min[k]) / (c.max[k] - c.min[k])).clamp(0.0, 1.0) * (c.size - 1) as f32;
                        let i = (t.floor() as u32).min(c.size as u32 - 2);
                        (i, t - i as f32)
                    }
                    None => (0, x),
                };
            }
        }
        out
    }
}

fn sample_1d(s: &Table1d, k: usize, x: f32) -> f32 {
    let n = s.values.len();
    let t = ((x - s.min[k]) / (s.max[k] - s.min[k])).clamp(0.0, 1.0) * (n - 1) as f32;
    let i = (t.floor() as usize).min(n - 2);
    let f = t - i as f32;
    let (a, b) = (s.values[i][k], s.values[i + 1][k]);
    a + (b - a) * f
}

/// The 3D table at a cell and fractions, by tetrahedral interpolation (the cube cut into six
/// tetrahedra along its gray diagonal: neutral colours stay neutral).
fn tetra(c: &Table3d, [ir, ig, ib]: [u32; 3], [fr, fg, fb]: [f32; 3]) -> [f32; 3] {
    let n = c.size;
    let at = |dr: usize, dg: usize, db: usize| {
        let i = (ir as usize + dr) + (ig as usize + dg) * n + (ib as usize + db) * n * n;
        c.values.get(i).copied().unwrap_or([0.0; 3])
    };
    let c000 = at(0, 0, 0);
    let c111 = at(1, 1, 1);
    // the two corners between 000 and 111 on the path that follows the largest fraction first
    let (c1, c2, f1, f2, f3) = if fr > fg {
        if fg > fb {
            (at(1, 0, 0), at(1, 1, 0), fr, fg, fb)
        } else if fr > fb {
            (at(1, 0, 0), at(1, 0, 1), fr, fb, fg)
        } else {
            (at(0, 0, 1), at(1, 0, 1), fb, fr, fg)
        }
    } else if fb > fg {
        (at(0, 0, 1), at(0, 1, 1), fb, fg, fr)
    } else if fb > fr {
        (at(0, 1, 0), at(0, 1, 1), fg, fb, fr)
    } else {
        (at(0, 1, 0), at(1, 1, 0), fg, fr, fb)
    };
    let mut out = [0.0; 3];
    for k in 0..3 {
        out[k] = c000[k] + (c1[k] - c000[k]) * f1 + (c2[k] - c1[k]) * f2 + (c111[k] - c2[k]) * f3;
    }
    out
}

/// The LUT at `amount` (0…1): each colour moved that far towards what the table gives it.
pub fn apply(img: &mut RgbaImage, lut: &Lut, amount: f32) {
    let amount = if amount.is_finite() { amount.clamp(0.0, 1.0) } else { 0.0 };
    if amount <= 0.0 {
        return;
    }
    let plan = lut.plan();
    let w = img.width().max(1) as usize;
    img.as_mut().par_chunks_mut(w * 4).for_each(|row| {
        for p in row.as_chunks_mut::<4>().0 {
            let [r, g, b] = [plan[0][p[0] as usize], plan[1][p[1] as usize], plan[2][p[2] as usize]];
            let v = match &lut.cube {
                Some(c) => tetra(c, [r.0, g.0, b.0], [r.1, g.1, b.1]),
                None => [r.1, g.1, b.1],
            };
            for k in 0..3 {
                let old = p[k] as f32;
                let new = v[k].clamp(0.0, 1.0) * 255.0;
                p[k] = (old + (new - old) * amount).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_cube(n: usize) -> String {
        let mut s = format!("TITLE \"Same\"\n# made for a test\nLUT_3D_SIZE {n}\n");
        for b in 0..n {
            for g in 0..n {
                for r in 0..n {
                    let f = |v: usize| v as f32 / (n - 1) as f32;
                    s.push_str(&format!("{} {} {}\n", f(r), f(g), f(b)));
                }
            }
        }
        s
    }

    #[test]
    fn an_identity_cube_leaves_the_picture_alone() {
        let (lut, title) = Lut::parse_cube(&identity_cube(17)).unwrap();
        assert_eq!(title.as_deref(), Some("Same"));
        assert_eq!(lut.size(), 17);
        let base = crate::imaging::sample_image(4, 60, 40);
        let mut img = base.clone();
        apply(&mut img, &lut, 1.0);
        for (a, b) in img.pixels().zip(base.pixels()) {
            for k in 0..4 {
                assert!((a[k] as i32 - b[k] as i32).abs() <= 1, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn an_inverting_cube_inverts_and_blends_by_amount() {
        // 2³: each corner to its opposite
        let mut s = String::from("LUT_3D_SIZE 2\n");
        for b in 0..2 {
            for g in 0..2 {
                for r in 0..2 {
                    s.push_str(&format!("{} {} {}\n", 1 - r, 1 - g, 1 - b));
                }
            }
        }
        let (lut, _) = Lut::parse_cube(&s).unwrap();
        let mut img = RgbaImage::from_pixel(2, 2, image::Rgba([10, 200, 128, 77]));
        apply(&mut img, &lut, 1.0);
        assert_eq!(img.get_pixel(0, 0).0, [245, 55, 127, 77]);
        let mut half = RgbaImage::from_pixel(1, 1, image::Rgba([0, 255, 0, 255]));
        apply(&mut half, &lut, 0.5);
        assert_eq!(half.get_pixel(0, 0).0, [128, 128, 128, 255]);
    }

    #[test]
    fn a_1d_table_and_a_shaper_with_its_range() {
        // 1D alone: a curve that halves every channel
        let (lut, _) = Lut::parse_cube("LUT_1D_SIZE 2\n0 0 0\n0.5 0.5 0.5\n").unwrap();
        let mut img = RgbaImage::from_pixel(1, 1, image::Rgba([200, 100, 0, 255]));
        apply(&mut img, &lut, 1.0);
        assert_eq!(img.get_pixel(0, 0).0, [100, 50, 0, 255]);
        // a shaper that doubles, then a 3D identity over 0…2
        let mut s = String::from("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\n0 0 0\n2 2 2\n");
        for b in 0..2 {
            for g in 0..2 {
                for r in 0..2 {
                    s.push_str(&format!("{r} {g} {b}\n"));
                }
            }
        }
        let (lut, _) = Lut::parse_cube(&s).unwrap();
        let mut img = RgbaImage::from_pixel(1, 1, image::Rgba([102, 0, 255, 255]));
        apply(&mut img, &lut, 1.0);
        assert_eq!(img.get_pixel(0, 0).0, [102, 0, 255, 255]);
    }

    #[test]
    fn bad_cube_files_are_refused() {
        for text in [
            "",
            "LUT_3D_SIZE 2\n0 0 0\n",
            "LUT_3D_SIZE 1\n0 0 0\n",
            "LUT_3D_SIZE 100000\n",
            "LUT_1D_SIZE 2\n0 0 0\n1 1 1\n1 1 1\n",
            "LUT_1D_SIZE 2\n0 0 nan\n1 1 1\n",
            "LUT_1D_SIZE 2\n0 0\n1 1 1\n",
            "LUT_1D_SIZE 2\nDOMAIN_MIN 1 1 1\nDOMAIN_MAX 0 0 0\n0 0 0\n1 1 1\n",
            "LUT_1D_SIZE 2\n0 0 0\nLUT_3D_SIZE 2\n1 1 1\n",
        ] {
            assert!(Lut::parse_cube(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn a_hald_identity_leaves_the_picture_alone() {
        // level 2: an 8 × 8 picture holding a 4³ cube
        let n = 4;
        let pixels: Vec<[f32; 3]> = (0..n * n * n).map(|i| [(i % n) as f32 / 3.0, (i / n % n) as f32 / 3.0, (i / n / n) as f32 / 3.0]).collect();
        let lut = Lut::from_hald(8, 8, &pixels).unwrap();
        assert_eq!(lut.size(), 4);
        let base = crate::imaging::sample_image(2, 30, 20);
        let mut img = base.clone();
        apply(&mut img, &lut, 1.0);
        assert!(img.pixels().zip(base.pixels()).all(|(a, b)| (0..3).all(|k| (a[k] as i32 - b[k] as i32).abs() <= 1)));
        assert!(Lut::from_hald(10, 10, &vec![[0.0; 3]; 100]).is_err());
        assert!(Lut::from_hald(8, 8, &pixels[..10]).is_err());
    }

    /// `cargo test --release -p albumcraft-edit lut_speed -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn lut_speed() {
        let (lut, _) = Lut::parse_cube(&identity_cube(33)).unwrap();
        let mut img = crate::imaging::sample_image(3, 6000, 4000);
        let t = std::time::Instant::now();
        apply(&mut img, &lut, 0.8);
        println!("33³ LUT on 24 MP: {:?}", t.elapsed());
    }

    #[test]
    fn ids_are_safe_file_names() {
        assert!(valid_id("0123456789abcdef"));
        assert!(!valid_id(""));
        assert!(!valid_id("../x"));
        assert!(!valid_id("ABCD"));
        assert!(!valid_id(&"a".repeat(65)));
    }
}
