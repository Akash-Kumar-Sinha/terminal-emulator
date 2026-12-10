use super::types::{SettingsAction, SettingsBadge, SettingsControlKind, SettingsRow, SettingsTab};
use akssora_terminal_config::{Action, Config, LineNumberMode, TabLayoutPreference};

pub struct SettingsView;

impl SettingsView {
    pub const NAV_WIDTH: f32 = 165.0;
    pub const CONTENT_OFFSET_X: f32 = 215.0;
    pub const ROW_GAP: f32 = 10.0;
    pub const LINE_NUMBER_DROPDOWN_WIDTH: f32 = 260.0;
    pub const LAYOUT_OPTION_COUNT: usize = 2;

    pub fn tab_button_rect(
        tab_idx: usize,
        workspace_x: f32,
        workspace_y: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let x = workspace_x + 30.0;
        let tab_w = Self::NAV_WIDTH;
        let tab_h = (cell_h + 12.0).max(32.0);
        let start_y = Self::tab_content_start_y(workspace_y, cell_h);
        let y = start_y + tab_idx as f32 * (tab_h + 6.0);
        (x, y, tab_w, tab_h)
    }

    pub fn tab_content_start_y(workspace_y: f32, cell_h: f32) -> f32 {
        workspace_y + cell_h * 2.0 + 42.0
    }

    pub fn content_x(workspace_x: f32) -> f32 {
        workspace_x + Self::CONTENT_OFFSET_X
    }

    pub fn content_width(workspace_w: f32) -> f32 {
        (workspace_w - Self::CONTENT_OFFSET_X - 36.0).max(240.0)
    }

    pub fn btn_h(cell_h: f32) -> f32 {
        (cell_h + 10.0).max(28.0)
    }

    // ── Top Search & Action Toolbar ──────────────────────────────────────────

