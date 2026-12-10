use crate::sink::IconSink;

// INFO: Semantic file icon categories resolved from filename or extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileIconKind {
    Rust,
    Go,
    C,
    Cpp,
    Java,
    Python,
    JavaScript,
    TypeScript,
    Html,
    Css,
    Json,
    Yaml,
    Toml,
    Xml,
    Markdown,
    Shell,
    Docker,
    Git,
    Lock,
    Image,
    Video,
    Audio,
    Font,
    Document,
    Config,
    Symlink,
    Generic,
}

impl FileIconKind {
    // INFO: Resolves the appropriate vector icon kind for a file name or extension.
    pub fn from_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();

        // Special developer filenames take precedence over generic extension matching.
        match lower.as_str() {
            "dockerfile" | ".dockerignore" | "docker-compose.yml" | "docker-compose.yaml" => {
                return Self::Docker;
            }
            "makefile" | "gnumakefile" | "justfile" => return Self::Shell,
            "cargo.toml" => return Self::Toml,
            "cargo.lock" | "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml" | "poetry.lock"
            | "composer.lock" | "gemfile.lock" => return Self::Lock,
            "package.json" | "tsconfig.json" | "jsconfig.json" => return Self::Json,
            ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitconfig" => return Self::Git,
            ".env" | ".editorconfig" | ".prettierrc" | ".eslintrc" | ".npmrc" => {
                return Self::Config;
            }
            _ => {}
        }

        if lower.starts_with("dockerfile.") {
            return Self::Docker;
        }
        if lower.starts_with(".env.") {
            return Self::Config;
        }

        let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");

