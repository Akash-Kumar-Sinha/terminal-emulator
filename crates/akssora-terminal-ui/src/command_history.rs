use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

// INFO: Execution lifecycle state of a recorded command block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandState {
    Running,
    Completed(Option<i32>),
}

// INFO: Represents an executed shell command and its captured output as an independent block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBlock {
    pub id: u64,
    pub pane_id: u64,
    pub command: String,
    pub output_lines: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub timestamp_secs: u64,
    pub start_abs_row: usize,
    pub bookmarked: bool,
    pub state: CommandState,
    pub exit_code: Option<i32>,
}

impl CommandBlock {
    pub fn output_preview(&self) -> &str {
        self.output_lines
            .iter()
            .find(|l| !l.trim().is_empty())
            .map(|s| s.trim())
            .unwrap_or("(no output)")
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        if self.command.to_ascii_lowercase().contains(&q) {
            return true;
        }
        if let Some(ref cwd) = self.cwd
            && cwd.to_string_lossy().to_ascii_lowercase().contains(&q)
        {
            return true;
        }
        self.output_lines
            .iter()
            .any(|line| line.to_ascii_lowercase().contains(&q))
    }

    // INFO: Formats the command block and its captured output into a portable Markdown export.
    pub fn format_export_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Command: `{}`\n\n", self.command));
        if let Some(ref cwd) = self.cwd {
            out.push_str(&format!("- **Directory**: `{}`\n", cwd.display()));
        }
        out.push_str(&format!("- **Timestamp**: `{}`\n", self.timestamp_secs));
        out.push_str(&format!(
            "- **Bookmarked**: {}\n\n",
            if self.bookmarked { "yes" } else { "no" }
        ));
        out.push_str("## Output\n\n```text\n");
        for line in &self.output_lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("```\n");
        out
    }
}

// INFO: Interactive hit-test actions within the structured command history overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandHistoryAction {
    ToggleBookmarksOnly,
    SelectItem(usize),
    ToggleBookmark(u64),
    Replay(u64),
    Export(u64),
}

// INFO: Configurable retention and privacy controls for persisted command history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandHistoryConfig {
    pub max_entries: usize,
    pub store_output: bool,
    pub redact_sensitive: bool,
}

impl Default for CommandHistoryConfig {
    fn default() -> Self {
        Self {
            max_entries: 500,
            store_output: false,
            redact_sensitive: true,
        }
    }
}

// INFO: Structured command history state managing independent command blocks, search, bookmarks, replay, and export.
#[derive(Clone, Debug)]
pub struct CommandHistoryUi {
    pub is_open: bool,
    pub query: String,
    pub bookmarks_only: bool,
    pub selected_index: usize,
    pub scroll_offset: usize,
    pub blocks: Vec<CommandBlock>,
    pub status_message: Option<String>,
    pub config: CommandHistoryConfig,
    next_id: u64,
}

impl Default for CommandHistoryUi {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandHistoryUi {
    pub const OVERLAY_WIDTH: f32 = 680.0;
    pub const INPUT_HEIGHT: f32 = 38.0;
    pub const ITEM_HEIGHT: f32 = 42.0;
    pub const MAX_VISIBLE_ITEMS: usize = 7;
    pub const PREVIEW_HEIGHT: f32 = 112.0;
    pub const FOOTER_HEIGHT: f32 = 24.0;
    pub const ACTION_BTN_W: f32 = 24.0;

    pub fn new() -> Self {
        Self {
            is_open: false,
            query: String::new(),
            bookmarks_only: false,
            selected_index: 0,
            scroll_offset: 0,
            blocks: Vec::new(),
            status_message: None,
            config: CommandHistoryConfig::default(),
            next_id: 1,
        }
    }

    pub fn default_history_path() -> PathBuf {
        if let Ok(dir) = std::env::var("AKSSORA_CONFIG_DIR") {
            PathBuf::from(dir).join("command_history.tsv")
        } else if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("akssora")
                .join("command_history.tsv")
        } else {
            PathBuf::from(".akssora_command_history.tsv")
        }
    }

