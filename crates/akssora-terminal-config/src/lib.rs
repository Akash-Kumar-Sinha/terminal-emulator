pub mod color;
pub mod config;
pub mod design_system;
pub mod font;
pub mod keybinding;
pub mod layout;
pub mod theme;
pub mod window;

pub use color::{Color, ColorOverrides, ColorToken, from_hex, rgb, srgb_to_linear, to_hex};
pub use config::{
    BellMode, CURRENT_SCHEMA_VERSION, Config, ConfigValidationError, GitIntelligenceConfig,
    LineNumberMode, SettingsCategory,
};
pub use design_system::{DesignTokens, InteractionState, SurfaceRole};
pub use font::{FontConfig, UiFontWeight};
pub use keybinding::{Action, ConflictWarning, KeybindingScope, Keybindings};
pub use layout::TabLayoutPreference;
pub use theme::{ButtonName, ButtonState, PanelName, Theme};
pub use window::WindowConfig;
