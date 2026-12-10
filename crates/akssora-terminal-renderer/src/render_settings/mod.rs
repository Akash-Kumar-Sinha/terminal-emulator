use akssora_terminal_config::{
    Action, ColorToken, Config, ConflictWarning, TabLayoutPreference, Theme,
};
use akssora_terminal_ui::{SettingsAction, SettingsControlKind, SettingsTab, SettingsView};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_quad, push_rounded_rect};
use crate::render_settings_shortcuts::render_shortcuts_section;
use crate::vertex::GlyphVertex;

pub mod dropdown;

pub use dropdown::{render_layout_dropdown_list, render_line_number_dropdown_list};

// INFO: Renders the full multi-section settings view with category tabs, search, toolbar, and live controls.
#[allow(clippy::too_many_arguments)]
pub fn render_settings_panel(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    _terminal_font_size: f32,
    theme: &Theme,
    config: &Config,
    active_tab: SettingsTab,
    search_query: &str,
    scroll_offset: usize,
    rebinding_action: Option<Action>,
    editing_color: Option<(ColorToken, &str)>,
    status_message: Option<&(String, bool)>,
    conflicts: &[ConflictWarning],
    current_layout: TabLayoutPreference,
    hovered_action: Option<SettingsAction>,
    layout_dropdown_open: bool,
    line_number_dropdown_open: bool,
    workspace_x: f32,
    workspace_y: f32,
    workspace_w: f32,
    workspace_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if workspace_w <= 0.0 || workspace_h <= 0.0 {
        return;
    }

    let cell_h = fonts.cell_h;

    // 1. Workspace background
    push_quad(
        verts,
        workspace_x,
        workspace_y,
        workspace_x + workspace_w,
        workspace_y + workspace_h,
        solid_uv,
        solid_uv,
        theme.background,
        screen_w,
        screen_h,
    );

    // 2. Page title & subtitle
    let title_x = workspace_x + 30.0;
    let title_y = workspace_y + 20.0;
    renderer.render_text(
        queue,
        fonts,
        verts,
        "Settings",
        title_x,
        title_y,
        300.0,
        theme.text_primary,
        true,
        screen_w,
        screen_h,
    );

    let sub_y = title_y + cell_h + 4.0;
    renderer.render_text(
        queue,
        fonts,
        verts,
        "Appearance, terminal, keyboard, workspace, editor, performance & privacy",
        title_x,
        sub_y,
        620.0,
        theme.text_muted,
        false,
        screen_w,
        screen_h,
    );

    // Status or validation feedback banner on the top right
    if let Some((msg, is_err)) = status_message {
        let banner_col = if *is_err {
            theme.danger_foreground
        } else {
            theme.success_foreground
        };
        let bx = workspace_x + workspace_w - 420.0;
        if bx > title_x + 320.0 {
            renderer.render_text(
                queue,
                fonts,
                verts,
                msg,
                bx,
                title_y + 4.0,
                390.0,
                banner_col,
                false,
                screen_w,
                screen_h,
            );
        }
    }

    // 3. Category Tabs (Vertical on the left)
    for (idx, &tab) in SettingsTab::ALL.iter().enumerate() {
        let (tx, ty, tw, th) = SettingsView::tab_button_rect(idx, workspace_x, workspace_y, cell_h);
        let is_selected = tab == active_tab && search_query.trim().is_empty();
        let is_hovered = hovered_action == Some(SettingsAction::SelectTab(tab));

        let tab_bg = if is_selected {
            theme.session_selected_background
        } else if is_hovered {
            theme.session_hover_background
        } else {
            theme.session_background
        };

        push_rounded_rect(
            verts,
            tx,
            ty,
            tx + tw,
            ty + th,
            5.0,
            circle_uv,
            solid_uv,
            tab_bg,
            screen_w,
            screen_h,
        );

        if is_selected {
            push_quad(
                verts,
                tx,
                ty + 5.0,
                tx + 2.5,
                ty + th - 5.0,
                solid_uv,
                solid_uv,
                theme.accent,
                screen_w,
                screen_h,
            );
        }

        let label_col = if is_selected || is_hovered {
            theme.text_primary
        } else {
            theme.text_secondary
        };
        renderer.render_text(
            queue,
            fonts,
            verts,
            tab.label(),
            tx + 12.0,
            ty + (th - cell_h) * 0.5,
            tw - 20.0,
            label_col,
            is_selected,
            screen_w,
            screen_h,
        );
    }

    // 4. Global Search Bar & Toolbar Buttons
    let (sx, sy, sw, sh) =
        SettingsView::search_box_rect(workspace_x, workspace_y, workspace_w, cell_h);
    let search_bg = if hovered_action == Some(SettingsAction::FocusSearch) {
        theme.session_hover_background
    } else {
        theme.session_background
    };
    push_rounded_rect(
        verts,
        sx,
        sy,
        sx + sw,
        sy + sh,
        5.0,
        circle_uv,
        solid_uv,
        search_bg,
        screen_w,
        screen_h,
    );
    let search_label = if search_query.is_empty() {
        "Search all settings...".to_string()
    } else {
        format!("Search: {search_query}")
    };
    renderer.render_text(
        queue,
        fonts,
        verts,
        &search_label,
        sx + 10.0,
        sy + (sh - cell_h) * 0.5,
        sw - 20.0,
        if search_query.is_empty() {
            theme.text_muted
        } else {
            theme.text_primary
        },
        false,
        screen_w,
        screen_h,
    );

    for (act, label, (bx, by, bw, bh)) in
        SettingsView::toolbar_buttons(workspace_x, workspace_y, workspace_w, cell_h)
    {
        let is_hover = hovered_action == Some(act);
        let bg = if is_hover {
            theme.button_hover_background
        } else {
            theme.session_background
        };
        push_rounded_rect(
            verts,
            bx,
            by,
            bx + bw,
            by + bh,
            5.0,
            circle_uv,
            solid_uv,
            bg,
            screen_w,
            screen_h,
        );
        renderer.render_text(
            queue,
            fonts,
            verts,
            label,
            bx + 8.0,
            by + (bh - cell_h) * 0.5,
            bw - 16.0,
            if is_hover {
                theme.text_primary
            } else {
                theme.text_secondary
            },
            false,
            screen_w,
            screen_h,
        );
    }

    // 5. Content Area
    let content_title_x = SettingsView::content_x(workspace_x);
    if active_tab == SettingsTab::Keyboard && search_query.trim().is_empty() {
        let kb_query = if let Some(act) = rebinding_action {
            format!(
                "Press new shortcut for {} (Esc to cancel)...",
                act.description()
            )
        } else {
            search_query.to_string()
        };
        render_shortcuts_section(
            renderer,
            queue,
            fonts,
            theme,
            &config.keybindings,
            &kb_query,
            hovered_action,
            conflicts,
            workspace_x,
            workspace_y,
            workspace_w,
            workspace_h,
            content_title_x,
            verts,
            solid_uv,
            circle_uv,
            screen_w,
            screen_h,
        );
        return;
    }

    let rows = SettingsView::build_rows(active_tab, config, search_query);
    let max_rows = SettingsView::max_visible_rows(workspace_y, workspace_h, cell_h);

    if rows.is_empty() {
        renderer.render_text(
            queue,
            fonts,
            verts,
            "No settings match your search.",
            content_title_x,
            SettingsView::rows_start_y(workspace_y, cell_h) + 12.0,
            400.0,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );
        return;
    }

    for (vis_idx, row) in rows.iter().skip(scroll_offset).take(max_rows).enumerate() {
        let r = SettingsView::row_rect(vis_idx, workspace_x, workspace_y, workspace_w, cell_h);
        let (rx, ry, rw, rh) = r;

        push_rounded_rect(
            verts,
            rx,
            ry,
            rx + rw,
            ry + rh,
            6.0,
            circle_uv,
            solid_uv,
            theme.session_background,
            screen_w,
            screen_h,
        );

        let title_y = ry + 10.0;
        let title_text = if search_query.trim().is_empty() {
            row.title.to_string()
        } else {
            format!("{}  [{}]", row.title, row.category_label)
        };
        renderer.render_text(
            queue,
            fonts,
            verts,
            &title_text,
            rx + 14.0,
            title_y,
            rw - 240.0,
            theme.text_primary,
            true,
            screen_w,
            screen_h,
        );

        if let Some(badge_text) = row.badge.label() {
            let badge_x = rx + 14.0 + (title_text.len() as f32 * fonts.cell_w) + 12.0;
            let badge_w = (badge_text.len() as f32 * fonts.cell_w) + 14.0;
            if badge_x + badge_w < rx + rw - 200.0 {
                push_rounded_rect(
                    verts,
                    badge_x,
                    title_y - 2.0,
                    badge_x + badge_w,
                    title_y + cell_h + 2.0,
                    4.0,
                    circle_uv,
                    solid_uv,
                    theme.tab_selected_background,
                    screen_w,
                    screen_h,
                );
                renderer.render_text(
                    queue,
                    fonts,
                    verts,
                    badge_text,
                    badge_x + 7.0,
                    title_y,
                    badge_w - 10.0,
                    theme.accent,
                    false,
                    screen_w,
                    screen_h,
                );
            }
        }

        let desc_y = title_y + cell_h + 4.0;
        renderer.render_text(
            queue,
            fonts,
            verts,
            row.description,
            rx + 14.0,
            desc_y,
            rw - 240.0,
            theme.text_muted,
            false,
            screen_w,
            screen_h,
        );

        match &row.control {
            SettingsControlKind::Toggle(enabled) => {
                let (bx, by, bw, bh) = SettingsView::toggle_control_rect(r, cell_h);
                let is_hover = hovered_action == Some(row.action);
                let bg = if *enabled {
                    theme.accent_subtle
                } else if is_hover {
                    theme.button_hover_background
                } else {
                    theme.tab_background
                };
                push_rounded_rect(
                    verts,
                    bx,
                    by,
                    bx + bw,
                    by + bh,
                    5.0,
                    circle_uv,
                    solid_uv,
                    bg,
                    screen_w,
                    screen_h,
                );
                let lbl = if *enabled { "Enabled" } else { "Disabled" };
                renderer.render_text(
                    queue,
                    fonts,
                    verts,
                    lbl,
                    bx + 12.0,
                    by + (bh - cell_h) * 0.5,
                    bw - 20.0,
                    if *enabled {
                        theme.accent
                    } else {
                        theme.text_secondary
                    },
                    *enabled,
                    screen_w,
                    screen_h,
                );
            }
            SettingsControlKind::Cycle(val_label) => {
                let (bx, by, bw, bh) = SettingsView::button_control_rect(r, cell_h);
                let is_hover = hovered_action == Some(row.action);
                let bg = if is_hover {
                    theme.button_hover_background
                } else {
                    theme.tab_background
                };
                push_rounded_rect(
                    verts,
                    bx,
                    by,
                    bx + bw,
                    by + bh,
                    5.0,
                    circle_uv,
                    solid_uv,
                    bg,
                    screen_w,
                    screen_h,
                );
                renderer.render_text(
                    queue,
                    fonts,
                    verts,
                    val_label,
                    bx + 12.0,
                    by + (bh - cell_h) * 0.5,
                    bw - 24.0,
                    theme.text_primary,
                    false,
                    screen_w,
                    screen_h,
                );
            }
            SettingsControlKind::Stepper {
                value_label,
                minus,
                plus,
                reset,
            } => {
                let (m_rect, v_rect, p_rect, r_rect) = SettingsView::stepper_rects(r, cell_h);
                for (rect, lbl, act) in [
                    (m_rect, "-", Some(*minus)),
                    (v_rect, value_label.as_str(), None),
                    (p_rect, "+", Some(*plus)),
                    (r_rect, "Reset", Some(*reset)),
                ] {
                    let is_hover = act.is_some() && hovered_action == act;
                    let bg = if act.is_none() {
                        theme.sidebar_background
                    } else if is_hover {
                        theme.button_hover_background
                    } else {
                        theme.tab_background
                    };
                    push_rounded_rect(
                        verts,
                        rect.0,
                        rect.1,
                        rect.0 + rect.2,
                        rect.1 + rect.3,
                        4.0,
                        circle_uv,
                        solid_uv,
                        bg,
                        screen_w,
                        screen_h,
                    );
                    renderer.render_text(
                        queue,
                        fonts,
                        verts,
                        lbl,
                        rect.0 + 6.0,
                        rect.1 + (rect.3 - cell_h) * 0.5,
                        rect.2 - 12.0,
                        if is_hover {
                            theme.text_primary
                        } else {
                            theme.text_secondary
                        },
                        false,
                        screen_w,
                        screen_h,
                    );
                }
            }
            SettingsControlKind::Color {
                hex_label,
                rgba_u8,
                token,
            } => {
                let (m_rect, v_rect, p_rect, r_rect) = SettingsView::stepper_rects(r, cell_h);

                // Live color swatch preview to the left of '-'
                let swatch_size = (m_rect.3 - 4.0).max(16.0);
                let swatch_x = m_rect.0 - swatch_size - 8.0;
                let swatch_y = m_rect.1 + (m_rect.3 - swatch_size) * 0.5;
                let live_rgba = editing_color
                    .filter(|(t, _)| *t == *token)
                    .and_then(|(_, buf)| akssora_terminal_config::from_hex(buf))
                    .unwrap_or([
                        rgba_u8[0] as f32 / 255.0,
                        rgba_u8[1] as f32 / 255.0,
                        rgba_u8[2] as f32 / 255.0,
                        rgba_u8[3] as f32 / 255.0,
                    ]);
                push_rounded_rect(
                    verts,
                    swatch_x,
                    swatch_y,
                    swatch_x + swatch_size,
                    swatch_y + swatch_size,
                    4.0,
                    circle_uv,
                    solid_uv,
                    live_rgba,
                    screen_w,
                    screen_h,
                );

                let is_editing = editing_color.is_some_and(|(t, _)| t == *token);
                let val_display =
                    if let Some((_, buf)) = editing_color.filter(|(t, _)| *t == *token) {
                        format!("{buf}|")
                    } else {
                        hex_label.clone()
                    };

                for (rect, lbl, act, is_val_box) in [
                    (m_rect, "-", SettingsAction::StepColorPrev(*token), false),
                    (
                        v_rect,
                        val_display.as_str(),
                        SettingsAction::EditColor(*token),
                        true,
                    ),
                    (p_rect, "+", SettingsAction::StepColorNext(*token), false),
                    (r_rect, "Reset", SettingsAction::ResetColor(*token), false),
                ] {
                    let is_hover = hovered_action == Some(act);
                    let bg = if is_val_box && is_editing {
                        theme.tab_hover_background
                    } else if is_hover {
                        theme.button_hover_background
                    } else if is_val_box {
                        theme.sidebar_background
                    } else {
                        theme.tab_background
                    };
                    push_rounded_rect(
                        verts,
                        rect.0,
                        rect.1,
                        rect.0 + rect.2,
                        rect.1 + rect.3,
                        4.0,
                        circle_uv,
                        solid_uv,
                        bg,
                        screen_w,
                        screen_h,
                    );
                    let text_col = if is_val_box && is_editing {
                        theme.accent
                    } else if is_hover {
                        theme.text_primary
                    } else {
                        theme.text_secondary
                    };
                    renderer.render_text(
                        queue,
                        fonts,
                        verts,
                        lbl,
                        rect.0 + 6.0,
                        rect.1 + (rect.3 - cell_h) * 0.5,
                        rect.2 - 12.0,
                        text_col,
                        is_val_box && is_editing,
                        screen_w,
                        screen_h,
                    );
                }
            }
        }
    }

    // 6. Open dropdown overlays
    if active_tab == SettingsTab::Workspace && layout_dropdown_open {
        render_layout_dropdown_list(
            renderer,
            queue,
            fonts,
            theme,
            current_layout,
            hovered_action,
            workspace_x,
            workspace_y,
            workspace_w,
            verts,
            solid_uv,
            circle_uv,
            screen_w,
            screen_h,
        );
    }

    if active_tab == SettingsTab::Editor && line_number_dropdown_open {
        render_line_number_dropdown_list(
            renderer,
            queue,
            fonts,
            theme,
            config.line_number_mode,
            hovered_action,
            workspace_x,
            workspace_y,
            workspace_w,
            verts,
            solid_uv,
            circle_uv,
            screen_w,
            screen_h,
        );
    }
}
