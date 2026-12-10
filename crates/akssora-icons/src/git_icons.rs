use crate::sink::IconSink;

// INFO: Crisp vector icon representing Git merge operations.
pub struct GitMergeIcon;

impl GitMergeIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.2 * s).max(1.0);
        sink.push_line(
            cx - 3.2 * s,
            cy - 4.4 * s,
            cx - 3.2 * s,
            cy + 4.4 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.8 * s,
            cy + 2.2 * s,
            cx - 3.2 * s,
            cy - 1.6 * s,
            st,
            color,
        );
        sink.push_quad(
            cx - 4.4 * s,
            cy - 5.0 * s,
            cx - 2.0 * s,
            cy - 2.6 * s,
            color,
        );
        sink.push_quad(
            cx - 4.4 * s,
            cy + 2.6 * s,
            cx - 2.0 * s,
            cy + 5.0 * s,
            color,
        );
        sink.push_quad(
            cx + 1.6 * s,
            cy + 1.0 * s,
            cx + 4.0 * s,
            cy + 3.4 * s,
            color,
        );
    }
}

// INFO: Crisp vector icon representing Git stashes (stacked tray).
pub struct GitStashIcon;

impl GitStashIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        sink.push_line(
            cx - 4.8 * s,
            cy + 0.5 * s,
            cx - 4.8 * s,
            cy + 4.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 4.8 * s,
            cy + 4.2 * s,
            cx + 4.8 * s,
            cy + 4.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 4.8 * s,
            cy + 4.2 * s,
            cx + 4.8 * s,
            cy + 0.5 * s,
            st,
            color,
        );
        // Downward arrow into tray
        sink.push_line(cx, cy - 4.6 * s, cx, cy + 1.6 * s, st, color);
        sink.push_line(cx - 2.4 * s, cy - 0.8 * s, cx, cy + 1.6 * s, st, color);
        sink.push_line(cx + 2.4 * s, cy - 0.8 * s, cx, cy + 1.6 * s, st, color);
    }
}

// INFO: Crisp vector icon representing Git tags.
pub struct GitTagIcon;

impl GitTagIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        sink.push_line(
            cx - 4.4 * s,
            cy - 4.4 * s,
            cx + 0.4 * s,
            cy - 4.4 * s,
            st,
            color,
        );
        sink.push_line(cx + 0.4 * s, cy - 4.4 * s, cx + 4.8 * s, cy, st, color);
        sink.push_line(cx + 4.8 * s, cy, cx, cy + 4.8 * s, st, color);
        sink.push_line(cx, cy + 4.8 * s, cx - 4.4 * s, cy + 0.4 * s, st, color);
        sink.push_line(
            cx - 4.4 * s,
            cy + 0.4 * s,
            cx - 4.4 * s,
            cy - 4.4 * s,
            st,
            color,
        );
        sink.push_quad(
            cx - 2.6 * s,
            cy - 2.6 * s,
            cx - 1.0 * s,
            cy - 1.0 * s,
            color,
        );
    }
}

// INFO: Crisp vector icon representing Git remotes (cloud/network node).
pub struct GitRemoteIcon;

impl GitRemoteIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        sink.push_line(cx - 4.6 * s, cy, cx + 4.6 * s, cy, st, color);
        sink.push_line(cx, cy - 4.6 * s, cx, cy + 4.6 * s, st, color);
        sink.push_line(
            cx - 3.6 * s,
            cy - 3.6 * s,
            cx + 3.6 * s,
            cy - 3.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 3.6 * s,
            cy + 3.6 * s,
            cx + 3.6 * s,
            cy + 3.6 * s,
            st,
            color,
        );
        sink.push_line(cx - 4.6 * s, cy, cx - 3.6 * s, cy - 3.6 * s, st, color);
        sink.push_line(cx - 4.6 * s, cy, cx - 3.6 * s, cy + 3.6 * s, st, color);
        sink.push_line(cx + 4.6 * s, cy, cx + 3.6 * s, cy - 3.6 * s, st, color);
        sink.push_line(cx + 4.6 * s, cy, cx + 3.6 * s, cy + 3.6 * s, st, color);
    }
}

