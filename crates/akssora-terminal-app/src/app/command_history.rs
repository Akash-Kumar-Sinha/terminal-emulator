use super::App;

// INFO: Coordinates structured command history overlay actions including replay, export, and live output capture.
impl App {
    pub fn toggle_command_history(&mut self) {
        self.command_history.toggle();
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    pub fn sync_command_block_outputs(&mut self) {
        let mut updates: Vec<(u64, Vec<String>)> = Vec::new();
        let mut completions: Vec<(u64, Option<i32>)> = Vec::new();
        let mut new_commands: Vec<(u64, String, usize)> = Vec::new();

        for (&pane_id, block) in &mut self.blocks {
            let events = block.shell.drain_shell_events();
            for ev in events {
                match ev {
                    akssora_terminal_core::ShellEvent::CommandOutputStart => {
                        let already_running = self
                            .command_history
                            .latest_block_for_pane(pane_id)
                            .is_some_and(|b| {
                                matches!(b.state, akssora_terminal_ui::CommandState::Running)
                            });
                        if !already_running {
                            let row = block.shell.abs_cursor_row();
                            let cmd_text = block
                                .shell
                                .extract_abs_lines(row, row)
                                .into_iter()
                                .next()
                                .unwrap_or_else(|| "(shell command)".to_string());
                            new_commands.push((pane_id, cmd_text, row));
                        }
                    }
                    akssora_terminal_core::ShellEvent::CommandFinished { exit_code } => {
                        completions.push((pane_id, exit_code));
                    }
                    _ => {}
                }
            }

            if let Some(cmd_block) = self.command_history.latest_block_for_pane(pane_id)
                && matches!(cmd_block.state, akssora_terminal_ui::CommandState::Running)
            {
                let start = cmd_block.start_abs_row.saturating_add(1);
                let end = block.shell.abs_cursor_row();
                if end >= start {
                    let lines = block.shell.extract_abs_lines(start, end);
                    updates.push((pane_id, lines));
                }
            }
        }

        for (pane_id, cmd, start_abs_row) in new_commands {
            let cwd = Some(self.explorer.tree.root_path.clone());
            self.command_history
                .record_command(pane_id, cmd, cwd, start_abs_row);
        }
        for (pane_id, lines) in updates {
            self.command_history.update_latest_output(pane_id, lines);
        }
        for (pane_id, exit_code) in completions {
            self.command_history
                .complete_latest_command(pane_id, exit_code);
            let _ = self
                .command_history
                .save_to_file(&akssora_terminal_ui::CommandHistoryUi::default_history_path());
        }
    }

    pub fn replay_command_block(&mut self, id: u64) -> bool {
        let Some(cmd) = self
            .command_history
            .get_block(id)
            .map(|b| b.command.clone())
        else {
            return false;
        };
        self.command_history.close();

        if let Some(pane_id) = self.active_pane_id()
            && let Some(block) = self.blocks.get_mut(&pane_id)
        {
            let start_abs_row = block.shell.abs_cursor_row();
            let cwd = block
                .shell
                .osc_cwd()
                .map(std::path::PathBuf::from)
                .or_else(|| Some(self.explorer.tree.root_path.clone()));
            block.shell.reset_scroll();
            let payload = format!("{cmd}\r");
            block.shell.send(payload.as_bytes());
            self.last_executed_commands.insert(pane_id, cmd.clone());
            self.command_history
                .record_command(pane_id, cmd, cwd, start_abs_row);
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
            return true;
        }
        false
    }

    pub fn export_command_block(&mut self, id: u64) -> Option<std::path::PathBuf> {
        let block = self.command_history.get_block(id)?.clone();
        let markdown = block.format_export_markdown();
        akssora_terminal_input::set_clipboard_text(&markdown);

        let home = std::env::var("HOME")
            .ok()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let export_dir = home.join(".local/share/akssora/exports");
        if std::fs::create_dir_all(&export_dir).is_ok() {
            let export_path = export_dir.join(format!("command_{}.md", block.id));
            if std::fs::write(&export_path, &markdown).is_ok() {
                self.command_history.status_message =
                    Some(format!("Copied & exported to {}", export_path.display()));
                if let Some(win) = self.window.as_ref() {
                    win.request_redraw();
                }
                return Some(export_path);
            }
        }

        self.command_history.status_message = Some("Copied command & output to clipboard".into());
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
        None
    }
}
