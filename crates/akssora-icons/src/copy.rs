use crate::sink::IconSink;

// INFO: Overlapping squares vector icon representing the Copy action.
pub struct CopyIcon;

impl CopyIcon {
    pub const GLYPH: &'static str = "\u{29C9}";
    pub const CHAR: char = '\u{29C9}';
    pub const SIZE: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, ix: f32, iy: f32, stroke: f32, color: [f32; 4]) {
        let s = Self::SIZE;
        // Back square (top-left)
        let bx0 = ix;
        let by0 = iy;
        let bx1 = ix + s * 0.65;
        let by1 = iy + s * 0.65;
        sink.push_quad(bx0, by0, bx1, by0 + stroke, color);
        sink.push_quad(bx0, by0, bx0 + stroke, by1, color);
        // Front square (bottom-right)
        let fx0 = ix + s * 0.35;
        let fy0 = iy + s * 0.35;
        let fx1 = ix + s;
        let fy1 = iy + s;
        sink.push_quad(fx0, fy0, fx1, fy0 + stroke, color);
        sink.push_quad(fx0, fy1 - stroke, fx1, fy1, color);
        sink.push_quad(fx0, fy0, fx0 + stroke, fy1, color);
        sink.push_quad(fx1 - stroke, fy0, fx1, fy1, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_icon() {
        assert_eq!(CopyIcon::GLYPH, "\u{29C9}");
        assert_eq!(CopyIcon::CHAR, '\u{29C9}');
    }
}
