use winit::event::KeyEvent;
use winit::keyboard::{Key, NamedKey};

use crate::app::App;

impl App {
    pub(crate) fn handle_code_review_keyboard(&mut self, event: &KeyEvent, ctrl: bool) -> bool {
        if let Some((f_idx, l_idx, mut draft)) = self.code_review.active_comment_input.take() {
            match &event.logical_key {
                Key::Named(NamedKey::Escape) => {
                    self.code_review.active_comment_input = None;
                }
                Key::Named(NamedKey::Enter) => {
                    let text = if draft.trim().is_empty() {
                        "Looks good!".to_string()
                    } else {
                        draft
                    };
                    if let Some(file) = self.code_review.diff.files.get(f_idx) {
                        let line_num = file
                            .hunks
                            .iter()
                            .flat_map(|h| h.lines.iter())
                            .nth(l_idx)
                            .and_then(|dl| dl.new_line_num.or(dl.old_line_num))
                            .unwrap_or(l_idx + 1);
                        self.code_review.add_comment(
                            file.path.clone(),
                            line_num,
                            "Reviewer",
                            &text,
                        );
                    }
                }
                Key::Named(NamedKey::Backspace) => {
                    draft.pop();
                    self.code_review.active_comment_input = Some((f_idx, l_idx, draft));
                }
                Key::Character(s) if !ctrl => {
                    draft.push_str(s);
                    self.code_review.active_comment_input = Some((f_idx, l_idx, draft));
                }
                _ => {
                    self.code_review.active_comment_input = Some((f_idx, l_idx, draft));
                }
            }
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
            return true;
        }

        if self.modifiers.alt_key() {
            let dvh = self
                .code_review_bounds()
                .map(|(_, _, _, h)| {
                    (h - akssora_terminal_ui::CodeReviewLayout::HEADER_HEIGHT).max(100.0)
                })
                .unwrap_or(600.0);
            match &event.logical_key {
                Key::Named(NamedKey::ArrowDown) => {
                    self.code_review.next_changed_file(dvh);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    self.code_review.prev_changed_file(dvh);
                }
                Key::Character(s) if s.eq_ignore_ascii_case("r") => {
                    if let Some(path) = self
                        .code_review
                        .diff
                        .files
                        .get(self.code_review.selected_file_idx)
                        .map(|f| f.path.clone())
                    {
                        self.code_review.toggle_file_reviewed(&path);
                    }
                }
                Key::Character(s) if s.eq_ignore_ascii_case("d") => {
                    self.code_review.toggle_diff_mode();
                }
                Key::Character(s) if s.eq_ignore_ascii_case("w") => {
                    self.code_review.show_whitespace = !self.code_review.show_whitespace;
                }
                Key::Character(s) if s.eq_ignore_ascii_case("n") => {
                    self.code_review.next_unresolved_comment(dvh);
                }
                Key::Character(s) if s.eq_ignore_ascii_case("p") => {
                    self.code_review.prev_unresolved_comment(dvh);
                }
                _ => return false,
            }
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
            return true;
        }

        if let Some(target) = self.code_review.confirm_discard.clone() {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    match target {
                        akssora_terminal_ui::DiscardTarget::File(path) => {
                            let full_path = self.code_review.repo_root.join(&path);
                            self.editor_documents.remove(&full_path);
                            self.code_review.discard_file_by_path(&path);
                            self.code_review.confirm_discard = None;
                            self.invalidate_code_review_data(Some(&path));
                        }
                        akssora_terminal_ui::DiscardTarget::Directory(dir) => {
                            let full_dir = self.code_review.repo_root.join(&dir);
                            self.editor_documents
                                .retain(|p, _| !p.starts_with(&full_dir));
                            self.code_review.discard_directory_by_path(&dir);
                            self.code_review.confirm_discard = None;
                            self.invalidate_code_review_data(None);
                        }
                        akssora_terminal_ui::DiscardTarget::All => {
                            self.editor_documents
                                .retain(|p, _| !p.starts_with(&self.code_review.repo_root));
                            self.code_review.discard_all_changes();
                            self.code_review.confirm_discard = None;
                            self.invalidate_code_review_data(None);
                        }
                    }
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Escape) => {
                    self.code_review.confirm_discard = None;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        if self.code_review.commit_dialog_open {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    let msg = self.code_review.commit_message.clone();
                    let _ = self.code_review.commit_staged(&msg);
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Escape) => {
                    self.code_review.commit_dialog_open = false;
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Backspace) => {
                    self.code_review.commit_message.pop();
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Named(NamedKey::Space) if !ctrl => {
                    self.code_review.commit_message.push(' ');
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                Key::Character(s) if !ctrl => {
                    self.code_review.commit_message.push_str(s);
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                    return true;
                }
                _ => return true,
            }
        } else if self.code_review.active_editing_file.is_none() {
            match &event.logical_key {
                Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Space) => {
                    let sel = self.code_review.selected_file_idx;
                    if let Some(file) = self.code_review.diff.files.get(sel) {
                        self.code_review.collapsed_files.remove(&file.path);
                        self.prepare_code_review_editor_file(sel);
                    }
                }
                Key::Named(NamedKey::ArrowUp) => {
                    if self.code_review.selected_file_idx > 0 {
                        self.code_review.selected_file_idx -= 1;
                    }
                }
                Key::Named(NamedKey::ArrowDown) => {
                    if self.code_review.selected_file_idx + 1 < self.code_review.diff.files.len() {
                        self.code_review.selected_file_idx += 1;
                    }
                }
                Key::Character(s) if !ctrl => match s.as_str() {
                    "k" => {
                        if self.code_review.selected_file_idx > 0 {
                            self.code_review.selected_file_idx -= 1;
                        }
                    }
                    "j" => {
                        if self.code_review.selected_file_idx + 1
                            < self.code_review.diff.files.len()
                        {
                            self.code_review.selected_file_idx += 1;
                        }
                    }
                    "r" => self.code_review.refresh(),
                    "s" => self.code_review.toggle_staged(),
                    "m" => self.code_review.toggle_diff_mode(),
                    "c" => self.code_review.commit_dialog_open = true,
                    "p" => {
                        let _ = self.code_review.push();
                    }
                    "f" => {
                        self.code_review.sidebar_expanded = !self.code_review.sidebar_expanded;
                    }
                    _ => {}
                },
                Key::Named(NamedKey::Escape) => {
                    self.toggle_code_review();
                }
                _ => {}
            }
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
            return true;
        }

        false
    }
}
