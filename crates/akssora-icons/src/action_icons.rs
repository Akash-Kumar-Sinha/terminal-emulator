use crate::sink::IconSink;

// INFO: Crisp vector icon for creating a new file (folded document + plus badge).
pub struct NewFileIcon;

impl NewFileIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        let l = cx - 4.2 * s;
        let r = cx + 3.4 * s;
        let t = cy - 5.2 * s;
        let b = cy + 5.2 * s;
        let fold = 2.4 * s;

        sink.push_line(l, t, r - fold, t, st, color);
        sink.push_line(r - fold, t, r, t + fold, st, color);
        sink.push_line(r, t + fold, r, cy + 0.5 * s, st, color);
        sink.push_line(l, t, l, b, st, color);
        sink.push_line(l, b, cx + 0.2 * s, b, st, color);

        // Plus badge in bottom-right
        let px = cx + 3.2 * s;
        let py = cy + 3.2 * s;
        sink.push_line(px - 2.0 * s, py, px + 2.0 * s, py, st, color);
        sink.push_line(px, py - 2.0 * s, px, py + 2.0 * s, st, color);
    }
}

// INFO: Crisp vector icon for creating a new folder (folder outline + plus badge).
pub struct NewFolderIcon;

impl NewFolderIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        let l = cx - 5.4 * s;
        let r = cx + 5.4 * s;
        let t = cy - 4.4 * s;
        let b = cy + 4.4 * s;
        let tab_r = cx - 0.6 * s;
        let shoulder_y = t + 2.0 * s;

        sink.push_line(l, t, tab_r, t, st, color);
        sink.push_line(tab_r, t, tab_r + 1.2 * s, shoulder_y, st, color);
        sink.push_line(tab_r + 1.2 * s, shoulder_y, r, shoulder_y, st, color);
        sink.push_line(l, t, l, b, st, color);
        sink.push_line(l, b, cx + 0.5 * s, b, st, color);
        sink.push_line(r, shoulder_y, r, cy + 0.4 * s, st, color);

        // Plus badge in bottom-right
        let px = cx + 3.2 * s;
        let py = cy + 3.2 * s;
        sink.push_line(px - 2.0 * s, py, px + 2.0 * s, py, st, color);
        sink.push_line(px, py - 2.0 * s, px, py + 2.0 * s, st, color);
    }
}

// INFO: Crisp vector eye icon for toggling hidden file visibility.
pub struct EyeIcon;

impl EyeIcon {
    pub fn draw<S: IconSink>(
        sink: &mut S,
        cx: f32,
        cy: f32,
        size: f32,
        visible: bool,
        color: [f32; 4],
    ) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Upper and lower almond curves
        sink.push_line(cx - 5.4 * s, cy, cx - 2.2 * s, cy - 3.0 * s, st, color);
        sink.push_line(
            cx - 2.2 * s,
            cy - 3.0 * s,
            cx + 2.2 * s,
            cy - 3.0 * s,
            st,
            color,
        );
        sink.push_line(cx + 2.2 * s, cy - 3.0 * s, cx + 5.4 * s, cy, st, color);

        sink.push_line(cx - 5.4 * s, cy, cx - 2.2 * s, cy + 3.0 * s, st, color);
        sink.push_line(
            cx - 2.2 * s,
            cy + 3.0 * s,
            cx + 2.2 * s,
            cy + 3.0 * s,
            st,
            color,
        );
        sink.push_line(cx + 2.2 * s, cy + 3.0 * s, cx + 5.4 * s, cy, st, color);

        // Pupil
        sink.push_quad(
            cx - 1.3 * s,
            cy - 1.3 * s,
            cx + 1.3 * s,
            cy + 1.3 * s,
            color,
        );

        if !visible {
            sink.push_line(
                cx - 4.4 * s,
                cy + 4.0 * s,
                cx + 4.4 * s,
                cy - 4.0 * s,
                st,
                color,
            );
        }
    }
}

// INFO: Crisp vector trash can icon for delete actions.
pub struct TrashIcon;

