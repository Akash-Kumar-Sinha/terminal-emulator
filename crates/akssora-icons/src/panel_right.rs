use crate::sink::IconSink;

// INFO: Native Rust implementation of @akssoraui/panel-right-icon (24x24 viewBox scaled to target size).
pub struct PanelRightIcon;

impl PanelRightIcon {
    pub const SIZE: f32 = 16.0;

    // INFO: Draws the filled rounded frame (rx=4) with a rounded left-window cutout (rx=1.8) matching Akssora UI.
    pub fn draw<S: IconSink>(
        sink: &mut S,
        ix: f32,
        iy: f32,
        size: f32,
        fill_col: [f32; 4],
        cutout_col: [f32; 4],
    ) {
        let s = size / 24.0;
        // Outer rounded rect: x=2.5, y=2.5, width=19, height=19, rx=4
        sink.push_rounded_rect(
            ix + 2.5 * s,
            iy + 2.5 * s,
            ix + 21.5 * s,
            iy + 21.5 * s,
            4.0 * s,
            fill_col,
        );
        // Inner masked cutout: x=5, y=5, width=8.5, height=14, rx=1.8
        sink.push_rounded_rect(
            ix + 5.0 * s,
            iy + 5.0 * s,
            ix + 13.5 * s,
            iy + 19.0 * s,
            1.8 * s,
            cutout_col,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_panel_right_icon_draw() {
        let mut sink = MockIconSink::default();
        PanelRightIcon::draw(&mut sink, 10.0, 10.0, 16.0, [1.0; 4], [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(sink.rounded_rects.len(), 2);
    }
}
