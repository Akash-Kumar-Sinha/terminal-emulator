use akssora_terminal_config::{InteractionState, Theme};
use akssora_terminal_ui::{CommandHistoryUi, SurfaceSpec, TactileButtonStyle};

use crate::font::{FontManager, PALETTE_FONT_SIZE, TOOLTIP_FONT_SIZE};
use crate::glyph::GlyphRenderer;
use crate::icon_sink::VertexIconSink;
use crate::quad::{push_quad, push_rounded_rect};
use crate::render_primitives::{render_surface, render_tactile_button};
use crate::vertex::GlyphVertex;

// INFO: Renders the structured command history overlay with search, bookmarks, output preview, and replay/export actions.
#[allow(clippy::too_many_arguments)]
pub fn render_command_history_overlay(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    ui_fonts: &FontManager,
    theme: &Theme,
    history: &CommandHistoryUi,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
    top_h: f32,
) {
    if !history.is_open {
        return;
    }

    let filtered = history.filtered_indices();
    let (ox, oy, ow, oh) = CommandHistoryUi::overlay_rect(screen_w, top_h, filtered.len());

    let mut palette_fonts = ui_fonts.clone();
    palette_fonts.set_size(PALETTE_FONT_SIZE);
    let mut small_fonts = ui_fonts.clone();
    small_fonts.set_size(TOOLTIP_FONT_SIZE);

    // 1 & 2. Obsidian surface with crisp 1px Orthogonal Edge border
    let surface = SurfaceSpec::obsidian_modal(ox, oy, ow, oh);
    render_surface(verts, &surface, solid_uv, circle_uv, screen_w, screen_h);

    // 3. Search input row
    let input_h = CommandHistoryUi::INPUT_HEIGHT;
    {
        let mut sink = VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        akssora_icons::SearchIcon::draw(
            &mut sink,
            ox + 18.0,
            oy + input_h * 0.5,
            1.2,
            theme.text_secondary,
        );
    }

    let (bx, by, bw, bh) = CommandHistoryUi::bookmarks_filter_rect(ox, oy, ow);
    let filter_bg = if history.bookmarks_only {
        theme.session_selected_background
    } else {
        theme.search_bar_background
    };
    push_rounded_rect(
        verts,
        bx,
        by,
        bx + bw,
        by + bh,
        4.0,
        circle_uv,
        solid_uv,
        filter_bg,
        screen_w,
        screen_h,
    );
    let filter_label = if history.bookmarks_only {
        "* Bookmarked"
    } else {
        "All Commands"
    };
    renderer.render_text(
        queue,
        &small_fonts,
        verts,
        filter_label,
        bx + 8.0,
        by + (bh - small_fonts.cell_h) * 0.5,
        bw - 16.0,
        if history.bookmarks_only {
            theme.text_primary
        } else {
            theme.text_secondary
        },
        false,
        screen_w,
        screen_h,
    );

    let query_text = if history.query.is_empty() {
        "Search command history & outputs...".to_string()
    } else {
        format!("{}_", history.query)
    };
    let query_col = if history.query.is_empty() {
        theme.text_secondary
    } else {
        theme.text_primary
    };
    renderer.render_text(
        queue,
        &palette_fonts,
        verts,
        &query_text,
        ox + 34.0,
        oy + (input_h - palette_fonts.cell_h) * 0.5,
        (bx - ox - 44.0).max(40.0),
        query_col,
        false,
        screen_w,
        screen_h,
    );

    // 4. Command block list
    let list_y = oy + input_h + 4.0;
    let item_h = CommandHistoryUi::ITEM_HEIGHT;
    let visible_rows = filtered.len().clamp(1, CommandHistoryUi::MAX_VISIBLE_ITEMS);

    if filtered.is_empty() {
        let msg = if history.blocks.is_empty() {
            "No commands recorded yet — run a command in the terminal"
        } else {
            "No matching command blocks"
        };
        renderer.render_text(
            queue,
            &palette_fonts,
            verts,
            msg,
            ox + 16.0,
            list_y + (item_h - palette_fonts.cell_h) * 0.5,
            ow - 32.0,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
    } else {
        let end = (history.scroll_offset + CommandHistoryUi::MAX_VISIBLE_ITEMS).min(filtered.len());
        for (vis_idx, &block_idx) in filtered[history.scroll_offset..end].iter().enumerate() {
            let actual_idx = history.scroll_offset + vis_idx;
            let block = &history.blocks[block_idx];
            let ry = list_y + vis_idx as f32 * item_h;
            let is_selected = actual_idx == history.selected_index;

            if is_selected {
                push_rounded_rect(
                    verts,
                    ox + 6.0,
                    ry + 1.0,
                    ox + ow - 6.0,
                    ry + item_h - 1.0,
                    4.0,
                    circle_uv,
                    solid_uv,
                    theme.session_selected_background,
                    screen_w,
                    screen_h,
                );
            }

            // Left accent stripe for bookmarked or selected block
            if block.bookmarked {
                push_quad(
                    verts,
                    ox + 8.0,
                    ry + 6.0,
                    ox + 10.5,
                    ry + item_h - 6.0,
                    solid_uv,
                    solid_uv,
                    theme.accent,
                    screen_w,
                    screen_h,
                );
            }

            // Action buttons on right: [Bookmark] [Replay] [Export] using native vector icons
            let btn_w = CommandHistoryUi::ACTION_BTN_W;
            let btn_h = 22.0;
            let btn_y = ry + (item_h - btn_h) * 0.5;
            let right_edge = ox + ow - 10.0;
            let export_x = right_edge - btn_w;
            let replay_x = export_x - btn_w - 4.0;
            let bookmark_x = replay_x - btn_w - 4.0;

            for (kind, bx_pos, active) in [
                (0u8, bookmark_x, block.bookmarked),
                (1u8, replay_x, false),
                (2u8, export_x, false),
            ] {
                let state = if active {
                    InteractionState::Selected
                } else {
                    InteractionState::Normal
                };
                let style = TactileButtonStyle::resolve(state, theme.accent);
                render_tactile_button(
                    verts, bx_pos, btn_y, btn_w, btn_h, &style, solid_uv, circle_uv, screen_w,
                    screen_h,
                );
                let icon_col = if active {
                    theme.accent
                } else {
                    theme.text_secondary
                };
                let mut sink = VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
                let icx = bx_pos + btn_w * 0.5;
                let icy = btn_y + btn_h * 0.5;
                match kind {
                    0 => {
                        if active {
                            akssora_icons::CheckmarkIcon::draw(&mut sink, icx, icy, 1.3, icon_col);
                        } else {
                            akssora_icons::AddIcon::draw(&mut sink, icx, icy, 1.2, icon_col);
                        }
                    }
                    1 => akssora_icons::ArrowRightIcon::draw(&mut sink, icx, icy, 1.2, icon_col),
                    _ => akssora_icons::ArrowUpRightIcon::draw(&mut sink, icx, icy, 1.2, icon_col),
                }
            }

            let text_max_w = (bookmark_x - ox - 24.0).max(80.0);
            let cmd_label = format!("$ {}", block.command);
            renderer.render_text(
                queue,
                &palette_fonts,
                verts,
                &cmd_label,
                ox + 16.0,
                ry + 4.0,
                text_max_w,
                if is_selected {
                    theme.text_primary
                } else {
                    theme.foreground
                },
                false,
                screen_w,
                screen_h,
            );

            let preview = block.output_preview();
            let status_tag = match block.state {
                akssora_terminal_ui::CommandState::Running => "running".to_string(),
                akssora_terminal_ui::CommandState::Completed(Some(code)) => format!("exit {code}"),
                akssora_terminal_ui::CommandState::Completed(None) => "done".to_string(),
            };
            let line_badge = format!(
                "{status_tag}  |  {} lines  |  {}",
                block.output_lines.len(),
                preview
            );
            renderer.render_text(
                queue,
                &small_fonts,
                verts,
                &line_badge,
                ox + 16.0,
                ry + 22.0,
                text_max_w,
                theme.text_muted,
                false,
                screen_w,
                screen_h,
            );
        }

        // 5. Output preview pane for selected block
        let preview_y = list_y + visible_rows as f32 * item_h + 2.0;
        // Subtle elevated surface for output preview (borderless)
        push_quad(
            verts,
            ox + 6.0,
            preview_y,
            ox + ow - 6.0,
            oy + oh - CommandHistoryUi::FOOTER_HEIGHT - 4.0,
            solid_uv,
            solid_uv,
            theme.session_background,
            screen_w,
            screen_h,
        );
        if let Some(sel) = history.selected_block() {
            let max_preview_lines = 6;
            if sel.output_lines.is_empty() {
                renderer.render_text(
                    queue,
                    &small_fonts,
                    verts,
                    "(no captured output for this command)",
                    ox + 14.0,
                    preview_y + 8.0,
                    ow - 28.0,
                    theme.text_muted,
                    false,
                    screen_w,
                    screen_h,
                );
            } else {
                for (i, line) in sel.output_lines.iter().take(max_preview_lines).enumerate() {
                    renderer.render_text(
                        queue,
                        &small_fonts,
                        verts,
                        line,
                        ox + 14.0,
                        preview_y + 6.0 + i as f32 * (small_fonts.cell_h + 2.0),
                        ow - 28.0,
                        theme.text_secondary,
                        false,
                        screen_w,
                        screen_h,
                    );
                }
            }
        }
    }

    // 6. Footer hints / status
    let footer_y = oy + oh - CommandHistoryUi::FOOTER_HEIGHT;
    let footer_text = history.status_message.as_deref().unwrap_or(
        "Enter: Replay  |  Ctrl+B: Bookmark  |  Ctrl+E: Export  |  Ctrl+F: Filter  |  Esc: Close",
    );
    renderer.render_text(
        queue,
        &small_fonts,
        verts,
        footer_text,
        ox + 14.0,
        footer_y + (CommandHistoryUi::FOOTER_HEIGHT - small_fonts.cell_h) * 0.5,
        ow - 28.0,
        if history.status_message.is_some() {
            theme.accent
        } else {
            theme.text_muted
        },
        false,
        screen_w,
        screen_h,
    );
}
