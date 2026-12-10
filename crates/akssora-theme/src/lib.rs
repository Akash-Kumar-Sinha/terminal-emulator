use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// INFO: Converts 8-bit sRGB channels into normalized linear-ready RGBA [0.0..1.0] with full alpha.
pub const fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

// INFO: Converts 8-bit sRGB channels and alpha [0.0..1.0] into normalized RGBA.
pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]
}

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

// INFO: Terminal color representation supporting standard defaults, 256 indexed colors, and 24-bit truecolor.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Color {
    #[default]
    Default,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

impl Color {
    pub fn is_default(&self) -> bool {
        matches!(self, Color::Default)
    }
}

// INFO: Global semantic color tokens used across Akssora Terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorToken {
    Background,
    Foreground,
    Accent,
    SidebarBackground,
    HeaderBackground,
    TitleBarBackground,
    TerminalBackground,
    EditorBackground,
    CodeReviewBackground,
    SelectionBackground,
    TextPrimary,
    TextSecondary,
    TextMuted,
    Success,
    Warning,
    Danger,
    DiffAdded,
    DiffModified,
    DiffDeleted,
    DiffRenamed,
    SyntaxKeyword,
    SyntaxString,
    SyntaxNumber,
    SyntaxType,
    SyntaxComment,
}

impl ColorToken {
    pub const ALL: &'static [ColorToken] = &[
        Self::Background,
        Self::Foreground,
        Self::Accent,
        Self::SidebarBackground,
        Self::HeaderBackground,
        Self::TitleBarBackground,
        Self::TerminalBackground,
        Self::EditorBackground,
        Self::CodeReviewBackground,
        Self::SelectionBackground,
        Self::TextPrimary,
        Self::TextSecondary,
        Self::TextMuted,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::DiffAdded,
        Self::DiffModified,
        Self::DiffDeleted,
        Self::DiffRenamed,
        Self::SyntaxKeyword,
        Self::SyntaxString,
        Self::SyntaxNumber,
        Self::SyntaxType,
        Self::SyntaxComment,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Background => "app.background",
            Self::Foreground => "app.foreground",
            Self::Accent => "app.accent",
            Self::SidebarBackground => "surface.sidebar",
            Self::HeaderBackground => "surface.header",
            Self::TitleBarBackground => "surface.title_bar",
            Self::TerminalBackground => "surface.terminal",
            Self::EditorBackground => "surface.editor",
            Self::CodeReviewBackground => "surface.code_review",
            Self::SelectionBackground => "surface.selection",
            Self::TextPrimary => "text.primary",
            Self::TextSecondary => "text.secondary",
            Self::TextMuted => "text.muted",
            Self::Success => "semantic.success",
            Self::Warning => "semantic.warning",
            Self::Danger => "semantic.danger",
            Self::DiffAdded => "git.diff_added",
            Self::DiffModified => "git.diff_modified",
            Self::DiffDeleted => "git.diff_deleted",
            Self::DiffRenamed => "git.diff_renamed",
            Self::SyntaxKeyword => "syntax.keyword",
            Self::SyntaxString => "syntax.string",
            Self::SyntaxNumber => "syntax.number",
            Self::SyntaxType => "syntax.type",
            Self::SyntaxComment => "syntax.comment",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Background => "App Background",
            Self::Foreground => "Default Foreground",
            Self::Accent => "Primary Accent",
            Self::SidebarBackground => "Sidebar Surface",
            Self::HeaderBackground => "Header Surface",
            Self::TitleBarBackground => "Title Bar Surface",
            Self::TerminalBackground => "Terminal Surface",
            Self::EditorBackground => "Editor Surface",
            Self::CodeReviewBackground => "Code Review Surface",
            Self::SelectionBackground => "Selection Highlight",
            Self::TextPrimary => "Primary Text",
            Self::TextSecondary => "Secondary Text",
            Self::TextMuted => "Muted Text",
            Self::Success => "Success Status",
            Self::Warning => "Warning Status",
            Self::Danger => "Danger / Error Status",
            Self::DiffAdded => "Git Diff Added",
            Self::DiffModified => "Git Diff Modified",
            Self::DiffDeleted => "Git Diff Deleted",
            Self::DiffRenamed => "Git Diff Renamed",
            Self::SyntaxKeyword => "Syntax Keyword",
            Self::SyntaxString => "Syntax String",
            Self::SyntaxNumber => "Syntax Number",
            Self::SyntaxType => "Syntax Type",
            Self::SyntaxComment => "Syntax Comment",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Background => "Primary base canvas background color",
            Self::Foreground => "Default code and terminal foreground color",
            Self::Accent => "Focus indicators, active pills, and primary highlights",
            Self::SidebarBackground => "Left/right sidebars and file explorer background",
            Self::HeaderBackground => "Top application header background",
            Self::TitleBarBackground => "Horizontal tab bar surface background",
            Self::TerminalBackground => "Terminal pane background surface",
            Self::EditorBackground => "Code editor canvas background surface",
            Self::CodeReviewBackground => "Code Review workspace background surface",
            Self::SelectionBackground => "Text and row selection background",
            Self::TextPrimary => "High-emphasis UI text color",
            Self::TextSecondary => "Medium-emphasis UI labels and inactive tabs",
            Self::TextMuted => "Low-emphasis metadata, timestamps, and hints",
            Self::Success => "Success badges and clean state indicators",
            Self::Warning => "Warning badges and caution indicators",
            Self::Danger => "Errors, delete actions, and destructive alerts",
            Self::DiffAdded => "Git added line gutter and diff indicator",
            Self::DiffModified => "Git modified line gutter and diff indicator",
            Self::DiffDeleted => "Git deleted line gutter and diff indicator",
            Self::DiffRenamed => "Git renamed file indicator",
            Self::SyntaxKeyword => "Editor syntax highlighting for language keywords",
            Self::SyntaxString => "Editor syntax highlighting for string literals",
            Self::SyntaxNumber => "Editor syntax highlighting for numeric literals",
            Self::SyntaxType => "Editor syntax highlighting for types and structs",
            Self::SyntaxComment => "Editor syntax highlighting for comments",
        }
    }

    // INFO: Curated developer-friendly hex presets for stepping through colors in Settings UI.
    pub const fn presets(self) -> &'static [&'static str] {
        match self {
            Self::Background
            | Self::TerminalBackground
            | Self::EditorBackground
            | Self::CodeReviewBackground => {
                &["#000000", "#0A0A0D", "#0F1117", "#14161D", "#1B1E28"]
            }
            Self::SidebarBackground | Self::HeaderBackground | Self::TitleBarBackground => {
                &["#060608", "#0E1015", "#12151C", "#181B24", "#1F2330"]
            }
            Self::SelectionBackground => &["#1E293B", "#263348", "#2B3A55", "#334155", "#3B2F4A"],
            Self::Accent | Self::SyntaxKeyword => &[
                "#3B82F6", "#60A5FA", "#8B5CF6", "#10B981", "#F59E0B", "#EC4899",
            ],
            Self::Foreground | Self::TextPrimary => &["#F8FAFC", "#E5E7EB", "#D4D4D8", "#CBD5E1"],
            Self::TextSecondary => &["#9CA3AF", "#94A3B8", "#A1A1AA", "#B4BDC8"],
            Self::TextMuted | Self::SyntaxComment => &["#6B7280", "#64748B", "#71717A", "#52525B"],
            Self::Success | Self::DiffAdded | Self::SyntaxString => {
                &["#22C55E", "#4ADE80", "#86EFAC", "#10B981", "#34D399"]
            }
            Self::Warning | Self::DiffModified | Self::SyntaxNumber => {
                &["#EAB308", "#FACC15", "#F59E0B", "#FB923C", "#D97706"]
            }
            Self::Danger | Self::DiffDeleted => &["#EF4444", "#F87171", "#E11D48", "#DC2626"],
            Self::DiffRenamed | Self::SyntaxType => {
                &["#38BDF8", "#60A5FA", "#818CF8", "#2DD4BF", "#A78BFA"]
            }
        }
    }
}

