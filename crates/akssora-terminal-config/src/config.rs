use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::font::{FontConfig, UiFontWeight};
use crate::keybinding::Keybindings;
use crate::layout::TabLayoutPreference;
use crate::theme::Theme;
use crate::window::WindowConfig;

pub const CURRENT_SCHEMA_VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LineNumberMode {
    Off,
    #[default]
    Absolute,
    Relative,
}

impl LineNumberMode {
    pub const ALL: &'static [LineNumberMode] = &[
        LineNumberMode::Off,
        LineNumberMode::Absolute,
        LineNumberMode::Relative,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Absolute => "Absolute",
            Self::Relative => "Relative",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "off" | "false" | "hidden" => Some(Self::Off),
            "absolute" | "on" | "true" | "shown" => Some(Self::Absolute),
            "relative" => Some(Self::Relative),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BellMode {
    None,
    #[default]
    Visual,
}

impl BellMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Visual => "Visual Flash",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::None => Self::Visual,
            Self::Visual => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsCategory {
    Appearance,
    Terminal,
    Keyboard,
    Workspace,
    Editor,
    Performance,
    PrivacySecurity,
    Colors,
}

// INFO: GitLens-inspired Git intelligence preferences persisted in user configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GitIntelligenceConfig {
    pub current_line_blame: bool,
    pub full_file_blame: bool,
    pub gutter_annotations: bool,
    pub codelens_enabled: bool,
    pub heatmap_enabled: bool,
    pub annotation_opacity: f32,
    pub history_page_size: usize,
    pub auto_refresh: bool,
    pub date_format: String,
}

impl Default for GitIntelligenceConfig {
    fn default() -> Self {
        Self {
            current_line_blame: true,
            full_file_blame: false,
            gutter_annotations: true,
            codelens_enabled: true,
            heatmap_enabled: false,
            annotation_opacity: 0.65,
            history_page_size: 100,
            auto_refresh: true,
            date_format: "relative".to_string(),
        }
    }
}

// INFO: Actionable configuration validation error returned by Config::validate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigValidationError {
    pub field: &'static str,
    pub message: String,
}

