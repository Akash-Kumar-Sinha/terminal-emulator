use crate::sink::IconSink;

// INFO: Crisp open-in-editor diagonal arrow icon.
pub struct ArrowUpRightIcon;

impl ArrowUpRightIcon {
    pub const GLYPH: &'static str = "\u{2197}";
    pub const CHAR: char = '\u{2197}';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let h = Self::SIZE * 0.4;
        sink.push_line(cx - h, cy + h, cx + h, cy - h, stroke, color);
        sink.push_line(cx - 1.0, cy - h, cx + h, cy - h, stroke, color);
        sink.push_line(cx + h, cy - h, cx + h, cy + 1.0, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_arrow_up_right_icon() {
        assert_eq!(ArrowUpRightIcon::GLYPH, "\u{2197}");
        let mut sink = MockIconSink::default();
        ArrowUpRightIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.lines.len(), 3);
    }
}
