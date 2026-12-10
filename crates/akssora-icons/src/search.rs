use crate::sink::IconSink;

// INFO: Search magnifying glass icon glyph and vector geometry for quick search and header.
pub struct SearchIcon;

impl SearchIcon {
    pub const GLYPH: &'static str = "\u{2315}";
    pub const HEADER_LABEL: &'static str = "\u{2315}  Search files";
    pub const SIZE: f32 = 12.0;

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        // Lens centered slightly top-left of (cx, cy) so handle sits symmetrically bottom-right
        let lx = cx - 1.5;
        let ly = cy - 1.5;
        let r = 3.5;
        let c = 2.0;

        // Octagonal lens outline
        sink.push_line(lx - c, ly - r, lx + c, ly - r, stroke, color);
        sink.push_line(lx + c, ly - r, lx + r, ly - c, stroke, color);
        sink.push_line(lx + r, ly - c, lx + r, ly + c, stroke, color);
        sink.push_line(lx + r, ly + c, lx + c, ly + r, stroke, color);
        sink.push_line(lx + c, ly + r, lx - c, ly + r, stroke, color);
        sink.push_line(lx - c, ly + r, lx - r, ly + c, stroke, color);
        sink.push_line(lx - r, ly + c, lx - r, ly - c, stroke, color);
        sink.push_line(lx - r, ly - c, lx - c, ly - r, stroke, color);

        // Diagonal handle
        sink.push_line(lx + 2.4, ly + 2.4, cx + 4.8, cy + 4.8, stroke + 0.2, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_search_icon() {
        assert_eq!(SearchIcon::GLYPH, "\u{2315}");
        let mut sink = MockIconSink::default();
        SearchIcon::draw(&mut sink, 10.0, 10.0, 1.0, [1.0; 4]);
        assert_eq!(sink.lines.len(), 9);
    }
}
