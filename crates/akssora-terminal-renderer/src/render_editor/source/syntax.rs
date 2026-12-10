use akssora_terminal_config::Theme;

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::vertex::GlyphVertex;

const KEYWORDS: &[&str] = &[
    "fn",
    "let",
    "mut",
    "pub",
    "struct",
    "enum",
    "impl",
    "trait",
    "match",
    "if",
    "else",
    "return",
    "for",
    "in",
    "while",
    "loop",
    "break",
    "continue",
    "const",
    "static",
    "use",
    "mod",
    "type",
    "where",
    "async",
    "await",
    "move",
    "ref",
    "self",
    "Self",
    "super",
    "crate",
    "as",
    "dyn",
    "unsafe",
    "true",
    "false",
    "None",
    "Some",
    "Ok",
    "Err",
    "def",
    "class",
    "import",
    "from",
    "function",
    "var",
    "export",
    "default",
    "interface",
    "extends",
    "implements",
    "package",
    "func",
    "switch",
    "case",
    "try",
    "catch",
    "throw",
    "finally",
    "new",
    "null",
    "undefined",
];

// INFO: Renders a single visible source line with restrained, readable semantic syntax coloring.
#[allow(clippy::too_many_arguments)]
pub fn render_syntax_highlighted_line(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    verts: &mut Vec<GlyphVertex>,
    line: &str,
    start_x: f32,
    y: f32,
    max_w: f32,
    theme: &Theme,
    screen_w: f32,
    screen_h: f32,
) {
    if line.is_empty() || max_w <= 0.0 {
        return;
    }

    let comment_col = theme.text_muted;
    let string_col = [
        akssora_theme::DEFAULT_SYNTAX_STRING[0],
        akssora_theme::DEFAULT_SYNTAX_STRING[1],
        akssora_theme::DEFAULT_SYNTAX_STRING[2],
        theme.foreground[3],
    ];
    let number_col = [
        akssora_theme::DEFAULT_SYNTAX_NUMBER[0],
        akssora_theme::DEFAULT_SYNTAX_NUMBER[1],
        akssora_theme::DEFAULT_SYNTAX_NUMBER[2],
        theme.foreground[3],
    ];
    let keyword_col = theme.accent;
    let type_col = [
        akssora_theme::DEFAULT_SYNTAX_TYPE[0],
        akssora_theme::DEFAULT_SYNTAX_TYPE[1],
        akssora_theme::DEFAULT_SYNTAX_TYPE[2],
        theme.foreground[3],
    ];

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut cur_x = start_x;
    let end_x = start_x + max_w;

    while i < len && cur_x < end_x {
        // Line comment (`//` or `#`)
        if (bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/') || bytes[i] == b'#' {
            let rest = &line[i..];
            renderer.render_text(
                queue,
                fonts,
                verts,
                rest,
                cur_x,
                y,
                (end_x - cur_x).max(0.0),
                comment_col,
                false,
                screen_w,
                screen_h,
            );
            break;
        }

        // String literal (`"..."` or `'...'`)
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let slice = &line[start..i];
            renderer.render_text(
                queue,
                fonts,
                verts,
                slice,
                cur_x,
                y,
                (end_x - cur_x).max(0.0),
                string_col,
                false,
                screen_w,
                screen_h,
            );
            cur_x += slice.chars().count() as f32 * fonts.cell_w;
            continue;
        }

        // Identifier / keyword / type
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let is_kw = KEYWORDS.contains(&word);
            let is_type = !is_kw && word.as_bytes()[0].is_ascii_uppercase();
            let col = if is_kw {
                keyword_col
            } else if is_type {
                type_col
            } else {
                theme.foreground
            };
            renderer.render_text(
                queue,
                fonts,
                verts,
                word,
                cur_x,
                y,
                (end_x - cur_x).max(0.0),
                col,
                false,
                screen_w,
                screen_h,
            );
            cur_x += word.len() as f32 * fonts.cell_w;
            continue;
        }

        // Number literal
        if bytes[i].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            let num = &line[start..i];
            renderer.render_text(
                queue,
                fonts,
                verts,
                num,
                cur_x,
                y,
                (end_x - cur_x).max(0.0),
                number_col,
                false,
                screen_w,
                screen_h,
            );
            cur_x += num.len() as f32 * fonts.cell_w;
            continue;
        }

        // Plain punctuation / whitespace / UTF-8 run
        let start = i;
        if let Some(ch) = line[i..].chars().next() {
            i += ch.len_utf8();
        } else {
            i += 1;
        }
        while i < len {
            let b = bytes[i];
            if b.is_ascii_alphanumeric()
                || b == b'_'
                || b == b'"'
                || b == b'\''
                || b == b'#'
                || (b == b'/' && i + 1 < len && bytes[i + 1] == b'/')
            {
                break;
            }
            if let Some(ch) = line[i..].chars().next() {
                i += ch.len_utf8();
            } else {
                i += 1;
            }
        }
        let plain = &line[start..i];
        renderer.render_text(
            queue,
            fonts,
            verts,
            plain,
            cur_x,
            y,
            (end_x - cur_x).max(0.0),
            theme.foreground,
            false,
            screen_w,
            screen_h,
        );
        cur_x += plain.chars().count() as f32 * fonts.cell_w;
    }
}
