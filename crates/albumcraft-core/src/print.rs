//! Print layouts: page layouts (5 x 8 cm … full page), shrink- or crop-to-fit, borders and
//! captions, and rendering the pages. Sending them to a printer is the app's `print` module.

use image::{imageops, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum PrintLayout {
    Cm5x8,
    Cm9x13,
    #[default]
    Cm10x15,
    Cm13x18,
    Cm20x25,
    FullPage,
}

impl PrintLayout {
    pub const ALL: [PrintLayout; 6] =
        [PrintLayout::Cm5x8, PrintLayout::Cm9x13, PrintLayout::Cm10x15, PrintLayout::Cm13x18, PrintLayout::Cm20x25, PrintLayout::FullPage];
    pub fn label(&self) -> &'static str {
        match self {
            PrintLayout::Cm5x8 => "5 x 8 cm",
            PrintLayout::Cm9x13 => "9 x 13 cm",
            PrintLayout::Cm10x15 => "10 x 15 cm",
            PrintLayout::Cm13x18 => "13 x 18 cm",
            PrintLayout::Cm20x25 => "20 x 25 cm",
            PrintLayout::FullPage => "Full Page",
        }
    }
    /// Print size in millimetres (short side, long side); None = the whole printable area.
    pub fn size_mm(&self) -> Option<(f32, f32)> {
        // stored in cm and turned into inches with CM_TO_INCH
        let cm = |a: f32, b: f32| Some((a * INCH_PER_CM * 25.4, b * INCH_PER_CM * 25.4));
        match self {
            PrintLayout::Cm5x8 => cm(5.0, 8.0),
            PrintLayout::Cm9x13 => cm(9.0, 13.0),
            PrintLayout::Cm10x15 => cm(10.0, 15.0),
            PrintLayout::Cm13x18 => cm(13.0, 18.0),
            PrintLayout::Cm20x25 => cm(20.0, 25.0),
            PrintLayout::FullPage => None,
        }
    }
}

/// A print size beside the `PrintLayout`s: one of `MORE_SIZES`, or typed in by the user.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct PrintSize {
    pub w: f32,
    pub h: f32,
    /// Inches rather than centimetres.
    #[serde(default)]
    pub inches: bool,
}

/// The sizes offered besides the page layouts, added to the print screen when picked.
pub const MORE_SIZES: [PrintSize; 16] = [
    PrintSize::cm(3.5, 4.5),
    PrintSize::cm(7.0, 10.0),
    PrintSize::cm(10.0, 10.0),
    PrintSize::cm(13.0, 13.0),
    PrintSize::cm(15.0, 20.0),
    PrintSize::cm(18.0, 24.0),
    PrintSize::cm(20.0, 20.0),
    PrintSize::cm(20.0, 30.0),
    PrintSize::cm(30.0, 40.0),
    PrintSize::inches(2.0, 2.0),
    PrintSize::inches(2.5, 3.5),
    PrintSize::inches(3.5, 5.0),
    PrintSize::inches(4.0, 6.0),
    PrintSize::inches(5.0, 7.0),
    PrintSize::inches(8.0, 10.0),
    PrintSize::inches(11.0, 14.0),
];

