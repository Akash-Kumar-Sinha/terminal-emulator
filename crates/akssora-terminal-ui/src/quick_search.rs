use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

// INFO: Active scope of the unified Command Palette & Global Search overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteMode {
    Files,
    Commands,
    Content,
    Symbols,
    Git,
}

impl PaletteMode {
    pub fn from_query(query: &str) -> (Self, &str) {
        let trimmed = query.trim_start();
        if let Some(rest) = trimmed.strip_prefix('>') {
            (Self::Commands, rest.trim_start())
        } else if let Some(rest) = trimmed.strip_prefix('/') {
            (Self::Content, rest.trim_start())
        } else if let Some(rest) = trimmed.strip_prefix('@') {
            (Self::Symbols, rest.trim_start())
        } else if let Some(rest) = trimmed.strip_prefix('#') {
            (Self::Git, rest.trim_start())
        } else {
            (Self::Files, trimmed)
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Files => "Files",
            Self::Commands => "Commands",
            Self::Content => "Content",
            Self::Symbols => "Symbols",
            Self::Git => "Git",
        }
    }
}

// INFO: Centralized command metadata registered in the Akssora Command Palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub keywords: &'static str,
    pub shortcut: &'static str,
}

// INFO: Returns the centralized registry of real, executable Akssora workspace commands.
pub fn command_registry() -> &'static [CommandEntry] {
    &[
        CommandEntry {
            id: "app.settings",
            label: "Open Settings",
            category: "Application",
            keywords: "preferences config theme font",
            shortcut: "Ctrl+,",
        },
        CommandEntry {
            id: "app.reload_config",
            label: "Reload Configuration",
            category: "Application",
            keywords: "reload config settings json",
            shortcut: "",
        },
        CommandEntry {
            id: "app.toggle_sidebar",
            label: "Toggle Sidebar",
            category: "Workspace",
            keywords: "sessions tabs navigation",
            shortcut: "Ctrl+B",
        },
        CommandEntry {
            id: "app.toggle_explorer",
            label: "Toggle File Explorer",
            category: "Files",
            keywords: "tree directory sidebar",
            shortcut: "Ctrl+Shift+E",
        },
        CommandEntry {
            id: "app.toggle_git_intel",
            label: "Toggle Git Sidebar",
            category: "Git",
            keywords: "git sidebar branches history repository",
            shortcut: "Ctrl+Shift+G",
        },
        CommandEntry {
            id: "app.toggle_code_review",
            label: "Toggle Code Review Panel",
            category: "Git",
            keywords: "diff changes review",
            shortcut: "Ctrl+Shift+R",
        },
        CommandEntry {
            id: "app.command_history",
            label: "Toggle Command History",
            category: "Terminal",
            keywords: "blocks replay export history",
            shortcut: "Ctrl+H",
        },
        CommandEntry {
            id: "app.quick_search",
            label: "Go to File",
            category: "Files",
            keywords: "open file search",
            shortcut: "Ctrl+P",
        },
        CommandEntry {
            id: "term.new_tab",
            label: "New Terminal Tab",
            category: "Terminal",
            keywords: "shell tab create",
            shortcut: "Ctrl+T",
        },
        CommandEntry {
            id: "term.split_vertical",
            label: "Split Terminal Vertically",
            category: "Tabs & Splits",
            keywords: "pane split vertical",
            shortcut: "Ctrl+Shift+D",
        },
        CommandEntry {
            id: "term.split_horizontal",
            label: "Split Terminal Horizontally",
            category: "Tabs & Splits",
            keywords: "pane split horizontal",
            shortcut: "",
        },
        CommandEntry {
            id: "term.close_tab",
            label: "Close Current Tab",
            category: "Tabs & Splits",
            keywords: "close tab pane",
            shortcut: "Ctrl+W",
        },
        CommandEntry {
            id: "editor.toggle_inline_diff",
            label: "Editor: Toggle Inline Git Diff",
            category: "Editor",
            keywords: "diff gutter changes",
            shortcut: "Ctrl+Alt+D",
        },
        CommandEntry {
            id: "editor.toggle_blame",
            label: "Editor: Toggle Inline Git Blame",
            category: "Editor",
            keywords: "blame authorship lens",
            shortcut: "Ctrl+Alt+B",
        },
        CommandEntry {
            id: "editor.toggle_heatmap",
            label: "Editor: Toggle Git Heatmap",
            category: "Editor",
            keywords: "heatmap age blame",
            shortcut: "",
        },
        CommandEntry {
            id: "editor.toggle_word_wrap",
            label: "Editor: Toggle Word Wrap",
            category: "Editor",
            keywords: "wrap line",
            shortcut: "",
        },
        CommandEntry {
            id: "editor.toggle_line_numbers",
            label: "Editor: Toggle Line Numbers",
            category: "Editor",
            keywords: "gutter numbers",
            shortcut: "",
        },
        CommandEntry {
            id: "editor.format",
            label: "Editor: Format Document",
            category: "Editor",
            keywords: "format markdown",
            shortcut: "",
        },
        CommandEntry {
            id: "git.commit_graph",
            label: "Git: View Commit Graph",
            category: "Git",
            keywords: "graph history branches",
            shortcut: "",
        },
        CommandEntry {
            id: "git.refresh",
            label: "Git: Refresh Repository",
            category: "Git",
            keywords: "reload status branches",
            shortcut: "",
        },
        CommandEntry {
            id: "git.fetch",
            label: "Git: Fetch All Remotes",
            category: "Git",
            keywords: "remote sync fetch",
            shortcut: "",
        },
        CommandEntry {
            id: "git.pull",
            label: "Git: Pull",
            category: "Git",
            keywords: "remote sync pull",
            shortcut: "",
        },
        CommandEntry {
            id: "git.push",
            label: "Git: Push",
            category: "Git",
            keywords: "remote sync push",
            shortcut: "",
        },
    ]
}

