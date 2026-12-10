use akssora_terminal_config::Theme;
use akssora_terminal_ui::{CodeReviewAction, CodeReviewModel};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;

// INFO: Renders the optional borderless Review Context drawer showing summary, progress, file details, and discussions.
#[allow(clippy::too_many_arguments)]
pub fn render_context_panel(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    ui_fonts: &FontManager,
    theme: &Theme,
    model: &CodeReviewModel,
    hovered_action: Option<&CodeReviewAction>,
    cx: f32,
    cy: f32,
    cw: f32,
    ch: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if cw <= 0.0 || ch <= 0.0 {
        return;
    }

    push_quad(
        verts,
        cx,
        cy,
        cx + cw,
        cy + ch,
        solid_uv,
        solid_uv,
        theme.code_review_sidebar_background,
        screen_w,
        screen_h,
    );

    let cell_h = ui_fonts.cell_h;
    let pad = 14.0;
    let inner_w = (cw - pad * 2.0).max(40.0);
    let mut y = cy + 14.0;

    // 1. Review Summary section
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        "Review Summary",
        cx + pad,
        y,
        inner_w,
        theme.text_muted,
        true,
        screen_w,
        screen_h,
    );
    y += cell_h + 8.0;

    let (rev_done, rev_total) = model.reviewed_progress();
    let total_add: usize = model.diff.files.iter().map(|f| f.additions).sum();
    let total_del: usize = model.diff.files.iter().map(|f| f.deletions).sum();
    let unresolved = model.unresolved_comment_count();

    let summary_lines = [
        format!("Files changed: {rev_total}"),
        format!("Reviewed: {rev_done} / {rev_total}"),
        format!("Changes: +{total_add}  -{total_del}"),
        format!("Open threads: {unresolved}"),
    ];
    for line in summary_lines {
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &line,
            cx + pad,
            y,
            inner_w,
            theme.text_secondary,
            false,
            screen_w,
            screen_h,
        );
        y += cell_h + 4.0;
    }

    // Reset Reviewed + Unresolved Navigation row
    y += 4.0;
    let btn_h = 24.0;
    let reset_w = 88.0;
    let prev_c_w = 56.0;
    let next_c_w = 56.0;
    for (bx, bw, act, lbl) in [
        (cx + pad, reset_w, CodeReviewAction::ResetReviewed, "Reset"),
        (
            cx + pad + reset_w + 6.0,
            prev_c_w,
            CodeReviewAction::PrevUnresolvedComment,
            "< Open",
        ),
        (
            cx + pad + reset_w + prev_c_w + 12.0,
            next_c_w,
            CodeReviewAction::NextUnresolvedComment,
            "Open >",
        ),
    ] {
        let is_hov = hovered_action == Some(&act);
        push_rounded_rect(
            verts,
            bx,
            y,
            bx + bw,
            y + btn_h,
            4.0,
            circle_uv,
            solid_uv,
            if is_hov {
                theme.code_review_header_button_hover
            } else {
                theme.session_background
            },
            screen_w,
            screen_h,
        );
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            lbl,
            bx + 8.0,
            y + (btn_h - cell_h) * 0.5,
            bw - 14.0,
            if is_hov {
                theme.text_primary
            } else {
                theme.text_secondary
            },
            false,
            screen_w,
            screen_h,
        );
    }
    y += btn_h + 16.0;

    // 2. Selected File Context
    if let Some(file) = model.diff.files.get(model.selected_file_idx) {
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            "Selected File",
            cx + pad,
            y,
            inner_w,
            theme.text_muted,
            true,
            screen_w,
            screen_h,
        );
        y += cell_h + 6.0;
        let fname = file.path.display().to_string();
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &fname,
            cx + pad,
            y,
            inner_w,
            theme.text_primary,
            false,
            screen_w,
            screen_h,
        );
        y += cell_h + 4.0;
        let meta = format!(
            "{:?}  ·  +{} -{}",
            file.status, file.additions, file.deletions
        );
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &meta,
            cx + pad,
            y,
            inner_w,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
        y += cell_h + 16.0;
    }

    // 3. Discussions List
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        "Discussions",
        cx + pad,
        y,
        inner_w,
        theme.text_muted,
        true,
        screen_w,
        screen_h,
    );
    y += cell_h + 8.0;

    if model.comments.is_empty() {
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            "No comments yet. Hover a diff line to add one.",
            cx + pad,
            y,
            inner_w,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
        return;
    }

    for c in &model.comments {
        let card_h = cell_h * 2.0 + 18.0;
        if y + card_h > cy + ch - 8.0 {
            break;
        }
        push_rounded_rect(
            verts,
            cx + pad,
            y,
            cx + cw - pad,
            y + card_h,
            5.0,
            circle_uv,
            solid_uv,
            if c.resolved {
                theme.session_background
            } else {
                theme.code_review_card_background
            },
            screen_w,
            screen_h,
        );
        let status_lbl = if c.resolved { "Resolved" } else { "Open" };
        let header_lbl = format!(
            "{}:{} · {}",
            c.file_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file"),
            c.line_number,
            status_lbl
        );
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &header_lbl,
            cx + pad + 8.0,
            y + 6.0,
            inner_w - 16.0,
            if c.resolved {
                theme.text_muted
            } else {
                theme.accent
            },
            false,
            screen_w,
            screen_h,
        );
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &c.body,
            cx + pad + 8.0,
            y + 6.0 + cell_h + 3.0,
            inner_w - 16.0,
            theme.text_primary,
            false,
            screen_w,
            screen_h,
        );
        y += card_h + 6.0;
    }
}