impl PrintSize {
    pub const fn cm(w: f32, h: f32) -> PrintSize {
        PrintSize { w, h, inches: false }
    }
    pub const fn inches(w: f32, h: f32) -> PrintSize {
        PrintSize { w, h, inches: true }
    }
    /// The smallest and largest side that can be asked for, in centimetres or inches.
    pub fn limits(inches: bool) -> (f32, f32) {
        if inches { (0.8, 40.0) } else { (2.0, 100.0) }
    }
    /// The size with its sides within `limits`, to a tenth, the shorter one first (which way
    /// the prints lie is worked out for each page). None when a side is not a number.
    pub fn tidy(self) -> Option<PrintSize> {
        if !(self.w.is_finite() && self.h.is_finite()) {
            return None;
        }
        let (min, max) = PrintSize::limits(self.inches);
        let side = |v: f32| (v.clamp(min, max) * 10.0).round() / 10.0;
        let (a, b) = (side(self.w), side(self.h));
        Some(PrintSize { w: a.min(b), h: a.max(b), inches: self.inches })
    }
    /// The same size turned into the other unit (or as it is).
    pub fn in_unit(self, inches: bool) -> PrintSize {
        let k = match (self.inches, inches) {
            (true, false) => 2.54,
            (false, true) => 1.0 / 2.54,
            _ => 1.0,
        };
        PrintSize { w: self.w * k, h: self.h * k, inches }
    }
    /// In millimetres (short side, long side).
    pub fn mm(&self) -> (f32, f32) {
        let k = if self.inches { 25.4 } else { 10.0 };
        (self.w.min(self.h) * k, self.w.max(self.h) * k)
    }
    /// "15 x 20 cm", "3.5 x 5 in" (with a decimal point).
    pub fn label(&self) -> String {
        format!("{} x {} {}", self.w, self.h, if self.inches { "in" } else { "cm" })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum BorderStyle {
    #[default]
    None,
    /// a thin black line around each picture
    ThinBlack,
    /// a white margin inside the print size
    White,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum CaptionMode {
    #[default]
    None,
    FileName,
    Caption,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PrintSettings {
    /// **No new values here**: AlbumCraft up to 1.4 can't read a library with one it doesn't
    /// know. Other sizes go in `size`.
    pub layout: PrintLayout,
    /// The print size when it is not one of the page layouts: used instead of `layout`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<PrintSize>,
    /// The sizes the user added to the print screen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sizes: Vec<PrintSize>,
    /// true = "Crop to Fit" (fill the print size), false = "Shrink to Fit" (whole picture visible)
    pub crop: bool,
    pub border: BorderStyle,
    pub caption: CaptionMode,
    pub copies: u32,
    pub printer: Option<String>,
}

impl Default for PrintSettings {
    fn default() -> Self {
        Self { layout: PrintLayout::Cm10x15, size: None, sizes: vec![], crop: false, border: BorderStyle::None, caption: CaptionMode::None, copies: 1, printer: None }
    }
}

impl PrintSettings {
    /// The chosen print size in millimetres (short side, long side); None = the whole printable
    /// area.
    pub fn size_mm(&self) -> Option<(f32, f32)> {
        self.size.map(|s| s.mm()).or_else(|| self.layout.size_mm())
    }

    /// Add a size to the print screen (once) and choose it.
    pub fn add_size(&mut self, size: PrintSize) {
        let Some(size) = size.tidy() else { return };
        if !self.sizes.contains(&size) {
            self.sizes.push(size);
        }
        self.size = Some(size);
    }

    /// Take a size the user added off the print screen; when it was the chosen one, the page
    /// layout chosen before is used again.
    pub fn remove_size(&mut self, size: PrintSize) {
        self.sizes.retain(|s| *s != size);
        if self.size == Some(size) {
            self.size = None;
        }
    }

    /// Bring values that a hand-edited file could hold back into range.
    pub fn sanitize(&mut self) {
        self.copies = self.copies.clamp(1, 99);
        let mut sizes: Vec<PrintSize> = vec![];
        for s in self.sizes.iter().filter_map(|s| s.tidy()) {
            if !sizes.contains(&s) {
                sizes.push(s);
            }
        }
        self.sizes = sizes;
        self.size = self.size.and_then(PrintSize::tidy);
        // the chosen size is always one that is shown
        if let Some(s) = self.size
            && !self.sizes.contains(&s)
        {
            self.sizes.push(s);
        }
    }
}

/// The paper as the printer reports it (all in millimetres, printable area relative to the sheet).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paper {
    pub sheet_w: f32,
    pub sheet_h: f32,
    pub area_x: f32,
    pub area_y: f32,
    pub area_w: f32,
    pub area_h: f32,
    pub dpi: u32,
}

impl Paper {
    /// A4 portrait with 5 mm margins, used when no printer answers.
    pub fn a4() -> Paper {
        Paper { sheet_w: 210.0, sheet_h: 297.0, area_x: 5.0, area_y: 5.0, area_w: 200.0, area_h: 287.0, dpi: 300 }
    }
    pub fn landscape(&self) -> bool {
        self.sheet_w > self.sheet_h
    }
    /// Printer line, e.g. "600 dpi, 8.3 x 11.7 in (Portrait)".
    pub fn describe(&self) -> String {
        format!(
            "{} dpi, {:.1} x {:.1} in ({})",
            self.dpi,
            self.sheet_w / 25.4,
            self.sheet_h / 25.4,
            if self.landscape() { "Landscape" } else { "Portrait" }
        )
    }
}

/// One picture position on a page, in millimetres inside the printable area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Layout constants of the print grid.
pub const FIT_TOLERANCE: f32 = 0.999;
pub const MIN_GAP_MM: f32 = 0.2 * 25.4;
pub const SHRINK_WHEN_TIGHT: f32 = 0.975;
/// cm → inch factor for the metric sizes.
pub const INCH_PER_CM: f32 = 0.3937;

/// Room kept under each picture for its caption.
pub const CAPTION_MM: f32 = 6.0;
/// White border width.
pub const WHITE_BORDER_MM: f32 = 4.0;

/// The grid of print positions for one page: as many prints of the chosen size as fit, turned
/// whichever way fits more, spread evenly over the printable area.
pub fn page_cells(paper: &Paper, layout: PrintLayout) -> Vec<Cell> {
    cells_of(paper, layout.size_mm())
}

/// A print of this size (millimetres) is larger than the printable area, whichever way it is
/// held: `cells_of` then makes it as big as fits.
pub fn too_large(paper: &Paper, size: (f32, f32)) -> bool {
    let (s, l) = size;
    let fits = |w: f32, h: f32| w * FIT_TOLERANCE <= paper.area_w && h * FIT_TOLERANCE <= paper.area_h;
    !fits(s, l) && !fits(l, s)
}

/// `page_cells` for a print size in millimetres (short side, long side); None = one print on
/// the whole printable area.
pub fn cells_of(paper: &Paper, size: Option<(f32, f32)>) -> Vec<Cell> {
    let (aw, ah) = (paper.area_w, paper.area_h);
    let Some((s, l)) = size else {
        return vec![Cell { x: 0.0, y: 0.0, w: aw, h: ah }];
    };
    // A print still counts as fitting when 99.9 % of it fits (size × 0.999).
    let count = |avail: f32, size: f32| ((avail + (1.0 - FIT_TOLERANCE) * size) / size).floor().max(0.0) as usize;
    let fit = |cw: f32, ch: f32| (count(aw, cw), count(ah, ch));
    // Lay the job out both ways and keeps the one needing fewer pages; a tie keeps the
    // first try (the print held upright).
    let (pc, pr) = fit(s, l); // portrait prints
    let (lc, lr) = fit(l, s); // landscape prints
    let (cols, rows, mut cw, mut ch) = if lc * lr > pc * pr { (lc, lr, l, s) } else { (pc, pr, s, l) };
    if cols == 0 || rows == 0 {
        // larger than the paper: one print, as big as fits with the same shape
        let k = (aw / cw).min(ah / ch);
        let (w, h) = (cw * k, ch * k);
        return vec![Cell { x: (aw - w) / 2.0, y: (ah - h) / 2.0, w, h }];
    }
    // The space left over is shared out between the prints; with more than one print in a
    // row/column the gap is at least 0.2 inch, and when there is less room the prints
    // are shrunk to 97.5 %. The leftover is spread evenly.
    let spread = |n: usize, avail: f32, size: &mut f32| -> f32 {
        let mut g = (avail - n as f32 * *size) / (n as f32 + 1.0);
        if n > 1 && g < MIN_GAP_MM {
            *size *= SHRINK_WHEN_TIGHT;
            g = ((avail - n as f32 * *size) / (n as f32 + 1.0)).max(0.0);
        }
        g.max(0.0)
    };
    let gx = spread(cols, aw, &mut cw);
    let gy = spread(rows, ah, &mut ch);
    let mut cells = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            cells.push(Cell { x: gx + c as f32 * (cw + gx), y: gy + r as f32 * (ch + gy), w: cw, h: ch });
        }
    }
    cells
}

/// Where the picture goes inside a cell, after the border and caption room are taken off:
/// (picture box in mm, rotate the picture a quarter turn clockwise to match the cell's shape).
pub fn picture_box(cell: &Cell, img_w: u32, img_h: u32, settings: &PrintSettings) -> (Cell, bool) {
    let mut b = *cell;
    if settings.border == BorderStyle::White {
        b = Cell { x: b.x + WHITE_BORDER_MM, y: b.y + WHITE_BORDER_MM, w: (b.w - 2.0 * WHITE_BORDER_MM).max(1.0), h: (b.h - 2.0 * WHITE_BORDER_MM).max(1.0) };
    }
    if settings.caption != CaptionMode::None {
        b.h = (b.h - CAPTION_MM).max(1.0);
    }
    // full page keeps the picture's own orientation only when the page has the same shape
    let rotate = (img_w > img_h) != (b.w > b.h) && img_w != img_h;
    (b, rotate)
}

/// How the (possibly rotated) picture of aspect `img_aspect` (w/h) sits in box `b`:
/// returns the drawn rectangle (mm) and the visible part of the picture as fractions (x0, y0, x1, y1).
pub fn fit_or_crop(b: &Cell, img_aspect: f32, crop: bool) -> (Cell, [f32; 4]) {
    let box_aspect = b.w / b.h;
    if crop {
        if img_aspect > box_aspect {
            let vis = box_aspect / img_aspect;
            (*b, [(1.0 - vis) / 2.0, 0.0, (1.0 + vis) / 2.0, 1.0])
        } else {
            let vis = img_aspect / box_aspect;
            (*b, [0.0, (1.0 - vis) / 2.0, 1.0, (1.0 + vis) / 2.0])
        }
    } else if img_aspect > box_aspect {
        let h = b.w / img_aspect;
        (Cell { x: b.x, y: b.y + (b.h - h) / 2.0, w: b.w, h }, [0.0, 0.0, 1.0, 1.0])
    } else {
        let w = b.h * img_aspect;
        (Cell { x: b.x + (b.w - w) / 2.0, y: b.y, w, h: b.h }, [0.0, 0.0, 1.0, 1.0])
    }
}

/// How many pages a print job needs.
pub fn page_count(pictures: usize, copies: u32, per_page: usize) -> usize {
    let n = pictures * copies.max(1) as usize;
    if n == 0 || per_page == 0 { 0 } else { n.div_ceil(per_page) }
}

/// Quality grades shown in the print review:
/// 2 = "Best quality (%d pixels/inch)", 1 = "Good quality (%d pixels/inch)", 0 = "Bad quality (%d pixels/inch)";
/// any grade 0 makes it ask "Some of your pictures are too small to print well…".
/// The pixels-per-inch limits between the grades were not found in the code — estimated.
pub const BEST_PPI: f32 = 200.0;
pub const GOOD_PPI: f32 = 150.0;

pub fn quality_grade(ppi: f32) -> u8 {
    if ppi >= BEST_PPI {
        2
    } else if ppi >= GOOD_PPI {
        1
    } else {
        0
    }
}

pub fn quality_text(grade: u8, ppi: f32) -> String {
    let p = ppi.round() as i64;
    match grade {
        2 => format!("Best quality ({p} pixels/inch)"),
        1 => format!("Good quality ({p} pixels/inch)"),
        _ => format!("Bad quality ({p} pixels/inch)"),
    }
}

pub const MSG_READY: &str = "All of your pictures are ready to print.";
pub const MSG_TOO_SMALL: &str = "Some of your pictures are too small to print well.  You can remove these pictures, print them anyway, or cancel and change the print size.";
pub const MSG_NONE_LEFT: &str = "There are no pictures left to print.";

// ---------------------------------------------------------------------------------------------
// Rendering a page into pixels

pub struct PageItem {
    /// the edited picture at a generous size
    pub image: RgbaImage,
    pub caption: String,
}

fn draw_text(img: &mut RgbaImage, text: &str, cx: f32, top: f32, px: f32, max_w: f32) {
    use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
    let Ok(font) = FontRef::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT) else { return };
    let scale = PxScale::from(px);
    let sf = font.as_scaled(scale);
    // shorten with "…" when too wide
    let mut chars: Vec<char> = text.chars().collect();
    let width = |cs: &[char]| cs.iter().map(|c| sf.h_advance(font.glyph_id(*c))).sum::<f32>();
    while chars.len() > 1 && width(&chars) > max_w {
        chars.pop();
        if let Some(l) = chars.last_mut() {
            *l = '…';
        }
    }
    let mut x = cx - width(&chars) / 2.0;
    let base = top + sf.ascent();
    let (iw, ih) = (img.width() as i32, img.height() as i32);
    for c in chars {
        let id = font.glyph_id(c);
        if let Some(o) = font.outline_glyph(id.with_scale_and_position(scale, point(x, base))) {
            let bb = o.px_bounds();
            o.draw(|gx, gy, cov| {
                let (px, py) = (bb.min.x as i32 + gx as i32, bb.min.y as i32 + gy as i32);
                if px >= 0 && py >= 0 && px < iw && py < ih {
                    let p = img.get_pixel_mut(px as u32, py as u32);
                    for i in 0..3 {
                        p[i] = (p[i] as f32 * (1.0 - cov) + 40.0 * cov) as u8;
                    }
                }
            });
        }
        x += sf.h_advance(id);
    }
}