        match ext {
            "rs" => Self::Rust,
            "go" | "mod" | "sum" => Self::Go,
            "c" | "h" => Self::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => Self::Cpp,
            "java" | "kt" | "kts" | "scala" => Self::Java,
            "py" | "pyi" | "pyw" | "ipynb" => Self::Python,
            "js" | "mjs" | "cjs" | "jsx" => Self::JavaScript,
            "ts" | "tsx" | "mts" | "cts" => Self::TypeScript,
            "html" | "htm" | "xhtml" => Self::Html,
            "css" | "scss" | "sass" | "less" | "styl" => Self::Css,
            "json" | "jsonc" | "json5" => Self::Json,
            "yaml" | "yml" => Self::Yaml,
            "toml" => Self::Toml,
            "xml" | "svg" | "plist" | "xsd" => Self::Xml,
            "md" | "mdx" | "rst" | "adoc" => Self::Markdown,
            "sh" | "bash" | "zsh" | "fish" | "ps1" | "bat" | "cmd" => Self::Shell,
            "lock" => Self::Lock,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "avif" | "tiff" => {
                Self::Image
            }
            "mp4" | "mov" | "mkv" | "webm" | "avi" | "flv" => Self::Video,
            "mp3" | "wav" | "ogg" | "flac" | "aac" | "m4a" => Self::Audio,
            "ttf" | "otf" | "woff" | "woff2" | "eot" => Self::Font,
            "txt" | "pdf" | "doc" | "docx" | "csv" | "log" | "rtf" => Self::Document,
            "ini" | "conf" | "cfg" | "properties" => Self::Config,
            _ => Self::Generic,
        }
    }

    // INFO: Restrained semantic accent color for the file icon, falling back to default_color for generic docs.
    pub fn tint_color(&self, default_color: [f32; 4]) -> [f32; 4] {
        let a = default_color[3];
        match self {
            Self::Rust => [0.87, 0.45, 0.30, a],
            Self::Go => [0.36, 0.72, 0.85, a],
            Self::C | Self::Cpp => [0.46, 0.64, 0.86, a],
            Self::Java => [0.85, 0.56, 0.33, a],
            Self::Python => [0.44, 0.66, 0.85, a],
            Self::JavaScript => [0.85, 0.74, 0.35, a],
            Self::TypeScript => [0.38, 0.61, 0.88, a],
            Self::Html => [0.85, 0.46, 0.34, a],
            Self::Css => [0.50, 0.63, 0.88, a],
            Self::Json => [0.82, 0.70, 0.38, a],
            Self::Yaml => [0.71, 0.53, 0.82, a],
            Self::Toml => [0.78, 0.58, 0.43, a],
            Self::Xml => [0.45, 0.74, 0.72, a],
            Self::Markdown => [0.56, 0.71, 0.85, a],
            Self::Shell => [0.45, 0.75, 0.55, a],
            Self::Docker => [0.39, 0.68, 0.88, a],
            Self::Git => [0.84, 0.44, 0.36, a],
            Self::Lock => [0.58, 0.62, 0.68, a],
            Self::Image => [0.74, 0.55, 0.82, a],
            Self::Video => [0.82, 0.48, 0.60, a],
            Self::Audio => [0.46, 0.76, 0.66, a],
            Self::Font => [0.66, 0.62, 0.84, a],
            Self::Config => [0.58, 0.68, 0.78, a],
            Self::Document | Self::Symlink | Self::Generic => default_color,
        }
    }

    // INFO: Draws crisp 2D vector geometry centered at (cx, cy) within a box of `size` px.
    pub fn draw<S: IconSink>(
        &self,
        sink: &mut S,
        cx: f32,
        cy: f32,
        size: f32,
        default_color: [f32; 4],
    ) {
        let color = self.tint_color(default_color);
        let s = (size / 12.0).max(0.5);
        let st = (1.15 * s).max(1.0);

        match self {
            Self::Rust => {
                // Gear ring + cardinal & diagonal teeth
                let r = 3.2 * s;
                draw_rect_outline(sink, cx - r, cy - r, cx + r, cy + r, st, color);
                sink.push_quad(
                    cx - 0.8 * s,
                    cy - 0.8 * s,
                    cx + 0.8 * s,
                    cy + 0.8 * s,
                    color,
                );
                // Cardinal teeth
                sink.push_quad(cx - 0.6 * s, cy - 5.2 * s, cx + 0.6 * s, cy - r, color);
                sink.push_quad(cx - 0.6 * s, cy + r, cx + 0.6 * s, cy + 5.2 * s, color);
                sink.push_quad(cx - 5.2 * s, cy - 0.6 * s, cx - r, cy + 0.6 * s, color);
                sink.push_quad(cx + r, cy - 0.6 * s, cx + 5.2 * s, cy + 0.6 * s, color);
            }
            Self::Go => {
                // Clean geometric G capsule
                let l = cx - 4.0 * s;
                let r = cx + 4.0 * s;
                let t = cy - 4.0 * s;
                let b = cy + 4.0 * s;
                sink.push_line(r, t + 1.0 * s, l + 1.0 * s, t, st, color);
                sink.push_line(l + 1.0 * s, t, l, t + 1.5 * s, st, color);
                sink.push_line(l, t + 1.5 * s, l, b - 1.5 * s, st, color);
                sink.push_line(l, b - 1.5 * s, l + 1.0 * s, b, st, color);
                sink.push_line(l + 1.0 * s, b, r, b - 1.0 * s, st, color);
                sink.push_line(r, b - 1.0 * s, r, cy, st, color);
                sink.push_line(r, cy, cx + 0.5 * s, cy, st, color);
            }
            Self::C => {
                draw_c_arc(sink, cx, cy, s, st, color);
            }
            Self::Cpp => {
                draw_c_arc(sink, cx - 1.6 * s, cy, s * 0.85, st, color);
                // Twin '+' marks
                let p1x = cx + 1.8 * s;
                let p2x = cx + 4.5 * s;
                sink.push_line(p1x - 1.1 * s, cy, p1x + 1.1 * s, cy, st * 0.85, color);
                sink.push_line(p1x, cy - 1.1 * s, p1x, cy + 1.1 * s, st * 0.85, color);
                sink.push_line(p2x - 1.1 * s, cy, p2x + 1.1 * s, cy, st * 0.85, color);
                sink.push_line(p2x, cy - 1.1 * s, p2x, cy + 1.1 * s, st * 0.85, color);
            }
            Self::Java => {
                // Cup body + handle + steam
                draw_rect_outline(
                    sink,
                    cx - 3.6 * s,
                    cy - 0.5 * s,
                    cx + 2.4 * s,
                    cy + 4.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 2.4 * s,
                    cy + 0.4 * s,
                    cx + 4.2 * s,
                    cy + 0.4 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 4.2 * s,
                    cy + 0.4 * s,
                    cx + 4.2 * s,
                    cy + 2.6 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 4.2 * s,
                    cy + 2.6 * s,
                    cx + 2.4 * s,
                    cy + 2.6 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 1.6 * s,
                    cy - 2.2 * s,
                    cx - 1.2 * s,
                    cy - 4.4 * s,
                    st * 0.9,
                    color,
                );
                sink.push_line(
                    cx + 0.6 * s,
                    cy - 2.2 * s,
                    cx + 1.0 * s,
                    cy - 4.4 * s,
                    st * 0.9,
                    color,
                );
            }
            Self::Python => {
                // Interlocking dual geometric loops
                draw_rect_outline(
                    sink,
                    cx - 3.5 * s,
                    cy - 4.5 * s,
                    cx + 1.8 * s,
                    cy + 0.2 * s,
                    st,
                    color,
                );
                draw_rect_outline(
                    sink,
                    cx - 1.8 * s,
                    cy - 0.2 * s,
                    cx + 3.5 * s,
                    cy + 4.5 * s,
                    st,
                    color,
                );
            }
            Self::JavaScript => {
                // Outer frame + J/S strokes
                draw_rect_outline(
                    sink,
                    cx - 4.5 * s,
                    cy - 4.5 * s,
                    cx + 4.5 * s,
                    cy + 4.5 * s,
                    st,
                    color,
                );
                // J
                sink.push_line(
                    cx - 1.0 * s,
                    cy - 2.0 * s,
                    cx - 1.0 * s,
                    cy + 2.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 1.0 * s,
                    cy + 2.2 * s,
                    cx - 2.6 * s,
                    cy + 2.2 * s,
                    st,
                    color,
                );
                // S
                sink.push_line(
                    cx + 2.8 * s,
                    cy - 2.0 * s,
                    cx + 0.8 * s,
                    cy - 2.0 * s,
                    st,
                    color,
                );
                sink.push_line(cx + 0.8 * s, cy - 2.0 * s, cx + 0.8 * s, cy, st, color);
                sink.push_line(cx + 0.8 * s, cy, cx + 2.8 * s, cy, st, color);
                sink.push_line(cx + 2.8 * s, cy, cx + 2.8 * s, cy + 2.2 * s, st, color);
                sink.push_line(
                    cx + 2.8 * s,
                    cy + 2.2 * s,
                    cx + 0.8 * s,
                    cy + 2.2 * s,
                    st,
                    color,
                );
            }
            Self::TypeScript => {
                // Outer frame + T/S strokes
                draw_rect_outline(
                    sink,
                    cx - 4.5 * s,
                    cy - 4.5 * s,
                    cx + 4.5 * s,
                    cy + 4.5 * s,
                    st,
                    color,
                );
                // T
                sink.push_line(
                    cx - 3.0 * s,
                    cy - 2.0 * s,
                    cx - 0.2 * s,
                    cy - 2.0 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 1.6 * s,
                    cy - 2.0 * s,
                    cx - 1.6 * s,
                    cy + 2.2 * s,
                    st,
                    color,
                );
                // S
                sink.push_line(
                    cx + 2.8 * s,
                    cy - 2.0 * s,
                    cx + 0.9 * s,
                    cy - 2.0 * s,
                    st,
                    color,
                );
                sink.push_line(cx + 0.9 * s, cy - 2.0 * s, cx + 0.9 * s, cy, st, color);
                sink.push_line(cx + 0.9 * s, cy, cx + 2.8 * s, cy, st, color);
                sink.push_line(cx + 2.8 * s, cy, cx + 2.8 * s, cy + 2.2 * s, st, color);
                sink.push_line(
                    cx + 2.8 * s,
                    cy + 2.2 * s,
                    cx + 0.9 * s,
                    cy + 2.2 * s,
                    st,
                    color,
                );
            }
            Self::Html | Self::Xml => {
                // Angle brackets < > (plus '/' for Xml)
                sink.push_line(cx - 1.8 * s, cy - 3.2 * s, cx - 4.8 * s, cy, st, color);
                sink.push_line(cx - 4.8 * s, cy, cx - 1.8 * s, cy + 3.2 * s, st, color);
                sink.push_line(cx + 1.8 * s, cy - 3.2 * s, cx + 4.8 * s, cy, st, color);
                sink.push_line(cx + 4.8 * s, cy, cx + 1.8 * s, cy + 3.2 * s, st, color);
                if matches!(self, Self::Xml) {
                    sink.push_line(
                        cx + 1.0 * s,
                        cy - 3.6 * s,
                        cx - 1.0 * s,
                        cy + 3.6 * s,
                        st,
                        color,
                    );
                }
            }
            Self::Css => {
                // '#' hash symbol
                sink.push_line(
                    cx - 1.8 * s,
                    cy - 4.2 * s,
                    cx - 2.4 * s,
                    cy + 4.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 2.4 * s,
                    cy - 4.2 * s,
                    cx + 1.8 * s,
                    cy + 4.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 4.4 * s,
                    cy - 1.6 * s,
                    cx + 4.4 * s,
                    cy - 1.6 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 4.4 * s,
                    cy + 1.6 * s,
                    cx + 4.4 * s,
                    cy + 1.6 * s,
                    st,
                    color,
                );
            }
            Self::Json => {
                // '{' and '}' curly braces
                draw_curly_braces(sink, cx, cy, s, st, color);
            }
            Self::Yaml => {
                // Indented key-value bars
                sink.push_line(
                    cx - 4.2 * s,
                    cy - 3.2 * s,
                    cx - 0.5 * s,
                    cy - 3.2 * s,
                    st,
                    color,
                );
                sink.push_line(cx - 2.0 * s, cy, cx + 4.2 * s, cy, st, color);
                sink.push_line(
                    cx - 2.0 * s,
                    cy + 3.2 * s,
                    cx + 2.8 * s,
                    cy + 3.2 * s,
                    st,
                    color,
                );
            }
            Self::Toml => {
                // '[ ]' section brackets + inner bar
                sink.push_line(
                    cx - 2.0 * s,
                    cy - 4.0 * s,
                    cx - 4.2 * s,
                    cy - 4.0 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 4.2 * s,
                    cy - 4.0 * s,
                    cx - 4.2 * s,
                    cy + 4.0 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 4.2 * s,
                    cy + 4.0 * s,
                    cx - 2.0 * s,
                    cy + 4.0 * s,
                    st,
                    color,
                );

                sink.push_line(
                    cx + 2.0 * s,
                    cy - 4.0 * s,
                    cx + 4.2 * s,
                    cy - 4.0 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 4.2 * s,
                    cy - 4.0 * s,
                    cx + 4.2 * s,
                    cy + 4.0 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 4.2 * s,
                    cy + 4.0 * s,
                    cx + 2.0 * s,
                    cy + 4.0 * s,
                    st,
                    color,
                );

                sink.push_line(cx - 1.8 * s, cy, cx + 1.8 * s, cy, st, color);
            }
            Self::Markdown => {
                // Frame + geometric 'M'
                draw_rect_outline(
                    sink,
                    cx - 4.8 * s,
                    cy - 3.6 * s,
                    cx + 4.8 * s,
                    cy + 3.6 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 2.8 * s,
                    cy + 1.8 * s,
                    cx - 2.8 * s,
                    cy - 1.8 * s,
                    st,
                    color,
                );
                sink.push_line(cx - 2.8 * s, cy - 1.8 * s, cx, cy + 0.5 * s, st, color);
                sink.push_line(cx, cy + 0.5 * s, cx + 2.8 * s, cy - 1.8 * s, st, color);
                sink.push_line(
                    cx + 2.8 * s,
                    cy - 1.8 * s,
                    cx + 2.8 * s,
                    cy + 1.8 * s,
                    st,
                    color,
                );
            }
            Self::Shell => {
                // Prompt '>_'
                sink.push_line(cx - 4.2 * s, cy - 2.8 * s, cx - 0.8 * s, cy, st, color);
                sink.push_line(cx - 0.8 * s, cy, cx - 4.2 * s, cy + 2.8 * s, st, color);
                sink.push_line(
                    cx + 0.4 * s,
                    cy + 2.8 * s,
                    cx + 4.4 * s,
                    cy + 2.8 * s,
                    st,
                    color,
                );
            }
            Self::Docker => {
                // Stacked container blocks + hull base
                draw_rect_outline(
                    sink,
                    cx - 3.6 * s,
                    cy - 3.8 * s,
                    cx - 0.6 * s,
                    cy - 1.0 * s,
                    st * 0.9,
                    color,
                );
                draw_rect_outline(
                    sink,
                    cx + 0.4 * s,
                    cy - 3.8 * s,
                    cx + 3.4 * s,
                    cy - 1.0 * s,
                    st * 0.9,
                    color,
                );
                draw_rect_outline(
                    sink,
                    cx - 3.6 * s,
                    cy - 0.4 * s,
                    cx + 3.4 * s,
                    cy + 2.4 * s,
                    st * 0.9,
                    color,
                );
                sink.push_line(
                    cx - 4.6 * s,
                    cy + 4.0 * s,
                    cx + 4.6 * s,
                    cy + 4.0 * s,
                    st,
                    color,
                );
            }
            Self::Git => {
                // Git branch fork
                sink.push_line(
                    cx - 2.6 * s,
                    cy - 4.2 * s,
                    cx - 2.6 * s,
                    cy + 4.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 2.6 * s,
                    cy + 1.2 * s,
                    cx + 2.4 * s,
                    cy - 1.4 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 2.4 * s,
                    cy - 1.4 * s,
                    cx + 2.4 * s,
                    cy - 3.2 * s,
                    st,
                    color,
                );
                sink.push_quad(
                    cx - 3.8 * s,
                    cy - 4.8 * s,
                    cx - 1.4 * s,
                    cy - 2.6 * s,
                    color,
                );
                sink.push_quad(
                    cx - 3.8 * s,
                    cy + 2.6 * s,
                    cx - 1.4 * s,
                    cy + 4.8 * s,
                    color,
                );
                sink.push_quad(
                    cx + 1.2 * s,
                    cy - 4.4 * s,
                    cx + 3.6 * s,
                    cy - 2.2 * s,
                    color,
                );
            }
            Self::Lock => {
                // Padlock shackle + body
                draw_rect_outline(
                    sink,
                    cx - 2.2 * s,
                    cy - 4.5 * s,
                    cx + 2.2 * s,
                    cy - 0.5 * s,
                    st,
                    color,
                );
                draw_rect_outline(
                    sink,
                    cx - 3.6 * s,
                    cy - 0.5 * s,
                    cx + 3.6 * s,
                    cy + 4.5 * s,
                    st,
                    color,
                );
                sink.push_quad(
                    cx - 0.7 * s,
                    cy + 1.2 * s,
                    cx + 0.7 * s,
                    cy + 2.8 * s,
                    color,
                );
            }
            Self::Image => {
                // Photo frame + mountain peak + sun
                draw_rect_outline(
                    sink,
                    cx - 4.8 * s,
                    cy - 4.0 * s,
                    cx + 4.8 * s,
                    cy + 4.0 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 3.8 * s,
                    cy + 3.0 * s,
                    cx - 1.0 * s,
                    cy - 0.5 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 1.0 * s,
                    cy - 0.5 * s,
                    cx + 1.2 * s,
                    cy + 1.8 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 1.2 * s,
                    cy + 1.8 * s,
                    cx + 2.6 * s,
                    cy + 0.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 2.6 * s,
                    cy + 0.2 * s,
                    cx + 4.0 * s,
                    cy + 3.0 * s,
                    st,
                    color,
                );
                sink.push_quad(
                    cx + 1.5 * s,
                    cy - 2.6 * s,
                    cx + 3.1 * s,
                    cy - 1.0 * s,
                    color,
                );
            }
            Self::Video => {
                // Frame + play triangle
                draw_rect_outline(
                    sink,
                    cx - 4.8 * s,
                    cy - 3.8 * s,
                    cx + 4.8 * s,
                    cy + 3.8 * s,
                    st,
                    color,
                );
                sink.push_line(cx - 1.4 * s, cy - 2.0 * s, cx + 2.4 * s, cy, st, color);
                sink.push_line(cx + 2.4 * s, cy, cx - 1.4 * s, cy + 2.0 * s, st, color);
                sink.push_line(
                    cx - 1.4 * s,
                    cy + 2.0 * s,
                    cx - 1.4 * s,
                    cy - 2.0 * s,
                    st,
                    color,
                );
            }
            Self::Audio => {
                // 3-bar equalizer
                sink.push_line(
                    cx - 3.0 * s,
                    cy - 1.5 * s,
                    cx - 3.0 * s,
                    cy + 3.5 * s,
                    st * 1.15,
                    color,
                );
                sink.push_line(cx, cy - 4.0 * s, cx, cy + 3.5 * s, st * 1.15, color);
                sink.push_line(
                    cx + 3.0 * s,
                    cy - 2.4 * s,
                    cx + 3.0 * s,
                    cy + 3.5 * s,
                    st * 1.15,
                    color,
                );
            }
            Self::Font => {
                // Geometric 'A'
                sink.push_line(cx, cy - 4.2 * s, cx - 3.6 * s, cy + 4.2 * s, st, color);
                sink.push_line(cx, cy - 4.2 * s, cx + 3.6 * s, cy + 4.2 * s, st, color);
                sink.push_line(
                    cx - 2.2 * s,
                    cy + 1.2 * s,
                    cx + 2.2 * s,
                    cy + 1.2 * s,
                    st,
                    color,
                );
            }
            Self::Document => {
                draw_doc_outline(sink, cx, cy, s, st, color);
                sink.push_line(
                    cx - 2.0 * s,
                    cy - 0.5 * s,
                    cx + 2.0 * s,
                    cy - 0.5 * s,
                    st * 0.9,
                    color,
                );
                sink.push_line(
                    cx - 2.0 * s,
                    cy + 1.8 * s,
                    cx + 2.0 * s,
                    cy + 1.8 * s,
                    st * 0.9,
                    color,
                );
            }
            Self::Config => {
                // Two horizontal slider tracks with knobs
                sink.push_line(
                    cx - 4.5 * s,
                    cy - 2.0 * s,
                    cx + 4.5 * s,
                    cy - 2.0 * s,
                    st,
                    color,
                );
                sink.push_quad(
                    cx - 2.4 * s,
                    cy - 3.4 * s,
                    cx - 0.4 * s,
                    cy - 0.6 * s,
                    color,
                );
                sink.push_line(
                    cx - 4.5 * s,
                    cy + 2.0 * s,
                    cx + 4.5 * s,
                    cy + 2.0 * s,
                    st,
                    color,
                );
                sink.push_quad(
                    cx + 0.6 * s,
                    cy + 0.6 * s,
                    cx + 2.6 * s,
                    cy + 3.4 * s,
                    color,
                );
            }
            Self::Symlink => {
                draw_doc_outline(sink, cx, cy, s, st, color);
                // Small up-right arrow inside
                sink.push_line(
                    cx - 1.6 * s,
                    cy + 2.2 * s,
                    cx + 1.8 * s,
                    cy - 1.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx - 0.2 * s,
                    cy - 1.2 * s,
                    cx + 1.8 * s,
                    cy - 1.2 * s,
                    st,
                    color,
                );
                sink.push_line(
                    cx + 1.8 * s,
                    cy - 1.2 * s,
                    cx + 1.8 * s,
                    cy + 0.8 * s,
                    st,
                    color,
                );
            }
            Self::Generic => {
                draw_doc_outline(sink, cx, cy, s, st, color);
            }
        }
    }
}

