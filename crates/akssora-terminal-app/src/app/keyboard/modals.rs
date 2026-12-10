use winit::event::KeyEvent;
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};

use crate::app::App;

impl App {
    pub(crate) fn handle_overlay_and_modal_keys(
        &mut self,
        event_loop: &ActiveEventLoop,
        event: &KeyEvent,
        ctrl: bool,
    ) -> bool {
        // 0. Settings keybinding rebind & search input
        let is_settings = self
            .tab_manager
            .active_tab()
            .map(|t| matches!(t.kind, akssora_terminal_ui::TabKind::Settings))
            .unwrap_or(false);
        if is_settings {
            if let Some(act) = self.settings_ui.rebinding_action {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) => {
                        self.settings_ui.rebinding_action = None;
                        self.settings_ui.status_message =
                            Some(("Rebind cancelled".to_string(), false));
                    }
                    Key::Named(
                        NamedKey::Control | NamedKey::Shift | NamedKey::Alt | NamedKey::Super,
                    ) => {}
                    _ => {
                        let key_part = match &event.logical_key {
                            Key::Character(s) => s.to_uppercase(),
                            Key::Named(NamedKey::Tab) => "Tab".to_string(),
                            Key::Named(NamedKey::Enter) => "Enter".to_string(),
                            Key::Named(NamedKey::PageUp) => "PageUp".to_string(),
                            Key::Named(NamedKey::PageDown) => "PageDown".to_string(),
                            Key::Named(NamedKey::Space) => "Space".to_string(),
                            Key::Named(n) => format!("{n:?}"),
                            _ => String::new(),
                        };
                        if !key_part.is_empty() {
                            let mut parts = Vec::new();
                            if self.modifiers.control_key() {
                                parts.push("Ctrl".to_string());
                            }
                            if self.modifiers.alt_key() {
                                parts.push("Alt".to_string());
                            }
                            if self.modifiers.shift_key() {
                                parts.push("Shift".to_string());
                            }
                            parts.push(key_part);
                            let combo = parts.join("+");
                            self.config
                                .keybindings
                                .set_shortcut(act, Some(combo.clone()));
                            self.settings_ui.rebinding_action = None;
                            let _ = self.config.save();
                            self.settings_ui.status_message =
                                Some((format!("Bound {} -> {}", act.description(), combo), false));
                        }
                    }
                }
                if let Some(win) = self.window.as_ref() {
                    win.request_redraw();
                }
                return true;
            }

