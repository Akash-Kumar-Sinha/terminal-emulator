use akssora_terminal_config::Theme;
use akssora_terminal_ui::Sidebar;

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;

// INFO: Renders project heading with toggle chevron and session count badge.
#[allow(clippy::too_many_arguments)]
pub fn render_project_header(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    project_name: &str,
    session_count: usize,
    is_collapsed: bool,
    y: f32,
    h: f32,
    sidebar_w: f32,
    verts: &mut Vec<GlyphVertex>,
    screen_w: f32,
    screen_h: f32,
) {
    let cell_h = fonts.cell_h;

    // Native vector chevron icon
    let chevron_col = theme.text_secondary;
    {
        let mut sink = crate::icon_sink::VertexIconSink::new(
            verts,
            [0.0, 0.0],
            [[0.0, 0.0], [0.0, 0.0]],
            screen_w,
            screen_h,
        );
        let chev_cx = 13.0;
        let chev_cy = y + h * 0.5;
        if is_collapsed {
            akssora_icons::ChevronRightIcon::draw(&mut sink, chev_cx, chev_cy, 1.2, chevron_col);
        } else {
            akssora_icons::ChevronDownIcon::draw(&mut sink, chev_cx, chev_cy, 1.2, chevron_col);
        }
    }

    // Project name in uppercase
    let name_x = 24.0;
    let name_y = y + (h - cell_h) / 2.0;
    let display_title = project_name.to_uppercase();
    let text_col = theme.text_primary;
    let title_max_w = (sidebar_w - 70.0).max(10.0);

    renderer.render_text(
        queue,
        fonts,
        verts,
        &display_title,
        name_x,
        name_y,
        title_max_w,
        text_col,
        false,
        screen_w,
        screen_h,
    );

    // Session count indicator e.g. "(2)"
    let count_label = format!("{session_count}");
    let count_col = theme.text_muted;
    let count_x = sidebar_w - 24.0;
    renderer.render_text(
        queue,
        fonts,
        verts,
        &count_label,
        count_x,
        name_y,
        20.0,
        count_col,
        false,
        screen_w,
        screen_h,
    );
}

// INFO: Renders split-view group header with toggle chevron and child count indicator.
#[allow(clippy::too_many_arguments)]
pub fn render_split_group_header(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    tab_title: Option<&str>,
    split_count: usize,
    is_collapsed: bool,
    y: f32,
    h: f32,
    sidebar_w: f32,
    verts: &mut Vec<GlyphVertex>,
    screen_w: f32,
    screen_h: f32,
) {
    let cell_h = fonts.cell_h;

    // Native vector chevron icon
    let chevron_col = theme.text_secondary;
    {
        let mut sink = crate::icon_sink::VertexIconSink::new(
            verts,
            [0.0, 0.0],
            [[0.0, 0.0], [0.0, 0.0]],
            screen_w,
            screen_h,
        );
        let chev_cx = 12.0;
        let chev_cy = y + h * 0.5;
        if is_collapsed {
            akssora_icons::ChevronRightIcon::draw(&mut sink, chev_cx, chev_cy, 1.2, chevron_col);
        } else {
            akssora_icons::ChevronDownIcon::draw(&mut sink, chev_cx, chev_cy, 1.2, chevron_col);
        }
    }

    // Group title
    let name_x = 22.0;
    let name_y = y + (h - cell_h) / 2.0;
    let title = tab_title.unwrap_or("Split View");
    let text_col = theme.text_secondary;
    let title_max_w = (sidebar_w - 65.0).max(10.0);

    renderer.render_text(
        queue,
        fonts,
        verts,
        title,
        name_x,
        name_y,
        title_max_w,
        text_col,
        false,
        screen_w,
        screen_h,
    );

    // Split count badge e.g. "[2]"
    let count_label = format!("[{split_count}]");
    let count_col = theme.text_muted;
    let count_x = sidebar_w - 32.0;
    renderer.render_text(
        queue,
        fonts,
        verts,
        &count_label,
        count_x,
        name_y,
        24.0,
        count_col,
        false,
        screen_w,
        screen_h,
    );
}

