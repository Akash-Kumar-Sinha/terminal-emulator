use akssora_terminal_config::{Config, FontConfig, Theme};
use akssora_terminal_ui::{SettingsAction, SettingsView, TabKind};

use crate::app::App;

impl App {
    pub fn apply_theme_with_opacity(&mut self) {
        let mut t = Theme::from_name(&self.config.theme_name);
        t.apply_overrides(&self.config.color_overrides);
        let op = self.config.window_opacity.clamp(0.5, 1.0);
        t.background[3] *= op;
        t.terminal_panel_background[3] *= op;
        t.header_background[3] *= op;
        t.header_panel_background[3] *= op;
        t.title_bar_background[3] *= op;
        t.sidebar_background[3] *= op;
        t.sidebar_panel_background[3] *= op;
        t.file_explorer_panel_background[3] *= op;
        t.code_review_background[3] *= op;
        t.code_review_panel_background[3] *= op;
        t.settings_panel_background[3] *= op;
        t.editor_panel_background[3] *= op;
        t.tab_background[3] *= op;
        t.tab_selected_background[3] *= op;
        t.tab_hover_background[3] *= op;
        t.session_background[3] *= op;
        for block in self.blocks.values_mut() {
            block.bg_color = t.terminal_panel_background;
        }
        self.config.theme = t.clone();
        self.theme = t;
    }

    pub(crate) fn save_config_with_status(&mut self, ok_msg: Option<&str>) {
        match self.config.save() {
            Ok(()) => {
                if let Some(msg) = ok_msg {
                    self.settings_ui.status_message = Some((msg.to_string(), false));
                } else {
                    self.settings_ui.status_message = None;
                }
            }
            Err(e) => {
                self.settings_ui.status_message = Some((format!("Save failed: {e}"), true));
            }
        }
    }

    fn sync_all_editors_from_config(&mut self) {
        for doc in self.editor_documents.values_mut() {
            doc.tab_size = self.config.tab_size;
            doc.line_height = self.config.line_height;
            doc.line_number_mode = self.config.line_number_mode;
            doc.line_numbers = self.config.line_numbers;
            doc.vim_enabled = self.config.vim_mode;
            doc.autocomplete_symbols = self.config.autocomplete_symbols;
            doc.line_wrap = self.config.line_wrap;
        }
        for doc in self.editors.values_mut() {
            doc.tab_size = self.config.tab_size;
            doc.line_height = self.config.line_height;
            doc.line_number_mode = self.config.line_number_mode;
            doc.line_numbers = self.config.line_numbers;
            doc.vim_enabled = self.config.vim_mode;
            doc.autocomplete_symbols = self.config.autocomplete_symbols;
            doc.line_wrap = self.config.line_wrap;
        }
        self.update_editor_scrollbar_geometries();
    }

    fn sync_all_terminals_from_config(&mut self) {
        let limit = self.config.scrollback_limit;
        for block in self.blocks.values_mut() {
            block.shell.set_scrollback_limit(limit);
        }
    }

