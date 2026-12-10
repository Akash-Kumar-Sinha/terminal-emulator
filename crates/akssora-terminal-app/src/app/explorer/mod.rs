use super::App;

// INFO: File Explorer coordination methods including toggles, path resolution, and terminal split opener.
impl App {
    // INFO: Toggles the left hierarchical file explorer panel visibility.
    pub fn toggle_explorer(&mut self) {
        self.explorer.toggle();
        self.header.is_explorer_expanded = self.explorer.is_expanded;
        self.layout_blocks();
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    // INFO: Updates the active workspace root directory for the file explorer.
    pub fn set_explorer_root(&mut self, root: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        self.explorer_has_custom_root = true;
        self.explorer.tree.set_root(root)?;
        self.refresh_git_status();
        Ok(())
    }

    // INFO: Syncs file explorer root with the active terminal's current directory when custom root is not locked.
    pub fn sync_explorer_with_active_terminal(&mut self) {
        if !self.explorer_has_custom_root
            && let Some(cwd) = self.active_working_directory()
            && self.explorer.tree.root_path != cwd
            && self.explorer.tree.set_root(&cwd).is_ok()
        {
            self.refresh_git_status();
        }
    }

    // INFO: Opens a file directly in a vertical split pane of the active terminal session.
    pub fn open_file_in_split_pane(&mut self, path: &std::path::Path) -> Option<u64> {
        let parent_dir = path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.explorer.tree.root_path.clone());
        let split_id = self
            .split_active_pane_in(
                akssora_terminal_ui::SplitDirection::Vertical,
                Some(&parent_dir),
            )
            .or_else(|| Some(self.open_terminal_tab_in(Some(&parent_dir))))?;
        if let Some(block) = self.blocks.get_mut(&split_id) {
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());
            let cmd = format!("{} \"{}\"\n", editor, path.to_string_lossy());
            block.shell.paste_text(&cmd);
        }
        self.layout_blocks();
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
        Some(split_id)
    }

    // INFO: Toggles the global quick file opener command-palette overlay.
    pub fn toggle_quick_search(&mut self) {
        if self.quick_search.is_open {
            self.quick_search.close();
        } else {
            let root = self.explorer.tree.root_path.clone();
            let exclusions = self.explorer.tree.exclusions.clone();
            let show_hidden = self.explorer.tree.show_hidden;
            self.quick_search.open(&root, &exclusions, show_hidden);
        }
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    // INFO: Opens the Command Palette directly in command (`>`) mode.
    pub fn open_command_palette(&mut self) {
        let root = self.explorer.tree.root_path.clone();
        let exclusions = self.explorer.tree.exclusions.clone();
        let show_hidden = self.explorer.tree.show_hidden;
        self.quick_search
            .open_commands(&root, &exclusions, show_hidden);
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    // INFO: Executes the selected Command Palette or Global Search result.
    pub fn execute_quick_search_result(&mut self, res: akssora_terminal_ui::QuickSearchResult) {
        self.quick_search.close();
        match res.kind {
            akssora_terminal_ui::QuickSearchKind::File => {
                self.open_editor_file(&res.path);
            }
            akssora_terminal_ui::QuickSearchKind::ContentMatch { line }
            | akssora_terminal_ui::QuickSearchKind::Symbol { line, .. } => {
                self.open_editor_file(&res.path);
                if let Some(doc) = self.active_editor_mut() {
                    let target = line.min(doc.buffer.line_count().saturating_sub(1));
                    doc.cursor = (target, 0);
                    doc.scroll_row = target.saturating_sub(4);
                }
            }
            akssora_terminal_ui::QuickSearchKind::GitCommit { sha } => {
                if !self.git_intel.is_open {
                    self.toggle_git_intel();
                }
                self.git_intel.graph_modal_open = true;
                if let Some(idx) = self
                    .git_intel
                    .graph_rows
                    .iter()
                    .position(|r| r.commit.sha == sha)
                {
                    self.git_intel.selected_graph_idx = Some(idx);
                }
            }
            akssora_terminal_ui::QuickSearchKind::Command { id, .. } => {
                self.quick_search.record_command_use(id);
                self.execute_palette_command(id);
            }
        }
    }

    // INFO: Routes a centralized Command Palette command identifier to its real App handler.
    pub fn execute_palette_command(&mut self, id: &str) {
        match id {
            "app.settings" => {
                self.open_settings_tab();
            }
            "app.reload_config" => {
                self.config = akssora_terminal_config::Config::load();
                self.apply_theme_with_opacity();
                for doc in self.editor_documents.values_mut() {
                    doc.tab_size = self.config.tab_size;
                    doc.line_height = self.config.line_height;
                    doc.line_number_mode = self.config.line_number_mode;
                    doc.line_numbers = self.config.line_numbers;
                    doc.vim_enabled = self.config.vim_mode;
                    doc.autocomplete_symbols = self.config.autocomplete_symbols;
                    doc.line_wrap = self.config.line_wrap;
                }
                let limit = self.config.scrollback_limit;
                for block in self.blocks.values_mut() {
                    block.shell.set_scrollback_limit(limit);
                }
                let term_size = self.config.font.size;
                if let Some(f) = self.fonts.as_mut() {
                    f.set_size(term_size);
                }
                let ui_size = self.config.ui_font_size;
                if let Some(uf) = self.ui_fonts.as_mut() {
                    uf.set_size(ui_size);
                }
            }
            "app.toggle_sidebar" => self.toggle_sidebar(),
            "app.toggle_explorer" => self.toggle_explorer(),
            "app.toggle_git_intel" => self.toggle_git_intel(),
            "app.toggle_code_review" => self.toggle_code_review(),
            "app.command_history" => self.toggle_command_history(),
            "app.quick_search" => self.toggle_quick_search(),
            "term.new_tab" => {
                self.open_terminal_tab();
            }
            "term.split_vertical" => {
                self.split_active_pane(akssora_terminal_ui::SplitDirection::Vertical);
            }
            "term.split_horizontal" => {
                self.split_active_pane(akssora_terminal_ui::SplitDirection::Horizontal);
            }
            "term.close_tab" => {
                let idx = self.tab_manager.active_index();
                self.close_tab(idx);
            }
            "editor.toggle_inline_diff" => self.toggle_active_inline_diff(),
            "editor.toggle_blame" => self.toggle_active_git_blame(),
            "editor.toggle_heatmap" => {
                self.config.git_intelligence.heatmap_enabled =
                    !self.config.git_intelligence.heatmap_enabled;
                let _ = self.config.save();
            }
            "editor.toggle_word_wrap" => {
                let next_wrap = !self.config.line_wrap;
                self.config.line_wrap = next_wrap;
                if let Some(doc) = self.active_editor_mut() {
                    doc.line_wrap = next_wrap;
                }
                let _ = self.config.save();
            }
            "editor.toggle_line_numbers" => {
                let next_ln = !self.config.line_numbers;
                self.config.line_numbers = next_ln;
                if let Some(doc) = self.active_editor_mut() {
                    doc.line_numbers = next_ln;
                }
                let _ = self.config.save();
            }
            "editor.format" => {
                self.format_active_editor();
            }
            "git.commit_graph" => {
                if !self.git_intel.is_open {
                    self.toggle_git_intel();
                }
                self.git_intel.graph_modal_open = !self.git_intel.graph_modal_open;
            }
            "git.refresh" => self.request_git_intel_refresh(),
            "git.fetch" => {
                let cwd = self.current_working_directory();
                let root = akssora_git::GitInspector::repo_root(&cwd).unwrap_or(cwd);
                let _ = akssora_git::fetch_remote(&root, None);
                self.request_git_intel_refresh();
            }
            "git.pull" => {
                let cwd = self.current_working_directory();
                let root = akssora_git::GitInspector::repo_root(&cwd).unwrap_or(cwd);
                let _ = akssora_git::pull_remote(&root);
                self.request_git_intel_refresh();
            }
            "git.push" => {
                let cwd = self.current_working_directory();
                let root = akssora_git::GitInspector::repo_root(&cwd).unwrap_or(cwd);
                let _ = akssora_git::GitInspector::push(&root);
                self.request_git_intel_refresh();
            }
            _ => {}
        }
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    // INFO: Updates search query and recalculates fuzzy match candidate list.
    pub fn update_quick_search(&mut self) {
        let root = self.explorer.tree.root_path.clone();
        let exclusions = self.explorer.tree.exclusions.clone();
        let show_hidden = self.explorer.tree.show_hidden;
        self.quick_search
            .update_search(&root, &exclusions, show_hidden);
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    // INFO: Resolves the effective working directory of the current terminal or active context.
    pub fn current_working_directory(&self) -> std::path::PathBuf {
        if let Some(cwd) = self.active_working_directory() {
            return cwd;
        }
        if let Some(active_file) = &self.editor_active_file
            && let Some(parent) = active_file.parent()
        {
            return parent.to_path_buf();
        }
        self.explorer.tree.root_path.clone()
    }

    // INFO: Resolves target directory for file/folder creation based on current explorer selection or workspace root.
    pub fn selected_explorer_directory(&self) -> std::path::PathBuf {
        if let Some(focused) = &self.explorer.tree.focused_path {
            if focused.is_dir() {
                return focused.clone();
            } else if let Some(parent) = focused.parent() {
                return parent.to_path_buf();
            }
        }
        if let Some(sel) = self.explorer.tree.selected_paths.iter().next() {
            if sel.is_dir() {
                return sel.clone();
            } else if let Some(parent) = sel.parent() {
                return parent.to_path_buf();
            }
        }
        self.explorer.tree.root_path.clone()
    }
}
