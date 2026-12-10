use crate::sink::IconSink;

// INFO: Prompt greater-than glyph and vector geometry representing a Terminal session.
pub struct TerminalSessionIcon;

impl TerminalSessionIcon {
    pub const CHAR: char = '>';
    pub const GLYPH: &'static str = ">";

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.2 * s).max(1.0);
        let l = cx - 5.2 * s;
        let r = cx + 5.2 * s;
        let t = cy - 4.2 * s;
        let b = cy + 4.2 * s;
        // Rounded terminal frame
        sink.push_quad(l, t, r, t + st, color);
        sink.push_quad(l, b - st, r, b, color);
        sink.push_quad(l, t, l + st, b, color);
        sink.push_quad(r - st, t, r, b, color);
        // '>_' prompt
        sink.push_line(cx - 2.8 * s, cy - 1.8 * s, cx - 0.6 * s, cy, st, color);
        sink.push_line(cx - 0.6 * s, cy, cx - 2.8 * s, cy + 1.8 * s, st, color);
        sink.push_line(
            cx + 0.4 * s,
            cy + 1.8 * s,
            cx + 3.0 * s,
            cy + 1.8 * s,
            st,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_session_icon() {
        assert_eq!(TerminalSessionIcon::CHAR, '>');
        assert_eq!(TerminalSessionIcon::GLYPH, ">");
    }
}
