use akssora_editor::{Document, MarkdownViewMode};
use akssora_terminal_config::{GitIntelligenceConfig, Theme};
use akssora_terminal_ui::{
    EditorFileTab, EditorTabBar, EditorToolbarAction, GitIntelligenceUi, Scrollbar,
};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::push_quad;
use crate::vertex::GlyphVertex;

pub mod breadcrumbs;
pub mod markdown;
pub mod source;
pub mod status_bar;
pub mod tabs;

pub use breadcrumbs::{BREADCRUMB_HEIGHT, language_label, render_editor_breadcrumbs};
pub use markdown::render_markdown_preview;
pub use source::render_source_editor_view;
pub use status_bar::render_editor_status_bar;
pub use tabs::render_editor_tabs;

pub const GUTTER_WIDTH: f32 = 48.0;
pub const STATUS_BAR_HEIGHT: f32 = 22.0;

// INFO: Renders the integrated code editor with fixed file-tab bar, breadcrumbs, Markdown toolbar, line numbers, cursor, selection, inline Git blame, status bar, and pill scrollbars.
#[allow(clippy::too_many_arguments)]
pub fn render_editor_view(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    ui_fonts: &FontManager,
    theme: &Theme,
    doc: &Document,
    file_tabs: &[EditorFileTab],
    hovered_tab: Option<usize>,
    hovered_close: Option<usize>,
    hovered_toolbar: Option<EditorToolbarAction>,
    editor_scrollbars: Option<(&Scrollbar, &Scrollbar)>,
    hovered_gutter: Option<(usize, Option<akssora_editor::GutterActionKind>)>,
    git_intel: Option<&GitIntelligenceUi>,
    git_cfg: &GitIntelligenceConfig,
    ws_x: f32,
    ws_y: f32,
    ws_w: f32,
    ws_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if ws_w <= 0.0 || ws_h <= 0.0 {
        return;
    }

    // 1. Editor Canvas Background (full editor panel)
    push_quad(
        verts,
        ws_x,
        ws_y,
        ws_x + ws_w,
        ws_y + ws_h,
        solid_uv,
        solid_uv,
        theme.background,
        screen_w,
        screen_h,
    );

    let tab_bar_h = if !file_tabs.is_empty() {
        EditorTabBar::HEIGHT
    } else {
        0.0
    };

    // 2. Fixed top file-tab bar directly above file content area
    render_editor_tabs(
        renderer,
        queue,
        ui_fonts,
        theme,
        doc,
        file_tabs,
        hovered_tab,
        hovered_close,
        hovered_toolbar,
        ws_x,
        ws_y,
        ws_w,
        tab_bar_h,
        verts,
        solid_uv,
        circle_uv,
        screen_w,
        screen_h,
    );

    // 2.5 Borderless Breadcrumb Bar directly below file tabs
    render_editor_breadcrumbs(
        renderer,
        queue,
        ui_fonts,
        theme,
        doc,
        git_intel,
        ws_x,
        ws_y + tab_bar_h,
        ws_w,
        verts,
        solid_uv,
        circle_uv,
        screen_w,
        screen_h,
    );

    let content_y = ws_y + tab_bar_h + BREADCRUMB_HEIGHT;
    let editor_content_h = (ws_h - tab_bar_h - BREADCRUMB_HEIGHT - STATUS_BAR_HEIGHT).max(0.0);

    // 3. Render based on Markdown view mode
    match doc.markdown_mode {
        MarkdownViewMode::Source => {
            render_source_editor_view(
                renderer,
                queue,
                fonts,
                ui_fonts,
                theme,
                doc,
                editor_scrollbars,
                hovered_gutter,
                ws_x,
                content_y,
                ws_w,
                editor_content_h,
                verts,
                solid_uv,
                circle_uv,
                screen_w,
                screen_h,
            );
            if let Some(gi) = git_intel
                && gi.active_blame_path.as_deref() == doc.path.as_deref()
                && let Some(ref blame) = gi.active_blame
            {
                let line_h = (fonts.cell_h * doc.line_height).max(fonts.cell_h);
                let visible_rows = (editor_content_h / line_h).floor() as usize;
                let gutter_w = if doc.line_numbers
                    && doc.line_number_mode != akssora_terminal_config::LineNumberMode::Off
                {
                    source::GUTTER_WIDTH
                } else {
                    0.0
                };
                crate::render_editor_blame_annotations(
                    renderer,
                    queue,
                    ui_fonts,
                    theme,
                    blame,
                    git_cfg,
                    doc.cursor.0,
                    doc.scroll_row,
                    visible_rows,
                    |r| doc.buffer.line_len(r),
                    ws_x + gutter_w + 8.0,
                    content_y,
                    ws_w - gutter_w - 8.0,
                    line_h,
                    verts,
                    solid_uv,
                    screen_w,
                    screen_h,
                );
            }
        }
        MarkdownViewMode::Preview => {
            render_markdown_preview(
                renderer,
                queue,
                fonts,
                ui_fonts,
                theme,
                doc,
                ws_x,
                content_y,
                ws_w,
                editor_content_h,
                verts,
                solid_uv,
                circle_uv,
                screen_w,
                screen_h,
            );
        }
        MarkdownViewMode::Split => {
            let left_w = ((ws_w - 1.0) * 0.5).floor().max(50.0);
            let right_x = ws_x + left_w + 1.0;
            let right_w = (ws_w - left_w - 1.0).max(50.0);

            // Left pane: editable source editor
            render_source_editor_view(
                renderer,
                queue,
                fonts,
                ui_fonts,
                theme,
                doc,
                editor_scrollbars,
                hovered_gutter,
                ws_x,
                content_y,
                left_w,
                editor_content_h,
                verts,
                solid_uv,
                circle_uv,
                screen_w,
                screen_h,
            );

            // Right pane: live rendered Markdown preview (surface-separated, borderless)
            render_markdown_preview(
                renderer,
                queue,
                fonts,
                ui_fonts,
                theme,
                doc,
                right_x,
                content_y,
                right_w,
                editor_content_h,
                verts,
                solid_uv,
                circle_uv,
                screen_w,
                screen_h,
            );
        }
    }

    // 4. Bottom Status Bar
    render_editor_status_bar(
        renderer,
        queue,
        fonts,
        theme,
        doc,
        ws_x,
        ws_y,
        ws_w,
        ws_h,
        STATUS_BAR_HEIGHT,
        verts,
        solid_uv,
        screen_w,
        screen_h,
    );
}
