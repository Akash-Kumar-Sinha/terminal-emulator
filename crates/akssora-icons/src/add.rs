use crate::sink::IconSink;

// INFO: Plus icon glyph and vector geometry representing Add, Stage, or New Tab.
pub struct AddIcon;

impl AddIcon {
    pub const GLYPH: &'static str = "+";
    pub const CHAR: char = '+';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let half = Self::SIZE * 0.5;
        let hs = stroke * 0.5;
        sink.push_quad(cx - half, cy - hs, cx + half, cy + hs, color);
        sink.push_quad(cx - hs, cy - half, cx + hs, cy + half, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_add_icon() {
        assert_eq!(AddIcon::GLYPH, "+");
        assert_eq!(AddIcon::CHAR, '+');
        let mut sink = MockIconSink::default();
        AddIcon::draw(&mut sink, 10.0, 10.0, 1.2, [1.0; 4]);
        assert_eq!(sink.quads.len(), 2);
    }
}
