use crate::sink::IconSink;

// INFO: Document and code-line vector icon representing an Editor session tab.
pub struct EditorSessionIcon;

impl EditorSessionIcon {
    pub const CHAR: char = '\u{2261}';
    pub const GLYPH: &'static str = "\u{2261}";

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        let l = cx - 4.2 * s;
        let r = cx + 4.2 * s;
        let t = cy - 5.2 * s;
        let b = cy + 5.2 * s;
        let fold = 2.4 * s;
        sink.push_line(l, t, r - fold, t, st, color);
        sink.push_line(r - fold, t, r, t + fold, st, color);
        sink.push_line(r, t + fold, r, b, st, color);
        sink.push_line(r, b, l, b, st, color);
        sink.push_line(l, b, l, t, st, color);
        sink.push_line(
            cx - 2.2 * s,
            cy - 1.2 * s,
            cx + 2.2 * s,
            cy - 1.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 2.2 * s,
            cy + 1.2 * s,
            cx + 2.2 * s,
            cy + 1.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 2.2 * s,
            cy + 3.2 * s,
            cx + 0.8 * s,
            cy + 3.2 * s,
            st,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_session_icon() {
        assert_eq!(EditorSessionIcon::CHAR, '\u{2261}');
    }
}
