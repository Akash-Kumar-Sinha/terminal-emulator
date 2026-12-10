use std::sync::Arc;

use akssora_terminal_config::UiFontWeight;
use font_kit::canvas::{Canvas, Format, RasterizationOptions};
use font_kit::family_name::FamilyName;
use font_kit::font::Font;
use font_kit::hinting::HintingOptions;
use font_kit::properties::Properties;
use font_kit::source::SystemSource;
use pathfinder_geometry::transform2d::Transform2F;
use pathfinder_geometry::vector::Vector2F;

pub const FONT_SIZE: f32 = 16.0;
pub const UI_FONT_SIZE: f32 = 12.0;
pub const PALETTE_FONT_SIZE: f32 = 12.0;
pub const TOOLTIP_FONT_SIZE: f32 = 11.0;
pub const LINE_HEIGHT_RATIO: f32 = 1.2;

pub struct RasterGlyph {
    pub width: u32,
    pub height: u32,
    pub coverage: Vec<u8>,
    pub bearing_left: f32,
    pub bearing_top: f32,
}

#[derive(Clone)]
struct Faces {
    regular: Font,
    bold: Font,
    italic: Font,
    #[allow(dead_code)]
    bold_italic: Font,
    use_bold_face: bool,
}

impl Faces {
    fn pick(&self, bold: bool, italic: bool) -> &Font {
        if self.use_bold_face && bold {
            &self.bold
        } else if italic {
            &self.italic
        } else {
            &self.regular
        }
    }
}

// INFO: Font rasterization and metrics calculation engine supporting Akssora UI proportional text, monospace terminal fonts, and system fallbacks.
#[derive(Clone)]
pub struct FontManager {
    faces: Faces,
    fallbacks: Vec<Font>,
    size: f32,
    line_height_ratio: f32,
    font_id: u32,
    is_proportional: bool,

    pub cell_w: f32,
    pub cell_h: f32,
    pub ascent_px: f32,
}

fn load_face(bytes: &[u8]) -> Option<Font> {
    Font::from_bytes(Arc::new(bytes.to_vec()), 0).ok()
}

fn ui_weight_bytes(weight: UiFontWeight) -> &'static [u8] {
    match weight {
        UiFontWeight::Regular => {
            include_bytes!("../../../assets/fonts/Akssora_UI/static/AkssoraUI-Regular.ttf")
        }
        UiFontWeight::Medium => {
            include_bytes!("../../../assets/fonts/Akssora_UI/static/AkssoraUI-Medium.ttf")
        }
        UiFontWeight::Semibold => {
            include_bytes!("../../../assets/fonts/Akssora_UI/static/AkssoraUI-SemiBold.ttf")
        }
        UiFontWeight::Bold => {
            include_bytes!("../../../assets/fonts/Akssora_UI/static/AkssoraUI-Bold.ttf")
        }
    }
}

fn kerning_adjustment_units(prev: char, curr: char) -> f32 {
    match (prev, curr) {
        ('A', 'V') | ('V', 'A') => -55.0,
        ('A', 'W') | ('W', 'A') => -45.0,
        ('A', 'Y') | ('Y', 'A') => -60.0,
        ('A', 'T') | ('T', 'A') => -45.0,
        ('T', 'o') | ('T', 'e') => -40.0,
        ('T', 'a') => -35.0,
        ('T', 'r') | ('T', 'y') => -30.0,
        ('W', 'e') | ('W', 'o') | ('W', 'a') => -25.0,
        ('Y', 'o') | ('Y', 'e') => -45.0,
        ('Y', 'a') => -40.0,
        ('L', 'T') | ('L', 'V') => -45.0,
        ('L', 'W') => -35.0,
        ('L', 'Y') => -50.0,
        ('F', 'A') => -45.0,
        ('P', 'A') => -40.0,
        ('r', '.') | ('r', ',') => -35.0,
        ('f', '.') | ('f', ',') => -25.0,
        ('r', 'n') => 12.0,
        _ => 0.0,
    }
}

impl FontManager {
    pub fn new() -> Self {
        let regular = load_face(include_bytes!(
            "../../../assets/fonts/Roboto_Mono/static/RobotoMono-Regular.ttf"
        ))
        .or_else(system_mono)
        .expect("no monospace font available (bundled or system)");

        let bold = load_face(include_bytes!(
            "../../../assets/fonts/Roboto_Mono/static/RobotoMono-Bold.ttf"
        ))
        .unwrap_or_else(|| regular.clone());

        let italic = load_face(include_bytes!(
            "../../../assets/fonts/Roboto_Mono/static/RobotoMono-Italic.ttf"
        ))
        .unwrap_or_else(|| regular.clone());

        let bold_italic = load_face(include_bytes!(
            "../../../assets/fonts/Roboto_Mono/static/RobotoMono-BoldItalic.ttf"
        ))
        .unwrap_or_else(|| bold.clone());

        let faces = Faces {
            regular,
            bold,
            italic,
            bold_italic,
            use_bold_face: false,
        };
        let fallbacks = load_system_fallbacks();

        let mut fm = Self {
            faces,
            fallbacks,
            size: FONT_SIZE,
            line_height_ratio: LINE_HEIGHT_RATIO,
            font_id: 0,
            is_proportional: false,
            cell_w: FONT_SIZE * 0.6,
            cell_h: FONT_SIZE * LINE_HEIGHT_RATIO,
            ascent_px: FONT_SIZE,
        };
        fm.recompute_metrics();
        fm
    }

