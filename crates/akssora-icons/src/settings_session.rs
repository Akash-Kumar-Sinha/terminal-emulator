use crate::sink::IconSink;

// INFO: Gear vector icon representing a Settings session tab.
pub struct SettingsSessionIcon;

impl SettingsSessionIcon {
    pub const CHAR: char = '\u{2699}';
    pub const GLYPH: &'static str = "\u{2699}";

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        let r = 3.2 * s;
        sink.push_quad(cx - r, cy - r, cx + r, cy - r + st, color);
        sink.push_quad(cx - r, cy + r - st, cx + r, cy + r, color);
        sink.push_quad(cx - r, cy - r, cx - r + st, cy + r, color);
        sink.push_quad(cx + r - st, cy - r, cx + r, cy + r, color);
        sink.push_quad(
            cx - 1.0 * s,
            cy - 1.0 * s,
            cx + 1.0 * s,
            cy + 1.0 * s,
            color,
        );
        // Cardinal gear teeth
        sink.push_quad(cx - 0.7 * s, cy - 5.0 * s, cx + 0.7 * s, cy - r, color);
        sink.push_quad(cx - 0.7 * s, cy + r, cx + 0.7 * s, cy + 5.0 * s, color);
        sink.push_quad(cx - 5.0 * s, cy - 0.7 * s, cx - r, cy + 0.7 * s, color);
        sink.push_quad(cx + r, cy - 0.7 * s, cx + 5.0 * s, cy + 0.7 * s, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_session_icon() {
        assert_eq!(SettingsSessionIcon::CHAR, '\u{2699}');
    }
}
