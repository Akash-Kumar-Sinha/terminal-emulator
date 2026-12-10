use crate::sink::IconSink;

// INFO: Crisp geometric undo/discard arrow icon.
pub struct ArrowUndoIcon;

impl ArrowUndoIcon {
    pub const GLYPH: &'static str = "\u{21BA}";
    pub const CHAR: char = '\u{21BA}';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        sink.push_line(cx - 4.0, cy - 1.5, cx + 2.5, cy - 1.5, stroke, color);
        sink.push_line(cx + 2.5, cy - 1.5, cx + 4.0, cy + 0.5, stroke, color);
        sink.push_line(cx + 4.0, cy + 0.5, cx + 2.5, cy + 3.0, stroke, color);
        sink.push_line(cx + 2.5, cy + 3.0, cx - 2.0, cy + 3.0, stroke, color);
        sink.push_line(cx - 4.0, cy - 1.5, cx - 1.5, cy - 4.0, stroke, color);
        sink.push_line(cx - 4.0, cy - 1.5, cx - 1.5, cy + 1.0, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_arrow_undo_icon() {
        assert_eq!(ArrowUndoIcon::GLYPH, "\u{21BA}");
        let mut sink = MockIconSink::default();
        ArrowUndoIcon::draw(&mut sink, 10.0, 10.0, 1.1, [1.0; 4]);
        assert_eq!(sink.lines.len(), 6);
    }
}
