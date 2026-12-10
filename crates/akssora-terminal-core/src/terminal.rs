use akssora_terminal_parser::{ShellEvent, TerminalParser};
use akssora_terminal_pty::{PtyEvent, PtySession, PtyWaker};
use akssora_terminal_screen::{Cell, TerminalGrid};

// INFO: Central terminal subsystem coordinator linking pseudo-terminal I/O, escape parser, and visual grid.
pub struct Terminal {
    parser: TerminalParser,
    grid: TerminalGrid,
    pty: PtySession,
    closed: bool,
}

impl Terminal {
    pub fn new(rows: usize, cols: usize) -> anyhow::Result<Self> {
        Self::new_in(rows, cols, None)
    }

    pub fn new_in(rows: usize, cols: usize, cwd: Option<&std::path::Path>) -> anyhow::Result<Self> {
        Self::new_with_waker(rows, cols, cwd, None)
    }

    pub fn new_with_waker(
        rows: usize,
        cols: usize,
        cwd: Option<&std::path::Path>,
        waker: Option<PtyWaker>,
    ) -> anyhow::Result<Self> {
        Self::new_with_options(rows, cols, None, &[], cwd, waker, 10_000)
    }

    pub fn new_with_options(
        rows: usize,
        cols: usize,
        shell: Option<&str>,
        shell_args: &[String],
        cwd: Option<&std::path::Path>,
        waker: Option<PtyWaker>,
        scrollback_limit: usize,
    ) -> anyhow::Result<Self> {
        let pty = PtySession::spawn_shell_in_with_waker(
            shell,
            shell_args,
            rows as u16,
            cols as u16,
            cwd,
            waker,
        )?;
        let mut grid = TerminalGrid::new(rows, cols);
        grid.set_scrollback_limit(scrollback_limit);
        Ok(Self {
            parser: TerminalParser::new(),
            grid,
            pty,
            closed: false,
        })
    }

    pub fn set_scrollback_limit(&mut self, limit: usize) {
        self.grid.set_scrollback_limit(limit);
    }

    pub fn process_id(&self) -> Option<u32> {
        self.pty.process_id()
    }

    pub fn drain_shell_events(&mut self) -> Vec<ShellEvent> {
        self.parser.drain_shell_events()
    }

    pub fn osc_title(&self) -> Option<&str> {
        self.parser.title.as_deref()
    }

    pub fn osc_cwd(&self) -> Option<&str> {
        self.parser.cwd.as_deref()
    }

    pub fn spawn_command(command: &str, rows: usize, cols: usize) -> anyhow::Result<Self> {
        let pty = PtySession::spawn_command(command, rows as u16, cols as u16)?;
        Ok(Self {
            parser: TerminalParser::new(),
            grid: TerminalGrid::new(rows, cols),
            pty,
            closed: false,
        })
    }

    // INFO: Pumps queued PTY events in bounded batches (max 512KB per pump cycle) to prevent UI thread starvation.
    pub fn pump(&mut self) -> bool {
        self.pump_batch().0
    }

    // INFO: Returns (changed, has_more) so the event loop only schedules another redraw when more data remains buffered.
    pub fn pump_batch(&mut self) -> (bool, bool) {
        const MAX_PUMP_BYTES: usize = 512 * 1024;
        let mut changed = false;
        let mut total_bytes = 0usize;
        let mut has_more = false;
        loop {
            if total_bytes >= MAX_PUMP_BYTES {
                has_more = true;
                break;
            }
            match self.pty.poll() {
                Some(PtyEvent::Data(bytes)) => {
                    total_bytes += bytes.len();
                    self.parser.advance(&mut self.grid, &bytes);
                    for resp in self.parser.drain_responses() {
                        let _ = self.pty.write_input(&resp);
                    }
                    changed = true;
                }
                Some(PtyEvent::Closed) => {
                    self.closed = true;
                    break;
                }
                None => break,
            }
        }
        (changed, has_more)
    }

    pub fn send(&mut self, bytes: &[u8]) {
        let _ = self.pty.write_input(bytes);
    }

    // INFO: Resizes terminal grid and updates pseudo-terminal dimensions if dimensions changed.
    pub fn resize(&mut self, rows: usize, cols: usize) {
        if rows == self.grid.rows() && cols == self.grid.cols() {
            return;
        }
        self.grid.resize(rows, cols);
        let _ = self.pty.resize(rows as u16, cols as u16);
    }

    pub fn grid(&self) -> &TerminalGrid {
        &self.grid
    }

    pub fn grid_mut(&mut self) -> &mut TerminalGrid {
        &mut self.grid
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.grid.cursor()
    }

    pub fn abs_cursor_row(&self) -> usize {
        self.grid.abs_cursor_row()
    }

    pub fn extract_abs_lines(&self, start_abs: usize, end_abs: usize) -> Vec<String> {
        self.grid.extract_abs_lines(start_abs, end_abs)
    }

    pub fn content_rows(&self) -> usize {
        self.grid.content_rows()
    }

    pub fn visible_lines(&self) -> Vec<&Vec<Cell>> {
        self.grid.visible_lines()
    }

    pub fn scroll_offset(&self) -> usize {
        self.grid.scroll_offset()
    }

    pub fn scroll_up(&mut self, n: usize) {
        self.grid.scroll_up_view(n);
    }

    pub fn scroll_down(&mut self, n: usize) {
        self.grid.scroll_down_view(n);
    }

    pub fn reset_scroll(&mut self) {
        self.grid.reset_scroll();
    }

    pub fn is_alt_screen(&self) -> bool {
        self.grid.is_alt_screen()
    }

    pub fn cursor_visible(&self) -> bool {
        self.grid.cursor_visible()
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn kill(&mut self) {
        self.pty.kill();
        self.closed = true;
    }

    pub fn bracketed_paste(&self) -> bool {
        self.parser.bracketed_paste
    }

    pub fn mouse_tracking(&self) -> bool {
        self.parser.mouse_tracking
    }

    pub fn selection(&self) -> Option<akssora_terminal_screen::SelectionRange> {
        self.grid.selection()
    }

    pub fn set_selection(&mut self, sel: Option<akssora_terminal_screen::SelectionRange>) {
        self.grid.set_selection(sel);
    }

    pub fn clear_selection(&mut self) {
        self.grid.clear_selection();
    }

    pub fn selected_text(&self) -> Option<String> {
        self.grid.selected_text()
    }

    // INFO: Safely pastes clipboard text, using bracketed paste mode if active or normalized newline escaping.
    pub fn paste_text(&mut self, text: &str) {
        self.reset_scroll();
        if self.parser.bracketed_paste {
            let mut payload = Vec::with_capacity(text.len() + 16);
            payload.extend_from_slice(b"\x1b[200~");
            payload.extend_from_slice(text.as_bytes());
            payload.extend_from_slice(b"\x1b[201~");
            self.send(&payload);
        } else {
            // When not bracketed, normalize line endings to prevent accidental instant execution of last command
            let normalized = text.replace("\r\n", "\r").replace('\n', "\r");
            self.send(normalized.as_bytes());
        }
    }
}
