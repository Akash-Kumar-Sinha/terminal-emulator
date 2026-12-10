use akssora_editor::{Document, VimMode};
use akssora_git::{DiffLineType, FileDiff};
use akssora_terminal_config::Theme;
use akssora_terminal_ui::{CodeReviewAction, CodeReviewLayout, CodeReviewModel};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::push_quad;
use crate::render_editor::source::GUTTER_WIDTH as EDITOR_GUTTER_WIDTH;
use crate::render_editor::source::cursor::render_editor_cursor;
use crate::render_editor::source::gutter::render_line_number;
use crate::vertex::GlyphVertex;

// INFO: Renders the card body using the live editor document for editing, with a git-native gutter and diff line tints.
#[allow(clippy::too_many_arguments)]
pub fn render_card_body(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    ui_fonts: &FontManager,
    theme: &Theme,
    model: &CodeReviewModel,
    file: &FileDiff,
    file_idx: usize,
    card_doc: Option<&Document>,
    _hovered_action: Option<&CodeReviewAction>,
    _hovered_gutter: Option<(usize, Option<akssora_editor::GutterActionKind>)>,
    cx: f32,
    cy: f32,
    cw: f32,
    ch: f32,
    header_y: f32,
    header_h: f32,
    clip_top: f32,
    clip_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let body_top = (header_y + header_h).max(clip_top);
    let body_bot = (cy + ch).min(clip_top + clip_h);
    let body_h = (body_bot - body_top).max(0.0);
    if body_h <= 0.0 {
        return;
    }

    // INFO: Small render buffer that keeps scrolling smooth without drawing the entire diff.
    const BUFFER_PX: f32 = 200.0;
    let render_min_y = (clip_top - BUFFER_PX).max(0.0);
    let render_max_y = clip_top + clip_h + BUFFER_PX;

    let cell_w = fonts.cell_w;
    let cell_h = fonts.cell_h;
    let ui_cell_h = ui_fonts.cell_h;
    let line_h = CodeReviewLayout::DIFF_LINE_HEIGHT;
    let is_full_file = model.is_full_file(&file.path);
    let gutter_w = if is_full_file {
        EDITOR_GUTTER_WIDTH
    } else {
        CodeReviewLayout::DIFF_GUTTER_WIDTH
    };

    let full_path = model.repo_root.join(&file.path);
    let is_active_editing_file = model.active_file_idx == Some(file_idx)
        || model.active_editing_file.as_ref() == Some(&full_path);

    push_quad(
        verts,
        cx,
        body_top,
        cx + gutter_w,
        body_bot,
        solid_uv,
        solid_uv,
        theme.sidebar_background,
        screen_w,
        screen_h,
    );
    let text_x = if is_full_file {
        CodeReviewLayout::full_file_text_x(cx)
    } else {
        CodeReviewLayout::diff_text_x(cx)
    };
    let max_text_w = (cw - gutter_w - 16.0).max(0.0);

    // ── Mode A: Full file editing view with inline Git decorations ───────────
    if is_full_file {
        let Some(doc) = card_doc else {
            render_empty_state(
                renderer,
                queue,
                ui_fonts,
                theme,
                "File content unavailable",
                cx,
                body_top,
                cw,
                body_h,
                verts,
                screen_w,
                screen_h,
            );
            return;
        };

        let line_count = doc.buffer.line_count();
        let start_y = cy + header_h + 8.0;

        let first_row = ((render_min_y - start_y).max(0.0) / line_h).floor() as usize;
        let last_row =
            (((render_max_y - start_y).max(0.0) / line_h).ceil() as usize).min(line_count);

        let selection_range = doc.selection_range();

        doc.with_git_line_statuses(|git_statuses| {
            for row in first_row..last_row {
                let line_y = start_y + row as f32 * line_h;
                if line_y + line_h <= body_top || line_y >= body_bot {
                    continue;
                }

                let is_hovered_line =
                    model.hovered_gutter.map(|h| (h.file_idx, h.row)) == Some((file_idx, row));
                if is_hovered_line {
                    push_quad(
                        verts,
                        cx,
                        line_y,
                        cx + cw,
                        line_y + line_h,
                        solid_uv,
                        solid_uv,
                        theme.hover_background,
                        screen_w,
                        screen_h,
                    );
                } else if is_active_editing_file && doc.cursor.0 == row {
                    push_quad(
                        verts,
                        cx + gutter_w,
                        line_y,
                        cx + cw,
                        line_y + line_h,
                        solid_uv,
                        solid_uv,
                        theme.current_line_background,
                        screen_w,
                        screen_h,
                    );
                }

                render_line_number(
                    renderer,
                    queue,
                    fonts,
                    verts,
                    row,
                    doc.cursor.0,
                    doc.line_number_mode,
                    cx,
                    line_y + (line_h - cell_h) * 0.5,
                    gutter_w,
                    theme,
                    screen_w,
                    screen_h,
                );

                if let Some(git_status) = git_statuses.get(row) {
                    crate::render_editor::source::gutter::render_git_gutter_indicator(
                        renderer, queue, fonts, verts, git_status, false, false, row, None, cx, cw,
                        line_y, gutter_w, 0.0, line_h, theme, solid_uv, circle_uv, screen_w,
                        screen_h,
                    );
                }

                if let Some(((s_row, s_col), (e_row, e_col))) = selection_range
                    && row >= s_row
                    && row <= e_row
                {
                    let line_len = doc.buffer.line_len(row);
                    let col_start = if row == s_row { s_col } else { 0 };
                    let col_end = if row == e_row { e_col } else { line_len + 1 };
                    if col_end > col_start {
                        let sel_x = text_x + col_start as f32 * cell_w;
                        let sel_w = ((col_end - col_start) as f32 * cell_w)
                            .min((text_x + max_text_w - sel_x).max(0.0));
                        if sel_w > 0.0 {
                            push_quad(
                                verts,
                                sel_x,
                                line_y,
                                sel_x + sel_w,
                                line_y + line_h,
                                solid_uv,
                                solid_uv,
                                theme.selection_background,
                                screen_w,
                                screen_h,
                            );
                        }
                    }
                }

                if let Some(line_content) = doc.buffer.get_line(row) {
                    let clean = line_content.trim_end_matches(['\r', '\n']);
                    if !clean.is_empty() {
                        renderer.render_text(
                            queue,
                            fonts,
                            verts,
                            clean,
                            text_x,
                            line_y + (line_h - cell_h) * 0.5,
                            max_text_w,
                            theme.foreground,
                            false,
                            screen_w,
                            screen_h,
                        );
                    }
                }

                if is_active_editing_file && doc.cursor.0 == row {
                    let is_block = doc.vim_enabled && doc.vim.mode == VimMode::Normal;
                    render_editor_cursor(
                        verts,
                        row,
                        doc.cursor.1,
                        0,
                        line_count,
                        is_block,
                        text_x,
                        line_y,
                        max_text_w,
                        cell_w,
                        cell_h,
                        line_h,
                        theme,
                        solid_uv,
                        screen_w,
                        screen_h,
                    );
                }
            }
        });
        return;
    }

    // ── Mode B: Git diff view with dual line numbers and change signs ────────
    if file.is_binary {
        render_empty_state(
            renderer,
            queue,
            ui_fonts,
            theme,
            "Binary file · preview unavailable",
            cx,
            body_top,
            cw,
            body_h,
            verts,
            screen_w,
            screen_h,
        );
        return;
    }

    if file.hunks.is_empty() {
        render_empty_state(
            renderer,
            queue,
            ui_fonts,
            theme,
            "No textual changes to display",
            cx,
            body_top,
            cw,
            body_h,
            verts,
            screen_w,
            screen_h,
        );
        return;
    }

    let hunk_header_h = CodeReviewLayout::UNMODIFIED_LINES_HEIGHT;
    let mut cur_y = cy + header_h + 8.0;

    for hunk in &file.hunks {
        let hunk_start_y = cur_y;
        let can_top = hunk.can_expand_top();
        let can_bot = hunk.can_expand_bottom(file.line_count);

        let top_bar_y = cur_y;
        cur_y += hunk_header_h;

        let lines_start_y = cur_y;
        cur_y += hunk.lines.len() as f32 * line_h;
        let hunk_end_y = cur_y;

        if hunk_end_y < render_min_y || hunk_start_y > render_max_y {
            continue;
        }

        // A. Hunk header strip with range information and context expanders.
        if top_bar_y + hunk_header_h > body_top && top_bar_y < body_bot {
            let bar_y0 = top_bar_y.max(body_top);
            let bar_y1 = (top_bar_y + hunk_header_h).min(body_bot);

            push_quad(
                verts,
                cx,
                bar_y0,
                cx + cw,
                bar_y1,
                solid_uv,
                solid_uv,
                theme.code_review_accordion_trigger_background,
                screen_w,
                screen_h,
            );
            push_quad(
                verts,
                cx,
                bar_y0,
                cx + 2.0,
                bar_y1,
                solid_uv,
                solid_uv,
                theme.accent_subtle,
                screen_w,
                screen_h,
            );
            if top_bar_y >= body_top && top_bar_y + ui_cell_h <= body_bot {
                let bar_text_y = top_bar_y + (hunk_header_h - ui_cell_h) * 0.5;
                let hunk_label = format_hunk_label(hunk);
                renderer.render_text(
                    queue,
                    ui_fonts,
                    verts,
                    &hunk_label,
                    cx + 12.0,
                    bar_text_y,
                    (cw - 80.0).max(40.0),
                    theme.diff_unmodified_banner_foreground,
                    false,
                    screen_w,
                    screen_h,
                );

                if can_top {
                    let btn_x = cx + cw - 48.0;
                    renderer.render_text(
                        queue,
                        ui_fonts,
                        verts,
                        akssora_icons::ChevronUpIcon::GLYPH_LARGE,
                        btn_x + 4.0,
                        bar_text_y,
                        20.0,
                        theme.text_secondary,
                        false,
                        screen_w,
                        screen_h,
                    );
                }

                if can_bot {
                    let btn_x = cx + cw - 24.0;
                    renderer.render_text(
                        queue,
                        ui_fonts,
                        verts,
                        akssora_icons::ChevronDownIcon::GLYPH_LARGE,
                        btn_x + 4.0,
                        bar_text_y,
                        20.0,
                        theme.text_secondary,
                        false,
                        screen_w,
                        screen_h,
                    );
                }
            }
        }

        // B. Virtualized diff lines.
        let first_line = ((render_min_y - lines_start_y).max(0.0) / line_h).floor() as usize;
        let last_line = (((render_max_y - lines_start_y).max(0.0) / line_h).ceil() as usize)
            .min(hunk.lines.len());

        let doc_selection = card_doc.and_then(|d| d.selection_range());

        let is_split_diff = model.diff_mode == akssora_terminal_ui::DiffViewMode::Split;
        let half_w = (cw * 0.5).floor();
        let split_gutter_w = 54.0;

        for line_idx in first_line..last_line {
            let diff_line = &hunk.lines[line_idx];
            let line_y = lines_start_y + line_idx as f32 * line_h;
            if line_y + line_h <= body_top || line_y >= body_bot {
                continue;
            }

            let text_y = line_y + (line_h - cell_h) * 0.5;
            let logical_row_opt = diff_line.new_line_num.map(|n| n.saturating_sub(1));
            let target_row_opt = diff_line
                .new_line_num
                .or(diff_line.old_line_num)
                .map(|n| n.saturating_sub(1));
            let is_del = diff_line.line_type == DiffLineType::Delete;
            let is_hovered_line = target_row_opt
                .map(|r| {
                    model
                        .hovered_gutter
                        .map(|h| (h.file_idx, h.row, h.is_deletion))
                        == Some((file_idx, r, is_del))
                })
                .unwrap_or(false);

            let is_active_line = is_active_editing_file
                && card_doc
                    .map(|d| {
                        if is_del {
                            diff_line.old_line_num.map(|n| n.saturating_sub(1)) == Some(d.cursor.0)
                        } else {
                            logical_row_opt == Some(d.cursor.0)
                        }
                    })
                    .unwrap_or(false);

            if is_split_diff {
                let left_x = cx;
                let right_x = cx + half_w;
                let left_text_x = left_x + split_gutter_w + 8.0;
                let right_text_x = right_x + split_gutter_w + 8.0;
                let col_text_w = (half_w - split_gutter_w - 16.0).max(20.0);

                // Left pane background (Old) & Right pane background (New)
                match diff_line.line_type {
                    DiffLineType::Delete => {
                        push_quad(
                            verts,
                            left_x,
                            line_y,
                            left_x + half_w,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.diff_delete_red_background,
                            screen_w,
                            screen_h,
                        );
                        push_quad(
                            verts,
                            left_x,
                            line_y,
                            left_x + 2.5,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.diff_delete_red,
                            screen_w,
                            screen_h,
                        );
                        push_quad(
                            verts,
                            right_x,
                            line_y,
                            cx + cw,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.sidebar_background,
                            screen_w,
                            screen_h,
                        );
                    }
                    DiffLineType::Add => {
                        push_quad(
                            verts,
                            left_x,
                            line_y,
                            left_x + half_w,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.sidebar_background,
                            screen_w,
                            screen_h,
                        );
                        push_quad(
                            verts,
                            right_x,
                            line_y,
                            cx + cw,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.diff_add_green_background,
                            screen_w,
                            screen_h,
                        );
                        push_quad(
                            verts,
                            right_x,
                            line_y,
                            right_x + 2.5,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.diff_add_green,
                            screen_w,
                            screen_h,
                        );
                    }
                    DiffLineType::Context => {
                        push_quad(
                            verts,
                            right_x,
                            line_y,
                            cx + cw,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.session_background,
                            screen_w,
                            screen_h,
                        );
                    }
                }

                let raw_text = if let Some(curr_row) = logical_row_opt
                    && let Some(doc) = card_doc
                    && let Some(l) = doc.buffer.get_line(curr_row)
                {
                    l.trim_end_matches(['\r', '\n']).to_string()
                } else {
                    diff_line.content.trim_end_matches(['\r', '\n']).to_string()
                };
                let display_text = if model.show_whitespace {
                    raw_text.replace(' ', "·").replace('\t', "→   ")
                } else {
                    raw_text
                };
                let scroll_chars = (model.diff_scroll_x / cell_w).floor().max(0.0) as usize;
                let visible_text: String = display_text.chars().skip(scroll_chars).collect();

                // Left side (Old): Context or Delete
                if diff_line.line_type != DiffLineType::Add {
                    render_right_aligned_number(
                        renderer,
                        queue,
                        fonts,
                        verts,
                        diff_line.old_line_num,
                        left_x + 6.0,
                        split_gutter_w - 10.0,
                        text_y,
                        if diff_line.line_type == DiffLineType::Delete {
                            theme.diff_delete_red
                        } else {
                            theme.diff_gutter_line_number
                        },
                        screen_w,
                        screen_h,
                    );
                    if !visible_text.is_empty() {
                        renderer.render_text(
                            queue,
                            fonts,
                            verts,
                            &visible_text,
                            left_text_x,
                            text_y,
                            col_text_w,
                            theme.foreground,
                            false,
                            screen_w,
                            screen_h,
                        );
                    }
                }

                // Right side (New): Context or Add
                if diff_line.line_type != DiffLineType::Delete {
                    render_right_aligned_number(
                        renderer,
                        queue,
                        fonts,
                        verts,
                        diff_line.new_line_num,
                        right_x + 6.0,
                        split_gutter_w - 10.0,
                        text_y,
                        if diff_line.line_type == DiffLineType::Add {
                            theme.diff_add_green
                        } else {
                            theme.diff_gutter_line_number
                        },
                        screen_w,
                        screen_h,
                    );
                    if !visible_text.is_empty() {
                        renderer.render_text(
                            queue,
                            fonts,
                            verts,
                            &visible_text,
                            right_text_x,
                            text_y,
                            col_text_w,
                            theme.foreground,
                            false,
                            screen_w,
                            screen_h,
                        );
                    }
                }
                continue;
            }

            // A. Row tint, hover, and current-line highlight (background layer).
            let (row_bg, row_accent) = match diff_line.line_type {
                DiffLineType::Add => (
                    Some(theme.diff_add_green_background),
                    Some(theme.diff_add_green),
                ),
                DiffLineType::Delete => (
                    Some(theme.diff_delete_red_background),
                    Some(theme.diff_delete_red),
                ),
                DiffLineType::Context => (None, None),
            };

            if let Some(bg) = row_bg {
                push_quad(
                    verts,
                    cx,
                    line_y,
                    cx + cw,
                    line_y + line_h,
                    solid_uv,
                    solid_uv,
                    bg,
                    screen_w,
                    screen_h,
                );
            }

            if is_hovered_line {
                push_quad(
                    verts,
                    cx,
                    line_y,
                    cx + cw,
                    line_y + line_h,
                    solid_uv,
                    solid_uv,
                    theme.hover_background,
                    screen_w,
                    screen_h,
                );
            } else if is_active_line {
                push_quad(
                    verts,
                    cx + gutter_w,
                    line_y,
                    cx + cw,
                    line_y + line_h,
                    solid_uv,
                    solid_uv,
                    theme.current_line_background,
                    screen_w,
                    screen_h,
                );
            }

            if let Some(accent) = row_accent {
                push_quad(
                    verts,
                    cx,
                    line_y,
                    cx + 2.5,
                    line_y + line_h,
                    solid_uv,
                    solid_uv,
                    accent,
                    screen_w,
                    screen_h,
                );
            }

            // B. Diff gutter: sign column plus old/new line number columns.
            let sign = match diff_line.line_type {
                DiffLineType::Add => "+",
                DiffLineType::Delete => "-",
                DiffLineType::Context => " ",
            };
            let sign_color = match diff_line.line_type {
                DiffLineType::Add => theme.diff_add_green,
                DiffLineType::Delete => theme.diff_delete_red,
                DiffLineType::Context => theme.text_muted,
            };
            renderer.render_text(
                queue,
                fonts,
                verts,
                sign,
                cx + 6.0,
                text_y,
                CodeReviewLayout::DIFF_SIGN_WIDTH,
                sign_color,
                false,
                screen_w,
                screen_h,
            );

            let (old_num, new_num, num_color) = match diff_line.line_type {
                DiffLineType::Add => (
                    None,
                    diff_line.new_line_num,
                    if is_active_line {
                        theme.text_primary
                    } else {
                        theme.diff_add_green
                    },
                ),
                DiffLineType::Delete => (
                    diff_line.old_line_num,
                    None,
                    if is_active_line {
                        theme.text_primary
                    } else {
                        theme.diff_delete_red
                    },
                ),
                DiffLineType::Context => (
                    diff_line.old_line_num,
                    diff_line.new_line_num,
                    if is_active_line {
                        theme.text_primary
                    } else {
                        theme.diff_gutter_line_number
                    },
                ),
            };

            render_right_aligned_number(
                renderer,
                queue,
                fonts,
                verts,
                old_num,
                CodeReviewLayout::diff_old_num_x(cx),
                CodeReviewLayout::DIFF_OLD_NUM_WIDTH,
                text_y,
                num_color,
                screen_w,
                screen_h,
            );
            render_right_aligned_number(
                renderer,
                queue,
                fonts,
                verts,
                new_num,
                CodeReviewLayout::diff_new_num_x(cx),
                CodeReviewLayout::DIFF_NEW_NUM_WIDTH,
                text_y,
                num_color,
                screen_w,
                screen_h,
            );

            // Gutter column separators.
            // C. Selection highlight for the active editor.
            if is_active_editing_file
                && let Some(((s_row, s_col), (e_row, e_col))) = doc_selection
                && let Some(row) = logical_row_opt
                && row >= s_row
                && row <= e_row
            {
                let line_len = card_doc.map(|d| d.buffer.line_len(row)).unwrap_or(0);
                let col_start = if row == s_row { s_col } else { 0 };
                let col_end = if row == e_row { e_col } else { line_len + 1 };
                if col_end > col_start {
                    let sel_x = text_x + col_start as f32 * cell_w;
                    let sel_w = ((col_end - col_start) as f32 * cell_w)
                        .min((text_x + max_text_w - sel_x).max(0.0));
                    if sel_w > 0.0 {
                        push_quad(
                            verts,
                            sel_x,
                            line_y,
                            sel_x + sel_w,
                            line_y + line_h,
                            solid_uv,
                            solid_uv,
                            theme.selection_background,
                            screen_w,
                            screen_h,
                        );
                    }
                }
            }

            // D. Text: prefer the live editor buffer for editable lines so edits appear instantly.
            let raw_text = if let Some(curr_row) = logical_row_opt
                && let Some(doc) = card_doc
                && let Some(l) = doc.buffer.get_line(curr_row)
            {
                l.trim_end_matches(['\r', '\n']).to_string()
            } else {
                diff_line.content.trim_end_matches(['\r', '\n']).to_string()
            };

            let display_text = if model.show_whitespace {
                raw_text.replace(' ', "·").replace('\t', "→   ")
            } else {
                raw_text.clone()
            };

            let scroll_chars = (model.diff_scroll_x / cell_w).floor().max(0.0) as usize;
            let visible_text: String = display_text.chars().skip(scroll_chars).collect();

            if !visible_text.is_empty() {
                renderer.render_text(
                    queue,
                    fonts,
                    verts,
                    &visible_text,
                    text_x,
                    text_y,
                    max_text_w,
                    theme.foreground,
                    false,
                    screen_w,
                    screen_h,
                );
            }

            // Inline review comments & active comment input for this line
            let line_num = diff_line
                .new_line_num
                .or(diff_line.old_line_num)
                .unwrap_or(line_idx + 1);
            let line_comments = model.comments_for_file_and_line(&file.path, line_num);
            if !line_comments.is_empty() {
                let mut cy_off = line_y + line_h;
                for c in line_comments {
                    if cy_off + 24.0 <= body_bot {
                        let bg = if c.resolved {
                            theme.session_background
                        } else {
                            theme.accent_subtle
                        };
                        crate::quad::push_rounded_rect(
                            verts,
                            text_x,
                            cy_off,
                            cx + cw - 16.0,
                            cy_off + 22.0,
                            4.0,
                            circle_uv,
                            solid_uv,
                            bg,
                            screen_w,
                            screen_h,
                        );
                        let tag = if c.resolved { "[Resolved]" } else { "[Open]" };
                        let msg = format!("{} {}: {}", tag, c.author, c.body);
                        renderer.render_text(
                            queue,
                            ui_fonts,
                            verts,
                            &msg,
                            text_x + 8.0,
                            cy_off + 3.0,
                            max_text_w - 16.0,
                            if c.resolved {
                                theme.text_muted
                            } else {
                                theme.text_primary
                            },
                            false,
                            screen_w,
                            screen_h,
                        );
                    }
                    cy_off += 24.0;
                }
            }
            if let Some((cf_idx, cl_idx, ref draft)) = model.active_comment_input
                && cf_idx == file_idx
                && cl_idx == line_idx
                && line_y + line_h + 24.0 <= body_bot
            {
                let iy = line_y + line_h;
                crate::quad::push_rounded_rect(
                    verts,
                    text_x,
                    iy,
                    cx + cw - 16.0,
                    iy + 24.0,
                    4.0,
                    circle_uv,
                    solid_uv,
                    theme.search_bar_background,
                    screen_w,
                    screen_h,
                );
                let prompt = if draft.is_empty() {
                    "Add comment (Enter to submit, Esc to cancel)...".to_string()
                } else {
                    format!("{draft}_")
                };
                renderer.render_text(
                    queue,
                    ui_fonts,
                    verts,
                    &prompt,
                    text_x + 8.0,
                    iy + 4.0,
                    max_text_w - 16.0,
                    if draft.is_empty() {
                        theme.text_muted
                    } else {
                        theme.text_primary
                    },
                    false,
                    screen_w,
                    screen_h,
                );
            }

            // E. Live editor cursor.
            if is_active_editing_file
                && let Some(doc) = card_doc
                && logical_row_opt == Some(doc.cursor.0)
            {
                let cursor_col = doc.cursor.1;
                let cursor_x = text_x + cursor_col as f32 * cell_w;
                if cursor_x >= text_x && cursor_x < cx + cw - 16.0 {
                    let is_block = doc.vim_enabled && doc.vim.mode == VimMode::Normal;
                    let cursor_w = if is_block {
                        (cell_w - 1.5).max(2.0)
                    } else {
                        2.0
                    };
                    let cur_pad_y = (cell_h * 0.1).clamp(1.0, 2.5);
                    let cy_cursor = line_y + (line_h - cell_h) * 0.5;
                    push_quad(
                        verts,
                        cursor_x,
                        cy_cursor + cur_pad_y,
                        cursor_x + cursor_w,
                        cy_cursor + cell_h - cur_pad_y,
                        solid_uv,
                        solid_uv,
                        theme.cursor,
                        screen_w,
                        screen_h,
                    );
                }
            }
        }
    }
}

