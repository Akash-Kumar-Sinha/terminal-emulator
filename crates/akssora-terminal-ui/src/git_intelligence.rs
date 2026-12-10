use std::collections::HashSet;
use std::path::PathBuf;

use akssora_git::{
    BranchInfo, CommitDetail, CommitInfo, ContributorInfo, FileBlame, FileRevision, GraphRow,
    LineRevision, RemoteInfo, RepoOverview, StashInfo, TagInfo, WorktreeInfo,
};

// INFO: Collapsible sections inside the GitLens-inspired Git intelligence sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GitSidebarSection {
    Overview,
    Changes,
    Branches,
    Remotes,
    Tags,
    Stashes,
    Worktrees,
    History,
    Contributors,
    Activity,
}

impl GitSidebarSection {
    pub const ALL: &'static [GitSidebarSection] = &[
        Self::Overview,
        Self::Changes,
        Self::Branches,
        Self::Remotes,
        Self::Tags,
        Self::Stashes,
        Self::Worktrees,
        Self::History,
        Self::Contributors,
        Self::Activity,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Repository",
            Self::Changes => "Changes",
            Self::Branches => "Branches",
            Self::Remotes => "Remotes",
            Self::Tags => "Tags",
            Self::Stashes => "Stashes",
            Self::Worktrees => "Worktrees",
            Self::History => "History",
            Self::Contributors => "Contributors",
            Self::Activity => "Activity",
        }
    }
}

// INFO: Locally recorded + Git-derived repository activity entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitActivityEntry {
    pub kind: String,
    pub summary: String,
    pub timestamp: i64,
}

// INFO: Destructive Git operations requiring explicit user confirmation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitConfirmAction {
    DeleteBranch { name: String, force: bool },
    DeleteTag { name: String },
    DropStash { ref_name: String },
    RemoveWorktree { path: PathBuf },
    DiscardAllChanges,
}

impl GitConfirmAction {
    pub fn description(&self) -> String {
        match self {
            Self::DeleteBranch { name, force } => {
                if *force {
                    format!("Force delete branch '{name}'?")
                } else {
                    format!("Delete branch '{name}'?")
                }
            }
            Self::DeleteTag { name } => format!("Delete tag '{name}'?"),
            Self::DropStash { ref_name } => format!("Drop stash '{ref_name}'?"),
            Self::RemoveWorktree { path } => {
                format!("Remove worktree '{}'?", path.display())
            }
            Self::DiscardAllChanges => "Discard all uncommitted working tree changes?".to_string(),
        }
    }
}

// INFO: Interactive targets inside the Git sidebar and Commit Graph view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitSidebarAction {
    Refresh,
    OpenCommitGraph,
    ToggleSection(GitSidebarSection),
    CheckoutBranch(String),
    CreateBranchPrompt,
    FetchAll,
    Pull,
    Push,
    SelectCommit(String),
    CherryPick(String),
    RevertCommit(String),
    ApplyStash(String),
    PopStash(String),
    DropStash(String),
    DeleteTag(String),
    SwitchWorktree(PathBuf),
    FilterByContributor(String),
    ConfirmActionOk,
    ConfirmActionCancel,
    CloseCommitGraph,
}

// INFO: Unified UI state for the Git sidebar, Commit Graph, Blame, and File/Line History.
#[derive(Clone, Debug)]
pub struct GitIntelligenceUi {
    pub is_open: bool,
    pub width: f32,
    pub scroll_y: f32,
    pub search_query: String,
    pub collapsed_sections: HashSet<GitSidebarSection>,
    pub overview: Option<RepoOverview>,
    pub branches: Vec<BranchInfo>,
    pub remotes: Vec<RemoteInfo>,
    pub tags: Vec<TagInfo>,
    pub stashes: Vec<StashInfo>,
    pub worktrees: Vec<WorktreeInfo>,
    pub history: Vec<CommitInfo>,
    pub graph_rows: Vec<GraphRow>,
    pub contributors: Vec<ContributorInfo>,
    pub selected_commit: Option<CommitDetail>,
    pub file_history: Vec<FileRevision>,
    pub line_history: Vec<LineRevision>,
    pub active_blame_path: Option<PathBuf>,
    pub active_blame: Option<FileBlame>,
    pub activity_log: Vec<GitActivityEntry>,
    pub graph_modal_open: bool,
    pub graph_scroll_y: f32,
    pub selected_graph_idx: Option<usize>,
    pub hovered_section: Option<GitSidebarSection>,
    pub hovered_row: Option<usize>,
    pub pending_confirmation: Option<GitConfirmAction>,
    pub last_error: Option<String>,
    pub last_notice: Option<String>,
}

