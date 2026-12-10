use akssora_terminal_config::Theme;
use akssora_terminal_ui::{QuickSearchKind, QuickSearchUi};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;

// INFO: Renders the borderless command-palette quick file search overlay centered below the header bar.
#[allow(clippy::too_many_arguments)]
pub fn render_quick_search_overlay(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    quick_search: &QuickSearchUi,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
    top_y: f32,
) {
    if !quick_search.is_open {
        return;
    }

    let palette_size = fonts.size().max(12.0);
    let mut palette_fonts = fonts.clone();
    palette_fonts.set_size(palette_size);

    // 1. Semi-transparent backdrop overlay
    push_quad(
        verts,
        0.0,
        0.0,
        screen_w,
        screen_h,
        solid_uv,
        solid_uv,
        theme.modal_backdrop,
        screen_w,
        screen_h,
    );

    let (ox, oy, ow, oh) = QuickSearchUi::overlay_rect(screen_w, top_y, quick_search.results.len());

    // 2. Soft drop shadow + borderless elevated palette surface
    push_rounded_rect(
        verts,
        ox + 4.0,
        oy + 6.0,
        ox + ow + 4.0,
        oy + oh + 6.0,
        8.0,
        circle_uv,
        solid_uv,
        [0.0, 0.0, 0.0, 0.35],
        screen_w,
        screen_h,
    );
    push_rounded_rect(
        verts,
        ox,
        oy,
        ox + ow,
        oy + oh,
        8.0,
        circle_uv,
        solid_uv,
        theme.palette_background,
        screen_w,
        screen_h,
    );

    // 3. Search Input Surface (differentiated borderless input box)
    let input_h = QuickSearchUi::INPUT_HEIGHT;
    let in_pad = 6.0;
    push_rounded_rect(
        verts,
        ox + in_pad,
        oy + in_pad,
        ox + ow - in_pad,
        oy + input_h - 2.0,
        6.0,
        circle_uv,
        solid_uv,
        theme.search_bar_background,
        screen_w,
        screen_h,
    );

    let text_y = oy + in_pad + ((input_h - in_pad - 2.0) - palette_fonts.cell_h) * 0.5;
    {
        let mut sink =
            crate::icon_sink::VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        akssora_icons::SearchIcon::draw(
            &mut sink,
            ox + 20.0,
            oy + in_pad + (input_h - in_pad - 2.0) * 0.5,
            1.15,
            theme.text_muted,
        );
    }

    let mode = quick_search.mode();
    let query_text = if quick_search.query.is_empty() {
        "Files, or prefix:  > cmd   / text   @ sym   # git".to_string()
    } else {
        format!("{}_", quick_search.query)
    };
    let query_col = if quick_search.query.is_empty() {
        theme.text_muted
    } else {
        theme.text_primary
    };

    let mode_lbl = mode.label();
    let mode_w = mode_lbl.len() as f32 * palette_fonts.cell_w + 14.0;
    let mode_x = ox + ow - in_pad - mode_w - 4.0;
    let mode_y = oy + in_pad + 3.0;
    let mode_h = (input_h - in_pad - 8.0).max(16.0);
    push_rounded_rect(
        verts,
        mode_x,
        mode_y,
        mode_x + mode_w,
        mode_y + mode_h,
        4.0,
        circle_uv,
        solid_uv,
        theme.session_selected_background,
        screen_w,
        screen_h,
    );
    renderer.render_text(
        queue,
        &palette_fonts,
        verts,
        mode_lbl,
        mode_x + 7.0,
        mode_y + (mode_h - palette_fonts.cell_h) * 0.5,
        mode_w - 10.0,
        theme.accent,
        true,
        screen_w,
        screen_h,
    );

    renderer.render_text(
        queue,
        &palette_fonts,
        verts,
        &query_text,
        ox + 36.0,
        text_y,
        (mode_x - ox - 44.0).max(40.0),
        query_col,
        false,
        screen_w,
        screen_h,
    );

    // 4. Candidate Results List
    let item_h = QuickSearchUi::ITEM_HEIGHT;
    let list_start_y = oy + input_h + 2.0;

    let visible_count = quick_search
        .results
        .len()
        .saturating_sub(quick_search.scroll_offset)
        .min(QuickSearchUi::MAX_VISIBLE_ITEMS);

    if quick_search.results.is_empty() {
        let empty_msg = if quick_search.query.is_empty() {
            "No files in workspace"
        } else {
            "No matching files found"
        };
        renderer.render_text(
            queue,
            &palette_fonts,
            verts,
            empty_msg,
            ox + 16.0,
            list_start_y + 4.0,
            ow - 32.0,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
    } else {
        for i in 0..visible_count {
            let actual_idx = quick_search.scroll_offset + i;
            let item = &quick_search.results[actual_idx];
            let iy = list_start_y + (i as f32 * item_h);
            let is_selected = actual_idx == quick_search.selected_index;

            if is_selected {
                push_rounded_rect(
                    verts,
                    ox + 6.0,
                    iy + 1.0,
                    ox + ow - 6.0,
                    iy + item_h - 1.0,
                    5.0,
                    circle_uv,
                    solid_uv,
                    theme.session_selected_background,
                    screen_w,
                    screen_h,
                );
                push_quad(
                    verts,
                    ox + 6.0,
                    iy + 5.0,
                    ox + 8.5,
                    iy + item_h - 5.0,
                    solid_uv,
                    solid_uv,
                    theme.accent,
                    screen_w,
                    screen_h,
                );
            }

            let item_text_y = iy + (item_h - palette_fonts.cell_h) * 0.5;
            let icon_col = if is_selected {
                theme.text_primary
            } else {
                theme.text_secondary
            };
            {
                let mut sink = crate::icon_sink::VertexIconSink::new(
                    verts, solid_uv, circle_uv, screen_w, screen_h,
                );
                let icx = ox + 22.0;
                let icy = iy + item_h * 0.5;
                match &item.kind {
                    QuickSearchKind::File => {
                        akssora_icons::draw_file_icon(
                            &mut sink,
                            &item.filename,
                            false,
                            icx,
                            icy,
                            12.0,
                            icon_col,
                        );
                    }
                    QuickSearchKind::Command { .. } => {
                        akssora_icons::TerminalSessionIcon::draw(
                            &mut sink, icx, icy, 12.0, icon_col,
                        );
                    }
                    QuickSearchKind::ContentMatch { .. } => {
                        akssora_icons::SearchIcon::draw(&mut sink, icx, icy, 1.1, icon_col);
                    }
                    QuickSearchKind::Symbol { .. } => {
                        akssora_icons::EditorSessionIcon::draw(&mut sink, icx, icy, 12.0, icon_col);
                    }
                    QuickSearchKind::GitCommit { .. } => {
                        akssora_icons::GitHistoryIcon::draw(&mut sink, icx, icy, 12.0, icon_col);
                    }
                }
            }

            // Right-aligned shortcut badge for Commands
            let mut right_reserve = 16.0;
            if let QuickSearchKind::Command { shortcut, .. } = &item.kind
                && !shortcut.is_empty()
            {
                let sc_w = shortcut.len() as f32 * palette_fonts.cell_w + 10.0;
                let sc_x = ox + ow - 14.0 - sc_w;
                let sc_y = iy + 5.0;
                let sc_h = (item_h - 10.0).max(14.0);
                push_rounded_rect(
                    verts,
                    sc_x,
                    sc_y,
                    sc_x + sc_w,
                    sc_y + sc_h,
                    4.0,
                    circle_uv,
                    solid_uv,
                    theme.search_bar_background,
                    screen_w,
                    screen_h,
                );
                renderer.render_text(
                    queue,
                    &palette_fonts,
                    verts,
                    shortcut,
                    sc_x + 5.0,
                    sc_y + (sc_h - palette_fonts.cell_h) * 0.5,
                    sc_w - 6.0,
                    theme.text_muted,
                    false,
                    screen_w,
                    screen_h,
                );
                right_reserve += sc_w + 8.0;
            }

            let measured_name_w = palette_fonts.measure_text_width(&item.filename, is_selected);
            let max_name_w = (ow * 0.55).max(80.0);
            let name_w = measured_name_w.min(max_name_w);
            renderer.render_text(
                queue,
                &palette_fonts,
                verts,
                &item.filename,
                ox + 36.0,
                item_text_y,
                name_w + 4.0,
                theme.text_primary,
                is_selected,
                screen_w,
                screen_h,
            );

            let path_x = ox + 36.0 + name_w + 12.0;
            let path_w = (ox + ow - right_reserve - path_x).max(0.0);
            if path_w > 20.0 {
                renderer.render_text(
                    queue,
                    &palette_fonts,
                    verts,
                    &item.relative_path,
                    path_x,
                    item_text_y,
                    path_w,
                    theme.text_muted,
                    false,
                    screen_w,
                    screen_h,
                );
            }
        }
    }
}
