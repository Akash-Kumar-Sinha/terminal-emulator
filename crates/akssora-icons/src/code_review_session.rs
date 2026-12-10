use crate::sink::IconSink;

// INFO: Branch vector icon representing a Code Review session tab.
pub struct CodeReviewSessionIcon;

impl CodeReviewSessionIcon {
    pub const CHAR: char = '\u{2387}';
    pub const GLYPH: &'static str = "\u{2387}";

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.2 * s).max(1.0);
        // Main stem + branch fork + nodes
        sink.push_line(
            cx - 2.8 * s,
            cy - 4.5 * s,
            cx - 2.8 * s,
            cy + 4.5 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 2.8 * s,
            cy + 1.4 * s,
            cx + 2.6 * s,
            cy - 1.4 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.6 * s,
            cy - 1.4 * s,
            cx + 2.6 * s,
            cy - 3.4 * s,
            st,
            color,
        );
        sink.push_quad(
            cx - 4.0 * s,
            cy - 5.0 * s,
            cx - 1.6 * s,
            cy - 2.6 * s,
            color,
        );
        sink.push_quad(
            cx - 4.0 * s,
            cy + 2.6 * s,
            cx - 1.6 * s,
            cy + 5.0 * s,
            color,
        );
        sink.push_quad(
            cx + 1.4 * s,
            cy - 4.6 * s,
            cx + 3.8 * s,
            cy - 2.2 * s,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_review_session_icon() {
        assert_eq!(CodeReviewSessionIcon::CHAR, '\u{2387}');
    }
}