impl Default for GitIntelligenceUi {
    fn default() -> Self {
        let mut collapsed = HashSet::new();
        // Start with secondary sections collapsed so the sidebar stays focused and scannable.
        collapsed.insert(GitSidebarSection::Remotes);
        collapsed.insert(GitSidebarSection::Tags);
        collapsed.insert(GitSidebarSection::Worktrees);
        collapsed.insert(GitSidebarSection::Contributors);
        collapsed.insert(GitSidebarSection::Activity);

        Self {
            is_open: false,
            width: 280.0,
            scroll_y: 0.0,
            search_query: String::new(),
            collapsed_sections: collapsed,
            overview: None,
            branches: Vec::new(),
            remotes: Vec::new(),
            tags: Vec::new(),
            stashes: Vec::new(),
            worktrees: Vec::new(),
            history: Vec::new(),
            graph_rows: Vec::new(),
            contributors: Vec::new(),
            selected_commit: None,
            file_history: Vec::new(),
            line_history: Vec::new(),
            active_blame_path: None,
            active_blame: None,
            activity_log: Vec::new(),
            graph_modal_open: false,
            graph_scroll_y: 0.0,
            selected_graph_idx: None,
            hovered_section: None,
            hovered_row: None,
            pending_confirmation: None,
            last_error: None,
            last_notice: None,
        }
    }
}

impl GitIntelligenceUi {
    pub const HEADER_HEIGHT: f32 = 34.0;
    pub const SECTION_HEADER_HEIGHT: f32 = 26.0;
    pub const ROW_HEIGHT: f32 = 24.0;

    pub fn toggle_section(&mut self, section: GitSidebarSection) {
        if self.collapsed_sections.contains(&section) {
            self.collapsed_sections.remove(&section);
        } else {
            self.collapsed_sections.insert(section);
        }
    }

    pub fn is_collapsed(&self, section: GitSidebarSection) -> bool {
        self.collapsed_sections.contains(&section)
    }

    // INFO: Returns the number of rendered rows for a given sidebar section.
    pub fn section_item_count(&self, section: GitSidebarSection) -> usize {
        if self.is_collapsed(section) {
            return 0;
        }
        match section {
            GitSidebarSection::Overview => {
                if let Some(ref ov) = self.overview {
                    if ov.last_commit_summary.is_empty() {
                        1
                    } else {
                        2
                    }
                } else {
                    1
                }
            }
            GitSidebarSection::Changes => {
                if self.overview.is_some() {
                    2
                } else {
                    0
                }
            }
            GitSidebarSection::Branches => self.branches.len(),
            GitSidebarSection::Remotes => self.remotes.len(),
            GitSidebarSection::Tags => self.tags.len(),
            GitSidebarSection::Stashes => self.stashes.len(),
            GitSidebarSection::Worktrees => self.worktrees.len(),
            GitSidebarSection::History => self.history.len(),
            GitSidebarSection::Contributors => self.contributors.len(),
            GitSidebarSection::Activity => self.activity_log.len(),
        }
    }

    // INFO: Computes the total scrollable content height of all sections in the Git sidebar.
    pub fn total_sidebar_content_height(&self) -> f32 {
        let mut total = 6.0;
        for &section in GitSidebarSection::ALL {
            total += Self::SECTION_HEADER_HEIGHT;
            total += self.section_item_count(section) as f32 * Self::ROW_HEIGHT;
        }
        total + 12.0
    }

