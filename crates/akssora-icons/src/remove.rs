use crate::sink::IconSink;

// INFO: Crisp horizontal minus bar icon representing Remove or Unstage.
pub struct RemoveIcon;

impl RemoveIcon {
    pub const GLYPH: &'static str = "\u{2212}";
    pub const CHAR: char = '\u{2212}';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let half = Self::SIZE * 0.5;
        let hs = stroke * 0.5;
        sink.push_quad(cx - half, cy - hs, cx + half, cy + hs, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_remove_icon() {
        assert_eq!(RemoveIcon::GLYPH, "\u{2212}");
        let mut sink = MockIconSink::default();
        RemoveIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.quads.len(), 1);
    }
}