// INFO: Crisp vector icon representing Git worktrees (linked directory nodes).
pub struct GitWorktreeIcon;

impl GitWorktreeIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        sink.push_line(
            cx - 3.0 * s,
            cy - 4.4 * s,
            cx - 3.0 * s,
            cy + 4.4 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 3.0 * s,
            cy - 2.0 * s,
            cx + 2.6 * s,
            cy - 2.0 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 3.0 * s,
            cy + 2.4 * s,
            cx + 2.6 * s,
            cy + 2.4 * s,
            st,
            color,
        );
        sink.push_quad(
            cx + 1.8 * s,
            cy - 3.2 * s,
            cx + 4.2 * s,
            cy - 0.8 * s,
            color,
        );
        sink.push_quad(
            cx + 1.8 * s,
            cy + 1.2 * s,
            cx + 4.2 * s,
            cy + 3.6 * s,
            color,
        );
    }
}

// INFO: Crisp vector icon representing repository contributors.
pub struct GitContributorIcon;

impl GitContributorIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Head
        sink.push_quad(
            cx - 1.8 * s,
            cy - 4.4 * s,
            cx + 1.8 * s,
            cy - 0.8 * s,
            color,
        );
        // Shoulders arc
        sink.push_line(
            cx - 4.4 * s,
            cy + 4.4 * s,
            cx - 3.2 * s,
            cy + 1.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 3.2 * s,
            cy + 1.2 * s,
            cx + 3.2 * s,
            cy + 1.2 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 3.2 * s,
            cy + 1.2 * s,
            cx + 4.4 * s,
            cy + 4.4 * s,
            st,
            color,
        );
    }
}

// INFO: Crisp vector icon representing Git blame / authorship annotations.
pub struct GitBlameIcon;

impl GitBlameIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        sink.push_line(
            cx - 4.8 * s,
            cy - 3.0 * s,
            cx - 1.2 * s,
            cy - 3.0 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 0.4 * s,
            cy - 3.0 * s,
            cx + 4.8 * s,
            cy - 3.0 * s,
            st,
            color,
        );
        sink.push_line(cx - 4.8 * s, cy, cx - 1.2 * s, cy, st, color);
        sink.push_line(cx + 0.4 * s, cy, cx + 4.8 * s, cy, st, color);
        sink.push_line(
            cx - 4.8 * s,
            cy + 3.0 * s,
            cx - 1.2 * s,
            cy + 3.0 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 0.4 * s,
            cy + 3.0 * s,
            cx + 4.8 * s,
            cy + 3.0 * s,
            st,
            color,
        );
    }
}

// INFO: Crisp vector icon representing chronological commit/file history (clock loop).
pub struct GitHistoryIcon;

impl GitHistoryIcon {
    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        let s = (size / 14.0).max(0.5);
        let st = (1.15 * s).max(1.0);
        // Octagonal clock ring
        sink.push_line(
            cx - 2.0 * s,
            cy - 4.6 * s,
            cx + 2.0 * s,
            cy - 4.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.0 * s,
            cy - 4.6 * s,
            cx + 4.6 * s,
            cy - 2.0 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 4.6 * s,
            cy - 2.0 * s,
            cx + 4.6 * s,
            cy + 2.0 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 4.6 * s,
            cy + 2.0 * s,
            cx + 2.0 * s,
            cy + 4.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx + 2.0 * s,
            cy + 4.6 * s,
            cx - 2.0 * s,
            cy + 4.6 * s,
            st,
            color,
        );
        sink.push_line(
            cx - 2.0 * s,
            cy + 4.6 * s,
            cx - 4.6 * s,
            cy + 2.0 * s,
            st,
            color,
        );
        // Clock hands
        sink.push_line(cx, cy - 2.4 * s, cx, cy, st, color);
        sink.push_line(cx, cy, cx + 2.2 * s, cy + 1.4 * s, st, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_git_intelligence_icons_emit_geometry() {
        let mut sink = MockIconSink::default();
        GitMergeIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitStashIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitTagIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitRemoteIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitWorktreeIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitContributorIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitBlameIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        GitHistoryIcon::draw(&mut sink, 10.0, 10.0, 14.0, [1.0; 4]);
        assert!(!sink.lines.is_empty());
    }
}