            if let Some((token, mut buf)) = self.settings_ui.editing_color.take() {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) => {
                        self.settings_ui.status_message = None;
                    }
                    Key::Named(NamedKey::Backspace) => {
                        buf.pop();
                        self.settings_ui.editing_color = Some((token, buf));
                    }
                    Key::Named(NamedKey::Enter) => {
                        let normalized = if buf.starts_with('#') {
                            buf.clone()
                        } else {
                            format!("#{buf}")
                        };
                        match self.config.color_overrides.set_hex(token, &normalized) {
                            Ok(()) => {
                                self.apply_theme_with_opacity();
                                let msg = format!(
                                    "Updated {} to {}",
                                    token.label(),
                                    normalized.to_ascii_uppercase()
                                );
                                self.save_config_with_status(Some(&msg));
                            }
                            Err(err) => {
                                self.settings_ui.editing_color = Some((token, buf));
                                self.settings_ui.status_message =
                                    Some((format!("{err} (use #RRGGBB or #RRGGBBAA)"), true));
                            }
                        }
                    }
                    Key::Character(s) if !ctrl => {
                        for ch in s.chars() {
                            if (ch == '#' && buf.is_empty())
                                || (ch.is_ascii_hexdigit() && buf.len() < 9)
                            {
                                buf.push(ch.to_ascii_uppercase());
                            }
                        }
                        self.settings_ui.editing_color = Some((token, buf));
                    }
                    _ => {
                        self.settings_ui.editing_color = Some((token, buf));
                    }
                }
                if let Some(win) = self.window.as_ref() {
                    win.request_redraw();
                }
                return true;
            }

            if self.settings_ui.search_focused {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) => {
                        self.settings_ui.search_query.clear();
                        self.settings_ui.search_focused = false;
                        self.settings_ui.scroll_offset = 0;
                    }
                    Key::Named(NamedKey::Backspace) => {
                        self.settings_ui.search_query.pop();
                        self.settings_ui.scroll_offset = 0;
                    }
                    Key::Named(NamedKey::Enter) => {
                        self.settings_ui.search_focused = false;
                    }
                    Key::Character(s) if !ctrl => {
                        self.settings_ui.search_query.push_str(s);
                        self.settings_ui.scroll_offset = 0;
                    }
                    _ => {}
                }
                if let Some(win) = self.window.as_ref() {
                    win.request_redraw();
                }
                return true;
            }
        }

        // 0. Unsaved changes modal keyboard handling
        if self.unsaved_prompt_target.is_some() {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    self.save_prompt_action();
                    return true;
                }
                Key::Named(NamedKey::Escape) => {
                    self.cancel_prompt_action();
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("d") => {
                    self.discard_prompt_action();
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("s") => {
                    self.save_prompt_action();
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("c") => {
                    self.cancel_prompt_action();
                    return true;
                }
                _ => return true,
            }
        }

        // 1. Exit confirmation modal keyboard handling
        if self.prompt_confirm_exit {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    self.close_all_tabs();
                    event_loop.exit();
                    return true;
                }
                Key::Named(NamedKey::Escape) => {
                    self.prompt_confirm_exit = false;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("y") => {
                    self.close_all_tabs();
                    event_loop.exit();
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("n") => {
                    self.prompt_confirm_exit = false;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        // INFO: 1.2 Structured command history overlay keyboard handling
        if self.command_history.is_open {
            match &event.logical_key {
                Key::Named(NamedKey::Escape) => {
                    self.command_history.close();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::ArrowDown) => {
                    self.command_history.select_next();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::ArrowUp) => {
                    self.command_history.select_prev();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Enter) => {
                    if let Some(id) = self.command_history.selected_block().map(|b| b.id) {
                        self.replay_command_block(id);
                    }
                    return true;
                }
                Key::Character(s) if ctrl && s.eq_ignore_ascii_case("b") => {
                    if let Some(id) = self.command_history.selected_block().map(|b| b.id) {
                        self.command_history.toggle_bookmark(id);
                        if let Some(win) = self.window.as_ref() {
                            win.request_redraw();
                        }
                    }
                    return true;
                }
                Key::Character(s) if ctrl && s.eq_ignore_ascii_case("e") => {
                    if let Some(id) = self.command_history.selected_block().map(|b| b.id) {
                        self.export_command_block(id);
                    }
                    return true;
                }
                Key::Character(s) if ctrl && s.eq_ignore_ascii_case("f") => {
                    self.command_history.bookmarks_only = !self.command_history.bookmarks_only;
                    self.command_history.clamp_selection();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Backspace) => {
                    self.command_history.query.pop();
                    self.command_history.clamp_selection();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Space) if !ctrl && !self.modifiers.alt_key() => {
                    self.command_history.query.push(' ');
                    self.command_history.clamp_selection();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Character(s) if !ctrl && !self.modifiers.alt_key() => {
                    self.command_history.query.push_str(s);
                    self.command_history.clamp_selection();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        // INFO: 1.1 Quick File Search overlay command-palette keyboard handling
        if self.quick_search.is_open {
            match &event.logical_key {
                Key::Named(NamedKey::Escape) => {
                    self.quick_search.close();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::ArrowDown) => {
                    self.quick_search.select_next();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::ArrowUp) => {
                    self.quick_search.select_prev();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Enter) => {
                    if let Some(res) = self.quick_search.selected_result().cloned() {
                        self.execute_quick_search_result(res);
                    }
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Backspace) => {
                    self.quick_search.query.pop();
                    self.update_quick_search();
                    return true;
                }
                Key::Named(NamedKey::Space) if !ctrl => {
                    self.quick_search.query.push(' ');
                    self.update_quick_search();
                    return true;
                }
                Key::Character(s) => {
                    if ctrl {
                        if s.eq_ignore_ascii_case("n") {
                            self.quick_search.select_next();
                        } else if s.eq_ignore_ascii_case("p") {
                            self.quick_search.select_prev();
                        }
                    } else {
                        self.quick_search.query.push_str(s);
                        self.update_quick_search();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        // Explorer confirmation modal keyboard handling
        if self.explorer.confirm_delete.is_some() {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    let deleted = self.explorer.tree.delete_selected().unwrap_or_default();
                    for p in deleted {
                        self.handle_file_deleted(&p);
                    }
                    self.explorer.confirm_delete = None;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("y") => {
                    let deleted = self.explorer.tree.delete_selected().unwrap_or_default();
                    for p in deleted {
                        self.handle_file_deleted(&p);
                    }
                    self.explorer.confirm_delete = None;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Escape) => {
                    self.explorer.confirm_delete = None;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("n") => {
                    self.explorer.confirm_delete = None;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        // Explorer inline text input keyboard handling
        if self.explorer.inline_input.is_some() {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    let Some((text, parent, mode)) =
                        self.explorer.inline_input.as_ref().map(|inp| {
                            (
                                inp.text.trim().to_string(),
                                inp.parent_dir.clone(),
                                inp.mode.clone(),
                            )
                        })
                    else {
                        return true;
                    };

                    if text.is_empty() {
                        if let Some(inp) = self.explorer.inline_input.as_mut() {
                            inp.error = Some("Name cannot be empty".to_string());
                        }
                        if let Some(win) = self.window.as_ref() {
                            win.request_redraw();
                        }
                        return true;
                    }

                    match mode {
                        akssora_terminal_ui::InlineInputMode::NewFile => {
                            match self.explorer.tree.create_file(&parent, &text) {
                                Ok(new_path) => {
                                    self.explorer.inline_input = None;
                                    self.open_editor_file(&new_path);
                                }
                                Err(e) => {
                                    if let Some(inp) = self.explorer.inline_input.as_mut() {
                                        inp.error = Some(e.to_string());
                                    }
                                }
                            }
                        }
                        akssora_terminal_ui::InlineInputMode::NewFolder => {
                            match self.explorer.tree.create_dir(&parent, &text) {
                                Ok(_) => {
                                    self.explorer.inline_input = None;
                                }
                                Err(e) => {
                                    if let Some(inp) = self.explorer.inline_input.as_mut() {
                                        inp.error = Some(e.to_string());
                                    }
                                }
                            }
                        }
                        akssora_terminal_ui::InlineInputMode::Rename { target } => {
                            match self.explorer.tree.rename(&target, &text) {
                                Ok(new_path) => {
                                    self.explorer.inline_input = None;
                                    self.handle_file_renamed(&target, &new_path);
                                }
                                Err(e) => {
                                    if let Some(inp) = self.explorer.inline_input.as_mut() {
                                        inp.error = Some(e.to_string());
                                    }
                                }
                            }
                        }
                        akssora_terminal_ui::InlineInputMode::ChangeRoot => {
                            let path = std::path::PathBuf::from(&text);
                            if path.is_dir() {
                                let _ = self.set_explorer_root(path);
                                self.explorer.inline_input = None;
                            } else if let Some(inp) = self.explorer.inline_input.as_mut() {
                                inp.error = Some("Not a valid directory".to_string());
                            }
                        }
                    }
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Escape) => {
                    self.explorer.inline_input = None;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Backspace) => {
                    if let Some(inp) = self.explorer.inline_input.as_mut() {
                        inp.text.pop();
                        inp.error = None;
                    }
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Space) if !ctrl => {
                    if let Some(inp) = self.explorer.inline_input.as_mut() {
                        inp.text.push(' ');
                        inp.error = None;
                    }
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Character(s) if !ctrl => {
                    if let Some(inp) = self.explorer.inline_input.as_mut() {
                        inp.text.push_str(s);
                        inp.error = None;
                    }
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        // Context menu dismiss on Escape
        if (self.context_menu.is_some() || self.explorer.context_menu.is_some())
            && matches!(&event.logical_key, Key::Named(NamedKey::Escape))
        {
            self.context_menu = None;
            self.explorer.context_menu = None;
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
            return true;
        }

        // INFO: File Explorer direct keyboard shortcuts: % creates file, F2 renames
        if self.explorer.is_expanded && !ctrl {
            match &event.logical_key {
                Key::Character(s) if s == "%" => {
                    let parent = self.selected_explorer_directory();
                    self.explorer.inline_input = Some(akssora_terminal_ui::InlineInputState {
                        mode: akssora_terminal_ui::InlineInputMode::NewFile,
                        text: String::new(),
                        parent_dir: parent,
                        error: None,
                    });
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::F2) => {
                    if let Some(focused) = self.explorer.tree.focused_path.clone() {
                        let name = focused
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        self.explorer.inline_input = Some(akssora_terminal_ui::InlineInputState {
                            mode: akssora_terminal_ui::InlineInputMode::Rename {
                                target: focused.clone(),
                            },
                            text: name,
                            parent_dir: focused
                                .parent()
                                .unwrap_or(&self.explorer.tree.root_path)
                                .to_path_buf(),
                            error: None,
                        });
                        if let Some(win) = self.window.as_ref() {
                            win.request_redraw();
                        }
                        return true;
                    }
                }
                _ => {}
            }
        }

        false
    }
}
