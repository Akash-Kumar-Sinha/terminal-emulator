use crate::sink::IconSink;

// INFO: Crisp outline folder icon representing directories in file trees, matching ExplorerToggleIcon.
pub struct FolderIcon;

impl FolderIcon {
    pub const GLYPH: &'static str = "\u{25A0}";
    pub const FOLDER_EMOJI: &'static str = "\u{1F4C1}";
    pub const WIDTH: f32 = 12.0;
    pub const HEIGHT: f32 = 10.0;

    pub fn draw<S: IconSink>(sink: &mut S, ix: f32, iy: f32, stroke: f32, color: [f32; 4]) {
        let w = Self::WIDTH;
        let h = Self::HEIGHT;
        let tab_w = 5.0;
        let tab_h = 2.0;

        sink.push_quad(ix, iy, ix + tab_w, iy + stroke, color);
        sink.push_quad(ix, iy, ix + stroke, iy + tab_h, color);
        sink.push_quad(
            ix + tab_w - stroke,
            iy + tab_h,
            ix + w,
            iy + tab_h + stroke,
            color,
        );
        sink.push_quad(ix, iy + h - stroke, ix + w, iy + h, color);
        sink.push_quad(ix, iy + tab_h, ix + stroke, iy + h, color);
        sink.push_quad(ix + w - stroke, iy + tab_h, ix + w, iy + h, color);
    }

    // INFO: Crisp outline open-folder icon representing expanded directories in file trees.
    pub fn draw_open<S: IconSink>(sink: &mut S, ix: f32, iy: f32, stroke: f32, color: [f32; 4]) {
        let w = Self::WIDTH;
        let h = Self::HEIGHT;
        let tab_w = 5.0;
        let tab_h = 2.0;

        // Top tab and back top edge
        sink.push_quad(ix, iy, ix + tab_w, iy + stroke, color);
        sink.push_quad(ix, iy, ix + stroke, iy + h, color);
        sink.push_quad(
            ix + tab_w - stroke,
            iy + tab_h,
            ix + w - 1.0,
            iy + tab_h + stroke,
            color,
        );
        // Back right short vertical edge
        sink.push_quad(
            ix + w - 1.0 - stroke,
            iy + tab_h,
            ix + w - 1.0,
            iy + 4.5,
            color,
        );
        // Open front flap (angled top edge + bottom + right slant)
        sink.push_line(ix + 1.5, iy + 4.5, ix + w, iy + 4.5, stroke, color);
        sink.push_line(ix, iy + h - stroke * 0.5, ix + 1.8, iy + 4.5, stroke, color);
        sink.push_line(
            ix + w - 1.5,
            iy + h - stroke * 0.5,
            ix + w,
            iy + 4.5,
            stroke,
            color,
        );
        sink.push_quad(ix, iy + h - stroke, ix + w - 1.5, iy + h, color);
    }

    // INFO: Native Rust implementation of @akssoraui/folder-icon (24x24 filled silhouette scaled to target size).
    pub fn draw_filled<S: IconSink>(sink: &mut S, ix: f32, iy: f32, size: f32, color: [f32; 4]) {
        let s = size / 24.0;
        // Top-left folder tab (M 4.8 4.5 H 9.6 ... L 12.5 8.0)
        sink.push_rounded_rect(
            ix + 2.0 * s,
            iy + 4.5 * s,
            ix + 12.2 * s,
            iy + 11.5 * s,
            2.6 * s,
            color,
        );
        // Sloped tab-to-body shoulder transition
        sink.push_line(
            ix + 10.6 * s,
            iy + 6.4 * s,
            ix + 13.4 * s,
            iy + 9.8 * s,
            2.4 * s,
            color,
        );
        // Main folder body (y=9.2..20.0, x=2.0..22.0, rx=2.8)
        sink.push_rounded_rect(
            ix + 2.0 * s,
            iy + 9.2 * s,
            ix + 22.0 * s,
            iy + 20.0 * s,
            2.8 * s,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_folder_icon() {
        assert_eq!(FolderIcon::GLYPH, "\u{25A0}");
        assert_eq!(FolderIcon::FOLDER_EMOJI, "\u{1F4C1}");
        let mut sink = MockIconSink::default();
        FolderIcon::draw(&mut sink, 10.0, 10.0, 1.0, [1.0; 4]);
        assert_eq!(sink.quads.len(), 6);
        let mut filled_sink = MockIconSink::default();
        FolderIcon::draw_filled(&mut filled_sink, 10.0, 10.0, 16.0, [1.0; 4]);
        assert_eq!(filled_sink.rounded_rects.len(), 2);
        assert_eq!(filled_sink.lines.len(), 1);
    }
}
