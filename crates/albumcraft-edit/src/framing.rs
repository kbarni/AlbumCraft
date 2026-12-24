//! Framing a picture for a fixed format (a platform's size): the largest box of the format's
//! shape inside the edited picture, placed where the user dragged it or, at first, where its
//! subject is (faces first, else what draws the eye), then cropped and scaled to the size. Or
//! the whole picture inside the format, a background colour filling the rest (`Padding`, `fit`).
//!
//! Positions are the box's centre as fractions of the edited picture; only one axis moves
//! (the box spans the other one entirely).

use image::RgbaImage;

/// The box of shape `ratio` (width / height) centred as near `at` as it fits in a picture of
/// `w` × `h`: [left, top, right, bottom] as fractions.
pub fn frame_box(w: u32, h: u32, ratio: f32, at: [f32; 2]) -> [f32; 4] {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let ratio = if ratio.is_finite() && ratio > 0.0 { ratio } else { w / h };
    let at = at.map(|v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.5 });
    if w / h > ratio {
        // wider than the format: the box spans the height and slides sideways
        let bw = (h * ratio / w).min(1.0);
        let x0 = (at[0] - bw / 2.0).clamp(0.0, 1.0 - bw);
        [x0, 0.0, x0 + bw, 1.0]
    } else {
        let bh = (w / ratio / h).min(1.0);
        let y0 = (at[1] - bh / 2.0).clamp(0.0, 1.0 - bh);
        [0.0, y0, 1.0, y0 + bh]
    }
}

/// The picture cropped to the box at `at` and scaled to `out_w` × `out_h`. A crop smaller than
/// that is not enlarged: it keeps its own size (the format's shape all the same).
pub fn apply(img: &RgbaImage, out_w: u32, out_h: u32, at: [f32; 2]) -> RgbaImage {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || out_w == 0 || out_h == 0 {
        return img.clone();
    }
    let b = frame_box(w, h, out_w as f32 / out_h as f32, at);
    let x0 = ((b[0] * w as f32).round() as u32).min(w - 1);
    let y0 = ((b[1] * h as f32).round() as u32).min(h - 1);
    let cw = (((b[2] - b[0]) * w as f32).round() as u32).clamp(1, w - x0);
    let ch = (((b[3] - b[1]) * h as f32).round() as u32).clamp(1, h - y0);
    let crop = image::imageops::crop_imm(img, x0, y0, cw, ch).to_image();
    if cw <= out_w || ch <= out_h {
        // too small to fill the size: the crop's own pixels, cut to the exact shape
        let (tw, th) = if (cw as u64) * (out_h as u64) > (ch as u64) * (out_w as u64) {
            (((ch as u64 * out_w as u64) / out_h as u64).max(1) as u32, ch)
        } else {
            (cw, ((cw as u64 * out_h as u64) / out_w as u64).max(1) as u32)
        };
        return image::imageops::crop_imm(&crop, (cw - tw.min(cw)) / 2, (ch - th.min(ch)) / 2, tw.min(cw), th.min(ch)).to_image();
    }
    image::imageops::resize(&crop, out_w, out_h, image::imageops::FilterType::Lanczos3)
}

/// How a whole picture sits inside a format (`fit`): the colour around it and the least border.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Padding {
    pub color: [u8; 3],
    /// The least border on every side, as a fraction of the format's shorter side (at most
    /// `MAX_MARGIN`).
    pub margin: f32,
}

impl Default for Padding {
    fn default() -> Self {
        Padding { color: [255, 255, 255], margin: 0.0 }
    }
}

/// The widest border `Padding.margin` gives.
pub const MAX_MARGIN: f32 = 0.25;