    pub fn handle_settings_clicks(
        &mut self,
        mx: f32,
        my: f32,
        w: f32,
        top_h: f32,
        sb_w: f32,
    ) -> bool {
        let is_settings = self
            .tab_manager
            .active_tab()
            .map(|t| matches!(t.kind, TabKind::Settings))
            .unwrap_or(false);
        if !is_settings {
            return false;
        }

        let exp_w = self.explorer.effective_width();
        let git_w = if self.git_intel.is_open {
            self.git_intel.width
        } else {
            0.0
        };
        let ws_x = sb_w + exp_w;
        let ws_w = (w - ws_x - git_w).max(0.0);
        let ws_h = self
            .window
            .as_ref()
            .map(|win| (win.inner_size().height as f32 - top_h).max(0.0))
            .unwrap_or(800.0);
        let cell_h = self.ui_fonts.as_ref().map(|f| f.cell_h).unwrap_or(18.0);

        let action_hit = SettingsView::hit_test_with_config(
            mx,
            my,
            ws_x,
            top_h,
            ws_w,
            ws_h,
            cell_h,
            self.settings_ui.active_tab,
            &self.config,
            &self.settings_ui.search_query,
            self.settings_ui.scroll_offset,
            akssora_terminal_config::Action::ALL,
            self.settings_ui.layout_dropdown_open,
            self.settings_ui.line_number_dropdown_open,
        );

        self.settings_ui.search_focused = matches!(
            action_hit,
            Some(SettingsAction::FocusSearch | SettingsAction::KeybindingSearchClick)
        );
        if !matches!(action_hit, Some(SettingsAction::KeybindingRebind(_))) {
            self.settings_ui.rebinding_action = None;
        }
        if !matches!(action_hit, Some(SettingsAction::EditColor(_))) {
            self.settings_ui.editing_color = None;
        }

        if let Some(action) = action_hit {
            match action {
                SettingsAction::SelectTab(tab) => {
                    self.settings_ui.active_tab = tab;
                    self.settings_ui.scroll_offset = 0;
                    self.settings_ui.layout_dropdown_open = false;
                    self.settings_ui.line_number_dropdown_open = false;
                    self.settings_ui.search_query.clear();
                }
                SettingsAction::FocusSearch | SettingsAction::KeybindingSearchClick => {
                    self.settings_ui.search_focused = true;
                }
                SettingsAction::ClearSearch => {
                    self.settings_ui.search_query.clear();
                    self.settings_ui.scroll_offset = 0;
                }
                SettingsAction::ResetCategory => {
                    self.config
                        .reset_category(self.settings_ui.active_tab.category());
                    self.apply_theme_with_opacity();
                    if let Some(uf) = self.ui_fonts.as_mut() {
                        uf.set_ui_weight(self.config.ui_font_weight);
                        uf.set_size(self.config.ui_font_size);
                    }
                    self.sync_all_editors_from_config();
                    self.sync_all_terminals_from_config();
                    self.save_config_with_status(Some("Category reset to defaults"));
                }
                SettingsAction::ResetAll => {
                    self.config.reset_all();
                    self.apply_theme_with_opacity();
                    if let Some(uf) = self.ui_fonts.as_mut() {
                        uf.set_ui_weight(self.config.ui_font_weight);
                        uf.set_size(self.config.ui_font_size);
                    }
                    self.sync_all_editors_from_config();
                    self.sync_all_terminals_from_config();
                    self.save_config_with_status(Some("All settings reset to defaults"));
                }
                SettingsAction::ExportConfig => {
                    let export_path = Config::config_path().with_file_name("config.export.json");
                    match self.config.export_to_file(&export_path) {
                        Ok(()) => {
                            self.settings_ui.status_message =
                                Some((format!("Exported to {}", export_path.display()), false));
                        }
                        Err(e) => {
                            self.settings_ui.status_message =
                                Some((format!("Export failed: {e}"), true));
                        }
                    }
                }
                SettingsAction::ImportConfig => {
                    let import_path = Config::config_path().with_file_name("config.export.json");
                    match Config::import_from_file(&import_path) {
                        Ok(cfg) => {
                            self.config = cfg;
                            self.apply_theme_with_opacity();
                            if let Some(uf) = self.ui_fonts.as_mut() {
                                uf.set_ui_weight(self.config.ui_font_weight);
                                uf.set_size(self.config.ui_font_size);
                            }
                            self.sync_all_editors_from_config();
                            self.sync_all_terminals_from_config();
                            self.save_config_with_status(Some("Imported config.export.json"));
                        }
                        Err(e) => {
                            self.settings_ui.status_message = Some((e, true));
                        }
                    }
                }
                SettingsAction::CycleTheme => {
                    let names = Theme::ALL_NAMES;
                    let idx = names
                        .iter()
                        .position(|&n| n.eq_ignore_ascii_case(&self.config.theme_name))
                        .unwrap_or(0);
                    let next = names[(idx + 1) % names.len()];
                    self.config.theme_name = next.to_string();
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(Some(&format!("Theme: {next}")));
                }
                SettingsAction::ToggleLayoutDropdown => {
                    self.settings_ui.layout_dropdown_open = !self.settings_ui.layout_dropdown_open;
                    self.settings_ui.line_number_dropdown_open = false;
                }
                SettingsAction::SelectLayout(opt) => {
                    self.set_tab_layout(opt);
                    self.settings_ui.layout_dropdown_open = false;
                }
                SettingsAction::DecreaseFontSize => self.decrease_font_size(),
                SettingsAction::IncreaseFontSize => self.increase_font_size(),
                SettingsAction::ResetFontSize => self.reset_font_size(),
                SettingsAction::DecreaseUiFontSize => self.decrease_ui_font_size(),
                SettingsAction::IncreaseUiFontSize => self.increase_ui_font_size(),
                SettingsAction::ResetUiFontSize => self.reset_ui_font_size(),
                SettingsAction::CycleUiFontWeight => {
                    self.config.ui_font_weight = self.config.ui_font_weight.next();
                    if let Some(uf) = self.ui_fonts.as_mut() {
                        uf.set_ui_weight(self.config.ui_font_weight);
                    }
                    self.save_config_with_status(Some(&format!(
                        "UI Font Weight: {}",
                        self.config.ui_font_weight.label()
                    )));
                }
                SettingsAction::DecreaseUiScale => {
                    self.config.ui_scale = (self.config.ui_scale - 0.05).clamp(0.8, 1.5);
                    self.save_config_with_status(None);
                }
                SettingsAction::IncreaseUiScale => {
                    self.config.ui_scale = (self.config.ui_scale + 0.05).clamp(0.8, 1.5);
                    self.save_config_with_status(None);
                }
                SettingsAction::ResetUiScale => {
                    self.config.ui_scale = 1.0;
                    self.save_config_with_status(None);
                }
                SettingsAction::DecreaseOpacity => {
                    self.config.window_opacity =
                        (self.config.window_opacity - 0.05).clamp(0.5, 1.0);
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(None);
                }
                SettingsAction::IncreaseOpacity => {
                    self.config.window_opacity =
                        (self.config.window_opacity + 0.05).clamp(0.5, 1.0);
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(None);
                }
                SettingsAction::ResetOpacity => {
                    self.config.window_opacity = 1.0;
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleCursorBlink => {
                    self.config.cursor_blink = !self.config.cursor_blink;
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleCursorStyle => {
                    self.config.cursor_style = match self.config.cursor_style.as_str() {
                        "Block" => "Beam".to_string(),
                        "Beam" => "Underline".to_string(),
                        _ => "Block".to_string(),
                    };
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleDefaultShell => {
                    let mut candidates: Vec<String> = vec![String::new()];
                    for p in [
                        "/bin/bash",
                        "/bin/zsh",
                        "/usr/bin/zsh",
                        "/bin/sh",
                        "/usr/bin/fish",
                    ] {
                        if std::path::Path::new(p).exists() {
                            candidates.push(p.to_string());
                        }
                    }
                    let idx = candidates
                        .iter()
                        .position(|s| s == &self.config.default_shell)
                        .unwrap_or(0);
                    self.config.default_shell = candidates[(idx + 1) % candidates.len()].clone();
                    self.save_config_with_status(Some("Applies to new terminals"));
                }
                SettingsAction::CycleDefaultCwd => {
                    let home = std::env::var("HOME").unwrap_or_default();
                    let cur = std::env::current_dir()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    let mut opts = vec![String::new()];
                    if !home.is_empty() {
                        opts.push(home);
                    }
                    if !cur.is_empty() && !opts.contains(&cur) {
                        opts.push(cur);
                    }
                    let idx = opts
                        .iter()
                        .position(|s| s == &self.config.default_cwd)
                        .unwrap_or(0);
                    self.config.default_cwd = opts[(idx + 1) % opts.len()].clone();
                    self.save_config_with_status(Some("Applies to new terminals"));
                }
                SettingsAction::DecreaseScrollback => {
                    self.config.scrollback_limit =
                        self.config.scrollback_limit.saturating_sub(1_000).max(500);
                    self.sync_all_terminals_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::IncreaseScrollback => {
                    self.config.scrollback_limit =
                        (self.config.scrollback_limit + 1_000).min(100_000);
                    self.sync_all_terminals_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ResetScrollback => {
                    self.config.scrollback_limit = 10_000;
                    self.sync_all_terminals_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleCopyOnSelect => {
                    self.config.copy_on_select = !self.config.copy_on_select;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleRightClickPaste => {
                    self.config.right_click_paste = !self.config.right_click_paste;
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleBellMode => {
                    self.config.bell_mode = self.config.bell_mode.next();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleRestoreSession => {
                    self.config.restore_session = !self.config.restore_session;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleConfirmExit => {
                    self.config.confirm_exit_running = !self.config.confirm_exit_running;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleNewTabInheritCwd => {
                    self.config.new_tab_inherit_cwd = !self.config.new_tab_inherit_cwd;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleSplitInheritCwd => {
                    self.config.split_pane_inherit_cwd = !self.config.split_pane_inherit_cwd;
                    self.save_config_with_status(None);
                }
                SettingsAction::DecreaseEditorFontSize => {
                    self.config.editor_font_size =
                        (self.config.editor_font_size - 1.0).max(FontConfig::MIN_SIZE);
                    self.save_config_with_status(None);
                }
                SettingsAction::IncreaseEditorFontSize => {
                    self.config.editor_font_size =
                        (self.config.editor_font_size + 1.0).min(FontConfig::MAX_SIZE);
                    self.save_config_with_status(None);
                }
                SettingsAction::ResetEditorFontSize => {
                    self.config.editor_font_size = FontConfig::DEFAULT_SIZE;
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleTabSize => {
                    self.config.tab_size = match self.config.tab_size {
                        2 => 4,
                        4 => 8,
                        _ => 2,
                    };
                    self.sync_all_editors_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleInsertSpaces => {
                    self.config.insert_spaces = !self.config.insert_spaces;
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleLineHeight => {
                    let next = if (self.config.line_height - 1.0).abs() < 0.05 {
                        1.1
                    } else if (self.config.line_height - 1.1).abs() < 0.05 {
                        1.2
                    } else if (self.config.line_height - 1.2).abs() < 0.05 {
                        1.3
                    } else if (self.config.line_height - 1.3).abs() < 0.05 {
                        1.4
                    } else if (self.config.line_height - 1.4).abs() < 0.05 {
                        1.5
                    } else if (self.config.line_height - 1.5).abs() < 0.05 {
                        1.6
                    } else if (self.config.line_height - 1.6).abs() < 0.05 {
                        1.8
                    } else if (self.config.line_height - 1.8).abs() < 0.05 {
                        2.0
                    } else {
                        1.0
                    };
                    self.config.line_height = next;
                    self.sync_all_editors_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleLineNumberDropdown => {
                    self.settings_ui.line_number_dropdown_open =
                        !self.settings_ui.line_number_dropdown_open;
                    self.settings_ui.layout_dropdown_open = false;
                }
                SettingsAction::SelectLineNumberMode(mode) => {
                    self.config.line_number_mode = mode;
                    self.config.line_numbers = mode != akssora_terminal_config::LineNumberMode::Off;
                    self.sync_all_editors_from_config();
                    self.save_config_with_status(None);
                    self.settings_ui.line_number_dropdown_open = false;
                }
                SettingsAction::ToggleVimMode => {
                    self.config.vim_mode = !self.config.vim_mode;
                    self.sync_all_editors_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleVimClipboard => {
                    self.config.vim_unnamed_system_clipboard =
                        !self.config.vim_unnamed_system_clipboard;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleVimStatusBar => {
                    self.config.vim_status_bar = !self.config.vim_status_bar;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleAutocompleteSymbols => {
                    self.config.autocomplete_symbols = !self.config.autocomplete_symbols;
                    self.sync_all_editors_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleGitCurrentLineBlame => {
                    self.config.git_intelligence.current_line_blame =
                        !self.config.git_intelligence.current_line_blame;
                    if self.config.git_intelligence.current_line_blame
                        && let Some(path) = self.editor_active_file.clone()
                    {
                        self.request_active_file_blame(&path);
                    }
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleGitFullFileBlame => {
                    self.config.git_intelligence.full_file_blame =
                        !self.config.git_intelligence.full_file_blame;
                    if self.config.git_intelligence.full_file_blame
                        && let Some(path) = self.editor_active_file.clone()
                    {
                        self.request_active_file_blame(&path);
                    }
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleGitCodeLens => {
                    self.config.git_intelligence.codelens_enabled =
                        !self.config.git_intelligence.codelens_enabled;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleGitHeatmap => {
                    self.config.git_intelligence.heatmap_enabled =
                        !self.config.git_intelligence.heatmap_enabled;
                    if self.config.git_intelligence.heatmap_enabled
                        && let Some(path) = self.editor_active_file.clone()
                    {
                        self.request_active_file_blame(&path);
                    }
                    self.save_config_with_status(None);
                }
                SettingsAction::DecreaseGitAnnotationOpacity => {
                    self.config.git_intelligence.annotation_opacity =
                        (self.config.git_intelligence.annotation_opacity - 0.1).clamp(0.15, 0.95);
                    self.save_config_with_status(None);
                }
                SettingsAction::IncreaseGitAnnotationOpacity => {
                    self.config.git_intelligence.annotation_opacity =
                        (self.config.git_intelligence.annotation_opacity + 0.1).clamp(0.15, 0.95);
                    self.save_config_with_status(None);
                }
                SettingsAction::ResetGitAnnotationOpacity => {
                    self.config.git_intelligence.annotation_opacity = 0.65;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleGitAutoRefresh => {
                    self.config.git_intelligence.auto_refresh =
                        !self.config.git_intelligence.auto_refresh;
                    self.save_config_with_status(None);
                }
                SettingsAction::StepColorPrev(token) => {
                    self.config.color_overrides.step_preset(token, -1);
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(None);
                }
                SettingsAction::StepColorNext(token) => {
                    self.config.color_overrides.step_preset(token, 1);
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(None);
                }
                SettingsAction::EditColor(token) => {
                    let active_rgba = self
                        .config
                        .color_overrides
                        .get(token)
                        .unwrap_or_else(|| self.config.theme.color_for_token(token));
                    let hex = akssora_terminal_config::to_hex(active_rgba);
                    self.settings_ui.editing_color = Some((token, hex));
                    self.settings_ui.status_message = Some((
                        format!(
                            "Type hex color for {} and press Enter (Esc to cancel)",
                            token.label()
                        ),
                        false,
                    ));
                }
                SettingsAction::ResetColor(token) => {
                    self.config.color_overrides.clear(token);
                    self.apply_theme_with_opacity();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleFormatOnSave => {
                    self.config.format_on_save = !self.config.format_on_save;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleLineWrap => {
                    self.config.line_wrap = !self.config.line_wrap;
                    self.sync_all_editors_from_config();
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleAutoSave => {
                    self.config.auto_save = !self.config.auto_save;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleCodeReviewDiffMode => {
                    self.config.code_review_diff_mode =
                        match self.config.code_review_diff_mode.as_str() {
                            "Unified" => "Split".to_string(),
                            _ => "Unified".to_string(),
                        };
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleCodeReviewFindBar => {
                    self.config.code_review_show_find_bar = !self.config.code_review_show_find_bar;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleAnimations => {
                    self.config.animations_enabled = !self.config.animations_enabled;
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleTargetFps => {
                    self.config.target_fps = match self.config.target_fps {
                        30 => 60,
                        60 => 120,
                        120 => 144,
                        _ => 30,
                    };
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleBackgroundGitPolling => {
                    self.config.background_git_polling = !self.config.background_git_polling;
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleGpuPowerPreference => {
                    self.config.gpu_power_preference =
                        match self.config.gpu_power_preference.as_str() {
                            "HighPerformance" => "LowPower".to_string(),
                            _ => "HighPerformance".to_string(),
                        };
                    self.save_config_with_status(Some("Restart required for GPU preference"));
                }
                SettingsAction::CycleHistoryRetention => {
                    self.config.history_retention_days = match self.config.history_retention_days {
                        7 => 30,
                        30 => 90,
                        90 => 365,
                        365 => 0,
                        _ => 7,
                    };
                    self.save_config_with_status(None);
                }
                SettingsAction::CycleHistoryMaxEntries => {
                    self.config.history_max_entries = match self.config.history_max_entries {
                        1_000 => 5_000,
                        5_000 => 20_000,
                        20_000 => 50_000,
                        _ => 1_000,
                    };
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleRedactSensitive => {
                    self.config.redact_sensitive_commands = !self.config.redact_sensitive_commands;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleClearClipboardOnExit => {
                    self.config.clipboard_clear_on_exit = !self.config.clipboard_clear_on_exit;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleDebugLogging => {
                    self.config.debug_logging = !self.config.debug_logging;
                    self.save_config_with_status(None);
                }
                SettingsAction::ToggleTelemetryDisabledInfo => {
                    self.config.telemetry_enabled = false;
                    self.settings_ui.status_message =
                        Some(("Telemetry is permanently disabled".to_string(), false));
                }
                SettingsAction::KeybindingResetAll => {
                    self.config.keybindings = akssora_terminal_config::Keybindings::default();
                    self.settings_ui.rebinding_action = None;
                    self.save_config_with_status(Some("Keybindings reset to defaults"));
                }
                SettingsAction::KeybindingRebind(act) => {
                    self.settings_ui.rebinding_action = Some(act);
                    self.settings_ui.status_message = Some((
                        format!("Press new shortcut for {}...", act.description()),
                        false,
                    ));
                }
            }
        } else if self.settings_ui.layout_dropdown_open
            || self.settings_ui.line_number_dropdown_open
        {
            self.settings_ui.layout_dropdown_open = false;
            self.settings_ui.line_number_dropdown_open = false;
        }

        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
        true
    }
}