// INFO: Typed variant of a unified Command Palette / Global Search result.
#[derive(Clone, Debug, PartialEq)]
pub enum QuickSearchKind {
    File,
    Command {
        id: &'static str,
        category: &'static str,
        shortcut: &'static str,
    },
    ContentMatch {
        line: usize,
    },
    Symbol {
        line: usize,
        symbol_kind: &'static str,
    },
    GitCommit {
        sha: String,
    },
}

// INFO: Search candidate matching a file, command, content line, symbol, or commit.
#[derive(Clone, Debug, PartialEq)]
pub struct QuickSearchResult {
    pub path: PathBuf,
    pub relative_path: String,
    pub filename: String,
    pub score: i32,
    pub kind: QuickSearchKind,
}

// INFO: Command-palette quick file search & unified global search controller.
#[derive(Clone, Debug)]
pub struct QuickSearchUi {
    pub is_open: bool,
    pub query: String,
    pub selected_index: usize,
    pub results: Vec<QuickSearchResult>,
    pub max_results: usize,
    pub scroll_offset: usize,
    pub cached_files: Vec<(PathBuf, String, String)>,
    pub cached_root: Option<PathBuf>,
    pub cached_show_hidden: bool,
    pub recent_commands: Vec<&'static str>,
}

impl Default for QuickSearchUi {
    fn default() -> Self {
        Self::new()
    }
}

impl QuickSearchUi {
    pub const OVERLAY_WIDTH: f32 = 600.0;
    pub const INPUT_HEIGHT: f32 = 40.0;
    pub const ITEM_HEIGHT: f32 = 30.0;
    pub const MAX_VISIBLE_ITEMS: usize = 10;