/// The copy's size and, inside it, the picture's, for a whole picture of `w` × `h` fitted into
/// `out_w` × `out_h` with that margin. A picture smaller than its place is not enlarged: the
/// copy is smaller instead, in the same shape.
pub fn fit_sizes(w: u32, h: u32, out_w: u32, out_h: u32, margin: f32) -> ([u32; 2], [u32; 2]) {
    let (w, h, ow, oh) = (w.max(1) as f64, h.max(1) as f64, out_w.max(1) as f64, out_h.max(1) as f64);
    let margin = if margin.is_finite() { margin.clamp(0.0, MAX_MARGIN) as f64 } else { 0.0 };
    let m = 2.0 * margin * ow.min(oh);
    let s = ((ow - m) / w).min((oh - m) / h);
    // smaller than its place: the copy shrinks, not the picture grows
    let k = s.max(1.0);
    let canvas = [ow / k, oh / k].map(|v| v.round().max(1.0) as u32);
    let mut pic = [w * s / k, h * s / k].map(|v| v.round().max(1.0) as u32);
    for i in 0..2 {
        // the same shape but for the rounding: no line of background one pixel wide
        if margin == 0.0 && pic[i] + 1 == canvas[i] {
            pic[i] = canvas[i];
        }
        pic[i] = pic[i].min(canvas[i]);
    }
    (canvas, pic)
}

/// The whole picture, centred on the background colour in the format's shape and size.
/// `finish` gets the picture at its final size before the background goes round it (the
/// signature belongs on the picture, not on its border).
pub fn fit(img: &RgbaImage, out_w: u32, out_h: u32, pad: &Padding, finish: impl FnOnce(RgbaImage) -> RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || out_w == 0 || out_h == 0 {
        return finish(img.clone());
    }
    let ([cw, ch], [pw, ph]) = fit_sizes(w, h, out_w, out_h, pad.margin);
    let pic = if (pw, ph) == (w, h) { img.clone() } else { image::imageops::resize(img, pw, ph, image::imageops::FilterType::Lanczos3) };
    let pic = finish(pic);
    let [r, g, b] = pad.color;
    let mut out = RgbaImage::from_pixel(cw, ch, image::Rgba([r, g, b, 255]));
    image::imageops::overlay(&mut out, &pic, ((cw - pw) / 2) as i64, ((ch - ph) / 2) as i64);
    out
}

/// The side of the map the subject is looked for on.
const MAP: u32 = 64;

