use crate::sink::IconSink;

// INFO: Crisp 2-segment geometric checkmark icon.
pub struct CheckmarkIcon;

impl CheckmarkIcon {
    pub const GLYPH: &'static str = "\u{2713}";
    pub const GLYPH_SPACE: &'static str = "\u{2713} ";
    pub const CHAR: char = '\u{2713}';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        sink.push_line(cx - 4.0, cy + 0.2, cx - 1.0, cy + 3.2, stroke, color);
        sink.push_line(cx - 1.0, cy + 3.2, cx + 4.2, cy - 3.0, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_checkmark_icon() {
        assert_eq!(CheckmarkIcon::GLYPH, "\u{2713}");
        let mut sink = MockIconSink::default();
        CheckmarkIcon::draw(&mut sink, 10.0, 10.0, 1.3, [1.0; 4]);
        assert_eq!(sink.lines.len(), 2);
    }
}