    pub fn new() -> Self {
        Self {
            is_open: false,
            query: String::new(),
            selected_index: 0,
            results: Vec::new(),
            max_results: 50,
            scroll_offset: 0,
            cached_files: Vec::new(),
            cached_root: None,
            cached_show_hidden: false,
            recent_commands: Vec::new(),
        }
    }

    pub fn mode(&self) -> PaletteMode {
        PaletteMode::from_query(&self.query).0
    }

    // INFO: Opens the quick search palette, clears query, and scans workspace files into cache.
    pub fn open(&mut self, root: &Path, exclusions: &[String], show_hidden: bool) {
        self.is_open = true;
        self.query.clear();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.refresh_file_cache(root, exclusions, show_hidden);
        self.update_search(root, exclusions, show_hidden);
    }

    // INFO: Opens directly in Command Palette (`>`) mode.
    pub fn open_commands(&mut self, root: &Path, exclusions: &[String], show_hidden: bool) {
        self.is_open = true;
        self.query = "> ".to_string();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.refresh_file_cache(root, exclusions, show_hidden);
        self.update_search(root, exclusions, show_hidden);
    }

    pub fn record_command_use(&mut self, id: &'static str) {
        self.recent_commands.retain(|&c| c != id);
        self.recent_commands.insert(0, id);
        self.recent_commands.truncate(16);
    }

    fn refresh_file_cache(&mut self, root: &Path, exclusions: &[String], show_hidden: bool) {
        let mut candidates = Vec::new();
        let mut scanned_count = 0;
        scan_dir_files(
            root,
            root,
            exclusions,
            show_hidden,
            &mut candidates,
            &mut scanned_count,
            3000,
        );
        self.cached_files = candidates;
        self.cached_root = Some(root.to_path_buf());
        self.cached_show_hidden = show_hidden;
    }

    // INFO: Closes the quick search palette and clears search state.
    pub fn close(&mut self) {
        self.is_open = false;
        self.query.clear();
        self.results.clear();
        self.selected_index = 0;
        self.scroll_offset = 0;
    }

    // INFO: Toggles the visibility of the quick search overlay.
    pub fn toggle(&mut self, root: &Path, exclusions: &[String], show_hidden: bool) {
        if self.is_open {
            self.close();
        } else {
            self.open(root, exclusions, show_hidden);
        }
    }

    pub fn select_next(&mut self) {
        if !self.results.is_empty() {
            self.selected_index = (self.selected_index + 1).min(self.results.len() - 1);
            if self.selected_index >= self.scroll_offset + Self::MAX_VISIBLE_ITEMS {
                self.scroll_offset = self.selected_index + 1 - Self::MAX_VISIBLE_ITEMS;
            }
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            if self.selected_index < self.scroll_offset {
                self.scroll_offset = self.selected_index;
            }
        }
    }

    pub fn selected_result(&self) -> Option<&QuickSearchResult> {
        self.results.get(self.selected_index)
    }

