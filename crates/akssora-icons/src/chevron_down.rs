use crate::sink::IconSink;

// INFO: Downward chevron icon for expanded trees, dropdowns, and context expansion.
pub struct ChevronDownIcon;

impl ChevronDownIcon {
    pub const GLYPH: &'static str = Self::GLYPH_SMALL;
    pub const GLYPH_SMALL: &'static str = "\u{25BE}";
    pub const GLYPH_LARGE: &'static str = "\u{25BC}";
    pub const CHAR_SMALL: char = '\u{25BE}';
    pub const CHAR_LARGE: char = '\u{25BC}';
    pub const SIZE: f32 = 8.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let hw = Self::SIZE * 0.45;
        let hh = Self::SIZE * 0.28;
        sink.push_line(cx - hw, cy - hh, cx, cy + hh, stroke, color);
        sink.push_line(cx, cy + hh, cx + hw, cy - hh, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_chevron_down_icon() {
        assert_eq!(ChevronDownIcon::GLYPH_SMALL, "\u{25BE}");
        assert_eq!(ChevronDownIcon::GLYPH_LARGE, "\u{25BC}");
        let mut sink = MockIconSink::default();
        ChevronDownIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.lines.len(), 2);
    }
}