    // INFO: Constructs a proportional UI FontManager backed by the Akssora UI typeface with weight support and graceful fallback.
    pub fn new_ui(weight: UiFontWeight) -> Self {
        let regular = load_face(ui_weight_bytes(weight))
            .or_else(system_sans)
            .or_else(system_mono)
            .expect("no UI font available (bundled Akssora UI or system)");

        let bold_weight = match weight {
            UiFontWeight::Regular => UiFontWeight::Semibold,
            UiFontWeight::Medium | UiFontWeight::Semibold | UiFontWeight::Bold => {
                UiFontWeight::Bold
            }
        };
        let bold = load_face(ui_weight_bytes(bold_weight)).unwrap_or_else(|| regular.clone());

        let faces = Faces {
            regular: regular.clone(),
            bold,
            italic: regular.clone(),
            bold_italic: regular,
            use_bold_face: true,
        };
        let fallbacks = load_system_fallbacks();

        let mut fm = Self {
            faces,
            fallbacks,
            size: UI_FONT_SIZE,
            line_height_ratio: LINE_HEIGHT_RATIO,
            font_id: weight.font_id(),
            is_proportional: true,
            cell_w: UI_FONT_SIZE * 0.56,
            cell_h: UI_FONT_SIZE * LINE_HEIGHT_RATIO,
            ascent_px: UI_FONT_SIZE,
        };
        fm.recompute_metrics();
        fm
    }

    pub fn from_bytes_with_fallback(bytes: &[u8], proportional: bool, font_id: u32) -> Self {
        let regular = load_face(bytes)
            .or_else(|| {
                if proportional {
                    system_sans()
                } else {
                    system_mono()
                }
            })
            .or_else(system_mono)
            .expect("no fallback font available");
        let faces = Faces {
            regular: regular.clone(),
            bold: regular.clone(),
            italic: regular.clone(),
            bold_italic: regular,
            use_bold_face: proportional,
        };
        let mut fm = Self {
            faces,
            fallbacks: load_system_fallbacks(),
            size: FONT_SIZE,
            line_height_ratio: LINE_HEIGHT_RATIO,
            font_id,
            is_proportional: proportional,
            cell_w: FONT_SIZE * 0.56,
            cell_h: FONT_SIZE * LINE_HEIGHT_RATIO,
            ascent_px: FONT_SIZE,
        };
        fm.recompute_metrics();
        fm
    }

    pub fn set_ui_weight(&mut self, weight: UiFontWeight) {
        if !self.is_proportional {
            return;
        }
        let size = self.size;
        *self = Self::new_ui(weight);
        self.set_size(size);
    }

    pub fn set_size(&mut self, size: f32) {
        self.size = size.max(4.0);
        self.recompute_metrics();
    }

    pub fn size(&self) -> f32 {
        self.size
    }

    pub fn font_id(&self) -> u32 {
        self.font_id
    }

    pub fn is_proportional(&self) -> bool {
        self.is_proportional
    }

    pub fn advance_for_char(&self, ch: char, prev_ch: Option<char>, bold: bool) -> f32 {
        if !self.is_proportional {
            return self.cell_w;
        }
        let font = self.faces.pick(bold, false);
        let upem = font.metrics().units_per_em as f32;
        let adv_px = if let Some(gid) = font.glyph_for_char(ch) {
            font.advance(gid)
                .map(|a| a.x() / upem * self.size)
                .unwrap_or(self.cell_w)
        } else {
            self.fallbacks
                .iter()
                .find_map(|f| {
                    let f_upem = f.metrics().units_per_em as f32;
                    f.glyph_for_char(ch)
                        .and_then(|gid| f.advance(gid).ok().map(|a| a.x() / f_upem * self.size))
                })
                .unwrap_or(self.cell_w)
        };
        let kern_px = prev_ch
            .map(|p| kerning_adjustment_units(p, ch) / upem * self.size)
            .unwrap_or(0.0);
        (adv_px + kern_px).max(1.0)
    }

    pub fn measure_text_width(&self, text: &str, bold: bool) -> f32 {
        if !self.is_proportional {
            return text.chars().count() as f32 * self.cell_w;
        }
        let mut w = 0.0;
        let mut prev = None;
        for ch in text.chars() {
            w += self.advance_for_char(ch, prev, bold);
            prev = Some(ch);
        }
        w
    }