    // INFO: Updates search results based on active mode prefix (`>`, `/`, `@`, `#`, or files).
    pub fn update_search(&mut self, root: &Path, exclusions: &[String], show_hidden: bool) {
        if self.cached_root.as_deref() != Some(root) || self.cached_show_hidden != show_hidden {
            self.refresh_file_cache(root, exclusions, show_hidden);
        }

        let (mode, sub_query) = PaletteMode::from_query(&self.query);
        let mut scored: Vec<QuickSearchResult> = match mode {
            PaletteMode::Files => self
                .cached_files
                .iter()
                .filter_map(|(path, rel_path, filename)| {
                    if sub_query.is_empty() {
                        Some(QuickSearchResult {
                            path: path.clone(),
                            relative_path: rel_path.clone(),
                            filename: filename.clone(),
                            score: 0,
                            kind: QuickSearchKind::File,
                        })
                    } else {
                        fuzzy_match(sub_query, filename, rel_path).map(|score| QuickSearchResult {
                            path: path.clone(),
                            relative_path: rel_path.clone(),
                            filename: filename.clone(),
                            score,
                            kind: QuickSearchKind::File,
                        })
                    }
                })
                .collect(),
            PaletteMode::Commands => command_registry()
                .iter()
                .filter_map(|cmd| {
                    let recent_bonus = self
                        .recent_commands
                        .iter()
                        .position(|&id| id == cmd.id)
                        .map(|idx| (20 - idx as i32).max(1))
                        .unwrap_or(0);
                    let base = if sub_query.is_empty() {
                        Some(recent_bonus)
                    } else {
                        fuzzy_match(sub_query, cmd.label, cmd.keywords)
                            .or_else(|| fuzzy_match(sub_query, cmd.category, cmd.id))
                            .map(|s| s + recent_bonus)
                    };
                    base.map(|score| QuickSearchResult {
                        path: PathBuf::new(),
                        relative_path: cmd.category.to_string(),
                        filename: cmd.label.to_string(),
                        score,
                        kind: QuickSearchKind::Command {
                            id: cmd.id,
                            category: cmd.category,
                            shortcut: cmd.shortcut,
                        },
                    })
                })
                .collect(),
            PaletteMode::Content => {
                search_workspace_content(&self.cached_files, sub_query, self.max_results)
            }
            PaletteMode::Symbols => {
                search_workspace_symbols(&self.cached_files, sub_query, self.max_results)
            }
            PaletteMode::Git => search_git_commits(root, sub_query, self.max_results),
        };

        if sub_query.is_empty() && mode == PaletteMode::Files {
            scored.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        } else {
            scored.sort_by(|a, b| {
                b.score
                    .cmp(&a.score)
                    .then_with(|| a.filename.len().cmp(&b.filename.len()))
                    .then_with(|| a.relative_path.cmp(&b.relative_path))
            });
        }

        if scored.len() > self.max_results {
            scored.truncate(self.max_results);
        }

        self.results = scored;
        if self.selected_index >= self.results.len() {
            self.selected_index = 0;
            self.scroll_offset = 0;
        }
    }

    // INFO: Computes screen geometry for the command-palette overlay.
    pub fn overlay_rect(screen_w: f32, top_y: f32, results_count: usize) -> (f32, f32, f32, f32) {
        let w = Self::OVERLAY_WIDTH.min(screen_w - 20.0);
        let x = ((screen_w - w) / 2.0).max(10.0);
        let y = top_y + 4.0;
        let visible_items = results_count.min(Self::MAX_VISIBLE_ITEMS);
        let bottom_pad = if visible_items > 0 { 6.0 } else { 8.0 };
        let h = Self::INPUT_HEIGHT + (visible_items as f32 * Self::ITEM_HEIGHT) + bottom_pad;
        (x, y, w, h)
    }

    // INFO: Hit tests item click in the quick search results list.
    pub fn hit_test_item(&self, mx: f32, my: f32, screen_w: f32, top_y: f32) -> Option<usize> {
        let (ox, oy, ow, _oh) = Self::overlay_rect(screen_w, top_y, self.results.len());
        if mx < ox || mx > ox + ow {
            return None;
        }
        let list_y = oy + Self::INPUT_HEIGHT;
        if my < list_y {
            return None;
        }
        let rel_y = my - list_y;
        let item_idx = (rel_y / Self::ITEM_HEIGHT) as usize + self.scroll_offset;
        if item_idx < self.results.len() {
            Some(item_idx)
        } else {
            None
        }
    }
}

