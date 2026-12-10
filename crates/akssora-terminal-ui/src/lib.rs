pub mod block;
pub mod button;
pub mod code_review;
pub mod command_history;
pub mod context_menu;
pub mod drop_zone;
pub mod editor_tabs;
pub mod explorer_ui;
pub mod git_intelligence;
pub mod header;
pub mod motion;
pub mod primitives;
pub mod quick_search;
pub mod scrollbar;
pub mod settings;
pub mod sidebar;
pub mod sidebar_session;
pub mod split;
pub mod tab;
pub mod tooltip;

pub use code_review::{
    CodeReviewAction, CodeReviewGutterHover, CodeReviewLayout, CodeReviewModel,
    CodeReviewSidebarMode, CodeReviewTreeItem, DiffViewMode, DiscardTarget,
    LineActionPopupGeometry, ReviewComment,
};
pub use command_history::{
    CommandBlock, CommandHistoryAction, CommandHistoryConfig, CommandHistoryUi, CommandState,
};

pub use context_menu::{ContextMenu, ContextMenuAction, ContextMenuItem};
pub use editor_tabs::{
    EditorFileTab, EditorTabBar, EditorTabTarget, EditorToolbarAction, file_type_icon,
};
pub use explorer_ui::{
    ExplorerContextAction, ExplorerContextMenu, ExplorerTarget, ExplorerToolbarAction, ExplorerUi,
    InlineInputMode, InlineInputState,
};
pub use git_intelligence::{
    GitActivityEntry, GitCommandItem, GitConfirmAction, GitIntelligenceUi, GitSidebarAction,
    GitSidebarSection, git_command_catalog,
};
pub use quick_search::{
    CommandEntry, PaletteMode, QuickSearchKind, QuickSearchResult, QuickSearchUi, command_registry,
    fuzzy_match,
};

pub use block::Block;
pub use button::ReusableButton;
pub use drop_zone::DropZone;
pub use header::{
    BUTTON_WIDTH, EXPLORER_TOGGLE_WIDTH, Header, HeaderButton, HeaderItem, SIDEBAR_TOGGLE_WIDTH,
    TAB_BAR_HEIGHT, TAB_HEIGHT, TAB_MAX_WIDTH, TAB_MIN_WIDTH,
};
pub use motion::SpringValue;
pub use primitives::{ChromeRect, ChromeText, SurfaceSpec, TactileButtonStyle};
pub use scrollbar::{Scrollbar, ScrollbarOrientation};
pub use settings::{
    SettingsAction, SettingsBadge, SettingsControlKind, SettingsRow, SettingsTab, SettingsView,
};
pub use sidebar::{Sidebar, SidebarRow, SidebarRowKind, SidebarTarget};
pub use sidebar_session::{
    PROJECT_HEADER_HEIGHT, SESSION_ITEM_HEIGHT, SessionRowData, compute_project_rows,
    hit_test_project_rows,
};
pub use split::{PaneTree, SplitDirection};
pub use tab::{Tab, TabKind, TabManager};
pub use tooltip::Tooltip;