// INFO: Formats a hunk header into a clean range label without raw diff punctuation noise.
fn format_hunk_label(hunk: &akssora_git::DiffHunk) -> String {
    let old_range = if hunk.old_lines <= 1 {
        format!("{}", hunk.old_start.max(1))
    } else {
        format!("{},{}", hunk.old_start.max(1), hunk.old_lines)
    };
    let new_range = if hunk.new_lines <= 1 {
        format!("{}", hunk.new_start.max(1))
    } else {
        format!("{},{}", hunk.new_start.max(1), hunk.new_lines)
    };
    let changes = hunk
        .lines
        .iter()
        .filter(|line| line.line_type != DiffLineType::Context)
        .count();
    format!("@@ -{old_range} +{new_range} @@   {changes} changed lines")
}

// INFO: Renders a right-aligned line number inside a fixed gutter column.
#[allow(clippy::too_many_arguments)]
fn render_right_aligned_number(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    verts: &mut Vec<GlyphVertex>,
    number: Option<usize>,
    col_x: f32,
    col_w: f32,
    y: f32,
    color: [f32; 4],
    screen_w: f32,
    screen_h: f32,
) {
    let Some(number) = number else {
        return;
    };
    let text = number.to_string();
    let text_w = text.len() as f32 * fonts.cell_w;
    let x = col_x + (col_w - text_w).max(0.0);
    renderer.render_text(
        queue,
        fonts,
        verts,
        &text,
        x,
        y,
        col_w + 2.0,
        color,
        false,
        screen_w,
        screen_h,
    );
}

// INFO: Renders a centered informational message inside a card body.
#[allow(clippy::too_many_arguments)]
fn render_empty_state(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    ui_fonts: &FontManager,
    theme: &Theme,
    message: &str,
    cx: f32,
    body_top: f32,
    cw: f32,
    body_h: f32,
    verts: &mut Vec<GlyphVertex>,
    screen_w: f32,
    screen_h: f32,
) {
    let message_w = message.chars().count() as f32 * ui_fonts.cell_w;
    let x = cx + ((cw - message_w) * 0.5).max(16.0);
    let y = body_top + (body_h - ui_fonts.cell_h) * 0.5;
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        message,
        x,
        y,
        (cw - 32.0).max(40.0),
        theme.text_muted,
        false,
        screen_w,
        screen_h,
    );
}