    // INFO: Detects common credential/secret patterns so sensitive commands are not persisted to disk.
    pub fn contains_sensitive_data(command: &str) -> bool {
        let upper = command.to_ascii_uppercase();
        [
            "PASSWORD=",
            "PASSWD=",
            "SECRET=",
            "TOKEN=",
            "API_KEY=",
            "AWS_SECRET",
            "BEARER ",
            "AUTHORIZATION:",
        ]
        .iter()
        .any(|pat| upper.contains(pat))
    }

    pub fn save_to_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let max_keep = self.config.max_entries.max(1);
        let start = self.blocks.len().saturating_sub(max_keep);
        let mut out = String::new();
        for b in &self.blocks[start..] {
            if self.config.redact_sensitive && Self::contains_sensitive_data(&b.command) {
                continue;
            }
            let cwd_str = b
                .cwd
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
                .replace(['\t', '\n', '\r'], " ");
            let cmd_escaped = b
                .command
                .replace('\\', "\\\\")
                .replace('\t', "\\t")
                .replace('\n', "\\n")
                .replace('\r', "");
            let exit_str = b
                .exit_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".to_string());
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                b.id,
                b.pane_id,
                b.timestamp_secs,
                if b.bookmarked { 1 } else { 0 },
                exit_str,
                cwd_str,
                cmd_escaped
            ));
        }
        let tmp = path.with_extension("tsv.tmp");
        std::fs::write(&tmp, out)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn load_from_file(&mut self, path: &std::path::Path) -> std::io::Result<usize> {
        let content = std::fs::read_to_string(path)?;
        let mut loaded = 0usize;
        let mut max_id = self.next_id;
        for line in content.lines() {
            let parts: Vec<&str> = line.splitn(7, '\t').collect();
            if parts.len() != 7 {
                continue;
            }
            let Ok(id) = parts[0].parse::<u64>() else {
                continue;
            };
            let Ok(pane_id) = parts[1].parse::<u64>() else {
                continue;
            };
            let Ok(timestamp_secs) = parts[2].parse::<u64>() else {
                continue;
            };
            let bookmarked = parts[3] == "1";
            let exit_code = if parts[4] == "-" {
                None
            } else {
                parts[4].parse::<i32>().ok()
            };
            let cwd = if parts[5].is_empty() {
                None
            } else {
                Some(PathBuf::from(parts[5]))
            };
            let command = parts[6]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\\", "\\");
            self.blocks.push(CommandBlock {
                id,
                pane_id,
                command,
                output_lines: Vec::new(),
                cwd,
                timestamp_secs,
                start_abs_row: 0,
                bookmarked,
                state: CommandState::Completed(exit_code),
                exit_code,
            });
            max_id = max_id.max(id + 1);
            loaded += 1;
        }
        self.next_id = max_id;
        let max_keep = self.config.max_entries.max(1);
        if self.blocks.len() > max_keep {
            let overflow = self.blocks.len() - max_keep;
            self.blocks.drain(0..overflow);
        }
        Ok(loaded)
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.status_message = None;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.query.clear();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.status_message = None;
    }

    pub fn toggle(&mut self) {
        if self.is_open {
            self.close();
        } else {
            self.open();
        }
    }

    // INFO: Records a newly executed command block for a terminal pane and caps history at 500 blocks.
    pub fn record_command(
        &mut self,
        pane_id: u64,
        command: String,
        cwd: Option<PathBuf>,
        start_abs_row: usize,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        if let Some(prev) = self.blocks.iter_mut().rev().find(|b| b.pane_id == pane_id)
            && matches!(prev.state, CommandState::Running)
        {
            prev.state = CommandState::Completed(prev.exit_code);
        }
        let timestamp_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.blocks.push(CommandBlock {
            id,
            pane_id,
            command,
            output_lines: Vec::new(),
            cwd,
            timestamp_secs,
            start_abs_row,
            bookmarked: false,
            state: CommandState::Running,
            exit_code: None,
        });
        if self.blocks.len() > 500 {
            let overflow = self.blocks.len() - 500;
            self.blocks.drain(0..overflow);
        }
        id
    }

    // INFO: Marks the latest command block for a pane as completed with an optional exit status from OSC 133;D.
    pub fn complete_latest_command(&mut self, pane_id: u64, exit_code: Option<i32>) {
        if let Some(block) = self.blocks.iter_mut().rev().find(|b| b.pane_id == pane_id) {
            block.state = CommandState::Completed(exit_code);
            block.exit_code = exit_code;
        }
    }

    // INFO: Updates the captured output lines of the most recent command block for a pane.
    pub fn update_latest_output(&mut self, pane_id: u64, output_lines: Vec<String>) {
        if let Some(block) = self.blocks.iter_mut().rev().find(|b| b.pane_id == pane_id) {
            block.output_lines = output_lines;
        }
    }

    pub fn latest_block_for_pane(&self, pane_id: u64) -> Option<&CommandBlock> {
        self.blocks.iter().rev().find(|b| b.pane_id == pane_id)
    }

    pub fn blocks_for_pane(&self, pane_id: u64) -> impl Iterator<Item = &CommandBlock> {
        self.blocks.iter().filter(move |b| b.pane_id == pane_id)
    }

    // INFO: Returns indices into self.blocks in reverse-chronological order matching query and bookmark filter.
    pub fn filtered_indices(&self) -> Vec<usize> {
        self.blocks
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, b)| (!self.bookmarks_only || b.bookmarked) && b.matches_query(&self.query))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn clamp_selection(&mut self) {
        let count = self.filtered_indices().len();
        if count == 0 {
            self.selected_index = 0;
            self.scroll_offset = 0;
        } else {
            self.selected_index = self.selected_index.min(count - 1);
            if self.selected_index < self.scroll_offset {
                self.scroll_offset = self.selected_index;
            } else if self.selected_index >= self.scroll_offset + Self::MAX_VISIBLE_ITEMS {
                self.scroll_offset = self.selected_index + 1 - Self::MAX_VISIBLE_ITEMS;
            }
        }
    }

    pub fn select_next(&mut self) {
        let count = self.filtered_indices().len();
        if count > 0 && self.selected_index + 1 < count {
            self.selected_index += 1;
            self.clamp_selection();
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.clamp_selection();
        }
    }

    pub fn selected_block(&self) -> Option<&CommandBlock> {
        let indices = self.filtered_indices();
        let idx = indices.get(self.selected_index).copied()?;
        self.blocks.get(idx)
    }

    pub fn get_block(&self, id: u64) -> Option<&CommandBlock> {
        self.blocks.iter().find(|b| b.id == id)
    }

    pub fn toggle_bookmark(&mut self, id: u64) -> Option<bool> {
        if let Some(block) = self.blocks.iter_mut().find(|b| b.id == id) {
            block.bookmarked = !block.bookmarked;
            let state = block.bookmarked;
            self.clamp_selection();
            return Some(state);
        }
        None
    }

    pub fn remove_pane_refs(&mut self, _pane_id: u64) {
        // INFO: Retain historical command blocks even after a pane closes so commands remain searchable and replayable.
    }

    pub fn overlay_rect(screen_w: f32, top_h: f32, filtered_count: usize) -> (f32, f32, f32, f32) {
        let w = Self::OVERLAY_WIDTH.min((screen_w - 32.0).max(320.0));
        let x = (screen_w - w) * 0.5;
        let y = top_h + 10.0;
        let visible_rows = filtered_count.clamp(1, Self::MAX_VISIBLE_ITEMS);
        let list_h = visible_rows as f32 * Self::ITEM_HEIGHT;
        let preview_h = if filtered_count > 0 {
            Self::PREVIEW_HEIGHT
        } else {
            0.0
        };
        let h = Self::INPUT_HEIGHT + list_h + preview_h + Self::FOOTER_HEIGHT + 8.0;
        (x, y, w, h)
    }

    pub fn bookmarks_filter_rect(ox: f32, oy: f32, ow: f32) -> (f32, f32, f32, f32) {
        let bw = 104.0;
        let bh = 24.0;
        (
            ox + ow - bw - 10.0,
            oy + (Self::INPUT_HEIGHT - bh) * 0.5,
            bw,
            bh,
        )
    }

    pub fn hit_test(
        &self,
        mx: f32,
        my: f32,
        screen_w: f32,
        top_h: f32,
    ) -> Option<CommandHistoryAction> {
        let filtered = self.filtered_indices();
        let (ox, oy, ow, oh) = Self::overlay_rect(screen_w, top_h, filtered.len());
        if mx < ox || mx > ox + ow || my < oy || my > oy + oh {
            return None;
        }

        let (bx, by, bw, bh) = Self::bookmarks_filter_rect(ox, oy, ow);
        if mx >= bx && mx <= bx + bw && my >= by && my <= by + bh {
            return Some(CommandHistoryAction::ToggleBookmarksOnly);
        }

        let list_y = oy + Self::INPUT_HEIGHT + 4.0;
        let visible_rows = filtered.len().clamp(1, Self::MAX_VISIBLE_ITEMS);
        let list_h = visible_rows as f32 * Self::ITEM_HEIGHT;
        if !filtered.is_empty() && my >= list_y && my < list_y + list_h {
            let rel_row = ((my - list_y) / Self::ITEM_HEIGHT).floor() as usize;
            let filtered_idx = self.scroll_offset + rel_row;
            if let Some(&block_idx) = filtered.get(filtered_idx) {
                let block = &self.blocks[block_idx];
                let btn_w = Self::ACTION_BTN_W;
                let right_edge = ox + ow - 10.0;
                let export_x = right_edge - btn_w;
                let replay_x = export_x - btn_w - 4.0;
                let bookmark_x = replay_x - btn_w - 4.0;

                if mx >= export_x && mx <= export_x + btn_w {
                    return Some(CommandHistoryAction::Export(block.id));
                }
                if mx >= replay_x && mx <= replay_x + btn_w {
                    return Some(CommandHistoryAction::Replay(block.id));
                }
                if mx >= bookmark_x && mx <= bookmark_x + btn_w {
                    return Some(CommandHistoryAction::ToggleBookmark(block.id));
                }
                return Some(CommandHistoryAction::SelectItem(filtered_idx));
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_history_record_search_bookmark_and_export() {
        let mut ui = CommandHistoryUi::new();
        let id1 = ui.record_command(
            1,
            "cargo test".to_string(),
            Some(PathBuf::from("/repo")),
            10,
        );
        ui.update_latest_output(1, vec!["test result: ok. 42 passed".to_string()]);

        let id2 = ui.record_command(
            2,
            "git status".to_string(),
            Some(PathBuf::from("/repo")),
            25,
        );
        ui.update_latest_output(2, vec!["nothing to commit".to_string()]);

        assert_eq!(ui.filtered_indices(), vec![1, 0]);

        // Search matches output content as well as command name
        ui.query = "42 passed".to_string();
        assert_eq!(ui.filtered_indices(), vec![0]);
        assert_eq!(ui.selected_block().map(|b| b.id), Some(id1));

        // Bookmarking & filtering
        ui.query.clear();
        assert_eq!(ui.toggle_bookmark(id2), Some(true));
        ui.bookmarks_only = true;
        assert_eq!(ui.filtered_indices(), vec![1]);

        // Export markdown formatting
        let md = ui
            .get_block(id1)
            .expect("block 1 exists")
            .format_export_markdown();
        assert!(md.contains("# Command: `cargo test`"));
        assert!(md.contains("test result: ok. 42 passed"));
    }

    #[test]
    fn test_command_history_hit_test_actions() {
        let mut ui = CommandHistoryUi::new();
        let id = ui.record_command(1, "ls -la".to_string(), None, 0);
        ui.open();

        let (ox, oy, ow, _) = CommandHistoryUi::overlay_rect(1200.0, 40.0, 1);
        let (bx, by, bw, bh) = CommandHistoryUi::bookmarks_filter_rect(ox, oy, ow);
        assert_eq!(
            ui.hit_test(bx + bw * 0.5, by + bh * 0.5, 1200.0, 40.0),
            Some(CommandHistoryAction::ToggleBookmarksOnly)
        );

        let row_y = oy + CommandHistoryUi::INPUT_HEIGHT + 4.0 + 10.0;
        let export_x = ox + ow - 10.0 - CommandHistoryUi::ACTION_BTN_W * 0.5;
        assert_eq!(
            ui.hit_test(export_x, row_y, 1200.0, 40.0),
            Some(CommandHistoryAction::Export(id))
        );
    }
}
