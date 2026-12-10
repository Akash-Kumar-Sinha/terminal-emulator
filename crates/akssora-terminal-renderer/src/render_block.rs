use akssora_terminal_config::{Config, Theme};
use akssora_terminal_ui::{Block, CommandHistoryUi};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_pill_thumb, push_quad};
use crate::vertex::GlyphVertex;

// INFO: Renders terminal buffer cells, bottom-up offsets, active cursor, borders, and pill scrollbar.
#[allow(clippy::too_many_arguments)]
pub fn render_terminal_blocks(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    config: &Config,
    blocks: &[&Block],
    active_pane_id: Option<u64>,
    command_history: Option<&CommandHistoryUi>,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let cell_w = fonts.cell_w;
    let cell_h = fonts.cell_h;
    let ascent = fonts.ascent_px;
    let cursor_blink_visible = !config.cursor_blink
        || ((std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            / 530)
            % 2
            == 0);

    for block in blocks {
        let is_active_pane = if blocks.len() > 1 && active_pane_id.is_some() {
            block.pane_id == active_pane_id
        } else {
            true
        };

        let grid = block.shell.grid();
        let line_count = grid.visible_line_count();
        let cursor = if is_active_pane && block.shell.scroll_offset() == 0 && grid.cursor_visible()
        {
            Some(block.shell.cursor())
        } else {
            None
        };

        let (y_offset, active_count) =
            if block.bottom_up && block.shell.scroll_offset() == 0 && !grid.is_alt_screen() {
                let (crow, _) = block.shell.cursor();
                let active = (crow + 1).max(grid.content_rows()).min(line_count);
                let offset = (line_count.saturating_sub(active)) as f32 * cell_h;
                (offset, active)
            } else {
                (0.0, line_count)
            };

        // Block background (subtle surface variation between active and inactive split panes)
        let pane_bg = if blocks.len() > 1 && !is_active_pane {
            theme.sidebar_background
        } else {
            theme.terminal_panel_background
        };
        push_quad(
            verts,
            block.x,
            block.y,
            block.x + block.width as f32,
            block.y + block.height as f32,
            solid_uv,
            solid_uv,
            pane_bg,
            screen_w,
            screen_h,
        );

        // Subtle borderless active-pane focus indicator pill when multiple panes are open
        if blocks.len() > 1 && is_active_pane {
            crate::quad::push_rounded_rect(
                verts,
                block.x + 2.0,
                block.y + 6.0,
                block.x + 4.5,
                (block.y + 22.0).min(block.y + block.height as f32 - 4.0),
                1.25,
                circle_uv,
                solid_uv,
                theme.accent,
                screen_w,
                screen_h,
            );
        }

        let margin = 2.0;
        let pad_x = margin;
        let pad_y = margin;
        let max_x = block.x + block.width as f32 - pad_x;
        let max_y = block.y + block.height as f32 - pad_y;
        let selection = block.shell.selection();

        // INFO: Render subtle bookmark markers for independent command blocks without divider lines.
        if let (Some(pane_id), Some(history)) = (block.pane_id, command_history) {
            let vis_abs_start = grid.visible_abs_start_row();
            let vis_abs_end = vis_abs_start + active_count;
            for cmd_block in history.blocks_for_pane(pane_id) {
                if cmd_block.start_abs_row > vis_abs_start
                    && cmd_block.start_abs_row < vis_abs_end
                    && cmd_block.bookmarked
                {
                    let rel_row = cmd_block.start_abs_row - vis_abs_start;
                    let sep_y = block.y + pad_y + y_offset + rel_row as f32 * cell_h - 1.0;
                    if sep_y >= block.y && sep_y < max_y {
                        if cmd_block.bookmarked {
                            push_quad(
                                verts,
                                block.x + pad_x,
                                sep_y + 1.0,
                                block.x + pad_x + 2.5,
                                (sep_y + cell_h).min(max_y),
                                solid_uv,
                                solid_uv,
                                theme.accent,
                                screen_w,
                                screen_h,
                            );
                        }
                    }
                }
            }
        }

        // INFO: Single-pass rendering of cell backgrounds, selection, active cursor, and glyphs within block bounds.
        let has_sel = selection.is_some();
        for row_idx in 0..active_count {
            let Some(row) = grid.visible_line(row_idx) else {
                break;
            };
            let y0 = block.y + pad_y + y_offset + row_idx as f32 * cell_h;
            if y0 >= max_y {
                break;
            }
            let y1 = (y0 + cell_h).min(max_y);
            let is_cursor_row = cursor.is_some_and(|(cr, _)| cr == row_idx);

            for (col_idx, cell) in row.iter().enumerate() {
                let x0 = block.x + pad_x + col_idx as f32 * cell_w;
                if x0 >= max_x {
                    break;
                }
                let is_selected =
                    has_sel && selection.is_some_and(|s| s.contains(row_idx, col_idx));
                let bg_opt = if is_selected {
                    Some(theme.selection_background)
                } else if cell.bg != akssora_terminal_config::Color::Default {
                    theme.resolve_bg(cell.bg)
                } else {
                    None
                };
                if let Some(bg) = bg_opt {
                    let x1 = (x0 + cell_w).min(max_x);
                    push_quad(
                        verts, x0, y0, x1, y1, solid_uv, solid_uv, bg, screen_w, screen_h,
                    );
                }

                let is_cursor_cell = is_cursor_row
                    && cursor_blink_visible
                    && cursor.is_some_and(|(_, cc)| cc == col_idx);
                if is_cursor_cell {
                    let cur_pad_y = (cell_h * 0.1).clamp(1.0, 2.5);
                    let cur_y0 = y0 + cur_pad_y;
                    let cur_y1 = (y0 + cell_h - cur_pad_y).min(max_y);
                    match config.cursor_style.as_str() {
                        "Beam" => {
                            let cur_x1 = (x0 + 2.0).min(max_x);
                            if cur_y0 < max_y && cur_x1 > x0 && cur_y1 > cur_y0 {
                                push_quad(
                                    verts,
                                    x0,
                                    cur_y0,
                                    cur_x1,
                                    cur_y1,
                                    solid_uv,
                                    solid_uv,
                                    theme.cursor,
                                    screen_w,
                                    screen_h,
                                );
                            }
                        }
                        "Underline" => {
                            let cur_x1 = (x0 + cell_w).min(max_x);
                            let uy0 = (cur_y1 - 2.0).max(cur_y0);
                            if uy0 < max_y && cur_x1 > x0 && cur_y1 > uy0 {
                                push_quad(
                                    verts,
                                    x0,
                                    uy0,
                                    cur_x1,
                                    cur_y1,
                                    solid_uv,
                                    solid_uv,
                                    theme.cursor,
                                    screen_w,
                                    screen_h,
                                );
                            }
                        }
                        _ => {
                            let cur_w = (cell_w - 1.5).max(2.0);
                            let cur_x1 = (x0 + cur_w).min(max_x);
                            if cur_y0 < max_y && cur_x1 > x0 && cur_y1 > cur_y0 {
                                push_quad(
                                    verts,
                                    x0,
                                    cur_y0,
                                    cur_x1,
                                    cur_y1,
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

                if cell.is_wide_continuation() || cell.ch == ' ' || cell.ch == '\0' {
                    continue;
                }
                let Some(info) = renderer.glyph(queue, fonts, cell.ch, false, cell.italic) else {
                    continue;
                };
                let fg = if is_cursor_cell && config.cursor_style == "Block" {
                    theme.cursor_foreground
                } else if is_selected {
                    theme.foreground
                } else {
                    theme.resolve_fg(cell.fg, cell.bold)
                };
                let gx0 = x0 + info.bearing_left;
                let gy0 = y0 + ascent + info.bearing_top;
                if gx0 < max_x && gy0 < max_y {
                    push_quad(
                        verts,
                        gx0,
                        gy0,
                        (gx0 + info.width).min(max_x),
                        (gy0 + info.height).min(max_y),
                        info.uv_min,
                        info.uv_max,
                        fg,
                        screen_w,
                        screen_h,
                    );
                }
            }
        }

        // Scrollbar
        let total_lines = grid.scrollback_len() + grid.rows();
        let visible_lines = grid.rows();
        let scroll_offset = grid.scroll_offset() as f32;
        let mut sb_ui = block.scrollbar.clone();
        sb_ui.update_geometry(block.x, block.y, block.width as f32, block.height as f32);
        if let Some((sx, sy, sw, sh)) = sb_ui.thumb_rect(total_lines, visible_lines, scroll_offset)
        {
            let track_col = sb_ui.track_color(theme);
            if track_col[3] > 0.0 {
                push_quad(
                    verts,
                    sx,
                    sb_ui.y,
                    sx + sw,
                    sb_ui.y + sb_ui.height,
                    solid_uv,
                    solid_uv,
                    track_col,
                    screen_w,
                    screen_h,
                );
            }

            let thumb_col = sb_ui.thumb_color(theme);
            push_pill_thumb(
                verts, sx, sy, sw, sh, circle_uv, solid_uv, thumb_col, screen_w, screen_h,
            );
        }
    }
}

// INFO: Renders borderless translucent drop indicator preview quad when dragging a terminal pane.
pub fn render_drop_indicator(
    verts: &mut Vec<GlyphVertex>,
    rect: (f32, f32, f32, f32),
    theme: &Theme,
    solid_uv: [f32; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let (x, y, w, h) = rect;
    if w <= 8.0 || h <= 8.0 {
        return;
    }
    let fill_color = [theme.accent[0], theme.accent[1], theme.accent[2], 0.16];
    let circle_uv = [[0.0, 0.0], [0.0, 0.0]];
    crate::quad::push_rounded_rect(
        verts,
        x + 4.0,
        y + 4.0,
        x + w - 4.0,
        y + h - 4.0,
        6.0,
        circle_uv,
        solid_uv,
        fill_color,
        screen_w,
        screen_h,
    );
    // Subtle centered target pill
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let pill_col = [theme.accent[0], theme.accent[1], theme.accent[2], 0.45];
    crate::quad::push_rounded_rect(
        verts,
        cx - 18.0,
        cy - 3.0,
        cx + 18.0,
        cy + 3.0,
        3.0,
        circle_uv,
        solid_uv,
        pill_col,
        screen_w,
        screen_h,
    );
}
