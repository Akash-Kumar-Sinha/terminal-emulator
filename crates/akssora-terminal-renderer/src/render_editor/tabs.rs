use akssora_editor::{Document, MarkdownViewMode};
use akssora_terminal_config::Theme;
use akssora_terminal_ui::{EditorFileTab, EditorTabBar, EditorToolbarAction};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;

// INFO: Renders the fixed top file-tab bar with tabs, close buttons, and markdown/diff toolbar icons.
#[allow(clippy::too_many_arguments)]
pub fn render_editor_tabs(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    ui_fonts: &FontManager,
    theme: &Theme,
    doc: &Document,
    file_tabs: &[EditorFileTab],
    hovered_tab: Option<usize>,
    hovered_close: Option<usize>,
    hovered_toolbar: Option<EditorToolbarAction>,
    ws_x: f32,
    ws_y: f32,
    ws_w: f32,
    tab_bar_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if tab_bar_h <= 0.0 {
        return;
    }

    // Tab bar container background
    push_quad(
        verts,
        ws_x,
        ws_y,
        ws_x + ws_w,
        ws_y + tab_bar_h,
        solid_uv,
        solid_uv,
        theme.sidebar_background,
        screen_w,
        screen_h,
    );

    for (i, tab) in file_tabs.iter().enumerate() {
        let (tx, ty, tw, th) = EditorTabBar::tab_rect(i, file_tabs.len(), ws_x, ws_y, ws_w);

        let tab_bg = if tab.is_active {
            theme.session_selected_background
        } else if hovered_tab == Some(i) {
            theme.session_hover_background
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };

        // INFO: Highlight selected file tab with rounded pill inspired by sidebar session styling
        if tab.is_active || hovered_tab == Some(i) {
            push_rounded_rect(
                verts,
                tx + 2.0,
                ty + 2.0,
                tx + tw - 2.0,
                ty + th - 2.0,
                4.0,
                circle_uv,
                solid_uv,
                tab_bg,
                screen_w,
                screen_h,
            );
        }

        // Native vector file icon + optional dirty dot
        let mut content_x = tx + 10.0;
        if tab.is_dirty {
            push_rounded_rect(
                verts,
                content_x,
                ty + th * 0.5 - 2.5,
                content_x + 5.0,
                ty + th * 0.5 + 2.5,
                2.5,
                circle_uv,
                solid_uv,
                theme.accent,
                screen_w,
                screen_h,
            );
            content_x += 9.0;
        }

        let icon_col = if tab.is_active {
            theme.text_primary
        } else {
            theme.text_secondary
        };
        {
            let mut sink = crate::icon_sink::VertexIconSink::new(
                verts, solid_uv, circle_uv, screen_w, screen_h,
            );
            akssora_icons::draw_file_icon(
                &mut sink,
                &tab.title,
                false,
                content_x + 5.0,
                ty + th * 0.5,
                11.0,
                icon_col,
            );
        }
        content_x += 15.0;

        let raw_label = if tab.is_preview {
            format!("{} (preview)", tab.title)
        } else {
            tab.title.clone()
        };

        let text_col = if tab.is_active {
            theme.text_primary
        } else {
            theme.text_secondary
        };

        let right_reserve = if tab.git_status.is_some() { 40.0 } else { 24.0 };
        let label_max_w = (tx + tw - content_x - right_reserve).max(10.0);
        let char_limit = (label_max_w / ui_fonts.cell_w.max(1.0)).floor() as usize;
        let label = if raw_label.chars().count() > char_limit && char_limit > 3 {
            let truncated: String = raw_label.chars().take(char_limit - 3).collect();
            format!("{truncated}...")
        } else {
            raw_label
        };

        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            &label,
            content_x,
            ty + (th - ui_fonts.cell_h) * 0.5,
            label_max_w,
            text_col,
            tab.is_active,
            screen_w,
            screen_h,
        );

        // Git badge if available
        if let Some(status) = &tab.git_status {
            let badge_x = tx + tw - 32.0;
            renderer.render_text(
                queue,
                ui_fonts,
                verts,
                status.badge_label(),
                badge_x,
                ty + (th - ui_fonts.cell_h) * 0.5,
                14.0,
                status.badge_color(),
                true,
                screen_w,
                screen_h,
            );
        }

        // Individual close button (pinned tabs omit close button or show subtle pin)
        if !tab.is_pinned {
            let (cx, cy, cw, ch) = EditorTabBar::close_rect(i, file_tabs.len(), ws_x, ws_y, ws_w);
            if hovered_close == Some(i) {
                push_rounded_rect(
                    verts,
                    cx,
                    cy,
                    cx + cw,
                    cy + ch,
                    3.0,
                    circle_uv,
                    solid_uv,
                    theme.close_button_hover_background,
                    screen_w,
                    screen_h,
                );
            }

            let close_col = if hovered_close == Some(i) {
                theme.close_button_foreground
            } else if tab.is_active {
                theme.text_secondary
            } else {
                theme.text_muted
            };
            let mut sink = crate::icon_sink::VertexIconSink::new(
                verts, solid_uv, circle_uv, screen_w, screen_h,
            );
            akssora_icons::CloseIcon::draw(
                &mut sink,
                cx + cw * 0.5,
                cy + ch * 0.5,
                1.15,
                close_col,
            );
        }
    }

    // INFO: Editor toolbar controls rendered on the right side of the tab bar using native vector icons
    let mut actions = Vec::new();
    if doc.is_markdown() {
        actions.push((
            EditorToolbarAction::TogglePreview,
            doc.markdown_mode == MarkdownViewMode::Preview,
        ));
        actions.push((
            EditorToolbarAction::ToggleSplitPreview,
            doc.markdown_mode == MarkdownViewMode::Split,
        ));
    }
    actions.push((EditorToolbarAction::ToggleBlame, false));
    actions.push((EditorToolbarAction::ToggleInlineDiff, doc.inline_diff));

    for (action, is_selected) in actions {
        let (bx, by, bw, bh) = EditorTabBar::toolbar_rect(action, ws_x, ws_y, ws_w);
        let is_hovered = hovered_toolbar == Some(action);

        let btn_bg = if is_selected {
            theme.session_selected_background
        } else if is_hovered {
            theme.header_button_hover_background
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };

        if is_selected || is_hovered {
            push_rounded_rect(
                verts,
                bx,
                by,
                bx + bw,
                by + bh,
                4.0,
                circle_uv,
                solid_uv,
                btn_bg,
                screen_w,
                screen_h,
            );
        }

        let icon_col = if is_selected {
            theme.text_primary
        } else if is_hovered {
            theme.header_foreground
        } else {
            theme.text_secondary
        };

        let cx = bx + bw * 0.5;
        let cy = by + bh * 0.5;
        let mut sink =
            crate::icon_sink::VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        match action {
            EditorToolbarAction::TogglePreview => {
                akssora_icons::EyeIcon::draw(&mut sink, cx, cy, 12.0, true, icon_col);
            }
            EditorToolbarAction::ToggleSplitPreview => {
                akssora_icons::SplitPaneIcon::draw(&mut sink, cx, cy, 12.0, icon_col);
            }
            EditorToolbarAction::ToggleInlineDiff => {
                akssora_icons::GitMergeIcon::draw(&mut sink, cx, cy, 12.0, icon_col);
            }
            EditorToolbarAction::ToggleBlame => {
                akssora_icons::GitBlameIcon::draw(&mut sink, cx, cy, 12.0, icon_col);
            }
            EditorToolbarAction::FormatDocument => {
                akssora_icons::EditorSessionIcon::draw(&mut sink, cx, cy, 12.0, icon_col);
            }
        }
    }
}
