use crate::sink::IconSink;

// INFO: Crisp geometric commit node icon (vertical line + centered hollow/filled node).
pub struct CommitIcon;

impl CommitIcon {
    pub const GLYPH: &'static str = "\u{25CB}";
    pub const CHAR: char = '\u{25CB}';
    pub const SIZE: f32 = 12.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        sink.push_line(cx - 5.0, cy, cx - 2.5, cy, stroke, color);
        sink.push_line(cx + 2.5, cy, cx + 5.0, cy, stroke, color);
        sink.push_quad(cx - 2.5, cy - 2.5, cx + 2.5, cy - 1.5, color);
        sink.push_quad(cx - 2.5, cy + 1.5, cx + 2.5, cy + 2.5, color);
        sink.push_quad(cx - 2.5, cy - 1.5, cx - 1.5, cy + 1.5, color);
        sink.push_quad(cx + 1.5, cy - 1.5, cx + 2.5, cy + 1.5, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_commit_icon() {
        assert_eq!(CommitIcon::GLYPH, "\u{25CB}");
        let mut sink = MockIconSink::default();
        CommitIcon::draw(&mut sink, 10.0, 10.0, 1.1, [1.0; 4]);
        assert_eq!(sink.lines.len(), 2);
        assert_eq!(sink.quads.len(), 4);
    }
}
