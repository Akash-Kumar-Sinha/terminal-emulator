use crate::sink::IconSink;

// INFO: Rightward chevron icon for collapsed trees and accordions.
pub struct ChevronRightIcon;

impl ChevronRightIcon {
    pub const GLYPH_SMALL: &'static str = "\u{25B8}";
    pub const GLYPH_LARGE: &'static str = "\u{25B6}";
    pub const CHAR_SMALL: char = '\u{25B8}';
    pub const CHAR_LARGE: char = '\u{25B6}';
    pub const SIZE: f32 = 8.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let hw = Self::SIZE * 0.28;
        let hh = Self::SIZE * 0.45;
        sink.push_line(cx - hw, cy - hh, cx + hw, cy, stroke, color);
        sink.push_line(cx + hw, cy, cx - hw, cy + hh, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_chevron_right_icon() {
        assert_eq!(ChevronRightIcon::GLYPH_SMALL, "\u{25B8}");
        assert_eq!(ChevronRightIcon::GLYPH_LARGE, "\u{25B6}");
        let mut sink = MockIconSink::default();
        ChevronRightIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.lines.len(), 2);
    }
}