    fn recompute_metrics(&mut self) {
        let px = self.size;
        let m = self.faces.regular.metrics();
        let upem = m.units_per_em as f32;

        let natural = (m.ascent - m.descent + m.line_gap) / upem * px;
        let cell_h = natural * self.line_height_ratio;
        let leading = (cell_h - natural) * 0.5;
        let ascent_px = leading + m.ascent / upem * px;

        let ref_char = if self.is_proportional { 'n' } else { 'M' };
        let cell_w = self
            .faces
            .regular
            .glyph_for_char(ref_char)
            .and_then(|gid| self.faces.regular.advance(gid).ok())
            .map(|adv| adv.x() / upem * px)
            .unwrap_or(px * 0.56);

        self.cell_w = cell_w;
        self.cell_h = cell_h;
        self.ascent_px = ascent_px;
    }

    pub fn rasterize(&self, ch: char, bold: bool, italic: bool) -> Option<RasterGlyph> {
        let styled = self.faces.pick(bold, italic);
        let (font, glyph_id) = if let Some(gid) = styled.glyph_for_char(ch) {
            (styled, gid)
        } else {
            let mut found = None;
            for f in &self.fallbacks {
                if let Some(gid) = f.glyph_for_char(ch) {
                    found = Some((f, gid));
                    break;
                }
            }
            found?
        };

        let px = self.size;
        let bounds = font
            .raster_bounds(
                glyph_id,
                px,
                Transform2F::default(),
                HintingOptions::None,
                RasterizationOptions::GrayscaleAa,
            )
            .ok()?;

        let width = bounds.width();
        let height = bounds.height();
        if width <= 0 || height <= 0 {
            return None;
        }

        let mut canvas = Canvas::new(bounds.size(), Format::A8);
        let origin = Vector2F::new(-bounds.origin_x() as f32, -bounds.origin_y() as f32);
        font.rasterize_glyph(
            &mut canvas,
            glyph_id,
            px,
            Transform2F::from_translation(origin),
            HintingOptions::None,
            RasterizationOptions::GrayscaleAa,
        )
        .ok()?;

        let w = width as usize;
        let h = height as usize;
        let mut coverage = Vec::with_capacity(w * h);
        for row in 0..h {
            let start = row * canvas.stride;
            coverage.extend_from_slice(&canvas.pixels[start..start + w]);
        }

        Some(RasterGlyph {
            width: width as u32,
            height: height as u32,
            coverage,
            bearing_left: bounds.origin_x() as f32,
            bearing_top: bounds.origin_y() as f32,
        })
    }
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}

fn system_mono() -> Option<Font> {
    SystemSource::new()
        .select_best_match(&[FamilyName::Monospace], &Properties::new())
        .ok()
        .and_then(|h| h.load().ok())
}

fn system_sans() -> Option<Font> {
    SystemSource::new()
        .select_best_match(&[FamilyName::SansSerif], &Properties::new())
        .ok()
        .and_then(|h| h.load().ok())
}

fn load_system_fallbacks() -> Vec<Font> {
    let src = SystemSource::new();
    [FamilyName::SansSerif, FamilyName::Monospace]
        .iter()
        .filter_map(|fam| {
            src.select_best_match(std::slice::from_ref(fam), &Properties::new())
                .ok()
        })
        .filter_map(|h| h.load().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_akssora_ui_all_weights_load_and_rasterize_specimen() {
        let specimen = concat!(
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            "abcdefghijklmnopqrstuvwxyz",
            "0123456789",
            "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~",
            "€£¥¢₹±×÷−≠≤≥≈∞°…–—•·→←↑↓✓✕▸▾§©®™",
            "ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÑÒÓÔÕÖØÙÚÛÜÝßàáâãäåæçèéêëìíîïñòóôõöøùúûüýÿ"
        );

        for weight in [
            UiFontWeight::Regular,
            UiFontWeight::Medium,
            UiFontWeight::Semibold,
            UiFontWeight::Bold,
        ] {
            let mut fm = FontManager::new_ui(weight);
            assert!(fm.is_proportional());
            assert_eq!(fm.font_id(), weight.font_id());

            for size in [11.0, 14.0, 28.0] {
                fm.set_size(size);
                for ch in specimen.chars() {
                    let g = fm.rasterize(ch, false, false);
                    assert!(
                        g.is_some(),
                        "Akssora UI {:?} at {}px failed to rasterize {:?}",
                        weight,
                        size,
                        ch
                    );
                }
            }
        }
    }

    #[test]
    fn test_akssora_ui_proportional_widths_kerning_and_fallback() {
        let fm = FontManager::new_ui(UiFontWeight::Regular);
        let w_i = fm.advance_for_char('i', None, false);
        let w_m = fm.advance_for_char('m', None, false);
        assert!(
            w_i < w_m,
            "Proportional UI font must have narrower 'i' ({w_i}) than 'm' ({w_m})"
        );

        let av_unkerned = fm.advance_for_char('V', None, false);
        let av_kerned = fm.advance_for_char('V', Some('A'), false);
        assert!(
            av_kerned < av_unkerned,
            "AV kerning pair must tighten advance"
        );

        // Graceful fallback on invalid font bytes
        let fallback_fm = FontManager::from_bytes_with_fallback(b"not a valid font", true, 99);
        assert!(fallback_fm.rasterize('A', false, false).is_some());
    }
}