// INFO: Fast recursive scanner for workspace files respecting exclusion lists and hidden file settings.
fn scan_dir_files(
    root: &Path,
    current: &Path,
    exclusions: &[String],
    show_hidden: bool,
    candidates: &mut Vec<(PathBuf, String, String)>,
    count: &mut usize,
    max_scan: usize,
) {
    if *count >= max_scan {
        return;
    }

    let Ok(entries) = fs::read_dir(current) else {
        return;
    };

    for res in entries.flatten() {
        if *count >= max_scan {
            break;
        }

        let path = res.path();
        let Some(file_name) = path.file_name() else {
            continue;
        };
        let name_str = file_name.to_string_lossy().to_string();

        let is_hidden = name_str.starts_with('.');
        if !show_hidden && is_hidden {
            continue;
        }
        if exclusions.iter().any(|exc| exc == &name_str) {
            continue;
        }

        *count += 1;
        let is_dir = res.file_type().map(|ft| ft.is_dir()).unwrap_or(false);

        if is_dir {
            scan_dir_files(
                root,
                &path,
                exclusions,
                show_hidden,
                candidates,
                count,
                max_scan,
            );
        } else {
            let rel_path = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| name_str.clone());
            candidates.push((path, rel_path, name_str));
        }
    }
}

// INFO: Calculates fuzzy match score between search query and file path.
pub fn fuzzy_match(query: &str, filename: &str, rel_path: &str) -> Option<i32> {
    let q_lower = query.to_lowercase();
    let f_lower = filename.to_lowercase();
    let p_lower = rel_path.to_lowercase();

    if q_lower.is_empty() {
        return Some(0);
    }

    // Exact filename match
    if f_lower == q_lower {
        return Some(1000);
    }

    // Filename starts with query
    if f_lower.starts_with(&q_lower) {
        return Some(500 + (100 - f_lower.len() as i32).max(0));
    }

    // Filename contains query substring
    if f_lower.contains(&q_lower) {
        return Some(250 + (100 - f_lower.len() as i32).max(0));
    }

    // Path contains query substring
    if p_lower.contains(&q_lower) {
        return Some(150 + (100 - p_lower.len() as i32).max(0));
    }

    // Subsequence matching on filename
    if let Some(score) = subsequence_score(&q_lower, &f_lower) {
        return Some(100 + score);
    }

    // Subsequence matching on full path
    if let Some(score) = subsequence_score(&q_lower, &p_lower) {
        return Some(50 + score);
    }

    None
}

// INFO: Scores ordered character subsequence matches with consecutive character bonuses.
fn subsequence_score(query: &str, target: &str) -> Option<i32> {
    let mut q_chars = query.chars().peekable();
    let mut score = 0;
    let mut prev_idx: Option<usize> = None;

    for (idx, t_ch) in target.chars().enumerate() {
        if let Some(&q_ch) = q_chars.peek() {
            if q_ch == t_ch {
                q_chars.next();
                score += 10;
                if let Some(p) = prev_idx
                    && idx == p + 1
                {
                    score += 15;
                }
                prev_idx = Some(idx);
            }
        } else {
            break;
        }
    }

    if q_chars.peek().is_none() {
        Some(score)
    } else {
        None
    }
}

fn search_workspace_content(
    files: &[(PathBuf, String, String)],
    query: &str,
    limit: usize,
) -> Vec<QuickSearchResult> {
    let q = query.trim();
    if q.len() < 2 {
        return Vec::new();
    }
    let q_lower = q.to_lowercase();
    let mut results = Vec::new();
    for (path, rel, _) in files.iter().take(400) {
        if results.len() >= limit {
            break;
        }
        let Ok(meta) = fs::metadata(path) else {
            continue;
        };
        if meta.len() > 512 * 1024 {
            continue;
        }
        let Ok(file) = fs::File::open(path) else {
            continue;
        };
        let reader = BufReader::new(file);
        for (idx, line_res) in reader.lines().enumerate() {
            let Ok(line) = line_res else {
                break;
            };
            if line.to_lowercase().contains(&q_lower) {
                results.push(QuickSearchResult {
                    path: path.clone(),
                    relative_path: format!("{}:{}", rel, idx + 1),
                    filename: line.trim().chars().take(64).collect(),
                    score: 300,
                    kind: QuickSearchKind::ContentMatch { line: idx },
                });
                if results.len() >= limit {
                    break;
                }
            }
        }
    }
    results
}

