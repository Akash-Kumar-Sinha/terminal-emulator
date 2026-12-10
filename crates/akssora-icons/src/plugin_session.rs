use crate::sink::IconSink;

// INFO: Joined module blocks vector icon representing a Plugin Management session tab.
pub struct PluginSessionIcon;

impl PluginSessionIcon {
    pub const CHAR: char = '\u{29C9}';
    pub const GLYPH: &'static str = "\u{29C9}";

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Top-left module square
        sink.push_quad(
            cx - 4.8 * s,
            cy - 4.8 * s,
            cx + 0.4 * s,
            cy - 4.8 * s + st,
            color,
        );
        sink.push_quad(
            cx - 4.8 * s,
            cy + 0.4 * s - st,
            cx + 0.4 * s,
            cy + 0.4 * s,
            color,
        );
        sink.push_quad(
            cx - 4.8 * s,
            cy - 4.8 * s,
            cx - 4.8 * s + st,
            cy + 0.4 * s,
            color,
        );
        sink.push_quad(
            cx + 0.4 * s - st,
            cy - 4.8 * s,
            cx + 0.4 * s,
            cy + 0.4 * s,
            color,
        );
        // Bottom-right overlapping module square
        sink.push_quad(
            cx - 0.4 * s,
            cy - 0.4 * s,
            cx + 4.8 * s,
            cy - 0.4 * s + st,
            color,
        );
        sink.push_quad(
            cx - 0.4 * s,
            cy + 4.8 * s - st,
            cx + 4.8 * s,
            cy + 4.8 * s,
            color,
        );
        sink.push_quad(
            cx - 0.4 * s,
            cy - 0.4 * s,
            cx - 0.4 * s + st,
            cy + 4.8 * s,
            color,
        );
        sink.push_quad(
            cx + 4.8 * s - st,
            cy - 0.4 * s,
            cx + 4.8 * s,
            cy + 4.8 * s,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_session_icon() {
        assert_eq!(PluginSessionIcon::CHAR, '\u{29C9}');
    }
}