/// Render one page of the printable area at `dpi`: white paper with the pictures in their cells.
pub fn render_page(paper: &Paper, dpi: u32, cells: &[Cell], items: &[PageItem], settings: &PrintSettings) -> RgbaImage {
    let k = dpi as f32 / 25.4; // pixels per mm
    let (w, h) = (((paper.area_w * k).round() as u32).max(1), ((paper.area_h * k).round() as u32).max(1));
    let mut page = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    for (cell, item) in cells.iter().zip(items) {
        let (b, rotate) = picture_box(cell, item.image.width(), item.image.height(), settings);
        let src = if rotate { imageops::rotate90(&item.image) } else { item.image.clone() };
        let aspect = src.width() as f32 / src.height() as f32;
        let (r, vis) = fit_or_crop(&b, aspect, settings.crop);
        let (sx0, sy0) = ((vis[0] * src.width() as f32) as u32, (vis[1] * src.height() as f32) as u32);
        let (sw, sh) = (
            (((vis[2] - vis[0]) * src.width() as f32) as u32).max(1).min(src.width() - sx0),
            (((vis[3] - vis[1]) * src.height() as f32) as u32).max(1).min(src.height() - sy0),
        );
        let part = imageops::crop_imm(&src, sx0, sy0, sw, sh).to_image();
        let (dw, dh) = (((r.w * k).round() as u32).max(1), ((r.h * k).round() as u32).max(1));
        let scaled = imageops::resize(&part, dw, dh, imageops::FilterType::CatmullRom);
        let (dx, dy) = ((r.x * k).round() as i64, (r.y * k).round() as i64);
        imageops::overlay(&mut page, &scaled, dx, dy);
        if settings.border == BorderStyle::ThinBlack {
            let t = ((0.3 * k).round() as i64).max(1); // 0.3 mm line
            for yy in dy - t..dy + dh as i64 + t {
                for xx in dx - t..dx + dw as i64 + t {
                    let inside = xx >= dx && xx < dx + dw as i64 && yy >= dy && yy < dy + dh as i64;
                    if !inside && xx >= 0 && yy >= 0 && (xx as u32) < w && (yy as u32) < h {
                        page.put_pixel(xx as u32, yy as u32, Rgba([0, 0, 0, 255]));
                    }
                }
            }
        }
        if settings.caption != CaptionMode::None && !item.caption.is_empty() {
            let px = 3.2 * k; // about 9 pt
            draw_text(&mut page, &item.caption, (b.x + b.w / 2.0) * k, (b.y + b.h + 1.2) * k, px, b.w * k);
        }
    }
    page
}