// INFO: Convenience helper resolving and drawing a file icon directly from filename and symlink flag.
pub fn draw_file_icon<S: IconSink>(
    sink: &mut S,
    name: &str,
    is_symlink: bool,
    cx: f32,
    cy: f32,
    size: f32,
    default_color: [f32; 4],
) {
    let kind = if is_symlink {
        FileIconKind::Symlink
    } else {
        FileIconKind::from_name(name)
    };
    kind.draw(sink, cx, cy, size, default_color);
}

fn draw_rect_outline<S: IconSink>(
    sink: &mut S,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    stroke: f32,
    color: [f32; 4],
) {
    sink.push_quad(x0, y0, x1, y0 + stroke, color);
    sink.push_quad(x0, y1 - stroke, x1, y1, color);
    sink.push_quad(x0, y0, x0 + stroke, y1, color);
    sink.push_quad(x1 - stroke, y0, x1, y1, color);
}

fn draw_doc_outline<S: IconSink>(sink: &mut S, cx: f32, cy: f32, s: f32, st: f32, color: [f32; 4]) {
    let l = cx - 3.6 * s;
    let r = cx + 3.6 * s;
    let t = cy - 4.6 * s;
    let b = cy + 4.6 * s;
    let fold = 2.4 * s;
    sink.push_line(l, t, r - fold, t, st, color);
    sink.push_line(r - fold, t, r, t + fold, st, color);
    sink.push_line(r, t + fold, r, b, st, color);
    sink.push_line(r, b, l, b, st, color);
    sink.push_line(l, b, l, t, st, color);
    // Fold crease
    sink.push_line(r - fold, t, r - fold, t + fold, st * 0.85, color);
    sink.push_line(r - fold, t + fold, r, t + fold, st * 0.85, color);
}