// INFO: Default syntax colors shared across editor and code review renderers.
pub const DEFAULT_SYNTAX_STRING: [f32; 4] = [0.56, 0.78, 0.56, 1.0];
pub const DEFAULT_SYNTAX_NUMBER: [f32; 4] = [0.84, 0.66, 0.44, 1.0];
pub const DEFAULT_SYNTAX_TYPE: [f32; 4] = [0.56, 0.74, 0.90, 1.0];

// INFO: Parses `#RRGGBB` or `#RRGGBBAA` hex strings into normalized RGBA floats.
pub fn from_hex(hex: &str) -> Option<[f32; 4]> {
    let s = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if s.len() != 6 && s.len() != 8 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    let a = if s.len() == 8 {
        u8::from_str_radix(&s[6..8], 16).ok()? as f32 / 255.0
    } else {
        1.0
    };
    Some([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a])
}

// INFO: Formats normalized RGBA floats into an uppercase `#RRGGBB` hex string.
pub fn to_hex(rgba: [f32; 4]) -> String {
    let r = (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

// INFO: User-configurable per-token color overrides persisted in application configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorOverrides {
    pub entries: BTreeMap<String, String>,
}

impl ColorOverrides {
    pub fn get(&self, token: ColorToken) -> Option<[f32; 4]> {
        self.entries.get(token.key()).and_then(|h| from_hex(h))
    }

    pub fn hex_for(&self, token: ColorToken) -> Option<&str> {
        self.entries.get(token.key()).map(|s| s.as_str())
    }

    pub fn set_hex(&mut self, token: ColorToken, hex: &str) -> Result<(), String> {
        let rgba = from_hex(hex).ok_or_else(|| format!("Invalid hex color: {hex}"))?;
        self.entries.insert(token.key().to_string(), to_hex(rgba));
        Ok(())
    }

    pub fn set_rgba(&mut self, token: ColorToken, rgba: [f32; 4]) {
        self.entries.insert(token.key().to_string(), to_hex(rgba));
    }

    pub fn clear(&mut self, token: ColorToken) {
        self.entries.remove(token.key());
    }

    pub fn clear_all(&mut self) {
        self.entries.clear();
    }

    // INFO: Steps through curated presets for a token (+1 forward, -1 backward).
    pub fn step_preset(&mut self, token: ColorToken, delta: i32) {
        let presets = token.presets();
        if presets.is_empty() {
            return;
        }
        let cur_idx = self
            .entries
            .get(token.key())
            .and_then(|cur| presets.iter().position(|p| p.eq_ignore_ascii_case(cur)));
        let next_idx = match cur_idx {
            Some(i) => {
                let len = presets.len() as i32;
                ((i as i32 + delta).rem_euclid(len)) as usize
            }
            None => {
                if delta >= 0 {
                    0
                } else {
                    presets.len() - 1
                }
            }
        };
        let _ = self.set_hex(token, presets[next_idx]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_roundtrip_and_overrides() {
        let rgba = from_hex("#3B82F6").expect("valid hex");
        assert_eq!(to_hex(rgba), "#3B82F6");

        let mut ov = ColorOverrides::default();
        assert!(ov.get(ColorToken::Accent).is_none());
        ov.step_preset(ColorToken::Accent, 1);
        assert!(ov.get(ColorToken::Accent).is_some());
        ov.clear(ColorToken::Accent);
        assert!(ov.get(ColorToken::Accent).is_none());
    }
}
