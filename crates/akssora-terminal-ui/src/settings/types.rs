use akssora_terminal_config::{
    Action, ColorToken, LineNumberMode, SettingsCategory, TabLayoutPreference,
};

// INFO: Category tabs for the Settings view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Appearance,
    Theme,
    Terminal,
    Keyboard,
    Workspace,
    Editor,
    Performance,
    Privacy,
}

impl SettingsTab {
    pub const ALL: &'static [SettingsTab] = &[
        SettingsTab::Appearance,
        SettingsTab::Theme,
        SettingsTab::Terminal,
        SettingsTab::Keyboard,
        SettingsTab::Workspace,
        SettingsTab::Editor,
        SettingsTab::Performance,
        SettingsTab::Privacy,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Theme => "Theme",
            Self::Terminal => "Terminal",
            Self::Keyboard => "Keyboard",
            Self::Workspace => "Workspace",
            Self::Editor => "Editor",
            Self::Performance => "Performance",
            Self::Privacy => "Privacy & Security",
        }
    }

    pub fn category(&self) -> SettingsCategory {
        match self {
            Self::Appearance => SettingsCategory::Appearance,
            Self::Theme => SettingsCategory::Colors,
            Self::Terminal => SettingsCategory::Terminal,
            Self::Keyboard => SettingsCategory::Keyboard,
            Self::Workspace => SettingsCategory::Workspace,
            Self::Editor => SettingsCategory::Editor,
            Self::Performance => SettingsCategory::Performance,
            Self::Privacy => SettingsCategory::PrivacySecurity,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsBadge {
    None,
    NewTerminals,
    RestartRequired,
}

impl SettingsBadge {
    pub fn label(&self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::NewTerminals => Some("New terminals"),
            Self::RestartRequired => Some("Restart required"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsControlKind {
    Toggle(bool),
    Cycle(String),
    Stepper {
        value_label: String,
        minus: SettingsAction,
        plus: SettingsAction,
        reset: SettingsAction,
    },
    Color {
        hex_label: String,
        rgba_u8: [u8; 4],
        token: ColorToken,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsRow {
    pub title: &'static str,
    pub description: &'static str,
    pub category_label: &'static str,
    pub badge: SettingsBadge,
    pub control: SettingsControlKind,
    pub action: SettingsAction,
}

// INFO: Interactive actions available on the Settings interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsAction {
    SelectTab(SettingsTab),
    FocusSearch,
    ClearSearch,
    ResetCategory,
    ResetAll,
    ExportConfig,
    ImportConfig,

    // Appearance
    CycleTheme,
    DecreaseFontSize,
    IncreaseFontSize,
    ResetFontSize,
    DecreaseUiFontSize,
    IncreaseUiFontSize,
    ResetUiFontSize,
    CycleUiFontWeight,
    DecreaseUiScale,
    IncreaseUiScale,
    ResetUiScale,
    DecreaseOpacity,
    IncreaseOpacity,
    ResetOpacity,
    CycleCursorStyle,
    ToggleCursorBlink,

    // Terminal
    CycleDefaultShell,
    CycleDefaultCwd,
    DecreaseScrollback,
    IncreaseScrollback,
    ResetScrollback,
    ToggleCopyOnSelect,
    ToggleRightClickPaste,
    CycleBellMode,

    // Workspace & Code Review
    ToggleLayoutDropdown,
    SelectLayout(TabLayoutPreference),
    ToggleRestoreSession,
    ToggleConfirmExit,
    ToggleNewTabInheritCwd,
    ToggleSplitInheritCwd,
    ToggleCodeReviewDiffMode,
    ToggleCodeReviewFindBar,

    // Editor
    DecreaseEditorFontSize,
    IncreaseEditorFontSize,
    ResetEditorFontSize,
    ToggleLineNumberDropdown,
    SelectLineNumberMode(LineNumberMode),
    CycleTabSize,
    ToggleInsertSpaces,
    CycleLineHeight,
    ToggleLineWrap,
    ToggleFormatOnSave,
    ToggleAutoSave,
    ToggleVimMode,
    ToggleVimClipboard,
    ToggleVimStatusBar,
    ToggleAutocompleteSymbols,
    ToggleGitCurrentLineBlame,
    ToggleGitFullFileBlame,
    ToggleGitCodeLens,
    ToggleGitHeatmap,
    DecreaseGitAnnotationOpacity,
    IncreaseGitAnnotationOpacity,
    ResetGitAnnotationOpacity,
    ToggleGitAutoRefresh,

    // Performance
    ToggleAnimations,
    CycleTargetFps,
    ToggleBackgroundGitPolling,
    CycleGpuPowerPreference,

    // Privacy & Security
    CycleHistoryRetention,
    CycleHistoryMaxEntries,
    ToggleRedactSensitive,
    ToggleClearClipboardOnExit,
    ToggleDebugLogging,
    ToggleTelemetryDisabledInfo,

    // Keybindings
    KeybindingSearchClick,
    KeybindingResetAll,
    KeybindingRebind(Action),

    // Global Color / Theme Manager
    StepColorPrev(ColorToken),
    StepColorNext(ColorToken),
    EditColor(ColorToken),
    ResetColor(ColorToken),
}