fn draw_c_arc<S: IconSink>(sink: &mut S, cx: f32, cy: f32, s: f32, st: f32, color: [f32; 4]) {
    sink.push_line(
        cx + 3.0 * s,
        cy - 2.6 * s,
        cx + 1.0 * s,
        cy - 4.0 * s,
        st,
        color,
    );
    sink.push_line(
        cx + 1.0 * s,
        cy - 4.0 * s,
        cx - 2.2 * s,
        cy - 3.2 * s,
        st,
        color,
    );
    sink.push_line(cx - 2.2 * s, cy - 3.2 * s, cx - 3.4 * s, cy, st, color);
    sink.push_line(cx - 3.4 * s, cy, cx - 2.2 * s, cy + 3.2 * s, st, color);
    sink.push_line(
        cx - 2.2 * s,
        cy + 3.2 * s,
        cx + 1.0 * s,
        cy + 4.0 * s,
        st,
        color,
    );
    sink.push_line(
        cx + 1.0 * s,
        cy + 4.0 * s,
        cx + 3.0 * s,
        cy + 2.6 * s,
        st,
        color,
    );
}

fn draw_curly_braces<S: IconSink>(
    sink: &mut S,
    cx: f32,
    cy: f32,
    s: f32,
    st: f32,
    color: [f32; 4],
) {
    // Left '{'
    sink.push_line(
        cx - 1.2 * s,
        cy - 4.2 * s,
        cx - 2.8 * s,
        cy - 3.2 * s,
        st,
        color,
    );
    sink.push_line(
        cx - 2.8 * s,
        cy - 3.2 * s,
        cx - 2.8 * s,
        cy - 0.8 * s,
        st,
        color,
    );
    sink.push_line(cx - 2.8 * s, cy - 0.8 * s, cx - 4.2 * s, cy, st, color);
    sink.push_line(cx - 4.2 * s, cy, cx - 2.8 * s, cy + 0.8 * s, st, color);
    sink.push_line(
        cx - 2.8 * s,
        cy + 0.8 * s,
        cx - 2.8 * s,
        cy + 3.2 * s,
        st,
        color,
    );
    sink.push_line(
        cx - 2.8 * s,
        cy + 3.2 * s,
        cx - 1.2 * s,
        cy + 4.2 * s,
        st,
        color,
    );
    // Right '}'
    sink.push_line(
        cx + 1.2 * s,
        cy - 4.2 * s,
        cx + 2.8 * s,
        cy - 3.2 * s,
        st,
        color,
    );
    sink.push_line(
        cx + 2.8 * s,
        cy - 3.2 * s,
        cx + 2.8 * s,
        cy - 0.8 * s,
        st,
        color,
    );
    sink.push_line(cx + 2.8 * s, cy - 0.8 * s, cx + 4.2 * s, cy, st, color);
    sink.push_line(cx + 4.2 * s, cy, cx + 2.8 * s, cy + 0.8 * s, st, color);
    sink.push_line(
        cx + 2.8 * s,
        cy + 0.8 * s,
        cx + 2.8 * s,
        cy + 3.2 * s,
        st,
        color,
    );
    sink.push_line(
        cx + 2.8 * s,
        cy + 3.2 * s,
        cx + 1.2 * s,
        cy + 4.2 * s,
        st,
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sink::MockIconSink;

    #[test]
    fn test_file_icon_kind_resolution() {
        assert_eq!(FileIconKind::from_name("main.rs"), FileIconKind::Rust);
        assert_eq!(FileIconKind::from_name("server.go"), FileIconKind::Go);
        assert_eq!(FileIconKind::from_name("engine.c"), FileIconKind::C);
        assert_eq!(FileIconKind::from_name("renderer.cpp"), FileIconKind::Cpp);
        assert_eq!(FileIconKind::from_name("App.java"), FileIconKind::Java);
        assert_eq!(FileIconKind::from_name("train.py"), FileIconKind::Python);
        assert_eq!(
            FileIconKind::from_name("index.js"),
            FileIconKind::JavaScript
        );
        assert_eq!(FileIconKind::from_name("App.tsx"), FileIconKind::TypeScript);
        assert_eq!(FileIconKind::from_name("index.html"), FileIconKind::Html);
        assert_eq!(FileIconKind::from_name("styles.css"), FileIconKind::Css);
        assert_eq!(FileIconKind::from_name("package.json"), FileIconKind::Json);
        assert_eq!(FileIconKind::from_name("ci.yml"), FileIconKind::Yaml);
        assert_eq!(FileIconKind::from_name("Cargo.toml"), FileIconKind::Toml);
        assert_eq!(FileIconKind::from_name("icon.svg"), FileIconKind::Xml);
        assert_eq!(FileIconKind::from_name("README.md"), FileIconKind::Markdown);
        assert_eq!(FileIconKind::from_name("Makefile"), FileIconKind::Shell);
        assert_eq!(FileIconKind::from_name("Dockerfile"), FileIconKind::Docker);
        assert_eq!(FileIconKind::from_name(".gitignore"), FileIconKind::Git);
        assert_eq!(FileIconKind::from_name("Cargo.lock"), FileIconKind::Lock);
        assert_eq!(FileIconKind::from_name("hero.png"), FileIconKind::Image);
        assert_eq!(FileIconKind::from_name("demo.mp4"), FileIconKind::Video);
        assert_eq!(FileIconKind::from_name("bell.wav"), FileIconKind::Audio);
        assert_eq!(FileIconKind::from_name("AkssoraUI.ttf"), FileIconKind::Font);
        assert_eq!(FileIconKind::from_name("notes.txt"), FileIconKind::Document);
        assert_eq!(FileIconKind::from_name(".env"), FileIconKind::Config);
        assert_eq!(
            FileIconKind::from_name("unknown.xyz"),
            FileIconKind::Generic
        );
    }

    #[test]
    fn test_draw_file_icon_emits_primitives_for_all_kinds() {
        let kinds = [
            FileIconKind::Rust,
            FileIconKind::Go,
            FileIconKind::C,
            FileIconKind::Cpp,
            FileIconKind::Java,
            FileIconKind::Python,
            FileIconKind::JavaScript,
            FileIconKind::TypeScript,
            FileIconKind::Html,
            FileIconKind::Css,
            FileIconKind::Json,
            FileIconKind::Yaml,
            FileIconKind::Toml,
            FileIconKind::Xml,
            FileIconKind::Markdown,
            FileIconKind::Shell,
            FileIconKind::Docker,
            FileIconKind::Git,
            FileIconKind::Lock,
            FileIconKind::Image,
            FileIconKind::Video,
            FileIconKind::Audio,
            FileIconKind::Font,
            FileIconKind::Document,
            FileIconKind::Config,
            FileIconKind::Symlink,
            FileIconKind::Generic,
        ];
        for kind in kinds {
            let mut sink = MockIconSink::default();
            kind.draw(&mut sink, 10.0, 10.0, 12.0, [0.8, 0.8, 0.8, 1.0]);
            assert!(
                !sink.quads.is_empty() || !sink.lines.is_empty() || !sink.rounded_rects.is_empty(),
                "icon kind {:?} emitted no geometry",
                kind
            );
        }
    }
}