    // INFO: Computes the maximum vertical scroll offset for the Git sidebar given a viewport height.
    pub fn max_sidebar_scroll(&self, viewport_h: f32) -> f32 {
        (self.total_sidebar_content_height() - viewport_h).max(0.0)
    }

    pub fn record_activity(&mut self, kind: impl Into<String>, summary: impl Into<String>) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        self.activity_log.insert(
            0,
            GitActivityEntry {
                kind: kind.into(),
                summary: summary.into(),
                timestamp: ts,
            },
        );
        self.activity_log.truncate(50);
    }

    // INFO: Computes filtered commit rows matching `search_query`.
    pub fn filtered_graph_rows(&self) -> Vec<&GraphRow> {
        let q = self.search_query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.graph_rows.iter().collect();
        }
        self.graph_rows
            .iter()
            .filter(|r| {
                r.commit.summary.to_ascii_lowercase().contains(&q)
                    || r.commit.author.to_ascii_lowercase().contains(&q)
                    || r.commit.short_sha.to_ascii_lowercase().contains(&q)
                    || r.commit
                        .decorations
                        .iter()
                        .any(|d| d.to_ascii_lowercase().contains(&q))
            })
            .collect()
    }
}

// INFO: Command palette entry for Git intelligence operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GitCommandItem {
    pub id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
}

// INFO: Returns the searchable Git command palette catalog.
pub fn git_command_catalog() -> &'static [GitCommandItem] {
    &[
        GitCommandItem {
            id: "git.toggle_sidebar",
            label: "Git: Toggle Git Sidebar",
            category: "Git",
        },
        GitCommandItem {
            id: "git.commit_graph",
            label: "Git: View Commit Graph",
            category: "Git",
        },
        GitCommandItem {
            id: "git.toggle_blame",
            label: "Git: Toggle Inline Blame",
            category: "Git",
        },
        GitCommandItem {
            id: "git.toggle_heatmap",
            label: "Git: Toggle Git Heatmap",
            category: "Git",
        },
        GitCommandItem {
            id: "git.file_history",
            label: "Git: View File History",
            category: "Git",
        },
        GitCommandItem {
            id: "git.line_history",
            label: "Git: View Line History",
            category: "Git",
        },
        GitCommandItem {
            id: "git.fetch",
            label: "Git: Fetch",
            category: "Git",
        },
        GitCommandItem {
            id: "git.pull",
            label: "Git: Pull",
            category: "Git",
        },
        GitCommandItem {
            id: "git.push",
            label: "Git: Push",
            category: "Git",
        },
        GitCommandItem {
            id: "git.refresh",
            label: "Git: Refresh Repository",
            category: "Git",
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_git_intelligence_ui_sections_and_activity() {
        let mut ui = GitIntelligenceUi::default();
        assert!(!ui.is_collapsed(GitSidebarSection::Branches));
        ui.toggle_section(GitSidebarSection::Branches);
        assert!(ui.is_collapsed(GitSidebarSection::Branches));
        ui.record_activity("checkout", "Switched to main");
        assert_eq!(ui.activity_log.len(), 1);
    }

    #[test]
    fn test_git_sidebar_full_list_count_and_scroll_height() {
        let mut ui = GitIntelligenceUi::default();
        for i in 0..25 {
            ui.branches.push(BranchInfo {
                name: format!("branch-{i}"),
                is_current: i == 0,
                is_remote: false,
                remote_name: None,
                upstream: None,
                ahead: 0,
                behind: 0,
                last_sha: "abc1234".to_string(),
                last_summary: "Initial commit".to_string(),
                last_timestamp: 0,
            });
        }
        assert_eq!(ui.section_item_count(GitSidebarSection::Branches), 25);
        assert!(ui.max_sidebar_scroll(300.0) > 0.0);
        ui.toggle_section(GitSidebarSection::Branches);
        assert_eq!(ui.section_item_count(GitSidebarSection::Branches), 0);
    }
}
