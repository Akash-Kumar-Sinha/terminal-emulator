use crate::sink::IconSink;

// INFO: Crisp vector cross glyph representing the Close button.
pub struct CloseIcon;

impl CloseIcon {
    pub const GLYPH: &'static str = "\u{00D7}";
    pub const CHAR: char = '\u{00D7}';
    pub const SIZE: f32 = 8.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let half = Self::SIZE * 0.5;
        sink.push_line(cx - half, cy - half, cx + half, cy + half, stroke, color);
        sink.push_line(cx + half, cy - half, cx - half, cy + half, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_close_icon() {
        assert_eq!(CloseIcon::GLYPH, "\u{00D7}");
        assert_eq!(CloseIcon::CHAR, '\u{00D7}');
        let mut sink = MockIconSink::default();
        CloseIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.lines.len(), 2);
    }
}
