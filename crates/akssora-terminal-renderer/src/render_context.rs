use std::collections::HashMap;
use std::path::PathBuf;

use akssora_editor::{Document, GutterActionKind};
use akssora_terminal_config::{
    Action, ColorToken, Config, ConflictWarning, TabLayoutPreference, Theme,
};
use akssora_terminal_ui::{
    Block, CodeReviewAction, CodeReviewModel, CommandHistoryUi, ContextMenu, EditorFileTab,
    EditorToolbarAction, ExplorerUi, GitIntelligenceUi, Header, PaneTree, QuickSearchUi, Scrollbar,
    SessionRowData, SettingsAction, SettingsTab, Sidebar, TabManager, Tooltip,
};

use crate::font::FontManager;

// INFO: Borrowed per-frame UI and terminal state passed from the application loop into the GPU renderer.
pub struct RenderFrameContext<'a> {
    pub fonts: &'a FontManager,
    pub ui_fonts: &'a FontManager,
    pub theme: &'a Theme,
    pub config: &'a Config,
    pub active_settings_tab: SettingsTab,
    pub settings_search_query: &'a str,
    pub settings_scroll_offset: usize,
    pub settings_rebinding_action: Option<Action>,
    pub settings_editing_color: Option<(ColorToken, &'a str)>,
    pub settings_status_message: Option<&'a (String, bool)>,
    pub conflicts: &'a [ConflictWarning],
    pub header: &'a Header,
    pub blocks: &'a [&'a Block],
    pub sidebar: &'a Sidebar,
    pub tab_manager: &'a TabManager,
    pub tab_layout: TabLayoutPreference,
    pub split_trees: &'a HashMap<u64, PaneTree>,
    pub active_pane_id: Option<u64>,
    pub active_tooltip: Option<&'a Tooltip>,
    pub hovered_setting_action: Option<SettingsAction>,
    pub layout_dropdown_open: bool,
    pub line_number_dropdown_open: bool,
    pub confirm_exit: bool,
    pub drop_indicator: Option<(f32, f32, f32, f32)>,
    pub sessions: Option<&'a [SessionRowData]>,
    pub context_menu: Option<&'a ContextMenu>,
    pub explorer: Option<&'a ExplorerUi>,
    pub editor_documents: &'a HashMap<PathBuf, Document>,
    pub active_editor: Option<&'a Document>,
    pub file_tabs: &'a [EditorFileTab],
    pub hovered_file_tab: Option<usize>,
    pub hovered_file_close: Option<usize>,
    pub hovered_file_toolbar: Option<EditorToolbarAction>,
    pub quick_search: Option<&'a QuickSearchUi>,
    pub editor_scrollbars: Option<(&'a Scrollbar, &'a Scrollbar)>,
    pub hovered_editor_gutter: Option<(usize, Option<GutterActionKind>)>,
    pub unsaved_changes_prompt: Option<&'a str>,
    pub code_review: Option<&'a CodeReviewModel>,
    pub hovered_code_review_action: Option<&'a CodeReviewAction>,
    pub command_history: Option<&'a CommandHistoryUi>,
    pub git_intel: Option<&'a GitIntelligenceUi>,
}