/// A PDF with one page per JPEG, each placed on the printable area of `paper`.
pub fn pdf_of_pages(pages: &[(Vec<u8>, u32, u32)], paper: &Paper) -> Vec<u8> {
    let pt = |mm: f32| mm / 25.4 * 72.0;
    let (sw, sh) = (pt(paper.sheet_w), pt(paper.sheet_h));
    let (ax, aw, ah) = (pt(paper.area_x), pt(paper.area_w), pt(paper.area_h));
    // PDF puts the origin at the bottom left
    let ay = sh - pt(paper.area_y) - ah;
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets: Vec<usize> = vec![];
    let n = pages.len();
    // objects: 1 catalog, 2 pages, then per page: page, content, image; last the sRGB profile
    // the pictures are in (they are turned into sRGB as they are read): a printer driver or
    // viewer converts from it to its own colours
    let page_obj = |i: usize| 3 + i * 3;
    let icc_obj = 3 + n * 3;
    let obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", offsets.len()).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut out, &mut offsets, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", page_obj(i))).collect();
    obj(&mut out, &mut offsets, format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).as_bytes());
    for (i, (jpeg, w, h)) in pages.iter().enumerate() {
        let (content, image) = (page_obj(i) + 1, page_obj(i) + 2);
        obj(
            &mut out,
            &mut offsets,
            format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {sw:.2} {sh:.2}] /Resources << /XObject << /Im0 {image} 0 R >> >> /Contents {content} 0 R >>").as_bytes(),
        );
        let draw = format!("q {aw:.2} 0 0 {ah:.2} {ax:.2} {ay:.2} cm /Im0 Do Q");
        obj(&mut out, &mut offsets, format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()).as_bytes());
        let mut body = format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace [/ICCBased {icc_obj} 0 R] /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", jpeg.len()).into_bytes();
        body.extend_from_slice(jpeg);
        body.extend_from_slice(b"\nendstream");
        obj(&mut out, &mut offsets, &body);
    }
    // ICC v2: what PDF 1.4 readers know
    let icc = crate::cms::srgb_icc_v2();
    let mut body = format!("<< /N 3 /Alternate /DeviceRGB /Length {} >>\nstream\n", icc.len()).into_bytes();
    body.extend_from_slice(&icc);
    body.extend_from_slice(b"\nendstream");
    obj(&mut out, &mut offsets, &body);
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for o in &offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).as_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_pictures_say_they_are_srgb() {
        let rgb = image::RgbImage::from_pixel(8, 8, image::Rgb([200, 100, 50]));
        let mut jpeg = vec![];
        rgb.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90)).unwrap();
        let pdf = pdf_of_pages(&[(jpeg.clone(), 8, 8), (jpeg, 8, 8)], &Paper::a4());
        let text = String::from_utf8_lossy(&pdf);
        // two pages: objects 3..=8, the profile is object 9, used by both pictures
        assert_eq!(text.matches("/ColorSpace [/ICCBased 9 0 R]").count(), 2);
        let head = b"\n9 0 obj\n<< /N 3 /Alternate /DeviceRGB";
        let at = pdf.windows(head.len()).position(|w| w == head).expect("the profile object");
        let icc = crate::cms::srgb_icc_v2();
        let start = pdf[at..].windows(7).position(|w| w == b"stream\n").unwrap() + at + 7;
        let p = craft_cms::Profile::parse(&pdf[start..start + icc.len()]).unwrap();
        assert!(p.same_colors(craft_cms::Builtin::Srgb.profile()));
        assert_eq!(pdf[start + 8], 2, "ICC version 2, for PDF 1.4");
        if let Ok(dir) = std::env::var("ALBUMCRAFT_PDF_OUT") {
            std::fs::write(std::path::Path::new(&dir).join("srgb-pages.pdf"), &pdf).unwrap();
        }
    }

    #[test]
    fn layouts_fill_a4() {
        let a4 = Paper::a4();
        // 10 x 15 on A4 portrait (200 x 287 printable): 2 x 1 landscape-held prints? portrait 1x1 vs landscape 1x2
        let c = page_cells(&a4, PrintLayout::Cm10x15);
        assert_eq!(c.len(), 2);
        assert_eq!(page_cells(&a4, PrintLayout::Cm5x8).len(), 4 * 3);
        assert_eq!(page_cells(&a4, PrintLayout::FullPage).len(), 1);
        // A4 landscape with 9 x 13: four prints
        let land = Paper { sheet_w: 297.0, sheet_h: 210.0, area_x: 5.0, area_y: 5.0, area_w: 287.0, area_h: 200.0, dpi: 600 };
        assert_eq!(page_cells(&land, PrintLayout::Cm9x13).len(), 4);
        assert_eq!(page_count(5, 1, 4), 2);
        assert_eq!(page_count(3, 2, 4), 2);
    }

    #[test]
    fn other_sizes_are_added_chosen_and_removed() {
        let mut p = PrintSettings { layout: PrintLayout::Cm13x18, ..Default::default() };
        p.add_size(PrintSize::cm(20.0, 15.04));
        assert_eq!((p.size, p.sizes.len()), (Some(PrintSize::cm(15.0, 20.0)), 1));
        assert_eq!(p.size_mm(), Some((150.0, 200.0)));
        p.add_size(PrintSize::inches(4.0, 6.0));
        p.add_size(PrintSize::cm(15.0, 20.0));
        assert_eq!(p.sizes, [PrintSize::cm(15.0, 20.0), PrintSize::inches(4.0, 6.0)], "each once");
        // removing one that is not chosen changes nothing else; the chosen one gives the layout back
        p.remove_size(PrintSize::inches(4.0, 6.0));
        assert_eq!(p.size, Some(PrintSize::cm(15.0, 20.0)));
        p.remove_size(PrintSize::cm(15.0, 20.0));
        assert_eq!((p.size, p.size_mm()), (None, PrintLayout::Cm13x18.size_mm()));
        // sizes out of range, and not numbers
        assert_eq!(PrintSize::cm(0.0, 900.0).tidy(), Some(PrintSize::cm(2.0, 100.0)));
        assert_eq!(PrintSize::cm(f32::NAN, 9.0).tidy(), None);
        assert_eq!(PrintSize::inches(4.0, 6.0).in_unit(false).tidy(), Some(PrintSize::cm(10.2, 15.2)));
        assert!(MORE_SIZES.iter().all(|s| s.tidy() == Some(*s)), "offered as they are kept");
        assert_eq!((PrintSize::inches(3.5, 5.0).label(), PrintSize::cm(15.0, 20.0).label()), ("3.5 x 5 in".into(), "15 x 20 cm".into()));
    }

    #[test]
    fn other_sizes_fill_the_page() {
        let a4 = Paper::a4();
        let mm = |s: PrintSize| Some(s.mm());
        // 4 x 6 in on 200 x 287 mm: two, held sideways, at their real size
        let c = cells_of(&a4, mm(PrintSize::inches(4.0, 6.0)));
        assert_eq!(c.len(), 2);
        assert!((c[0].w - 152.4).abs() < 0.01 && (c[0].h - 101.6).abs() < 0.01, "{c:?}");
        // passport pictures, held sideways: 4 x 8
        assert_eq!(cells_of(&a4, mm(PrintSize::cm(3.5, 4.5))).len(), 32);
        // 30 x 40 cm does not fit: one print with that shape, as big as the page allows
        let big = PrintSize::cm(30.0, 40.0);
        assert!(too_large(&a4, big.mm()) && !too_large(&a4, PrintSize::cm(20.0, 28.0).mm()));
        let c = cells_of(&a4, mm(big));
        assert_eq!(c.len(), 1);
        assert!((c[0].w - 200.0).abs() < 0.01 && (c[0].w / c[0].h - 0.75).abs() < 0.001, "{c:?}");
        // every size offered gives prints inside the printable area
        for s in MORE_SIZES {
            for c in cells_of(&a4, mm(s)) {
                assert!(c.x >= -0.01 && c.y >= -0.01 && c.x + c.w <= 200.2 && c.y + c.h <= 287.2, "{s:?} {c:?}");
            }
        }
    }

    #[test]
    fn sizes_are_kept_and_older_versions_can_read_them() {
        let mut p = PrintSettings::default();
        let plain = serde_json::to_value(&p).unwrap();
        assert!(plain.get("size").is_none() && plain.get("sizes").is_none());
        p.add_size(PrintSize::inches(5.0, 7.0));
        let json = serde_json::to_value(&p).unwrap();
        // the layout stays one that 1.4 knows
        assert_eq!(json["layout"], "Cm10x15");
        let back: PrintSettings = serde_json::from_value(json).unwrap();
        assert_eq!((back.size, back.sizes), (p.size, p.sizes));
        // damaged by hand
        let mut p: PrintSettings = serde_json::from_str(r#"{"copies":0,"size":{"w":500,"h":1},"sizes":[{"w":20,"h":15},{"w":15,"h":20}]}"#).unwrap();
        p.sanitize();
        assert_eq!((p.copies, p.size), (1, Some(PrintSize::cm(2.0, 100.0))));
        assert_eq!(p.sizes, [PrintSize::cm(15.0, 20.0), PrintSize::cm(2.0, 100.0)]);
    }

    #[test]
    fn review_texts() {
        assert_eq!(quality_text(quality_grade(312.0), 312.0), "Best quality (312 pixels/inch)");
        assert_eq!(quality_text(quality_grade(160.0), 160.0), "Good quality (160 pixels/inch)");
        assert_eq!(quality_text(quality_grade(90.4), 90.4), "Bad quality (90 pixels/inch)");
    }

    #[test]
    fn renders_a_page_with_a_rotated_crop() {
        let paper = Paper::a4();
        let cells = page_cells(&paper, PrintLayout::Cm10x15);
        let settings = PrintSettings { crop: true, caption: CaptionMode::FileName, border: BorderStyle::ThinBlack, ..Default::default() };
        let img = RgbaImage::from_pixel(400, 300, Rgba([200, 30, 30, 255]));
        let items = vec![PageItem { image: img.clone(), caption: "IMG_0001.JPG".into() }, PageItem { image: img, caption: String::new() }];
        let page = render_page(&paper, 50, &cells, &items, &settings);
        assert_eq!(page.dimensions(), ((200.0 * 50.0 / 25.4f32).round() as u32, (287.0 * 50.0 / 25.4f32).round() as u32));
        // the middle of the first print is red, the paper corner stays white
        let k = 50.0 / 25.4;
        let mid = page.get_pixel(((cells[0].x + cells[0].w / 2.0) * k) as u32, ((cells[0].y + cells[0].h / 3.0) * k) as u32);
        assert_eq!(mid[0], 200);
        assert_eq!(page.get_pixel(0, 0).0, [255, 255, 255, 255]);
    }
}