// INFO: Root configuration model aggregating appearance, terminal, workspace, editor, performance, privacy, and keybindings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub schema_version: u32,
    #[serde(skip)]
    pub theme: Theme,
    pub theme_name: String,
    pub font: FontConfig,
    pub ui_font_family: String,
    pub ui_font_weight: UiFontWeight,
    pub ui_font_size: f32,
    pub ui_scale: f32,
    pub window_opacity: f32,
    pub window: WindowConfig,
    pub tab_layout: TabLayoutPreference,
    pub keybindings: Keybindings,
    pub sidebar_width: f32,

    // Terminal settings
    pub default_shell: String,
    pub shell_args: Vec<String>,
    pub default_cwd: String,
    pub scrollback_limit: usize,
    pub cursor_style: String, // "Block", "Beam", "Underline"
    pub cursor_blink: bool,
    pub copy_on_select: bool,
    pub right_click_paste: bool,
    pub bell_mode: BellMode,

    // Workspace & Code Review settings
    pub restore_session: bool,
    pub confirm_exit_running: bool,
    pub new_tab_inherit_cwd: bool,
    pub split_pane_inherit_cwd: bool,
    pub code_review_diff_mode: String, // "Unified", "Split"
    pub code_review_file_sidebar_width: f32,
    pub code_review_show_find_bar: bool,

    // Editor & Vim settings
    pub editor_font_size: f32,
    pub tab_size: usize,
    pub insert_spaces: bool,
    pub line_height: f32,
    pub line_numbers: bool,
    pub line_number_mode: LineNumberMode,
    pub line_wrap: bool,
    pub format_on_save: bool,
    pub auto_save: bool,
    pub markdown_formatter: String,
    pub vim_mode: bool,
    pub vim_unnamed_system_clipboard: bool,
    pub vim_status_bar: bool,
    pub autocomplete_symbols: bool,

    // Performance settings
    pub animations_enabled: bool,
    pub target_fps: u32,
    pub background_git_polling: bool,
    pub gpu_power_preference: String, // "HighPerformance", "LowPower"

    // Privacy & Security settings
    pub history_retention_days: u32,
    pub history_max_entries: usize,
    pub redact_sensitive_commands: bool,
    pub clipboard_clear_on_exit: bool,
    pub debug_logging: bool,
    pub telemetry_enabled: bool,

    // Git Intelligence settings
    pub git_intelligence: GitIntelligenceConfig,

    // Global Color Manager overrides
    pub color_overrides: akssora_theme::ColorOverrides,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            theme: Theme::default(),
            theme_name: "Akssora Pure Black".to_string(),
            font: FontConfig::default(),
            ui_font_family: "Akssora UI".to_string(),
            ui_font_weight: UiFontWeight::Regular,
            ui_font_size: 12.0,
            ui_scale: 1.0,
            window_opacity: 1.0,
            window: WindowConfig::default(),
            tab_layout: TabLayoutPreference::default(),
            keybindings: Keybindings::default(),
            sidebar_width: 240.0,
            default_shell: String::new(),
            shell_args: Vec::new(),
            default_cwd: String::new(),
            scrollback_limit: 10_000,
            cursor_style: "Block".to_string(),
            cursor_blink: true,
            copy_on_select: false,
            right_click_paste: true,
            bell_mode: BellMode::Visual,
            restore_session: true,
            confirm_exit_running: true,
            new_tab_inherit_cwd: true,
            split_pane_inherit_cwd: true,
            code_review_diff_mode: "Unified".to_string(),
            code_review_file_sidebar_width: 240.0,
            code_review_show_find_bar: false,
            editor_font_size: 16.0,
            tab_size: 4,
            insert_spaces: true,
            line_height: 1.2,
            line_numbers: true,
            line_number_mode: LineNumberMode::Absolute,
            line_wrap: true,
            format_on_save: false,
            auto_save: false,
            markdown_formatter: "builtin".to_string(),
            vim_mode: true,
            vim_unnamed_system_clipboard: false,
            vim_status_bar: true,
            autocomplete_symbols: true,
            animations_enabled: true,
            target_fps: 60,
            background_git_polling: true,
            gpu_power_preference: "HighPerformance".to_string(),
            history_retention_days: 90,
            history_max_entries: 5_000,
            redact_sensitive_commands: true,
            clipboard_clear_on_exit: false,
            debug_logging: false,
            telemetry_enabled: false,
            git_intelligence: GitIntelligenceConfig::default(),
            color_overrides: akssora_theme::ColorOverrides::default(),
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::load()
    }

    pub fn config_path() -> PathBuf {
        if let Ok(dir) = std::env::var("AKSSORA_CONFIG_DIR") {
            PathBuf::from(dir).join("config.json")
        } else if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
            PathBuf::from(home)
                .join(".config")
                .join("akssora")
                .join("config.json")
        } else {
            PathBuf::from(".config").join("akssora").join("config.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(data) => match Self::from_json_str(&data) {
                    Ok((cfg, migrated)) => {
                        if migrated {
                            let _ = cfg.save();
                        }
                        return cfg;
                    }
                    Err(_) => {
                        // INFO: Preserve corrupted config for inspection and attempt backup recovery.
                        let corrupted_path = path.with_extension("json.corrupted");
                        let _ = std::fs::copy(&path, &corrupted_path);
                        let bak_path = path.with_extension("json.bak");
                        if bak_path.exists()
                            && let Ok(bak_data) = std::fs::read_to_string(&bak_path)
                            && let Ok((cfg, _)) = Self::from_json_str(&bak_data)
                        {
                            return cfg;
                        }
                    }
                },
                Err(_) => {}
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Err(errs) = self.validate() {
            let msg = errs
                .into_iter()
                .map(|e| format!("{}: {}", e.field, e.message))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("cannot save invalid configuration: {msg}"),
            ));
        }

        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if path.exists() {
            let bak_path = path.with_extension("json.bak");
            let _ = std::fs::copy(&path, &bak_path);
        }
        let json = self.to_json();
        let tmp_path = path.with_extension("json.tmp");
        std::fs::write(&tmp_path, json)?;
        std::fs::rename(&tmp_path, &path)?;
        Ok(())
    }

    // INFO: Parses JSON with v1->v2 schema migration, graceful field defaults, and theme synchronization.
    pub fn from_json_str(json_str: &str) -> Result<(Self, bool), String> {
        let val: serde_json::Value =
            serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
        let obj = val
            .as_object()
            .ok_or_else(|| "configuration root must be a JSON object".to_string())?;

        let version = obj
            .get("schema_version")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32;
        let migrated = version < CURRENT_SCHEMA_VERSION;

        let mut cfg: Config = serde_json::from_value(val.clone()).unwrap_or_default();

        // INFO: Migrate legacy v1 flat keys when present.
        if version <= 1 {
            if let Some(layout_str) = obj.get("tab_layout").and_then(|v| v.as_str()) {
                cfg.tab_layout = TabLayoutPreference::parse(layout_str);
            }
            if let Some(sz) = obj.get("font_size").and_then(|v| v.as_f64()) {
                cfg.font.size = (sz as f32).clamp(FontConfig::MIN_SIZE, FontConfig::MAX_SIZE);
                cfg.editor_font_size = cfg.font.size;
            }
            if let Some(w) = obj.get("window_width").and_then(|v| v.as_u64())
                && w >= 400
            {
                cfg.window.width = w as u32;
            }
            if let Some(h) = obj.get("window_height").and_then(|v| v.as_u64())
                && h >= 300
            {
                cfg.window.height = h as u32;
            }
            if let Some(theme_str) = obj.get("theme").and_then(|v| v.as_str()) {
                cfg.theme_name = theme_str.to_string();
            }
        }

        cfg.schema_version = CURRENT_SCHEMA_VERSION;
        cfg.sanitize();
        cfg.theme = Theme::from_name(&cfg.theme_name);
        cfg.line_numbers = cfg.line_number_mode != LineNumberMode::Off;
        Ok((cfg, migrated))
    }

    pub fn apply_json(&mut self, json_str: &str) {
        if let Ok((cfg, _)) = Self::from_json_str(json_str) {
            *self = cfg;
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn sanitize(&mut self) {
        self.font.size = self
            .font
            .size
            .clamp(FontConfig::MIN_SIZE, FontConfig::MAX_SIZE);
        self.ui_font_size = self
            .ui_font_size
            .clamp(FontConfig::MIN_SIZE, FontConfig::MAX_SIZE);
        self.editor_font_size = self
            .editor_font_size
            .clamp(FontConfig::MIN_SIZE, FontConfig::MAX_SIZE);
        self.ui_scale = self.ui_scale.clamp(0.8, 1.5);
        self.window_opacity = self.window_opacity.clamp(0.5, 1.0);
        self.window.width = self.window.width.max(400);
        self.window.height = self.window.height.max(300);
        self.sidebar_width = self.sidebar_width.clamp(160.0, 480.0);
        self.scrollback_limit = self.scrollback_limit.clamp(500, 100_000);
        self.tab_size = self.tab_size.clamp(1, 16);
        self.line_height = self.line_height.clamp(0.8, 3.0);
        self.code_review_file_sidebar_width =
            self.code_review_file_sidebar_width.clamp(140.0, 600.0);
        self.history_max_entries = self.history_max_entries.clamp(100, 100_000);
        if !matches!(self.cursor_style.as_str(), "Block" | "Beam" | "Underline") {
            self.cursor_style = "Block".to_string();
        }
        if !matches!(self.code_review_diff_mode.as_str(), "Unified" | "Split") {
            self.code_review_diff_mode = "Unified".to_string();
        }
        if !matches!(
            self.gpu_power_preference.as_str(),
            "HighPerformance" | "LowPower"
        ) {
            self.gpu_power_preference = "HighPerformance".to_string();
        }
        if !matches!(self.target_fps, 30 | 60 | 120 | 144) {
            self.target_fps = 60;
        }
    }

    // INFO: Validates all configuration values and returns actionable errors if out of supported bounds.
    pub fn validate(&self) -> Result<(), Vec<ConfigValidationError>> {
        let mut errors = Vec::new();
        if !(FontConfig::MIN_SIZE..=FontConfig::MAX_SIZE).contains(&self.font.size) {
            errors.push(ConfigValidationError {
                field: "font.size",
                message: format!(
                    "must be between {} and {} (got {})",
                    FontConfig::MIN_SIZE,
                    FontConfig::MAX_SIZE,
                    self.font.size
                ),
            });
        }
        if !(FontConfig::MIN_SIZE..=FontConfig::MAX_SIZE).contains(&self.ui_font_size) {
            errors.push(ConfigValidationError {
                field: "ui_font_size",
                message: format!(
                    "must be between {} and {} (got {})",
                    FontConfig::MIN_SIZE,
                    FontConfig::MAX_SIZE,
                    self.ui_font_size
                ),
            });
        }
        if !(FontConfig::MIN_SIZE..=FontConfig::MAX_SIZE).contains(&self.editor_font_size) {
            errors.push(ConfigValidationError {
                field: "editor_font_size",
                message: format!(
                    "must be between {} and {} (got {})",
                    FontConfig::MIN_SIZE,
                    FontConfig::MAX_SIZE,
                    self.editor_font_size
                ),
            });
        }
        if !(0.8..=1.5).contains(&self.ui_scale) {
            errors.push(ConfigValidationError {
                field: "ui_scale",
                message: format!("must be between 0.8 and 1.5 (got {})", self.ui_scale),
            });
        }
        if !(0.5..=1.0).contains(&self.window_opacity) {
            errors.push(ConfigValidationError {
                field: "window_opacity",
                message: format!("must be between 0.5 and 1.0 (got {})", self.window_opacity),
            });
        }
        if self.window.width < 400 || self.window.height < 300 {
            errors.push(ConfigValidationError {
                field: "window",
                message: "window dimensions must be at least 400x300".to_string(),
            });
        }
        if !(500..=100_000).contains(&self.scrollback_limit) {
            errors.push(ConfigValidationError {
                field: "scrollback_limit",
                message: format!(
                    "must be between 500 and 100000 (got {})",
                    self.scrollback_limit
                ),
            });
        }
        if !(1..=16).contains(&self.tab_size) {
            errors.push(ConfigValidationError {
                field: "tab_size",
                message: format!("must be between 1 and 16 (got {})", self.tab_size),
            });
        }
        if !(0.8..=3.0).contains(&self.line_height) {
            errors.push(ConfigValidationError {
                field: "line_height",
                message: format!("must be between 0.8 and 3.0 (got {})", self.line_height),
            });
        }
        if !matches!(self.cursor_style.as_str(), "Block" | "Beam" | "Underline") {
            errors.push(ConfigValidationError {
                field: "cursor_style",
                message: format!("unsupported cursor_style '{}'", self.cursor_style),
            });
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn reset_category(&mut self, category: SettingsCategory) {
        let def = Self::default();
        match category {
            SettingsCategory::Appearance => {
                self.theme_name = def.theme_name;
                self.theme = def.theme;
                self.font = def.font;
                self.ui_font_family = def.ui_font_family;
                self.ui_font_weight = def.ui_font_weight;
                self.ui_font_size = def.ui_font_size;
                self.ui_scale = def.ui_scale;
                self.window_opacity = def.window_opacity;
                self.cursor_style = def.cursor_style;
                self.cursor_blink = def.cursor_blink;
            }
            SettingsCategory::Terminal => {
                self.default_shell = def.default_shell;
                self.shell_args = def.shell_args;
                self.default_cwd = def.default_cwd;
                self.scrollback_limit = def.scrollback_limit;
                self.copy_on_select = def.copy_on_select;
                self.right_click_paste = def.right_click_paste;
                self.bell_mode = def.bell_mode;
            }
            SettingsCategory::Keyboard => {
                self.keybindings = def.keybindings;
            }
            SettingsCategory::Workspace => {
                self.tab_layout = def.tab_layout;
                self.sidebar_width = def.sidebar_width;
                self.restore_session = def.restore_session;
                self.confirm_exit_running = def.confirm_exit_running;
                self.new_tab_inherit_cwd = def.new_tab_inherit_cwd;
                self.split_pane_inherit_cwd = def.split_pane_inherit_cwd;
                self.code_review_diff_mode = def.code_review_diff_mode;
                self.code_review_file_sidebar_width = def.code_review_file_sidebar_width;
                self.code_review_show_find_bar = def.code_review_show_find_bar;
            }
            SettingsCategory::Editor => {
                self.editor_font_size = def.editor_font_size;
                self.tab_size = def.tab_size;
                self.insert_spaces = def.insert_spaces;
                self.line_height = def.line_height;
                self.line_numbers = def.line_numbers;
                self.line_number_mode = def.line_number_mode;
                self.line_wrap = def.line_wrap;
                self.format_on_save = def.format_on_save;
                self.auto_save = def.auto_save;
                self.markdown_formatter = def.markdown_formatter;
                self.vim_mode = def.vim_mode;
                self.vim_unnamed_system_clipboard = def.vim_unnamed_system_clipboard;
                self.vim_status_bar = def.vim_status_bar;
                self.autocomplete_symbols = def.autocomplete_symbols;
            }
            SettingsCategory::Performance => {
                self.animations_enabled = def.animations_enabled;
                self.target_fps = def.target_fps;
                self.background_git_polling = def.background_git_polling;
                self.gpu_power_preference = def.gpu_power_preference;
            }
            SettingsCategory::PrivacySecurity => {
                self.history_retention_days = def.history_retention_days;
                self.history_max_entries = def.history_max_entries;
                self.redact_sensitive_commands = def.redact_sensitive_commands;
                self.clipboard_clear_on_exit = def.clipboard_clear_on_exit;
                self.debug_logging = def.debug_logging;
                self.telemetry_enabled = def.telemetry_enabled;
            }
            SettingsCategory::Colors => {
                self.color_overrides.clear_all();
            }
        }
    }

    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    pub fn export_to_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, self.to_json())?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn import_from_file(path: &std::path::Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read config '{}': {e}", path.display()))?;
        let (cfg, _) = Self::from_json_str(&content)?;
        if let Err(errs) = cfg.validate() {
            let msg = errs
                .into_iter()
                .map(|e| format!("{}: {}", e.field, e.message))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(format!("invalid configuration: {msg}"));
        }
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validation_and_export_import_roundtrip() {
        let mut cfg = Config::default();
        assert!(cfg.validate().is_ok());

        cfg.font.size = 2.0;
        let errs = cfg.validate().unwrap_err();
        assert_eq!(errs[0].field, "font.size");

        cfg.font.size = 15.0;
        cfg.tab_size = 2;
        cfg.theme_name = "Obsidian Zinc".to_string();
        cfg.scrollback_limit = 25_000;
        let tmp =
            std::env::temp_dir().join(format!("akssora_cfg_test_{}.json", std::process::id()));
        cfg.export_to_file(&tmp).expect("export config");
        let imported = Config::import_from_file(&tmp).expect("import config");
        assert_eq!(imported.font.size, 15.0);
        assert_eq!(imported.tab_size, 2);
        assert_eq!(imported.theme_name, "Obsidian Zinc");
        assert_eq!(imported.theme.name, "Obsidian Zinc");
        assert_eq!(imported.scrollback_limit, 25_000);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_v1_migration_and_corrupted_recovery() {
        let v1_json = r#"{
            "schema_version": 1,
            "tab_layout": "Sidebar",
            "font_size": 17,
            "window_width": 1280,
            "window_height": 720,
            "theme": "Midnight Slate"
        }"#;
        let (cfg, migrated) = Config::from_json_str(v1_json).expect("v1 migration");
        assert!(migrated);
        assert_eq!(cfg.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(cfg.tab_layout, TabLayoutPreference::Sidebar);
        assert_eq!(cfg.font.size, 17.0);
        assert_eq!(cfg.window.width, 1280);
        assert_eq!(cfg.window.height, 720);
        assert_eq!(cfg.theme_name, "Midnight Slate");
        assert_eq!(cfg.theme.name, "Midnight Slate");

        assert!(Config::from_json_str("{ not valid json").is_err());
    }

    #[test]
    fn test_reset_category_and_reset_all() {
        let mut cfg = Config::default();
        cfg.scrollback_limit = 50_000;
        cfg.tab_size = 8;
        cfg.reset_category(SettingsCategory::Terminal);
        assert_eq!(cfg.scrollback_limit, 10_000);
        assert_eq!(cfg.tab_size, 8);
        cfg.reset_all();
        assert_eq!(cfg.tab_size, 4);
    }
}
