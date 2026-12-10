use akssora_editor::Document;
use akssora_git::FileDiff;
use akssora_terminal_config::Theme;
use akssora_terminal_ui::{CodeReviewAction, CodeReviewLayout, CodeReviewModel};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;

// INFO: Renders the file diff card header with status badge, emphasized path, stats, and accordion actions.
#[allow(clippy::too_many_arguments)]
pub fn render_card_header(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    ui_fonts: &FontManager,
    theme: &Theme,
    model: &CodeReviewModel,
    file: &FileDiff,
    file_idx: usize,
    card_doc: Option<&Document>,
    hovered_action: Option<&CodeReviewAction>,
    is_collapsed: bool,
    cx: f32,
    header_y: f32,
    cw: f32,
    header_h: f32,
    clip_top: f32,
    clip_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let ui_cell_h = ui_fonts.cell_h;
    let ui_cell_w = ui_fonts.cell_w;
    let header_bot = (header_y + header_h).min(clip_top + clip_h);
    if header_bot <= header_y.max(clip_top) || header_y >= clip_top + clip_h {
        return;
    }

    let hdr_y0 = header_y.max(clip_top);
    let is_sticky = header_y < clip_top - 0.5;
    if is_sticky {
        push_quad(
            verts,
            cx,
            hdr_y0,
            cx + cw,
            header_bot,
            solid_uv,
            solid_uv,
            theme.code_review_accordion_trigger_background,
            screen_w,
            screen_h,
        );
    } else {
        push_rounded_rect(
            verts,
            cx,
            hdr_y0,
            cx + cw,
            header_bot,
            6.0,
            circle_uv,
            solid_uv,
            theme.code_review_accordion_trigger_background,
            screen_w,
            screen_h,
        );
    }

    let header_text_y = header_y + (header_h - ui_cell_h) * 0.5;
    if header_text_y < clip_top || header_text_y + ui_cell_h > clip_top + clip_h {
        return;
    }

    let chevron = if is_collapsed {
        akssora_icons::ChevronRightIcon::GLYPH_LARGE
    } else {
        akssora_icons::ChevronDownIcon::GLYPH_LARGE
    };
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        chevron,
        cx + 10.0,
        header_text_y,
        14.0,
        theme.text_secondary,
        false,
        screen_w,
        screen_h,
    );

    // Compact status badge (M/A/D/R/U/!) next to the chevron.
    let badge_x = cx + 28.0;
    let badge_w = 18.0;
    let badge_h = 18.0;
    let badge_y = header_y + (header_h - badge_h) * 0.5;
    push_rounded_rect(
        verts,
        badge_x,
        badge_y,
        badge_x + badge_w,
        badge_y + badge_h,
        4.0,
        circle_uv,
        solid_uv,
        theme.header_button_hover_background,
        screen_w,
        screen_h,
    );
    let badge_label = file.status.badge_label();
    let badge_text_w = ui_fonts.measure_text_width(badge_label, true);
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        badge_label,
        badge_x + (badge_w - badge_text_w) * 0.5,
        badge_y + (badge_h - ui_cell_h) * 0.5,
        badge_w,
        file.status.badge_color(),
        true,
        screen_w,
        screen_h,
    );

    // Right-side action controls.
    let (rx_rev, _, _, _) = CodeReviewLayout::card_reviewed_btn_rect(cx, header_y, cw);
    let (fx, fy, fw, fh) = CodeReviewLayout::card_full_file_btn_rect(cx, header_y, cw);
    let (ox, oy, ow, oh) = CodeReviewLayout::card_open_file_btn_rect(cx, header_y, cw);
    let (sx, sy, sw, sh) = CodeReviewLayout::card_stage_btn_rect(cx, header_y, cw);
    let (dx, dy, dw, dh) = CodeReviewLayout::card_discard_btn_rect(cx, header_y, cw);

    // Stats pill is placed just before the Reviewed pill when horizontal room allows.
    let add_str = format!("+{}", file.additions);
    let del_str = format!("-{}", file.deletions);
    let add_w = ui_fonts.measure_text_width(&add_str, false);
    let del_w = ui_fonts.measure_text_width(&del_str, false);
    let pill_w = (add_w + del_w + 26.0).clamp(56.0, 118.0);
    let pill_x = rx_rev - pill_w - 8.0;
    let show_stats = pill_x > cx + 140.0;

    // Path area is bounded by the stats pill or the Reviewed pill.
    let path_x = badge_x + badge_w + 10.0;
    let path_limit = if show_stats { pill_x } else { rx_rev };
    let path_area_w = (path_limit - path_x - 8.0).max(0.0);
    let path_str = file.path.to_string_lossy();
    let (dir_prefix, file_name) = match path_str.rsplit_once('/') {
        Some((dir, name)) => (Some(format!("{dir}/")), name),
        None => (None, path_str.as_ref()),
    };
    let name_w = file_name.chars().count() as f32 * ui_cell_w;
    let dir_w = dir_prefix
        .as_ref()
        .map(|d| d.chars().count() as f32 * ui_cell_w)
        .unwrap_or(0.0);

    let name_end;
    if let Some(ref dir) = dir_prefix
        && dir_w + name_w <= path_area_w
    {
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            dir,
            path_x,
            header_text_y,
            dir_w + 1.0,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            file_name,
            path_x + dir_w,
            header_text_y,
            (path_area_w - dir_w).max(0.0),
            theme.text_primary,
            false,
            screen_w,
            screen_h,
        );
        name_end = path_x + dir_w + name_w.min((path_area_w - dir_w).max(0.0));
    } else {
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &path_str,
            path_x,
            header_text_y,
            path_area_w,
            theme.text_primary,
            false,
            screen_w,
            screen_h,
        );
        name_end = path_x + path_str.chars().count() as f32 * ui_cell_w;
    }

    // Dirty indicator for in-panel edits.
    if card_doc.map(|doc| doc.dirty).unwrap_or(false) && name_end + 10.0 <= path_limit {
        let dot_x = name_end + 6.0;
        let dot_y = header_y + header_h * 0.5 - 3.0;
        push_rounded_rect(
            verts,
            dot_x,
            dot_y,
            dot_x + 6.0,
            dot_y + 6.0,
            3.0,
            circle_uv,
            solid_uv,
            theme.diff_modified_yellow,
            screen_w,
            screen_h,
        );
    }

    if show_stats {
        let pill_h = 20.0;
        let pill_y = header_y + (header_h - pill_h) * 0.5;
        push_rounded_rect(
            verts,
            pill_x,
            pill_y,
            pill_x + pill_w,
            pill_y + pill_h,
            4.0,
            circle_uv,
            solid_uv,
            theme.diff_stats_pill_background,
            screen_w,
            screen_h,
        );

        let mut inner_x = pill_x + 8.0;
        let pill_text_y = pill_y + (pill_h - ui_cell_h) * 0.5;
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &add_str,
            inner_x,
            pill_text_y,
            add_w + 2.0,
            theme.diff_add_green,
            false,
            screen_w,
            screen_h,
        );
        inner_x += add_w + 5.0;
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            "·",
            inner_x,
            pill_text_y,
            8.0,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
        inner_x += 8.0;
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &del_str,
            inner_x,
            pill_text_y,
            del_w + 2.0,
            theme.diff_delete_red,
            false,
            screen_w,
            screen_h,
        );
    }

    let is_full_file_hovered = hovered_action == Some(&CodeReviewAction::ToggleFullFile(file_idx));
    let is_full_file_active = model.is_full_file(&file.path);
    let is_open_hovered = hovered_action == Some(&CodeReviewAction::OpenFileInEditor(file_idx));
    let is_stage_hovered = if model.is_staged {
        hovered_action == Some(&CodeReviewAction::UnstageFile(file_idx))
    } else {
        hovered_action == Some(&CodeReviewAction::StageFile(file_idx))
    };
    let is_discard_hovered = hovered_action == Some(&CodeReviewAction::DiscardFile(file_idx));

    // Reviewed pill button
    let (rx, ry, rw, rh) = CodeReviewLayout::card_reviewed_btn_rect(cx, header_y, cw);
    let is_reviewed = model.is_file_reviewed(&file.path);
    let is_rev_hovered = hovered_action == Some(&CodeReviewAction::ToggleFileReviewed(file_idx));
    let rev_bg = if is_reviewed {
        theme.accent_subtle
    } else if is_rev_hovered {
        theme.code_review_action_button_hover
    } else {
        theme.diff_stats_pill_background
    };
    push_rounded_rect(
        verts,
        rx,
        ry,
        rx + rw,
        ry + rh,
        4.0,
        circle_uv,
        solid_uv,
        rev_bg,
        screen_w,
        screen_h,
    );
    let rev_label = if is_reviewed { "✓" } else { "○" };
    let rev_w = ui_fonts.measure_text_width(rev_label, is_reviewed);
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        rev_label,
        rx + ((rw - rev_w) * 0.5).max(2.0),
        ry + (rh - ui_cell_h) * 0.5,
        rw - 4.0,
        if is_reviewed {
            theme.accent
        } else {
            theme.text_secondary
        },
        is_reviewed,
        screen_w,
        screen_h,
    );

    // Edit / Diff toggle.
    let (full_file_bg, ff_color) = if is_full_file_hovered {
        (theme.code_review_action_button_hover, theme.text_primary)
    } else if is_full_file_active {
        (theme.header_button_active_background, theme.text_primary)
    } else {
        (theme.diff_stats_pill_background, theme.text_primary)
    };
    push_rounded_rect(
        verts,
        fx,
        fy,
        fx + fw,
        fy + fh,
        4.0,
        circle_uv,
        solid_uv,
        full_file_bg,
        screen_w,
        screen_h,
    );
    let full_file_label = if is_full_file_active { "Diff" } else { "Full" };
    let ff_text_w = ui_fonts.measure_text_width(full_file_label, false);
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        full_file_label,
        fx + ((fw - ff_text_w) * 0.5).max(4.0),
        fy + (fh - ui_cell_h) * 0.5,
        fw,
        ff_color,
        false,
        screen_w,
        screen_h,
    );

    // Open in editor tab.
    if is_open_hovered {
        push_rounded_rect(
            verts,
            ox,
            oy,
            ox + ow,
            oy + oh,
            4.0,
            circle_uv,
            solid_uv,
            theme.code_review_action_button_hover,
            screen_w,
            screen_h,
        );
    }
    let open_color = if is_open_hovered {
        theme.text_primary
    } else {
        theme.text_secondary
    };
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        akssora_icons::ArrowUpRightIcon::GLYPH,
        ox + (ow - 12.0) * 0.5,
        oy + (oh - ui_cell_h) * 0.5,
        ow,
        open_color,
        false,
        screen_w,
        screen_h,
    );

    // Stage / Unstage.
    let stage_bg = if is_stage_hovered {
        if model.is_staged {
            theme.diff_delete_red_background
        } else {
            theme.diff_add_green_background
        }
    } else {
        theme.code_review_header_button_background
    };
    push_rounded_rect(
        verts,
        sx,
        sy,
        sx + sw,
        sy + sh,
        4.0,
        circle_uv,
        solid_uv,
        stage_bg,
        screen_w,
        screen_h,
    );
    let stage_symbol = if model.is_staged {
        akssora_icons::RemoveIcon::GLYPH
    } else {
        akssora_icons::AddIcon::GLYPH
    };
    let stage_color = if is_stage_hovered {
        if model.is_staged {
            theme.diff_delete_red
        } else {
            theme.diff_add_green
        }
    } else {
        theme.text_primary
    };
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        stage_symbol,
        sx + (sw - 10.0) * 0.5,
        sy + (sh - ui_cell_h) * 0.5,
        sw,
        stage_color,
        false,
        screen_w,
        screen_h,
    );

    // Discard.
    if is_discard_hovered {
        push_rounded_rect(
            verts,
            dx,
            dy,
            dx + dw,
            dy + dh,
            4.0,
            circle_uv,
            solid_uv,
            theme.diff_delete_red_background,
            screen_w,
            screen_h,
        );
    }
    let discard_color = if is_discard_hovered {
        theme.diff_delete_red
    } else {
        theme.text_secondary
    };
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        akssora_icons::ArrowUndoIcon::GLYPH,
        dx + (dw - 12.0) * 0.5,
        dy + (dh - ui_cell_h) * 0.5,
        dw,
        discard_color,
        false,
        screen_w,
        screen_h,
    );
}