fn search_workspace_symbols(
    files: &[(PathBuf, String, String)],
    query: &str,
    limit: usize,
) -> Vec<QuickSearchResult> {
    let q = query.trim().to_lowercase();
    let mut results = Vec::new();
    for (path, rel, _) in files.iter().take(300) {
        if results.len() >= limit {
            break;
        }
        let Ok(file) = fs::File::open(path) else {
            continue;
        };
        let reader = BufReader::new(file);
        for (idx, line_res) in reader.lines().enumerate() {
            let Ok(line) = line_res else {
                break;
            };
            let trimmed = line.trim_start();
            let rest = trimmed
                .strip_prefix("pub(crate) ")
                .or_else(|| trimmed.strip_prefix("pub "))
                .unwrap_or(trimmed);
            let rest = rest.strip_prefix("async ").unwrap_or(rest);
            for (kw, kind_lbl) in [
                ("fn ", "fn"),
                ("struct ", "struct"),
                ("enum ", "enum"),
                ("trait ", "trait"),
                ("impl ", "impl"),
                ("def ", "def"),
                ("class ", "class"),
                ("function ", "function"),
                ("func ", "func"),
            ] {
                if let Some(after) = rest.strip_prefix(kw) {
                    let ident: String = after
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                        .collect();
                    if !ident.is_empty() && (q.is_empty() || ident.to_lowercase().contains(&q)) {
                        results.push(QuickSearchResult {
                            path: path.clone(),
                            relative_path: format!("{}:{}", rel, idx + 1),
                            filename: ident,
                            score: 400,
                            kind: QuickSearchKind::Symbol {
                                line: idx,
                                symbol_kind: kind_lbl,
                            },
                        });
                    }
                    break;
                }
            }
            if results.len() >= limit {
                break;
            }
        }
    }
    results
}

fn search_git_commits(root: &Path, query: &str, limit: usize) -> Vec<QuickSearchResult> {
    let filter = akssora_git::CommitSearchFilter {
        query: query.to_string(),
        limit: limit.min(30),
        ..Default::default()
    };
    akssora_git::load_commit_history(root, &filter)
        .into_iter()
        .map(|c| QuickSearchResult {
            path: root.to_path_buf(),
            relative_path: format!("{} · {}", c.short_sha, c.author),
            filename: c.summary,
            score: 350,
            kind: QuickSearchKind::GitCommit { sha: c.sha },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palette_mode_prefix_parsing() {
        assert_eq!(
            PaletteMode::from_query("main.rs"),
            (PaletteMode::Files, "main.rs")
        );
        assert_eq!(
            PaletteMode::from_query("> blame"),
            (PaletteMode::Commands, "blame")
        );
        assert_eq!(
            PaletteMode::from_query("/ fn foo"),
            (PaletteMode::Content, "fn foo")
        );
        assert_eq!(
            PaletteMode::from_query("@ App"),
            (PaletteMode::Symbols, "App")
        );
        assert_eq!(PaletteMode::from_query("# fix"), (PaletteMode::Git, "fix"));
    }

    #[test]
    fn test_command_registry_has_unique_ids_and_ranks_recent() {
        let cmds = command_registry();
        assert!(!cmds.is_empty());
        let mut seen = std::collections::HashSet::new();
        for c in cmds {
            assert!(seen.insert(c.id), "duplicate command id: {}", c.id);
        }

        let mut qs = QuickSearchUi::new();
        qs.query = "> ".to_string();
        qs.record_command_use("git.commit_graph");
        qs.update_search(Path::new("."), &[], false);
        assert!(matches!(
            qs.results.first().map(|r| &r.kind),
            Some(QuickSearchKind::Command {
                id: "git.commit_graph",
                ..
            })
        ));
    }
}