/// Where the box of shape `ratio` goes at first on this (edited) picture: over the faces
/// (left, top, width, height as fractions of the edited picture; with room above for the
/// hair), else over what draws the eye (edges and colour that stand out), the middle when
/// nothing does.
pub fn auto_at(img: &RgbaImage, faces: &[[f32; 4]], ratio: f32) -> [f32; 2] {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || !ratio.is_finite() || ratio <= 0.0 {
        return [0.5, 0.5];
    }
    let small = image::imageops::thumbnail(img, (MAP * w / w.max(h)).max(1), (MAP * h / w.max(h)).max(1));
    let (sw, sh) = (small.width() as usize, small.height() as usize);
    let lum: Vec<f32> = small.pixels().map(|p| 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32).collect();
    let n = (sw * sh).max(1) as f32;
    let mean = small.pixels().fold([0.0f32; 3], |a, p| [a[0] + p[0] as f32, a[1] + p[1] as f32, a[2] + p[2] as f32]).map(|v| v / n);
    let mut score = vec![0.0f32; sw * sh];
    for y in 0..sh {
        for x in 0..sw {
            let i = y * sw + x;
            let at = |xx: usize, yy: usize| lum[yy * sw + xx];
            let gx = at((x + 1).min(sw - 1), y) - at(x.saturating_sub(1), y);
            let gy = at(x, (y + 1).min(sh - 1)) - at(x, y.saturating_sub(1));
            let p = small.get_pixel(x as u32, y as u32);
            let away = ((p[0] as f32 - mean[0]).powi(2) + (p[1] as f32 - mean[1]).powi(2) + (p[2] as f32 - mean[2]).powi(2)).sqrt();
            let chroma = (p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2])) as f32;
            score[i] = (gx * gx + gy * gy).sqrt() + 0.5 * away + 0.3 * chroma;
        }
    }
    let total: f32 = score.iter().sum::<f32>();
    if faces.is_empty() && total < n {
        // nothing stands out
        return [0.5, 0.5];
    }
    // a face weighs more than all the rest of the picture: it is kept in the box when it fits
    let total = total.max(n);
    for f in faces {
        if !f.iter().all(|v| v.is_finite()) || f[2] <= 0.0 || f[3] <= 0.0 {
            continue;
        }
        let (fx0, fx1) = (f[0] - 0.2 * f[2], f[0] + 1.2 * f[2]);
        let (fy0, fy1) = (f[1] - 0.5 * f[3], f[1] + 1.2 * f[3]);
        let cells: Vec<usize> = (0..sh)
            .flat_map(|y| (0..sw).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let (cx, cy) = ((x as f32 + 0.5) / sw as f32, (y as f32 + 0.5) / sh as f32);
                cx >= fx0 && cx <= fx1 && cy >= fy0 && cy <= fy1
            })
            .map(|(x, y)| y * sw + x)
            .collect();
        let each = 2.0 * total / cells.len().max(1) as f32;
        for i in cells {
            score[i] += each;
        }
    }
    // slide the box along its free axis and keep the place that holds the most
    let wide = w as f32 / h as f32 > ratio;
    let line: Vec<f32> = if wide { (0..sw).map(|x| (0..sh).map(|y| score[y * sw + x]).sum()).collect() } else { (0..sh).map(|y| score[y * sw..(y + 1) * sw].iter().sum()).collect() };
    let len = line.len();
    let span = if wide { ((sh as f32 * ratio).round() as usize).clamp(1, len) } else { ((sw as f32 / ratio).round() as usize).clamp(1, len) };
    if span >= len {
        return [0.5, 0.5];
    }
    let mut best = (f32::MIN, 0usize);
    let mut sum: f32 = line[..span].iter().sum();
    let mid = (len - span) as f32 / 2.0;
    for start in 0..=len - span {
        if start > 0 {
            sum += line[start + span - 1] - line[start - 1];
        }
        // nearly as good nearer the middle wins: a flat picture keeps its middle
        let off = (start as f32 - mid).abs() / len as f32;
        let s = sum * (1.0 - 0.04 * off) - off;
        if s > best.0 {
            best = (s, start);
        }
    }
    let c = (best.1 as f32 + span as f32 / 2.0) / len as f32;
    if wide { [c, 0.5] } else { [0.5, c] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn the_box_has_the_shape_and_stays_inside() {
        // a 3:2 picture into 9:16: a narrow box sliding sideways
        let b = frame_box(3000, 2000, 9.0 / 16.0, [0.0, 0.5]);
        assert_eq!(b[0], 0.0);
        assert!(((b[2] - b[0]) * 3000.0 / 2000.0 - 9.0 / 16.0).abs() < 1e-4);
        let b = frame_box(3000, 2000, 9.0 / 16.0, [1.0, 0.5]);
        assert!((b[2] - 1.0).abs() < 1e-6);
        // a portrait picture into 16:9: a band sliding up and down
        let b = frame_box(2000, 3000, 16.0 / 9.0, [0.5, 0.5]);
        assert_eq!((b[0], b[2]), (0.0, 1.0));
        assert!((b[1] + b[3] - 1.0).abs() < 1e-5);
        // nonsense in, a sane box out
        let b = frame_box(0, 0, f32::NAN, [f32::NAN, 9.0]);
        assert!(b.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn crops_and_scales_to_the_exact_size_never_enlarging() {
        let img = crate::imaging::sample_image(1, 600, 400);
        assert_eq!(apply(&img, 300, 300, [0.5, 0.5]).dimensions(), (300, 300));
        assert_eq!(apply(&img, 108, 192, [0.2, 0.5]).dimensions(), (108, 192));
        // 1920 × 1080 asked of a 600 × 400 picture: its own 600 × 337
        assert_eq!(apply(&img, 1920, 1080, [0.5, 0.5]).dimensions(), (600, 337));
        assert_eq!(apply(&img, 1080, 1920, [0.5, 0.5]).dimensions(), (225, 400));
    }

    #[test]
    fn a_whole_picture_fits_with_the_background_around_it() {
        let red = Rgba([200, 10, 10, 255]);
        let white = Rgba([255, 255, 255, 255]);
        let img = RgbaImage::from_pixel(600, 400, red);
        let fit = |img: &RgbaImage, w, h, pad: Padding| super::fit(img, w, h, &pad, |p| p);
        // 3:2 into a square: bands above and below, nothing cropped
        let out = fit(&img, 300, 300, Padding::default());
        assert_eq!(out.dimensions(), (300, 300));
        assert_eq!((*out.get_pixel(150, 48), *out.get_pixel(150, 52)), (white, red));
        assert_eq!((*out.get_pixel(150, 251), *out.get_pixel(150, 247)), (white, red));
        assert_eq!((*out.get_pixel(0, 150), *out.get_pixel(299, 150)), (red, red));
        // a margin and a colour: a border on every side, also when the shape is the format's
        let black = Padding { color: [0, 0, 0], margin: 0.1 };
        let out = fit(&img, 300, 200, black);
        assert_eq!(out.dimensions(), (300, 200));
        for (x, y) in [(150, 5), (150, 195), (5, 100), (295, 100)] {
            assert_eq!(*out.get_pixel(x, y), Rgba([0, 0, 0, 255]), "{x} {y}");
        }
        assert_eq!(*out.get_pixel(150, 100), red);
        // never enlarged: the copy is smaller instead, in the format's shape
        let out = fit(&img, 1080, 1920, Padding::default());
        assert_eq!(out.dimensions(), (600, 1067));
        assert_eq!(fit_sizes(600, 400, 3000, 2000, 0.1), ([750, 500], [600, 400]));
        // rounding leaves no line of background
        assert_eq!(fit_sizes(4000, 2247, 1920, 1080, 0.0), ([1920, 1080], [1920, 1080]));
        // what is transparent shows the background; the last step sees the picture alone
        let clear = RgbaImage::from_pixel(100, 100, Rgba([9, 9, 9, 0]));
        assert_eq!(*fit(&clear, 100, 100, Padding::default()).get_pixel(50, 50), white);
        super::fit(&img, 300, 300, &Padding::default(), |p| {
            assert_eq!(p.dimensions(), (300, 200));
            p
        });
        // nonsense in, sane sizes out
        let (c, p) = fit_sizes(0, 9, 10, 0, f32::NAN);
        assert!(c.iter().chain(&p).all(|v| *v >= 1) && p[0] <= c[0] && p[1] <= c[1]);
        let (c, p) = fit_sizes(100_000, 1, 1080, 1080, 9.0);
        assert_eq!((c, p), ([1080, 1080], [540, 1]));
    }

    #[test]
    fn the_frame_goes_to_the_face_else_the_subject() {
        // a flat picture with a bright, busy patch on the right
        let mut img = RgbaImage::from_pixel(300, 100, Rgba([90, 90, 90, 255]));
        for y in 30..70 {
            for x in 230..270 {
                let v = if (x + y) % 2 == 0 { 255 } else { 0 };
                img.put_pixel(x, y, Rgba([v, 40, 40, 255]));
            }
        }
        let at = auto_at(&img, &[], 1.0);
        assert!(at[0] > 0.7, "{at:?}");
        // a face on the left wins over the busy patch
        let at = auto_at(&img, &[[0.05, 0.3, 0.08, 0.3]], 1.0);
        assert!(at[0] < 0.3, "{at:?}");
        let b = frame_box(300, 100, 1.0, at);
        assert!(b[0] <= 0.05 && b[2] >= 0.13);
        // nothing stands out: the middle
        let flat = RgbaImage::from_pixel(300, 100, Rgba([90, 90, 90, 255]));
        assert_eq!(auto_at(&flat, &[], 1.0), [0.5, 0.5]);
        // a portrait picture: the face at the top is kept
        let tall = RgbaImage::from_pixel(100, 300, Rgba([90, 90, 90, 255]));
        assert!(auto_at(&tall, &[[0.4, 0.05, 0.2, 0.08]], 16.0 / 9.0)[1] < 0.3);
    }
}
