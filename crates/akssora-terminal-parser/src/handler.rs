use akssora_terminal_screen::TerminalGrid;
use vte::{Params, Parser, Perform};

use crate::params::{first_param, flatten_params_stack, nth_param};

// INFO: Shell integration lifecycle markers parsed from OSC 133 sequences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellEvent {
    PromptStart,
    CommandStart,
    CommandOutputStart,
    CommandFinished { exit_code: Option<i32> },
}

// INFO: Adapts TerminalGrid to the vte::Perform trait to execute parsed ANSI sequences.
pub struct GridHandler<'a> {
    pub grid: &'a mut TerminalGrid,
    pub title: &'a mut Option<String>,
    pub cwd: &'a mut Option<String>,
    pub bracketed_paste: &'a mut bool,
    pub mouse_tracking: &'a mut bool,
    pub responses: &'a mut Vec<Vec<u8>>,
    pub shell_events: &'a mut Vec<ShellEvent>,
}

impl Perform for GridHandler<'_> {
    fn print(&mut self, c: char) {
        self.grid.put_char(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' | 0x0b | 0x0c => {
                self.grid.newline();
                self.grid.set_wrap_pending(false);
            }
            b'\r' => {
                let row = self.grid.cursor().0;
                self.grid.move_cursor(row, 0);
            }
            0x08 => {
                let (row, col) = self.grid.cursor();
                self.grid.move_cursor(row, col.saturating_sub(1));
            }
            b'\t' => {
                let (row, col) = self.grid.cursor();
                let next = ((col / 8) + 1) * 8;
                let target = next.min(self.grid.cols() - 1);
                self.grid.move_cursor(row, target);
            }
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], _ignore: bool, action: char) {
        let private = intermediates.first() == Some(&b'?');
        let secondary = intermediates.first() == Some(&b'>');
        let (row, col) = self.grid.cursor();

        match action {
            'A' => {
                let n = first_param(params, 1) as usize;
                self.grid.move_cursor(row.saturating_sub(n), col);
            }
            'B' => {
                let n = first_param(params, 1) as usize;
                self.grid.move_cursor(row + n, col);
            }
            'C' => {
                let n = first_param(params, 1) as usize;
                self.grid.move_cursor(row, col + n);
            }
            'D' => {
                let n = first_param(params, 1) as usize;
                self.grid.move_cursor(row, col.saturating_sub(n));
            }
            'E' => {
                let n = first_param(params, 1) as usize;
                self.grid.move_cursor(row + n, 0);
            }
            'F' => {
                let n = first_param(params, 1) as usize;
                self.grid.move_cursor(row.saturating_sub(n), 0);
            }
            'G' => {
                let new_col = first_param(params, 1) as usize;
                self.grid.move_cursor(row, new_col.saturating_sub(1));
            }
            'I' => {
                let n = first_param(params, 1) as usize;
                let mut target = col;
                for _ in 0..n {
                    target = ((target / 8) + 1) * 8;
                }
                let max_col = self.grid.cols().saturating_sub(1);
                self.grid.move_cursor(row, target.min(max_col));
            }
            'Z' => {
                let n = first_param(params, 1) as usize;
                let mut target = col;
                for _ in 0..n {
                    if target == 0 {
                        break;
                    }
                    target = ((target - 1) / 8) * 8;
                }
                self.grid.move_cursor(row, target);
            }
            'd' => {
                let new_row = first_param(params, 1) as usize;
                self.grid.move_cursor_csi(new_row.saturating_sub(1), col);
            }
            'H' | 'f' => {
                let new_row = first_param(params, 1) as usize;
                let new_col = nth_param(params, 1, 1) as usize;
                self.grid
                    .move_cursor_csi(new_row.saturating_sub(1), new_col.saturating_sub(1));
            }
            'J' if !private => {
                self.grid.erase_in_display(first_param(params, 0));
            }
            'K' if !private => {
                self.grid.erase_in_line(first_param(params, 0));
            }
            'P' if !private => {
                self.grid.delete_chars(first_param(params, 1) as usize);
            }
            '@' if !private => {
                self.grid.insert_chars(first_param(params, 1) as usize);
            }
            'X' if !private => {
                self.grid.erase_chars(first_param(params, 1) as usize);
            }
            'L' if !private => {
                self.grid.insert_lines(first_param(params, 1) as usize);
            }
            'M' if !private => {
                self.grid.delete_lines(first_param(params, 1) as usize);
            }
            'S' if !private => {
                self.grid.scroll_up_region(first_param(params, 1) as usize);
            }
            'T' if !private => {
                self.grid
                    .scroll_down_region(first_param(params, 1) as usize);
            }
            'r' if !private => {
                let raw = flatten_params_stack(params);
                let top = raw.first().copied().unwrap_or(0) as usize;
                let bottom = raw.get(1).copied().unwrap_or(0) as usize;
                self.grid.set_scroll_region(top, bottom);
            }
            'n' if !private => match first_param(params, 0) {
                5 => self.responses.push(b"\x1b[0n".to_vec()),
                6 => {
                    let resp = format!("\x1b[{};{}R", row + 1, col + 1);
                    self.responses.push(resp.into_bytes());
                }
                _ => {}
            },
            'c' if !private && !secondary => {
                self.responses.push(b"\x1b[?1;2c".to_vec());
            }
            'c' if secondary => {
                self.responses.push(b"\x1b[>0;10;1c".to_vec());
            }
            's' => {
                self.grid.save_cursor();
            }
            'u' => {
                self.grid.restore_cursor();
            }
            'm' => {
                self.grid.apply_sgr(&flatten_params_stack(params));
            }
            'h' if private => {
                for &val in flatten_params_stack(params).iter() {
                    match val {
                        6 => self.grid.set_origin_mode(true),
                        25 => self.grid.set_cursor_visible(true),
                        47 => self.grid.enter_alt_screen(false, false),
                        1047 => self.grid.enter_alt_screen(true, false),
                        1049 => self.grid.enter_alt_screen(true, true),
                        2004 => *self.bracketed_paste = true,
                        1000 | 1002 | 1003 | 1006 => *self.mouse_tracking = true,
                        _ => {}
                    }
                }
            }
            'l' if private => {
                for &val in flatten_params_stack(params).iter() {
                    match val {
                        6 => self.grid.set_origin_mode(false),
                        25 => self.grid.set_cursor_visible(false),
                        47 => self.grid.exit_alt_screen(false),
                        1047 => self.grid.exit_alt_screen(false),
                        1049 => self.grid.exit_alt_screen(true),
                        2004 => *self.bracketed_paste = false,
                        1000 | 1002 | 1003 | 1006 => *self.mouse_tracking = false,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, _intermediates: &[u8], _ignore: bool, byte: u8) {
        match byte {
            b'7' => self.grid.save_cursor(),
            b'8' => self.grid.restore_cursor(),
            b'D' => {
                self.grid.newline();
                self.grid.set_wrap_pending(false);
            }
            b'E' => {
                let row = self.grid.cursor().0;
                self.grid.move_cursor(row, 0);
                self.grid.newline();
            }
            b'M' => self.grid.reverse_index(),
            b'c' => self.grid.reset(),
            _ => {}
        }
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        if params.is_empty() {
            return;
        }
        match params[0] {
            b"0" | b"2" => {
                if let Some(raw) = params.get(1)
                    && let Ok(t) = std::str::from_utf8(raw)
                {
                    let trimmed = t.trim();
                    if !trimmed.is_empty() {
                        *self.title = Some(trimmed.to_string());
                    }
                }
            }
            b"7" => {
                if let Some(raw) = params.get(1)
                    && let Ok(url) = std::str::from_utf8(raw)
                {
                    let path = if let Some(stripped) = url.strip_prefix("file://") {
                        if let Some(slash_idx) = stripped.find('/') {
                            &stripped[slash_idx..]
                        } else {
                            stripped
                        }
                    } else {
                        url
                    };
                    let trimmed = path.trim();
                    if !trimmed.is_empty() {
                        *self.cwd = Some(trimmed.to_string());
                    }
                }
            }
            b"133" => {
                if let Some(kind) = params.get(1) {
                    match kind.first().copied() {
                        Some(b'A') => self.shell_events.push(ShellEvent::PromptStart),
                        Some(b'B') => self.shell_events.push(ShellEvent::CommandStart),
                        Some(b'C') => self.shell_events.push(ShellEvent::CommandOutputStart),
                        Some(b'D') => {
                            let exit_code = params
                                .get(2)
                                .and_then(|raw| std::str::from_utf8(raw).ok())
                                .and_then(|s| s.trim().parse::<i32>().ok());
                            self.shell_events
                                .push(ShellEvent::CommandFinished { exit_code });
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

// INFO: High-level terminal state machine parsing ANSI byte streams into grid mutations.
pub struct TerminalParser {
    parser: Parser,
    pub title: Option<String>,
    pub cwd: Option<String>,
    pub bracketed_paste: bool,
    pub mouse_tracking: bool,
    pub responses: Vec<Vec<u8>>,
    pub shell_events: Vec<ShellEvent>,
}

impl Default for TerminalParser {
    fn default() -> Self {
        Self::new()
    }
}

impl TerminalParser {
    pub fn new() -> Self {
        Self {
            parser: Parser::new(),
            title: None,
            cwd: None,
            bracketed_paste: false,
            mouse_tracking: false,
            responses: Vec::new(),
            shell_events: Vec::new(),
        }
    }

    pub fn advance(&mut self, grid: &mut TerminalGrid, bytes: &[u8]) {
        let mut handler = GridHandler {
            grid,
            title: &mut self.title,
            cwd: &mut self.cwd,
            bracketed_paste: &mut self.bracketed_paste,
            mouse_tracking: &mut self.mouse_tracking,
            responses: &mut self.responses,
            shell_events: &mut self.shell_events,
        };
        self.parser.advance(&mut handler, bytes);
    }

    pub fn drain_responses(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.responses)
    }

    pub fn drain_shell_events(&mut self) -> Vec<ShellEvent> {
        std::mem::take(&mut self.shell_events)
    }
}
