use std::path::Path;

use akssora_editor::Document;
use akssora_git::format_relative_time;
use akssora_terminal_config::Theme;
use akssora_terminal_ui::GitIntelligenceUi;

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::push_quad;
use crate::vertex::GlyphVertex;

pub const BREADCRUMB_HEIGHT: f32 = 24.0;

// INFO: Resolves a human-readable language label from a file path extension.
pub fn language_label(path: Option<&Path>) -> &'static str {
    let Some(ext) = path.and_then(|p| p.extension()).and_then(|e| e.to_str()) else {
        return "Plain Text";
    };
    match ext.to_ascii_lowercase().as_str() {
        "rs" => "Rust",
        "go" => "Go",
        "c" | "h" => "C",
        "cpp" | "cc" | "cxx" | "hpp" => "C++",
        "java" => "Java",
        "py" | "pyi" => "Python",
        "js" | "mjs" | "jsx" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "html" | "htm" => "HTML",
        "css" | "scss" => "CSS",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "md" | "mdx" => "Markdown",
        "sh" | "bash" | "zsh" => "Shell",
        _ => "Plain Text",
    }
}

// INFO: Renders the borderless editor breadcrumb bar with path segments, file icon, language badge, and latest Git authorship.
#[allow(clippy::too_many_arguments)]
pub fn render_editor_breadcrumbs(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    ui_fonts: &FontManager,
    theme: &Theme,
    doc: &Document,
    git_intel: Option<&GitIntelligenceUi>,
    ws_x: f32,
    y: f32,
    ws_w: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if ws_w <= 40.0 {
        return;
    }

    push_quad(
        verts,
        ws_x,
        y,
        ws_x + ws_w,
        y + BREADCRUMB_HEIGHT,
        solid_uv,
        solid_uv,
        theme.background,
        screen_w,
        screen_h,
    );

    let text_y = y + (BREADCRUMB_HEIGHT - ui_fonts.cell_h) * 0.5;
    let mut cur_x = ws_x + 12.0;

    // Right-side metadata: Language + latest commit summary
    let lang = language_label(doc.path.as_deref());
    let right_meta = if let Some(gi) = git_intel
        && gi.active_blame_path.as_deref() == doc.path.as_deref()
        && let Some(blame) = gi.active_blame.as_ref()
        && let Some(latest) = blame.latest_commit()
    {
        format!(
            "{} · {} ({})  |  {}",
            latest.author,
            format_relative_time(latest.timestamp),
            latest.short_sha,
            lang
        )
    } else {
        lang.to_string()
    };

    let right_w = (right_meta.len() as f32 * ui_fonts.cell_w).min(ws_w * 0.45);
    let right_x = (ws_x + ws_w - right_w - 12.0).max(ws_x + 40.0);
    renderer.render_text(
        queue,
        ui_fonts,
        verts,
        &right_meta,
        right_x,
        text_y,
        right_w,
        theme.text_muted,
        false,
        screen_w,
        screen_h,
    );

    let max_left_x = (right_x - 12.0).max(cur_x);
    let mut segments: Vec<String> = if let Some(ref p) = doc.path {
        let comps: Vec<String> = p
            .components()
            .filter_map(|c| match c {
                std::path::Component::Normal(os) => Some(os.to_string_lossy().to_string()),
                _ => None,
            })
            .collect();
        let skip = comps.len().saturating_sub(4);
        comps.into_iter().skip(skip).collect()
    } else {
        vec![doc.display_title()]
    };
    let file_seg_idx = segments.len().saturating_sub(1);
    if let Some(sym) = enclosing_symbol_at(doc, doc.cursor.0) {
        segments.push(sym);
    }

    for (idx, seg) in segments.iter().enumerate() {
        let is_last = idx + 1 == segments.len();
        if idx == file_seg_idx {
            // Draw file icon before the final filename segment
            if cur_x + 16.0 < max_left_x {
                let mut sink = crate::icon_sink::VertexIconSink::new(
                    verts, solid_uv, circle_uv, screen_w, screen_h,
                );
                akssora_icons::draw_file_icon(
                    &mut sink,
                    seg,
                    false,
                    cur_x + 5.0,
                    y + BREADCRUMB_HEIGHT * 0.5,
                    11.0,
                    theme.text_secondary,
                );
                cur_x += 14.0;
            }
        }

        let seg_w = seg.len() as f32 * ui_fonts.cell_w;
        let avail = (max_left_x - cur_x).max(0.0);
        if avail < 12.0 {
            break;
        }
        renderer.render_text(
            queue,
            ui_fonts,
            verts,
            seg,
            cur_x,
            text_y,
            avail,
            if is_last {
                theme.text_primary
            } else {
                theme.text_secondary
            },
            is_last,
            screen_w,
            screen_h,
        );
        cur_x += seg_w.min(avail) + 4.0;

        if !is_last && cur_x + 12.0 < max_left_x {
            let mut sink = crate::icon_sink::VertexIconSink::new(
                verts, solid_uv, circle_uv, screen_w, screen_h,
            );
            akssora_icons::ChevronRightIcon::draw(
                &mut sink,
                cur_x + 3.0,
                y + BREADCRUMB_HEIGHT * 0.5,
                1.0,
                theme.text_muted,
            );
            cur_x += 10.0;
        }
    }
}

// INFO: Scans upward from `row` to find the nearest enclosing symbol declaration in the buffer.
fn enclosing_symbol_at(doc: &Document, row: usize) -> Option<String> {
    let start = row.min(doc.buffer.line_count().saturating_sub(1));
    let min_row = start.saturating_sub(250);
    for r in (min_row..=start).rev() {
        let Some(line) = doc.buffer.get_line(r) else {
            continue;
        };
        let trimmed = line.trim_start();
        let rest = trimmed
            .strip_prefix("pub(crate) ")
            .or_else(|| trimmed.strip_prefix("pub "))
            .unwrap_or(trimmed);
        let rest = rest.strip_prefix("async ").unwrap_or(rest);
        for kw in [
            "fn ",
            "struct ",
            "enum ",
            "trait ",
            "impl ",
            "mod ",
            "def ",
            "class ",
            "function ",
            "func ",
        ] {
            if let Some(after) = rest.strip_prefix(kw) {
                let ident: String = after
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                    .collect();
                if !ident.is_empty() {
                    return Some(ident);
                }
            }
        }
    }
    None
}