// INFO: Renders individual terminal session item with icon, title, secondary metadata, and border.
#[allow(clippy::too_many_arguments)]
pub fn render_session_entry(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    sidebar: &Sidebar,
    pane_id: u64,
    session_name: &str,
    secondary_meta: &str,
    icon_char: char,
    is_active: bool,
    is_split: bool,
    y: f32,
    h: f32,
    sidebar_w: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let is_hovered = sidebar.hovered_pane == Some(pane_id);

    let bg_color = if is_active {
        theme.session_selected_background
    } else if is_hovered {
        theme.session_hover_background
    } else {
        [0.0, 0.0, 0.0, 0.0]
    };

    let (left_x, right_x) = if is_split {
        (16.0, sidebar_w - 6.0)
    } else {
        (6.0, sidebar_w - 6.0)
    };

    // Draw background rounded rect
    push_rounded_rect(
        verts,
        left_x,
        y + 2.0,
        right_x,
        y + h - 2.0,
        5.0,
        circle_uv,
        solid_uv,
        bg_color,
        screen_w,
        screen_h,
    );

    // Subtle active pill indicator on the left edge (borderless)
    if is_active {
        push_rounded_rect(
            verts,
            left_x + 2.0,
            y + 10.0,
            left_x + 4.5,
            y + h - 10.0,
            1.25,
            circle_uv,
            solid_uv,
            theme.accent,
            screen_w,
            screen_h,
        );
    }

    // Native vector session icon
    let icon_x = left_x + 10.0;
    let icon_col = if is_active {
        theme.text_primary
    } else {
        theme.text_secondary
    };
    {
        let mut sink =
            crate::icon_sink::VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        draw_session_icon_for_char(&mut sink, icon_char, icon_x + 5.0, y + 12.0, 12.0, icon_col);
    }

    // Line 1: Primary session name (e.g. "cargo run", "agy", "Terminal 1")
    let title_x = icon_x + 17.0;
    let title_y = y + 4.0;
    let title_max_w = (sidebar_w - title_x - 30.0).max(10.0);
    let title_col = if is_active {
        theme.text_primary
    } else {
        theme.text_secondary
    };

    let char_limit = (title_max_w / fonts.cell_w.max(1.0)).floor() as usize;
    let title_str = if session_name.chars().count() > char_limit && char_limit > 3 {
        let truncated: String = session_name.chars().take(char_limit - 3).collect();
        format!("{truncated}...")
    } else {
        session_name.to_string()
    };

    renderer.render_text(
        queue,
        fonts,
        verts,
        &title_str,
        title_x,
        title_y,
        title_max_w,
        title_col,
        false,
        screen_w,
        screen_h,
    );

    // Line 2: Secondary metadata (e.g. "~/dev/agy · main")
    let meta_y = y + 22.0;
    let meta_max_w = (sidebar_w - title_x - 10.0).max(10.0);
    let meta_col = theme.text_muted;

    let meta_limit = (meta_max_w / fonts.cell_w.max(1.0)).floor() as usize;
    let meta_str = if secondary_meta.chars().count() > meta_limit && meta_limit > 3 {
        let truncated: String = secondary_meta.chars().take(meta_limit - 3).collect();
        format!("{truncated}...")
    } else {
        secondary_meta.to_string()
    };

    renderer.render_text(
        queue, fonts, verts, &meta_str, title_x, meta_y, meta_max_w, meta_col, false, screen_w,
        screen_h,
    );

    // Close button '×' on hover or active
    if is_active || is_hovered || sidebar.hovered_pane_close == Some(pane_id) {
        let btn_size = 18.0;
        let cx = sidebar_w - btn_size - 8.0;
        let cy = y + (h - btn_size) / 2.0;
        let is_close_hovered = sidebar.hovered_pane_close == Some(pane_id);

        if is_close_hovered {
            push_quad(
                verts,
                cx,
                cy,
                cx + btn_size,
                cy + btn_size,
                circle_uv[0],
                circle_uv[1],
                theme.close_button_hover_background,
                screen_w,
                screen_h,
            );
        }
        let close_col = if is_close_hovered {
            theme.close_button_foreground
        } else {
            theme.text_muted
        };
        let mut sink =
            crate::icon_sink::VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        akssora_icons::CloseIcon::draw(
            &mut sink,
            cx + btn_size * 0.5,
            cy + btn_size * 0.5,
            1.2,
            close_col,
        );
    }
}

fn draw_session_icon_for_char<S: akssora_icons::IconSink>(
    sink: &mut S,
    icon_char: char,
    cx: f32,
    cy: f32,
    size: f32,
    color: [f32; 4],
) {
    if icon_char == akssora_icons::EditorSessionIcon::CHAR {
        akssora_icons::EditorSessionIcon::draw(sink, cx, cy, size, color);
    } else if icon_char == akssora_icons::CodeReviewSessionIcon::CHAR {
        akssora_icons::CodeReviewSessionIcon::draw(sink, cx, cy, size, color);
    } else if icon_char == akssora_icons::ApiTestingSessionIcon::CHAR {
        akssora_icons::ApiTestingSessionIcon::draw(sink, cx, cy, size, color);
    } else if icon_char == akssora_icons::PluginSessionIcon::CHAR {
        akssora_icons::PluginSessionIcon::draw(sink, cx, cy, size, color);
    } else if icon_char == akssora_icons::SettingsSessionIcon::CHAR {
        akssora_icons::SettingsSessionIcon::draw(sink, cx, cy, size, color);
    } else {
        akssora_icons::TerminalSessionIcon::draw(sink, cx, cy, size, color);
    }
}