    pub fn search_box_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let x = Self::content_x(workspace_x);
        let y = Self::tab_content_start_y(workspace_y, cell_h);
        let w = (Self::content_width(workspace_w) - 340.0).max(180.0);
        let h = Self::btn_h(cell_h);
        (x, y, w, h)
    }

    pub fn toolbar_buttons(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> [(SettingsAction, &'static str, (f32, f32, f32, f32)); 4] {
        let (sx, sy, sw, sh) = Self::search_box_rect(workspace_x, workspace_y, workspace_w, cell_h);
        let mut x = sx + sw + 10.0;
        let specs = [
            (SettingsAction::ResetCategory, "Reset Tab", 82.0),
            (SettingsAction::ResetAll, "Reset All", 78.0),
            (SettingsAction::ExportConfig, "Export", 66.0),
            (SettingsAction::ImportConfig, "Import", 66.0),
        ];
        let mut out = [
            (
                SettingsAction::ResetCategory,
                "Reset Tab",
                (0.0, 0.0, 0.0, 0.0),
            ),
            (SettingsAction::ResetAll, "Reset All", (0.0, 0.0, 0.0, 0.0)),
            (SettingsAction::ExportConfig, "Export", (0.0, 0.0, 0.0, 0.0)),
            (SettingsAction::ImportConfig, "Import", (0.0, 0.0, 0.0, 0.0)),
        ];
        for (i, (act, label, bw)) in specs.into_iter().enumerate() {
            out[i] = (act, label, (x, sy, bw, sh));
            x += bw + 6.0;
        }
        out
    }

    pub fn rows_start_y(workspace_y: f32, cell_h: f32) -> f32 {
        Self::tab_content_start_y(workspace_y, cell_h) + Self::btn_h(cell_h) + 18.0
    }

    pub fn row_height(cell_h: f32) -> f32 {
        (cell_h * 2.0 + 24.0).max(58.0)
    }

    pub fn row_rect(
        visible_idx: usize,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let x = Self::content_x(workspace_x);
        let w = Self::content_width(workspace_w);
        let h = Self::row_height(cell_h);
        let y = Self::rows_start_y(workspace_y, cell_h) + visible_idx as f32 * (h + Self::ROW_GAP);
        (x, y, w, h)
    }

    pub fn max_visible_rows(workspace_y: f32, workspace_h: f32, cell_h: f32) -> usize {
        let start = Self::rows_start_y(workspace_y, cell_h) - workspace_y;
        let avail = (workspace_h - start - 20.0).max(0.0);
        let step = Self::row_height(cell_h) + Self::ROW_GAP;
        (avail / step).floor().max(1.0) as usize
    }

    pub fn stepper_rects(
        row: (f32, f32, f32, f32),
        cell_h: f32,
    ) -> (
        (f32, f32, f32, f32),
        (f32, f32, f32, f32),
        (f32, f32, f32, f32),
        (f32, f32, f32, f32),
    ) {
        let (rx, ry, rw, rh) = row;
        let bh = Self::btn_h(cell_h);
        let by = ry + (rh - bh) * 0.5;
        let reset_w = 56.0;
        let plus_w = 28.0;
        let val_w = 72.0;
        let minus_w = 28.0;
        let reset_x = rx + rw - reset_w - 12.0;
        let plus_x = reset_x - plus_w - 6.0;
        let val_x = plus_x - val_w - 4.0;
        let minus_x = val_x - minus_w - 4.0;
        (
            (minus_x, by, minus_w, bh),
            (val_x, by, val_w, bh),
            (plus_x, by, plus_w, bh),
            (reset_x, by, reset_w, bh),
        )
    }

    pub fn button_control_rect(row: (f32, f32, f32, f32), cell_h: f32) -> (f32, f32, f32, f32) {
        let (rx, ry, rw, rh) = row;
        let bh = Self::btn_h(cell_h);
        let bw = 176.0;
        (rx + rw - bw - 12.0, ry + (rh - bh) * 0.5, bw, bh)
    }

    pub fn toggle_control_rect(row: (f32, f32, f32, f32), cell_h: f32) -> (f32, f32, f32, f32) {
        let (rx, ry, rw, rh) = row;
        let bh = Self::btn_h(cell_h);
        let bw = 96.0;
        (rx + rw - bw - 12.0, ry + (rh - bh) * 0.5, bw, bh)
    }

    pub fn build_rows(tab: SettingsTab, config: &Config, search_query: &str) -> Vec<SettingsRow> {
        let q = search_query.trim().to_ascii_lowercase();
        if !q.is_empty() {
            let mut all = Vec::new();
            for &t in &[
                SettingsTab::Appearance,
                SettingsTab::Theme,
                SettingsTab::Terminal,
                SettingsTab::Workspace,
                SettingsTab::Editor,
                SettingsTab::Performance,
                SettingsTab::Privacy,
            ] {
                for row in Self::rows_for_tab(t, config) {
                    if row.title.to_ascii_lowercase().contains(&q)
                        || row.description.to_ascii_lowercase().contains(&q)
                        || row.category_label.to_ascii_lowercase().contains(&q)
                    {
                        all.push(row);
                    }
                }
            }
            return all;
        }
        Self::rows_for_tab(tab, config)
    }

    fn rows_for_tab(tab: SettingsTab, config: &Config) -> Vec<SettingsRow> {
        match tab {
            SettingsTab::Appearance => vec![
                SettingsRow {
                    title: "Color Theme",
                    description: "Select the active color palette for terminal, header, and panels",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.theme_name.clone()),
                    action: SettingsAction::CycleTheme,
                },
                SettingsRow {
                    title: "Terminal Font Size",
                    description: "Font size in pixels used for terminal panes and output",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!("{:.0} px", config.font.size),
                        minus: SettingsAction::DecreaseFontSize,
                        plus: SettingsAction::IncreaseFontSize,
                        reset: SettingsAction::ResetFontSize,
                    },
                    action: SettingsAction::ResetFontSize,
                },
                SettingsRow {
                    title: "UI Font Size",
                    description: "Font size in pixels for header, sidebar, explorer, and settings",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!("{:.0} px", config.ui_font_size),
                        minus: SettingsAction::DecreaseUiFontSize,
                        plus: SettingsAction::IncreaseUiFontSize,
                        reset: SettingsAction::ResetUiFontSize,
                    },
                    action: SettingsAction::ResetUiFontSize,
                },
                SettingsRow {
                    title: "UI Font Weight",
                    description: "Weight of the Akssora UI geometric sans-serif interface typeface",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.ui_font_weight.label().to_string()),
                    action: SettingsAction::CycleUiFontWeight,
                },
                SettingsRow {
                    title: "UI Scale",
                    description: "Global interface scaling factor (0.80x to 1.50x)",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!("{:.2}x", config.ui_scale),
                        minus: SettingsAction::DecreaseUiScale,
                        plus: SettingsAction::IncreaseUiScale,
                        reset: SettingsAction::ResetUiScale,
                    },
                    action: SettingsAction::ResetUiScale,
                },
                SettingsRow {
                    title: "Window Opacity",
                    description: "Surface opacity level where supported by the compositor",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!("{:.0}%", config.window_opacity * 100.0),
                        minus: SettingsAction::DecreaseOpacity,
                        plus: SettingsAction::IncreaseOpacity,
                        reset: SettingsAction::ResetOpacity,
                    },
                    action: SettingsAction::ResetOpacity,
                },
                SettingsRow {
                    title: "Cursor Style",
                    description: "Terminal cursor shape: Block, Beam, or Underline",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.cursor_style.clone()),
                    action: SettingsAction::CycleCursorStyle,
                },
                SettingsRow {
                    title: "Cursor Blink",
                    description: "Blink the active terminal cursor at a 530ms interval",
                    category_label: "Appearance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.cursor_blink),
                    action: SettingsAction::ToggleCursorBlink,
                },
            ],
            SettingsTab::Terminal => vec![
                SettingsRow {
                    title: "Default Shell",
                    description: "Shell executable spawned for new terminal sessions",
                    category_label: "Terminal",
                    badge: SettingsBadge::NewTerminals,
                    control: SettingsControlKind::Cycle(if config.default_shell.is_empty() {
                        "System Default".to_string()
                    } else {
                        config.default_shell.clone()
                    }),
                    action: SettingsAction::CycleDefaultShell,
                },
                SettingsRow {
                    title: "Default Working Directory",
                    description: "Initial directory when opening a new session",
                    category_label: "Terminal",
                    badge: SettingsBadge::NewTerminals,
                    control: SettingsControlKind::Cycle(if config.default_cwd.is_empty() {
                        "Inherit / Home".to_string()
                    } else {
                        config.default_cwd.clone()
                    }),
                    action: SettingsAction::CycleDefaultCwd,
                },
                SettingsRow {
                    title: "Scrollback Limit",
                    description: "Maximum lines retained in terminal scrollback history",
                    category_label: "Terminal",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!("{} ln", config.scrollback_limit),
                        minus: SettingsAction::DecreaseScrollback,
                        plus: SettingsAction::IncreaseScrollback,
                        reset: SettingsAction::ResetScrollback,
                    },
                    action: SettingsAction::ResetScrollback,
                },
                SettingsRow {
                    title: "Copy on Select",
                    description: "Automatically copy terminal text selection to clipboard on release",
                    category_label: "Terminal",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.copy_on_select),
                    action: SettingsAction::ToggleCopyOnSelect,
                },
                SettingsRow {
                    title: "Right-Click Paste",
                    description: "Paste clipboard contents on right-click inside a terminal pane",
                    category_label: "Terminal",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.right_click_paste),
                    action: SettingsAction::ToggleRightClickPaste,
                },
                SettingsRow {
                    title: "Bell Mode",
                    description: "How terminal BEL (0x07) events are surfaced",
                    category_label: "Terminal",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.bell_mode.label().to_string()),
                    action: SettingsAction::CycleBellMode,
                },
            ],
            SettingsTab::Keyboard => Vec::new(),
            SettingsTab::Workspace => vec![
                SettingsRow {
                    title: "Tab Layout",
                    description: "Display open tabs in the top Title Bar or left Sidebar",
                    category_label: "Workspace",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.tab_layout.label().to_string()),
                    action: SettingsAction::ToggleLayoutDropdown,
                },
                SettingsRow {
                    title: "Restore Session on Startup",
                    description: "Restore previous tab layout and working directories on launch",
                    category_label: "Workspace",
                    badge: SettingsBadge::RestartRequired,
                    control: SettingsControlKind::Toggle(config.restore_session),
                    action: SettingsAction::ToggleRestoreSession,
                },
                SettingsRow {
                    title: "Confirm Exit with Running Processes",
                    description: "Prompt before closing when terminal processes are still running",
                    category_label: "Workspace",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.confirm_exit_running),
                    action: SettingsAction::ToggleConfirmExit,
                },
                SettingsRow {
                    title: "New Tab Inherits Working Directory",
                    description: "Open new tabs in the active terminal's working directory",
                    category_label: "Workspace",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.new_tab_inherit_cwd),
                    action: SettingsAction::ToggleNewTabInheritCwd,
                },
                SettingsRow {
                    title: "Split Pane Inherits Working Directory",
                    description: "Open split panes in the focused pane's working directory",
                    category_label: "Workspace",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.split_pane_inherit_cwd),
                    action: SettingsAction::ToggleSplitInheritCwd,
                },
                SettingsRow {
                    title: "Code Review Diff Mode",
                    description: "Render git diffs in Unified or Side-by-Side Split layout",
                    category_label: "Workspace",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.code_review_diff_mode.clone()),
                    action: SettingsAction::ToggleCodeReviewDiffMode,
                },
                SettingsRow {
                    title: "Code Review Find Bar",
                    description: "Show the file/diff search bar by default in Code Review",
                    category_label: "Workspace",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.code_review_show_find_bar),
                    action: SettingsAction::ToggleCodeReviewFindBar,
                },
            ],
            SettingsTab::Editor => vec![
                SettingsRow {
                    title: "Editor Font Size",
                    description: "Font size in pixels used inside the code editor",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!("{:.0} px", config.editor_font_size),
                        minus: SettingsAction::DecreaseEditorFontSize,
                        plus: SettingsAction::IncreaseEditorFontSize,
                        reset: SettingsAction::ResetEditorFontSize,
                    },
                    action: SettingsAction::ResetEditorFontSize,
                },
                SettingsRow {
                    title: "Line Numbers",
                    description: "Gutter line numbering mode: Off, Absolute, or Relative",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(
                        config.line_number_mode.label().to_string(),
                    ),
                    action: SettingsAction::ToggleLineNumberDropdown,
                },
                SettingsRow {
                    title: "Tab Width",
                    description: "Number of columns per indentation stop",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(format!("{} spaces", config.tab_size)),
                    action: SettingsAction::CycleTabSize,
                },
                SettingsRow {
                    title: "Insert Spaces",
                    description: "Insert spaces instead of literal tab characters",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.insert_spaces),
                    action: SettingsAction::ToggleInsertSpaces,
                },
                SettingsRow {
                    title: "Line Height",
                    description: "Vertical line spacing multiplier for editor text",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(format!("{:.1}x", config.line_height)),
                    action: SettingsAction::CycleLineHeight,
                },
                SettingsRow {
                    title: "Word Wrap",
                    description: "Wrap long lines at the editor viewport boundary",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.line_wrap),
                    action: SettingsAction::ToggleLineWrap,
                },
                SettingsRow {
                    title: "Format on Save",
                    description: "Automatically format supported files when saving",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.format_on_save),
                    action: SettingsAction::ToggleFormatOnSave,
                },
                SettingsRow {
                    title: "Auto Save",
                    description: "Persist modified editor buffers automatically",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.auto_save),
                    action: SettingsAction::ToggleAutoSave,
                },
                SettingsRow {
                    title: "Vim Mode",
                    description: "Enable modal Normal/Insert/Visual editing keybindings",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.vim_mode),
                    action: SettingsAction::ToggleVimMode,
                },
                SettingsRow {
                    title: "Vim System Clipboard",
                    description: "Sync Vim unnamed register yanks and pastes with system clipboard",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.vim_unnamed_system_clipboard),
                    action: SettingsAction::ToggleVimClipboard,
                },
                SettingsRow {
                    title: "Vim Status Bar",
                    description: "Display current Vim mode and cursor coordinates in editor footer",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.vim_status_bar),
                    action: SettingsAction::ToggleVimStatusBar,
                },
                SettingsRow {
                    title: "Autocomplete Symbols",
                    description: "Auto-close matching brackets, parentheses, and quotes",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.autocomplete_symbols),
                    action: SettingsAction::ToggleAutocompleteSymbols,
                },
                SettingsRow {
                    title: "Inline Git Blame (Current Line)",
                    description: "Show commit author, age, and summary on the active line",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(
                        config.git_intelligence.current_line_blame,
                    ),
                    action: SettingsAction::ToggleGitCurrentLineBlame,
                },
                SettingsRow {
                    title: "Inline Git Blame (Full File)",
                    description: "Show commit authorship annotations on every visible line",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.git_intelligence.full_file_blame),
                    action: SettingsAction::ToggleGitFullFileBlame,
                },
                SettingsRow {
                    title: "Git CodeLens",
                    description: "Show latest commit and contributor count in the editor",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.git_intelligence.codelens_enabled),
                    action: SettingsAction::ToggleGitCodeLens,
                },
                SettingsRow {
                    title: "Git Age Heatmap",
                    description: "Tint gutter lines by relative commit recency",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.git_intelligence.heatmap_enabled),
                    action: SettingsAction::ToggleGitHeatmap,
                },
                SettingsRow {
                    title: "Git Annotation Opacity",
                    description: "Opacity of inline blame and heatmap annotations",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Stepper {
                        value_label: format!(
                            "{}%",
                            (config.git_intelligence.annotation_opacity * 100.0).round() as u32
                        ),
                        minus: SettingsAction::DecreaseGitAnnotationOpacity,
                        plus: SettingsAction::IncreaseGitAnnotationOpacity,
                        reset: SettingsAction::ResetGitAnnotationOpacity,
                    },
                    action: SettingsAction::ResetGitAnnotationOpacity,
                },
                SettingsRow {
                    title: "Git Auto-Refresh",
                    description: "Automatically refresh Git intelligence when opening panels",
                    category_label: "Editor",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.git_intelligence.auto_refresh),
                    action: SettingsAction::ToggleGitAutoRefresh,
                },
            ],
            SettingsTab::Theme => {
                let mut rows = vec![SettingsRow {
                    title: "Color Theme",
                    description: "Select the active color palette preset for terminal, header, and panels",
                    category_label: "Theme",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(config.theme_name.clone()),
                    action: SettingsAction::CycleTheme,
                }];
                rows.extend(
                    akssora_terminal_config::ColorToken::ALL
                        .iter()
                        .map(|&token| {
                            let active_rgba = config
                                .color_overrides
                                .get(token)
                                .unwrap_or_else(|| config.theme.color_for_token(token));
                            let hex_label = akssora_terminal_config::to_hex(active_rgba);
                            let rgba_u8 = [
                                (active_rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                                (active_rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                                (active_rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                                (active_rgba[3].clamp(0.0, 1.0) * 255.0).round() as u8,
                            ];
                            SettingsRow {
                                title: token.label(),
                                description: token.description(),
                                category_label: "Theme",
                                badge: SettingsBadge::None,
                                control: SettingsControlKind::Color {
                                    hex_label,
                                    rgba_u8,
                                    token,
                                },
                                action: SettingsAction::EditColor(token),
                            }
                        }),
                );
                rows
            }
            SettingsTab::Performance => vec![
                SettingsRow {
                    title: "UI Animations",
                    description: "Enable smooth spring transitions where supported",
                    category_label: "Performance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.animations_enabled),
                    action: SettingsAction::ToggleAnimations,
                },
                SettingsRow {
                    title: "Target Frame Rate",
                    description: "Maximum render cadence for animated updates",
                    category_label: "Performance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(format!("{} FPS", config.target_fps)),
                    action: SettingsAction::CycleTargetFps,
                },
                SettingsRow {
                    title: "Background Git Polling",
                    description: "Refresh repository status and branch stats in background workers",
                    category_label: "Performance",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.background_git_polling),
                    action: SettingsAction::ToggleBackgroundGitPolling,
                },
                SettingsRow {
                    title: "GPU Power Preference",
                    description: "Adapter selection preference for wgpu rendering",
                    category_label: "Performance",
                    badge: SettingsBadge::RestartRequired,
                    control: SettingsControlKind::Cycle(config.gpu_power_preference.clone()),
                    action: SettingsAction::CycleGpuPowerPreference,
                },
            ],
            SettingsTab::Privacy => vec![
                SettingsRow {
                    title: "History Retention",
                    description: "Days to retain persisted structured command history",
                    category_label: "Privacy & Security",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(if config.history_retention_days == 0 {
                        "Unlimited".to_string()
                    } else {
                        format!("{} days", config.history_retention_days)
                    }),
                    action: SettingsAction::CycleHistoryRetention,
                },
                SettingsRow {
                    title: "Max History Entries",
                    description: "Maximum structured command history blocks stored on disk",
                    category_label: "Privacy & Security",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Cycle(format!("{}", config.history_max_entries)),
                    action: SettingsAction::CycleHistoryMaxEntries,
                },
                SettingsRow {
                    title: "Redact Sensitive Commands",
                    description: "Mask tokens, passwords, and secrets before persisting history",
                    category_label: "Privacy & Security",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.redact_sensitive_commands),
                    action: SettingsAction::ToggleRedactSensitive,
                },
                SettingsRow {
                    title: "Clear Clipboard on Exit",
                    description: "Clear clipboard contents when closing Akssora Terminal",
                    category_label: "Privacy & Security",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.clipboard_clear_on_exit),
                    action: SettingsAction::ToggleClearClipboardOnExit,
                },
                SettingsRow {
                    title: "Debug Logging",
                    description: "Emit diagnostic logs for PTY, parser, and worker events",
                    category_label: "Privacy & Security",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.debug_logging),
                    action: SettingsAction::ToggleDebugLogging,
                },
                SettingsRow {
                    title: "Telemetry",
                    description: "Akssora collects zero telemetry or usage analytics",
                    category_label: "Privacy & Security",
                    badge: SettingsBadge::None,
                    control: SettingsControlKind::Toggle(config.telemetry_enabled),
                    action: SettingsAction::ToggleTelemetryDisabledInfo,
                },
            ],
        }
    }

    // ── Keybindings Geometry ─────────────────────────────────────────────────

    pub fn shortcuts_search_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let x = Self::content_x(workspace_x);
        let y = Self::rows_start_y(workspace_y, cell_h);
        let max_w = (Self::content_width(workspace_w) - 130.0).max(160.0);
        (x, y, max_w, Self::btn_h(cell_h))
    }

    pub fn shortcuts_reset_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let (sx, sy, sw, sh) =
            Self::shortcuts_search_rect(workspace_x, workspace_y, workspace_w, cell_h);
        (sx + sw + 12.0, sy, 118.0, sh)
    }

    pub fn shortcut_row_rect(
        idx: usize,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let x = Self::content_x(workspace_x);
        let (_, sy, _, sh) =
            Self::shortcuts_search_rect(workspace_x, workspace_y, workspace_w, cell_h);
        let start_y = sy + sh + 12.0;
        let row_h = (cell_h + 10.0).max(28.0);
        let max_w = Self::content_width(workspace_w);
        (x, start_y + idx as f32 * (row_h + 4.0), max_w, row_h)
    }

    // ── Legacy / Compatibility Geometry Helpers ──────────────────────────────

    pub fn dropdown_height(cell_h: f32) -> f32 {
        (cell_h + 14.0).max(30.0)
    }

    pub fn dropdown_item_height(cell_h: f32) -> f32 {
        (cell_h + 10.0).max(26.0)
    }

    pub fn layout_dropdown_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::button_control_rect(
            Self::row_rect(0, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
    }

    pub fn layout_dropdown_item_rect(
        idx: usize,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let (dx, dy, dw, dh) =
            Self::layout_dropdown_rect(workspace_x, workspace_y, workspace_w, cell_h);
        let item_y = dy + dh + idx as f32 * Self::dropdown_item_height(cell_h);
        (dx, item_y, dw, Self::dropdown_item_height(cell_h))
    }

    pub fn font_minus_button_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::stepper_rects(
            Self::row_rect(1, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
        .0
    }

    pub fn font_plus_button_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::stepper_rects(
            Self::row_rect(1, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
        .2
    }

    pub fn font_reset_button_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::stepper_rects(
            Self::row_rect(1, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
        .3
    }

    pub fn ui_font_minus_button_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::stepper_rects(
            Self::row_rect(2, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
        .0
    }

    pub fn ui_font_plus_button_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::stepper_rects(
            Self::row_rect(2, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
        .2
    }

    pub fn ui_font_reset_button_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::stepper_rects(
            Self::row_rect(2, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
        .3
    }

    pub fn line_number_dropdown_rect(
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        Self::button_control_rect(
            Self::row_rect(1, workspace_x, workspace_y, workspace_w, cell_h),
            cell_h,
        )
    }

    pub fn line_number_dropdown_item_rect(
        idx: usize,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> (f32, f32, f32, f32) {
        let (dx, dy, dw, dh) =
            Self::line_number_dropdown_rect(workspace_x, workspace_y, workspace_w, cell_h);
        let item_y = dy + dh + idx as f32 * Self::dropdown_item_height(cell_h);
        (dx, item_y, dw, Self::dropdown_item_height(cell_h))
    }

    fn in_rect(mx: f32, my: f32, r: (f32, f32, f32, f32)) -> bool {
        mx >= r.0 && mx < r.0 + r.2 && my >= r.1 && my < r.1 + r.3
    }

    // ── Hit-Testing ──────────────────────────────────────────────────────────

    pub fn hit_test_option(
        mx: f32,
        my: f32,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> Option<TabLayoutPreference> {
        for (i, opt) in [TabLayoutPreference::Sidebar, TabLayoutPreference::TitleBar]
            .iter()
            .enumerate()
        {
            if Self::in_rect(
                mx,
                my,
                Self::layout_dropdown_item_rect(i, workspace_x, workspace_y, workspace_w, cell_h),
            ) {
                return Some(*opt);
            }
        }
        None
    }

    pub fn hit_test_action(
        mx: f32,
        my: f32,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        cell_h: f32,
    ) -> Option<SettingsAction> {
        let cfg = Config::default();
        Self::hit_test_with_config(
            mx,
            my,
            workspace_x,
            workspace_y,
            workspace_w,
            900.0,
            cell_h,
            SettingsTab::Appearance,
            &cfg,
            "",
            0,
            Action::ALL,
            false,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn hit_test_with_config(
        mx: f32,
        my: f32,
        workspace_x: f32,
        workspace_y: f32,
        workspace_w: f32,
        workspace_h: f32,
        cell_h: f32,
        active_tab: SettingsTab,
        config: &Config,
        search_query: &str,
        scroll_offset: usize,
        visible_actions: &[Action],
        layout_dropdown_open: bool,
        line_number_dropdown_open: bool,
    ) -> Option<SettingsAction> {
        for (idx, &tab) in SettingsTab::ALL.iter().enumerate() {
            if Self::in_rect(
                mx,
                my,
                Self::tab_button_rect(idx, workspace_x, workspace_y, cell_h),
            ) {
                return Some(SettingsAction::SelectTab(tab));
            }
        }

        if Self::in_rect(
            mx,
            my,
            Self::search_box_rect(workspace_x, workspace_y, workspace_w, cell_h),
        ) {
            return Some(SettingsAction::FocusSearch);
        }

        for (act, _, rect) in Self::toolbar_buttons(workspace_x, workspace_y, workspace_w, cell_h) {
            if Self::in_rect(mx, my, rect) {
                return Some(act);
            }
        }

        if active_tab == SettingsTab::Workspace && layout_dropdown_open {
            if let Some(opt) =
                Self::hit_test_option(mx, my, workspace_x, workspace_y, workspace_w, cell_h)
            {
                return Some(SettingsAction::SelectLayout(opt));
            }
        }

        if active_tab == SettingsTab::Editor && line_number_dropdown_open {
            for (i, &mode) in LineNumberMode::ALL.iter().enumerate() {
                if Self::in_rect(
                    mx,
                    my,
                    Self::line_number_dropdown_item_rect(
                        i,
                        workspace_x,
                        workspace_y,
                        workspace_w,
                        cell_h,
                    ),
                ) {
                    return Some(SettingsAction::SelectLineNumberMode(mode));
                }
            }
        }

        if active_tab == SettingsTab::Keyboard && search_query.trim().is_empty() {
            if Self::in_rect(
                mx,
                my,
                Self::shortcuts_search_rect(workspace_x, workspace_y, workspace_w, cell_h),
            ) {
                return Some(SettingsAction::KeybindingSearchClick);
            }
            if Self::in_rect(
                mx,
                my,
                Self::shortcuts_reset_rect(workspace_x, workspace_y, workspace_w, cell_h),
            ) {
                return Some(SettingsAction::KeybindingResetAll);
            }
            let max_rows = Self::max_visible_rows(workspace_y, workspace_h, cell_h);
            for (i, &act) in visible_actions
                .iter()
                .skip(scroll_offset)
                .take(max_rows)
                .enumerate()
            {
                let (rx, ry, rw, rh) =
                    Self::shortcut_row_rect(i, workspace_x, workspace_y, workspace_w, cell_h);
                if mx >= rx && mx < rx + rw && my >= ry && my < ry + rh {
                    return Some(SettingsAction::KeybindingRebind(act));
                }
            }
            return None;
        }

        let rows = Self::build_rows(active_tab, config, search_query);
        let max_rows = Self::max_visible_rows(workspace_y, workspace_h, cell_h);
        for (vis_idx, row) in rows.iter().skip(scroll_offset).take(max_rows).enumerate() {
            let r = Self::row_rect(vis_idx, workspace_x, workspace_y, workspace_w, cell_h);
            match &row.control {
                SettingsControlKind::Stepper {
                    minus, plus, reset, ..
                } => {
                    let (m_rect, _, p_rect, r_rect) = Self::stepper_rects(r, cell_h);
                    if Self::in_rect(mx, my, m_rect) {
                        return Some(*minus);
                    }
                    if Self::in_rect(mx, my, p_rect) {
                        return Some(*plus);
                    }
                    if Self::in_rect(mx, my, r_rect) {
                        return Some(*reset);
                    }
                }
                SettingsControlKind::Color { token, .. } => {
                    let (m_rect, v_rect, p_rect, r_rect) = Self::stepper_rects(r, cell_h);
                    if Self::in_rect(mx, my, m_rect) {
                        return Some(SettingsAction::StepColorPrev(*token));
                    }
                    if Self::in_rect(mx, my, v_rect) {
                        return Some(SettingsAction::EditColor(*token));
                    }
                    if Self::in_rect(mx, my, p_rect) {
                        return Some(SettingsAction::StepColorNext(*token));
                    }
                    if Self::in_rect(mx, my, r_rect) {
                        return Some(SettingsAction::ResetColor(*token));
                    }
                }
                SettingsControlKind::Toggle(_) => {
                    if Self::in_rect(mx, my, Self::toggle_control_rect(r, cell_h)) {
                        return Some(row.action);
                    }
                }
                SettingsControlKind::Cycle(_) => {
                    if Self::in_rect(mx, my, Self::button_control_rect(r, cell_h)) {
                        return Some(row.action);
                    }
                }
            }
        }

        None
    }
}