impl TrashIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Lid & handle
        sink.push_line(
            cx - 4.6 * s,
            cy - 3.0 * s,
            cx + 4.6 * s,
            cy - 3.0 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 1.8 * s,
            cy - 3.0 * s,
            cx - 1.4 * s,
            cy - 4.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 1.4 * s,
            cy - 4.6 * s,
            cx + 1.4 * s,
            cy - 4.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 1.4 * s,
            cy - 4.6 * s,
            cx + 1.8 * s,
            cy - 3.0 * s,
            st,
            color,
        );
        // Body
        sink.push_line(
            cx - 3.4 * s,
            cy - 3.0 * s,
            cx - 2.8 * s,
            cy + 4.8 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 2.8 * s,
            cy + 4.8 * s,
            cx + 2.8 * s,
            cy + 4.8 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.8 * s,
            cy + 4.8 * s,
            cx + 3.4 * s,
            cy - 3.0 * s,
            st,
            color,
        );
        // Inner vertical ribs
        sink.push_line(
            cx - 1.2 * s,
            cy - 1.2 * s,
            cx - 1.0 * s,
            cy + 3.2 * s,
            st * 0.9,
            color,
        );
        sink.push_line(
            cx + 1.2 * s,
            cy - 1.2 * s,
            cx + 1.0 * s,
            cy + 3.2 * s,
            st * 0.9,
            color,
        );
    }
}

// INFO: Crisp vector pencil icon for rename/edit actions.
pub struct RenameIcon;

impl RenameIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Diagonal pencil shaft
        sink.push_line(
            cx - 3.6 * s,
            cy + 1.6 * s,
            cx + 2.4 * s,
            cy - 4.4 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 1.6 * s,
            cy + 3.6 * s,
            cx + 4.4 * s,
            cy - 2.4 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.4 * s,
            cy - 4.4 * s,
            cx + 4.4 * s,
            cy - 2.4 * s,
            st,
            color,
        );
        // Tip
        sink.push_line(
            cx - 3.6 * s,
            cy + 1.6 * s,
            cx - 4.6 * s,
            cy + 4.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 4.6 * s,
            cy + 4.6 * s,
            cx - 1.6 * s,
            cy + 3.6 * s,
            st,
            color,
        );
    }
}

// INFO: Crisp vector split-pane icon for opening files in a split view.
pub struct SplitPaneIcon;

impl SplitPaneIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        let l = cx - 5.0 * s;
        let r = cx + 5.0 * s;
        let t = cy - 4.2 * s;
        let b = cy + 4.2 * s;
        sink.push_quad(l, t, r, t + st, color);
        sink.push_quad(l, b - st, r, b, color);
        sink.push_quad(l, t, l + st, b, color);
        sink.push_quad(r - st, t, r, b, color);
        // Center split divider
        sink.push_quad(cx - st * 0.5, t, cx + st * 0.5, b, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_action_icons_emit_geometry() {
        let mut s1 = MockIconSink::default();
        NewFileIcon::draw(&mut s1, 10.0, 10.0, 14.0, [1.0; 4]);
        assert!(!s1.lines.is_empty());

        let mut s2 = MockIconSink::default();
        NewFolderIcon::draw(&mut s2, 10.0, 10.0, 14.0, [1.0; 4]);
        assert!(!s2.lines.is_empty());

        let mut s3 = MockIconSink::default();
        EyeIcon::draw(&mut s3, 10.0, 10.0, 14.0, false, [1.0; 4]);
        assert!(!s3.lines.is_empty());

        let mut s4 = MockIconSink::default();
        TrashIcon::draw(&mut s4, 10.0, 10.0, 14.0, [1.0; 4]);
        assert!(!s4.lines.is_empty());

        let mut s5 = MockIconSink::default();
        RenameIcon::draw(&mut s5, 10.0, 10.0, 14.0, [1.0; 4]);
        assert!(!s5.lines.is_empty());

        let mut s6 = MockIconSink::default();
        SplitPaneIcon::draw(&mut s6, 10.0, 10.0, 14.0, [1.0; 4]);
        assert!(!s6.quads.is_empty());
    }
}
