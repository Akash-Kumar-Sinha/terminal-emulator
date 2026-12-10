use akssora_terminal_config::Theme;
use akssora_terminal_ui::{ContextMenu, ContextMenuAction};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::push_rounded_rect;
use crate::vertex::GlyphVertex;

// INFO: Renders floating terminal context menu popup with item hover states, vector icons, and shortcut labels.
#[allow(clippy::too_many_arguments)]
pub fn render_context_menu(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    menu: &ContextMenu,
    verts: &mut Vec<GlyphVertex>,
    circle_uv: [[f32; 2]; 2],
    solid_uv: [f32; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let (mx, my, mw, mh) = menu.clamped_bounds(screen_w, screen_h);

    // Soft drop shadow (borderless)
    push_rounded_rect(
        verts,
        mx + 2.0,
        my + 4.0,
        mx + mw + 2.0,
        my + mh + 4.0,
        7.0,
        circle_uv,
        solid_uv,
        [0.0, 0.0, 0.0, 0.30],
        screen_w,
        screen_h,
    );

    // Menu background surface
    push_rounded_rect(
        verts,
        mx,
        my,
        mx + mw,
        my + mh,
        6.0,
        circle_uv,
        solid_uv,
        theme.sidebar_background,
        screen_w,
        screen_h,
    );

    let mut item_y = my + 4.0;
    for (idx, item) in menu.items.iter().enumerate() {
        let is_hovered = menu.hovered_idx == Some(idx) && item.enabled;

        if is_hovered {
            push_rounded_rect(
                verts,
                mx + 4.0,
                item_y,
                mx + mw - 4.0,
                item_y + menu.item_height,
                4.0,
                circle_uv,
                solid_uv,
                theme.hover_background,
                screen_w,
                screen_h,
            );
        }

        let text_color = if !item.enabled {
            theme.text_muted
        } else if is_hovered {
            theme.foreground
        } else {
            theme.text_secondary
        };

        // Render native vector icon
        let icx = mx + 16.0;
        let icy = item_y + menu.item_height * 0.5;
        {
            let mut sink = crate::icon_sink::VertexIconSink::new(
                verts, solid_uv, circle_uv, screen_w, screen_h,
            );
            match item.action {
                ContextMenuAction::Copy => {
                    akssora_icons::CopyIcon::draw(
                        &mut sink,
                        icx - akssora_icons::CopyIcon::SIZE * 0.5,
                        icy - akssora_icons::CopyIcon::SIZE * 0.5,
                        1.1,
                        text_color,
                    );
                }
                ContextMenuAction::Paste => {
                    akssora_icons::NewFileIcon::draw(&mut sink, icx, icy, 12.0, text_color);
                }
                ContextMenuAction::SelectAll => {
                    akssora_icons::CheckmarkIcon::draw(&mut sink, icx, icy, 1.15, text_color);
                }
            }
        }

        // Render item label
        let text_x = mx + 30.0;
        let text_y = item_y + (menu.item_height - fonts.cell_h) * 0.5;
        renderer.render_text(
            queue,
            fonts,
            verts,
            item.label,
            text_x,
            text_y,
            mw - 68.0,
            text_color,
            false,
            screen_w,
            screen_h,
        );

        // Render item shortcut label
        if !item.shortcut.is_empty() {
            let sc_w = item.shortcut.len() as f32 * fonts.cell_w;
            let sc_x = mx + mw - sc_w - 12.0;
            renderer.render_text(
                queue,
                fonts,
                verts,
                item.shortcut,
                sc_x,
                text_y,
                sc_w,
                theme.text_muted,
                false,
                screen_w,
                screen_h,
            );
        }

        item_y += menu.item_height;
    }
}
