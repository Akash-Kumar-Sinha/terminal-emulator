use crate::sink::IconSink;

// INFO: Git branch icon representing current branch in header and sidebar sessions.
pub struct GitBranchIcon;

impl GitBranchIcon {
    pub const GLYPH: &'static str = "\u{2387}";
    pub const CHAR: char = '\u{2387}';
    pub const SIZE: f32 = 12.0;

    pub fn format_branch(branch: &str) -> String {
        format!("{} {branch}", Self::GLYPH)
    }

    pub fn draw<S: IconSink>(sink: &mut S, cx: f32, cy: f32, stroke: f32, color: [f32; 4]) {
        let left_x = cx - 2.5;
        let right_x = cx + 2.5;

        // Main vertical trunk
        sink.push_quad(
            left_x - stroke * 0.5,
            cy - 3.5,
            left_x + stroke * 0.5,
            cy + 3.5,
            color,
        );

        // Top-left node
        sink.push_quad(left_x - 1.5, cy - 5.0, left_x + 1.5, cy - 2.5, color);
        // Bottom-left node
        sink.push_quad(left_x - 1.5, cy + 2.5, left_x + 1.5, cy + 5.0, color);
        // Top-right branch node
        sink.push_quad(right_x - 1.5, cy - 3.5, right_x + 1.5, cy - 1.0, color);

        // Branch connector arm from trunk to top-right node
        sink.push_line(left_x, cy + 1.5, right_x, cy - 1.5, stroke, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_git_branch_icon() {
        assert_eq!(GitBranchIcon::GLYPH, "\u{2387}");
        assert_eq!(GitBranchIcon::format_branch("main"), "⎇ main");
        let mut sink = MockIconSink::default();
        GitBranchIcon::draw(&mut sink, 10.0, 10.0, 1.0, [1.0; 4]);
        assert_eq!(sink.quads.len(), 4);
        assert_eq!(sink.lines.len(), 1);
    }
}
