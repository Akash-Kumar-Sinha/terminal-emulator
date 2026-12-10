use crate::sink::IconSink;

// INFO: Bidirectional arrow vector icon representing an API Testing session tab.
pub struct ApiTestingSessionIcon;

impl ApiTestingSessionIcon {
    pub const CHAR: char = '\u{21C4}';
    pub const GLYPH: &'static str = "\u{21C4}";

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Top right-pointing arrow
        sink.push_line(
            cx - 4.6 * s,
            cy - 2.2 * s,
            cx + 4.6 * s,
            cy - 2.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.2 * s,
            cy - 4.4 * s,
            cx + 4.6 * s,
            cy - 2.2 * s,
            st,
            color,
        );
        sink.push_line(cx + 4.6 * s, cy - 2.2 * s, cx + 2.2 * s, cy, st, color);
        // Bottom left-pointing arrow
        sink.push_line(
            cx - 4.6 * s,
            cy + 2.2 * s,
            cx + 4.6 * s,
            cy + 2.2 * s,
            st,
            color,
        );
        sink.push_line(cx - 2.2 * s, cy, cx - 4.6 * s, cy + 2.2 * s, st, color);
        sink.push_line(
            cx - 4.6 * s,
            cy + 2.2 * s,
            cx - 2.2 * s,
            cy + 4.4 * s,
            st,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_testing_session_icon() {
        assert_eq!(ApiTestingSessionIcon::CHAR, '\u{21C4}');
    }
}
