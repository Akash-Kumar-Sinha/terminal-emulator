use std::collections::HashMap;
use std::time::Instant;

use akssora_terminal_config::{Action, ColorToken};
use akssora_terminal_ui::{SessionRowData, SettingsAction, SettingsTab};

use super::git_worker::GitIntelligenceWorker;
use super::review::DiffBackgroundWorker;
use super::workspace_worker::{PaneProcessInfo, WorkspaceWorker};

// INFO: Groups Settings UI navigation, dropdown, and hover state out of the top-level App struct.
pub struct SettingsUiState {
    pub hovered_action: Option<SettingsAction>,
    pub layout_dropdown_open: bool,
    pub line_number_dropdown_open: bool,
    pub active_tab: SettingsTab,
    pub search_query: String,
    pub search_focused: bool,
    pub rebinding_action: Option<Action>,
    pub editing_color: Option<(ColorToken, String)>,
    pub scroll_offset: usize,
    pub status_message: Option<(String, bool)>,
}

impl Default for SettingsUiState {
    fn default() -> Self {
        Self {
            hovered_action: None,
            layout_dropdown_open: false,
            line_number_dropdown_open: false,
            active_tab: SettingsTab::Appearance,
            search_query: String::new(),
            search_focused: false,
            rebinding_action: None,
            editing_color: None,
            scroll_offset: 0,
            status_message: None,
        }
    }
}

// INFO: Coordinates background workers and cached polling state isolated from the UI thread.
#[derive(Default)]
pub struct BackgroundTasks {
    pub diff_worker: DiffBackgroundWorker,
    pub workspace_worker: WorkspaceWorker,
    pub git_worker: GitIntelligenceWorker,
    pub workspace_generation: u64,
    pub git_intel_generation: u64,
    pub last_process_poll: Option<Instant>,
    pub cached_pane_states: HashMap<u64, PaneProcessInfo>,
    pub cached_session_items: Vec<SessionRowData>,
}
