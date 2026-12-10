use crate::sink::IconSink;

// INFO: Crisp geometric right-pointing arrow icon for replay and navigation actions.
pub struct ArrowRightIcon;

impl ArrowRightIcon {
    pub const GLYPH: &'static str = "\u{2192}";
    pub const CHAR: char = '\u{2192}';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let h = Self::SIZE * 0.4;
        sink.push_line(cx - h, cy, cx + h, cy, stroke, color);
        sink.push_line(cx + 0.5, cy - h, cx + h, cy, stroke, color);
        sink.push_line(cx + 0.5, cy + h, cx + h, cy, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_arrow_right_icon() {
        assert_eq!(ArrowRightIcon::GLYPH, "\u{2192}");
        let mut sink = MockIconSink::default();
        ArrowRightIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.lines.len(), 3);
    }
}
