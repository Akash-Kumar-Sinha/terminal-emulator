use std::collections::VecDeque;

use akssora_terminal_config::Color;
use unicode_width::UnicodeWidthChar;

use crate::cell::Cell;
use crate::cursor::Cursor;
use crate::pen::Pen;
use crate::reflow::reflow_terminal_content;
use crate::selection::SelectionRange;

#[derive(Clone, Copy, Debug)]
struct SavedCursorState {
    row: usize,
    col: usize,
    pen: Pen,
    origin_mode: bool,
    wrap_pending: bool,
}

#[derive(Clone, Debug)]
struct AltScreenBackup {
    lines: Vec<Vec<Cell>>,
    line_wrapped: Vec<bool>,
    scroll_offset: usize,
    origin_mode: bool,
}

// INFO: Terminal 2D character matrix managing active display lines, alternate screen, scroll regions, scrollback history, selection, and ANSI grid operations.
#[derive(Clone, Debug)]
pub struct TerminalGrid {
    rows: usize,
    cols: usize,
    lines: Vec<Vec<Cell>>,
    line_wrapped: Vec<bool>,
    cursor: Cursor,
    pen: Pen,
    wrap_pending: bool,
    scrollback: VecDeque<Vec<Cell>>,
    scrollback_wrapped: VecDeque<bool>,
    scroll_offset: usize,
    selection: Option<SelectionRange>,
    saved_cursor: Option<SavedCursorState>,
    total_lines_scrolled: usize,
    scroll_top: usize,
    scroll_bottom: usize,
    origin_mode: bool,
    alt_backup: Option<AltScreenBackup>,
    scrollback_limit: usize,
}

impl TerminalGrid {
    pub fn new(rows: usize, cols: usize) -> Self {
        let rows = rows.max(1);
        let cols = cols.max(1);
        Self {
            rows,
            cols,
            lines: vec![vec![Cell::default(); cols]; rows],
            line_wrapped: vec![false; rows],
            cursor: Cursor::new(0, 0),
            pen: Pen::default(),
            wrap_pending: false,
            scrollback: VecDeque::new(),
            scrollback_wrapped: VecDeque::new(),
            scroll_offset: 0,
            selection: None,
            saved_cursor: None,
            total_lines_scrolled: 0,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            origin_mode: false,
            alt_backup: None,
            scrollback_limit: 10_000,
        }
    }

    pub fn scrollback_limit(&self) -> usize {
        self.scrollback_limit
    }

    pub fn set_scrollback_limit(&mut self, limit: usize) {
        let limit = limit.max(100);
        self.scrollback_limit = limit;
        while self.scrollback.len() > limit {
            self.scrollback.pop_front();
            self.scrollback_wrapped.pop_front();
        }
        self.scroll_offset = self.scroll_offset.min(self.scrollback.len());
    }

    pub fn is_alt_screen(&self) -> bool {
        self.alt_backup.is_some()
    }

    pub fn cursor_visible(&self) -> bool {
        self.cursor.visible
    }

    pub fn set_cursor_visible(&mut self, visible: bool) {
        self.cursor.visible = visible;
    }

    pub fn scroll_region(&self) -> (usize, usize) {
        (self.scroll_top, self.scroll_bottom)
    }

    pub fn origin_mode(&self) -> bool {
        self.origin_mode
    }

    pub fn lines(&self) -> &[Vec<Cell>] {
        &self.lines
    }

    pub fn line_wrapped(&self) -> &[bool] {
        &self.line_wrapped
    }

    pub fn is_line_wrapped(&self, row: usize) -> bool {
        self.line_wrapped.get(row).copied().unwrap_or(false)
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.cursor.pos()
    }

    pub fn cursor_ref(&self) -> &Cursor {
        &self.cursor
    }

    pub fn cursor_mut(&mut self) -> &mut Cursor {
        &mut self.cursor
    }

    pub fn pen(&self) -> &Pen {
        &self.pen
    }

    pub fn pen_mut(&mut self) -> &mut Pen {
        &mut self.pen
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn size(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    pub fn scrollback_len(&self) -> usize {
        if self.is_alt_screen() {
            0
        } else {
            self.scrollback.len()
        }
    }

    pub fn scroll_up_view(&mut self, n: usize) {
        if self.is_alt_screen() {
            return;
        }
        self.scroll_offset = (self.scroll_offset + n).min(self.scrollback.len());
    }

    pub fn scroll_down_view(&mut self, n: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(n);
    }

    pub fn reset_scroll(&mut self) {
        self.scroll_offset = 0;
    }

    pub fn scrollback(&self) -> &VecDeque<Vec<Cell>> {
        &self.scrollback
    }

    pub fn scrollback_wrapped(&self) -> &VecDeque<bool> {
        &self.scrollback_wrapped
    }

    pub fn set_scroll_offset(&mut self, offset: usize) {
        self.scroll_offset = offset.min(self.scrollback.len());
    }

    pub fn selection(&self) -> Option<SelectionRange> {
        self.selection
    }

    pub fn set_selection(&mut self, sel: Option<SelectionRange>) {
        self.selection = sel;
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn scroll_up(&mut self) {
        if self.is_alt_screen() {
            self.lines.rotate_left(1);
            self.lines[self.rows - 1].fill(Cell::default());
            if !self.line_wrapped.is_empty() {
                self.line_wrapped.rotate_left(1);
                self.line_wrapped[self.rows - 1] = false;
            }
            return;
        }

        // INFO: Recycle evicted scrollback row buffers at capacity to avoid O(N) shifts and heap allocations.
        let blank_row = if self.scrollback.len() >= self.scrollback_limit {
            let mut recycled = self.scrollback.pop_front().unwrap_or_default();
            self.scrollback_wrapped.pop_front();
            recycled.fill(Cell::default());
            if recycled.len() != self.cols {
                recycled.resize(self.cols, Cell::default());
            }
            recycled
        } else {
            vec![Cell::default(); self.cols]
        };

        let top_line = std::mem::replace(&mut self.lines[0], blank_row);
        self.lines.rotate_left(1);
        let wrapped = if !self.line_wrapped.is_empty() {
            let w = self.line_wrapped[0];
            self.line_wrapped[0] = false;
            self.line_wrapped.rotate_left(1);
            w
        } else {
            false
        };

        self.scrollback.push_back(top_line);
        self.scrollback_wrapped.push_back(wrapped);
        self.total_lines_scrolled += 1;
        if self.scroll_offset > 0 {
            self.scroll_offset = (self.scroll_offset + 1).min(self.scrollback.len());
        }
    }

    // INFO: Returns the total number of lines scrolled off the top of the active grid.
    pub fn total_lines_scrolled(&self) -> usize {
        self.total_lines_scrolled
    }

    // INFO: Returns the monotonic absolute row index of the active cursor.
    pub fn abs_cursor_row(&self) -> usize {
        self.total_lines_scrolled + self.cursor.row
    }

    // INFO: Returns the monotonic absolute row index of visible_line(0).
    pub fn visible_abs_start_row(&self) -> usize {
        let base_abs = self
            .total_lines_scrolled
            .saturating_sub(self.scrollback.len());
        let total = self.scrollback.len() + self.lines.len();
        let end = total.saturating_sub(self.scroll_offset);
        let start = end.saturating_sub(self.rows);
        base_abs + start
    }

    // INFO: Extracts trimmed text lines between two monotonic absolute row indices (inclusive).
    pub fn extract_abs_lines(&self, start_abs: usize, end_abs: usize) -> Vec<String> {
        if start_abs > end_abs {
            return Vec::new();
        }
        let base_abs = self
            .total_lines_scrolled
            .saturating_sub(self.scrollback.len());
        let total_abs_end = self.total_lines_scrolled + self.lines.len();
        let clamped_start = start_abs.max(base_abs);
        let clamped_end = end_abs.min(total_abs_end.saturating_sub(1));
        if clamped_start > clamped_end {
            return Vec::new();
        }

        let mut out = Vec::with_capacity(clamped_end - clamped_start + 1);
        for abs_row in clamped_start..=clamped_end {
            let rel = abs_row - base_abs;
            let row_slice = if rel < self.scrollback.len() {
                self.scrollback.get(rel).map(|v| v.as_slice())
            } else {
                self.lines
                    .get(rel - self.scrollback.len())
                    .map(|v| v.as_slice())
            };
            if let Some(cells) = row_slice {
                let mut s = String::with_capacity(cells.len());
                for c in cells {
                    c.push_text_to(&mut s);
                }
                out.push(s.trim_end_matches([' ', '\0']).to_string());
            }
        }
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
        out
    }

    pub fn visible_line_count(&self) -> usize {
        if self.is_alt_screen() {
            return self.lines.len();
        }
        let total = self.scrollback.len() + self.lines.len();
        let end = total.saturating_sub(self.scroll_offset);
        let start = end.saturating_sub(self.rows);
        end - start
    }

    pub fn visible_line(&self, index: usize) -> Option<&[Cell]> {
        if self.is_alt_screen() {
            return self.lines.get(index).map(|v| v.as_slice());
        }
        let total = self.scrollback.len() + self.lines.len();
        let end = total.saturating_sub(self.scroll_offset);
        let start = end.saturating_sub(self.rows);
        let i = start + index;
        if i >= end {
            return None;
        }
        if i < self.scrollback.len() {
            self.scrollback.get(i).map(|v| v.as_slice())
        } else {
            self.lines
                .get(i - self.scrollback.len())
                .map(|v| v.as_slice())
        }
    }

    pub fn visible_lines(&self) -> Vec<&Vec<Cell>> {
        if self.is_alt_screen() {
            return self.lines.iter().collect();
        }
        let total = self.scrollback.len() + self.lines.len();
        let end = total.saturating_sub(self.scroll_offset);
        let start = end.saturating_sub(self.rows);
        (start..end)
            .map(|i| {
                if i < self.scrollback.len() {
                    &self.scrollback[i]
                } else {
                    &self.lines[i - self.scrollback.len()]
                }
            })
            .collect()
    }

    pub fn visible_line_wrapped(&self) -> Vec<bool> {
        if self.is_alt_screen() {
            return self.line_wrapped.clone();
        }
        let total = self.scrollback.len() + self.lines.len();
        let end = total.saturating_sub(self.scroll_offset);
        let start = end.saturating_sub(self.rows);
        (start..end)
            .map(|i| {
                if i < self.scrollback.len() {
                    self.scrollback_wrapped.get(i).copied().unwrap_or(false)
                } else {
                    let idx = i - self.scrollback.len();
                    self.line_wrapped.get(idx).copied().unwrap_or(false)
                }
            })
            .collect()
    }

    pub fn content_rows(&self) -> usize {
        self.lines
            .iter()
            .rposition(|line| line.iter().any(|c| !c.is_empty()))
            .map(|idx| idx + 1)
            .unwrap_or(1)
    }

    // INFO: Dynamically reflows existing cell lines and scrollback, wrapping or unwrapping text to fit new dimensions while tracking cursor position.
    pub fn resize(&mut self, rows: usize, cols: usize) {
        let new_rows = rows.max(1);
        let new_cols = cols.max(1);
        if new_rows == self.rows && new_cols == self.cols {
            return;
        }

        if self.is_alt_screen() {
            let mut new_lines = vec![vec![Cell::default(); new_cols]; new_rows];
            let mut new_wrapped = vec![false; new_rows];
            for (r, old_row) in self.lines.iter().take(new_rows).enumerate() {
                let copy_len = old_row.len().min(new_cols);
                new_lines[r][..copy_len].copy_from_slice(&old_row[..copy_len]);
                new_wrapped[r] = self.line_wrapped.get(r).copied().unwrap_or(false);
            }
            self.lines = new_lines;
            self.line_wrapped = new_wrapped;
            self.rows = new_rows;
            self.cols = new_cols;
            self.scroll_top = 0;
            self.scroll_bottom = new_rows - 1;
            self.cursor.row = self.cursor.row.min(new_rows - 1);
            self.cursor.col = self.cursor.col.min(new_cols - 1);
            self.wrap_pending = false;
            self.selection = None;
            return;
        }

        let scrollback_slice = self.scrollback.make_contiguous();
        let scrollback_wrapped_slice = self.scrollback_wrapped.make_contiguous();
        let reflow_res = reflow_terminal_content(
            scrollback_slice,
            scrollback_wrapped_slice,
            &self.lines,
            &self.line_wrapped,
            self.cursor.row,
            self.cursor.col,
            new_rows,
            new_cols,
        );

        self.scrollback = VecDeque::from(reflow_res.scrollback);
        self.scrollback_wrapped = VecDeque::from(reflow_res.scrollback_wrapped);
        self.lines = reflow_res.lines;
        self.line_wrapped = reflow_res.line_wrapped;
        self.rows = new_rows;
        self.cols = new_cols;
        self.scroll_top = 0;
        self.scroll_bottom = new_rows - 1;
        self.cursor.row = reflow_res.cursor_row;
        self.cursor.col = reflow_res.cursor_col;
        self.wrap_pending = false;
        self.scroll_offset = self.scroll_offset.min(self.scrollback.len());
        self.selection = None;
    }

    // INFO: Switches to the alternate screen buffer (?47h, ?1047h, ?1049h), preserving primary screen state.
    pub fn enter_alt_screen(&mut self, clear: bool, save_cursor: bool) {
        if save_cursor {
            self.save_cursor();
        }
        if self.alt_backup.is_some() {
            if clear {
                for row in &mut self.lines {
                    row.fill(Cell::default());
                }
                self.line_wrapped.fill(false);
                self.cursor.set_pos(0, 0);
                self.wrap_pending = false;
            }
            return;
        }

        let backup = AltScreenBackup {
            lines: std::mem::replace(
                &mut self.lines,
                vec![vec![Cell::default(); self.cols]; self.rows],
            ),
            line_wrapped: std::mem::replace(&mut self.line_wrapped, vec![false; self.rows]),
            scroll_offset: self.scroll_offset,
            origin_mode: self.origin_mode,
        };
        if !clear {
            self.lines = backup.lines.clone();
            self.line_wrapped = backup.line_wrapped.clone();
        }
        self.alt_backup = Some(backup);
        self.scroll_offset = 0;
        self.scroll_top = 0;
        self.scroll_bottom = self.rows - 1;
        self.origin_mode = false;
        self.wrap_pending = false;
        self.selection = None;
        self.cursor.set_pos(0, 0);
    }

    // INFO: Restores the primary screen buffer (?47l, ?1047l, ?1049l) and optionally restores cursor state.
    pub fn exit_alt_screen(&mut self, restore_cursor: bool) {
        let Some(backup) = self.alt_backup.take() else {
            return;
        };
        if backup.lines.len() == self.rows
            && backup.lines.first().map(|r| r.len()).unwrap_or(0) == self.cols
        {
            self.lines = backup.lines;
            self.line_wrapped = backup.line_wrapped;
        } else {
            let mut resized = vec![vec![Cell::default(); self.cols]; self.rows];
            let mut resized_wrap = vec![false; self.rows];
            for (r, old_row) in backup.lines.iter().take(self.rows).enumerate() {
                let copy_len = old_row.len().min(self.cols);
                resized[r][..copy_len].copy_from_slice(&old_row[..copy_len]);
                resized_wrap[r] = backup.line_wrapped.get(r).copied().unwrap_or(false);
            }
            self.lines = resized;
            self.line_wrapped = resized_wrap;
        }
        self.scroll_offset = backup.scroll_offset.min(self.scrollback.len());
        self.scroll_top = 0;
        self.scroll_bottom = self.rows - 1;
        self.selection = None;

        if restore_cursor {
            self.restore_cursor();
        } else {
            self.cursor.row = self.cursor.row.min(self.rows - 1);
            self.cursor.col = self.cursor.col.min(self.cols - 1);
            self.origin_mode = backup.origin_mode;
            self.wrap_pending = false;
        }
    }

    // INFO: Sets DECSTBM vertical scrolling region (1-based top/bottom parameters; 0 resets to full screen).
    pub fn set_scroll_region(&mut self, top_1based: usize, bottom_1based: usize) {
        let top = top_1based.saturating_sub(1);
        let bottom = if bottom_1based == 0 {
            self.rows - 1
        } else {
            (bottom_1based - 1).min(self.rows - 1)
        };
        if top < bottom {
            self.scroll_top = top;
            self.scroll_bottom = bottom;
            let home_row = if self.origin_mode { self.scroll_top } else { 0 };
            self.move_cursor(home_row, 0);
        }
    }

    pub fn set_origin_mode(&mut self, enabled: bool) {
        self.origin_mode = enabled;
        let home_row = if enabled { self.scroll_top } else { 0 };
        self.move_cursor(home_row, 0);
    }

    // INFO: Moves cursor for CSI H/f/d, respecting DECOM origin mode when enabled.
    pub fn move_cursor_csi(&mut self, row: usize, col: usize) {
        let target_row = if self.origin_mode {
            (self.scroll_top + row).min(self.scroll_bottom)
        } else {
            row.min(self.rows - 1)
        };
        self.move_cursor(target_row, col);
    }

    pub fn scroll_up_region(&mut self, n: usize) {
        let count = n.max(1);
        if self.scroll_top == 0 && self.scroll_bottom + 1 == self.rows && !self.is_alt_screen() {
            for _ in 0..count {
                self.scroll_up();
            }
            return;
        }
        let region_len = self.scroll_bottom.saturating_sub(self.scroll_top) + 1;
        let shift = count.min(region_len);
        if shift == 0 {
            return;
        }
        let top = self.scroll_top;
        let bottom = self.scroll_bottom;
        self.lines[top..=bottom].rotate_left(shift);
        self.line_wrapped[top..=bottom].rotate_left(shift);
        for r in (bottom + 1 - shift)..=bottom {
            self.lines[r].fill(Cell::default());
            self.line_wrapped[r] = false;
        }
    }

    pub fn scroll_down_region(&mut self, n: usize) {
        let region_len = self.scroll_bottom.saturating_sub(self.scroll_top) + 1;
        let shift = n.max(1).min(region_len);
        if shift == 0 {
            return;
        }
        let top = self.scroll_top;
        let bottom = self.scroll_bottom;
        self.lines[top..=bottom].rotate_right(shift);
        self.line_wrapped[top..=bottom].rotate_right(shift);
        for r in top..(top + shift) {
            self.lines[r].fill(Cell::default());
            self.line_wrapped[r] = false;
        }
    }

    pub fn reverse_index(&mut self) {
        if self.cursor.row == self.scroll_top {
            self.scroll_down_region(1);
        } else if self.cursor.row > 0 {
            self.cursor.row -= 1;
        }
        self.wrap_pending = false;
    }

    pub fn reset(&mut self) {
        self.alt_backup = None;
        for row in &mut self.lines {
            row.fill(Cell::default());
        }
        self.line_wrapped.fill(false);
        self.cursor = Cursor::new(0, 0);
        self.pen.reset();
        self.wrap_pending = false;
        self.scroll_offset = 0;
        self.scroll_top = 0;
        self.scroll_bottom = self.rows - 1;
        self.origin_mode = false;
        self.selection = None;
        self.saved_cursor = None;
    }

    pub fn newline(&mut self) {
        if self.cursor.row == self.scroll_bottom {
            self.scroll_up_region(1);
        } else if self.cursor.row + 1 < self.rows {
            self.cursor.row += 1;
        }
    }

    fn clear_split_wide_at(&mut self, row: usize, col: usize) {
        if row >= self.rows || col >= self.cols {
            return;
        }
        let w = self.lines[row][col].width;
        if w == 0 && col > 0 {
            self.lines[row][col - 1] = Cell::default();
        } else if w == 2 && col + 1 < self.cols {
            self.lines[row][col + 1] = Cell::default();
        }
    }

    pub fn put_char(&mut self, ch: char) {
        let char_w = ch.width().unwrap_or(0);

        // INFO: Combining and zero-width characters attach to the preceding cell without advancing the cursor.
        if char_w == 0 {
            let row = self.cursor.row.min(self.rows - 1);
            let target_col = if self.wrap_pending {
                self.cursor.col.min(self.cols - 1)
            } else if self.cursor.col > 0 {
                self.cursor.col - 1
            } else {
                return;
            };
            let attach_col = if self.lines[row][target_col].width == 0 && target_col > 0 {
                target_col - 1
            } else {
                target_col
            };
            self.lines[row][attach_col].push_combining(ch);
            return;
        }

        if self.wrap_pending {
            let row = self.cursor.row.min(self.rows - 1);
            if row < self.line_wrapped.len() {
                self.line_wrapped[row] = true;
            }
            self.cursor.col = 0;
            self.newline();
            self.wrap_pending = false;
        }

        // If a 2-column character doesn't fit in the last column, wrap to the next line first.
        if char_w == 2 && self.cols >= 2 && self.cursor.col + 1 >= self.cols {
            let row = self.cursor.row.min(self.rows - 1);
            self.clear_split_wide_at(row, self.cursor.col);
            self.lines[row][self.cursor.col] = Cell::default();
            if row < self.line_wrapped.len() {
                self.line_wrapped[row] = true;
            }
            self.cursor.col = 0;
            self.newline();
        }

        let (fg, bg) = self.pen.cell_style();
        let row = self.cursor.row.min(self.rows - 1);
        let col = self.cursor.col.min(self.cols - 1);

        if char_w == 2 && self.cols >= 2 && col + 1 < self.cols {
            self.clear_split_wide_at(row, col);
            self.clear_split_wide_at(row, col + 1);
            self.lines[row][col] = Cell {
                ch,
                combining: ['\0'; crate::cell::MAX_COMBINING],
                combining_len: 0,
                width: 2,
                fg,
                bg,
                bold: self.pen.bold,
                italic: self.pen.italic,
            };
            self.lines[row][col + 1] = Cell::wide_spacer(fg, bg, self.pen.bold, self.pen.italic);
            if col + 2 >= self.cols {
                self.cursor.col = self.cols - 1;
                self.wrap_pending = true;
            } else {
                self.cursor.col = col + 2;
            }
        } else {
            self.clear_split_wide_at(row, col);
            self.lines[row][col] = Cell {
                ch,
                combining: ['\0'; crate::cell::MAX_COMBINING],
                combining_len: 0,
                width: 1,
                fg,
                bg,
                bold: self.pen.bold,
                italic: self.pen.italic,
            };
            if col + 1 >= self.cols {
                self.wrap_pending = true;
            } else {
                self.cursor.col = col + 1;
            }
        }
    }

    pub fn set_wrap_pending(&mut self, pending: bool) {
        self.wrap_pending = pending;
    }

    pub fn clear_line_range(&mut self, row: usize, from: usize, to: usize) {
        if row >= self.rows || from >= self.cols {
            return;
        }
        let end = to.min(self.cols);
        if from >= end {
            return;
        }
        self.clear_split_wide_at(row, from);
        if end < self.cols {
            self.clear_split_wide_at(row, end - 1);
        }
        self.lines[row][from..end].fill(Cell::default());
        if to >= self.cols && row < self.line_wrapped.len() {
            self.line_wrapped[row] = false;
        }
    }

    pub fn erase_in_line(&mut self, mode: u16) {
        let row = self.cursor.row;
        match mode {
            0 => self.clear_line_range(row, self.cursor.col, self.cols),
            1 => self.clear_line_range(row, 0, self.cursor.col + 1),
            2 => self.clear_line_range(row, 0, self.cols),
            _ => {}
        }
    }

    pub fn erase_in_display(&mut self, mode: u16) {
        match mode {
            0 => {
                self.clear_line_range(self.cursor.row, self.cursor.col, self.cols);
                for row in (self.cursor.row + 1)..self.rows {
                    self.clear_line_range(row, 0, self.cols);
                }
            }
            1 => {
                for row in 0..self.cursor.row {
                    self.clear_line_range(row, 0, self.cols);
                }
                self.clear_line_range(self.cursor.row, 0, self.cursor.col + 1);
            }
            2 => {
                for row in 0..self.rows {
                    self.clear_line_range(row, 0, self.cols);
                }
            }
            3 => {
                for row in 0..self.rows {
                    self.clear_line_range(row, 0, self.cols);
                }
                if !self.is_alt_screen() {
                    self.scrollback.clear();
                    self.scrollback_wrapped.clear();
                    self.scroll_offset = 0;
                }
            }
            _ => {}
        }
    }

    pub fn move_cursor(&mut self, row: usize, col: usize) {
        self.cursor.row = row.min(self.rows - 1);
        self.cursor.col = col.min(self.cols - 1);
        self.wrap_pending = false;
    }

    // INFO: Deletes N characters at cursor position, shifting remaining characters on the row to the left (DCH: CSI P).
    pub fn delete_chars(&mut self, n: usize) {
        let row = self.cursor.row;
        let col = self.cursor.col;
        if row >= self.rows || col >= self.cols {
            return;
        }
        let count = n.max(1).min(self.cols.saturating_sub(col));
        if count == 0 {
            return;
        }
        for c in col..(self.cols - count) {
            self.lines[row][c] = self.lines[row][c + count];
        }
        for c in (self.cols - count)..self.cols {
            self.lines[row][c] = Cell::default();
        }
        self.wrap_pending = false;
    }

    // INFO: Inserts N blank characters at cursor position, shifting existing characters to the right (ICH: CSI @).
    pub fn insert_chars(&mut self, n: usize) {
        let row = self.cursor.row;
        let col = self.cursor.col;
        if row >= self.rows || col >= self.cols {
            return;
        }
        let count = n.max(1).min(self.cols.saturating_sub(col));
        if count == 0 {
            return;
        }
        for c in ((col + count)..self.cols).rev() {
            self.lines[row][c] = self.lines[row][c - count];
        }
        self.lines[row][col..(col + count)].fill(Cell::default());
        self.wrap_pending = false;
    }

    // INFO: Erases N characters from cursor position without moving cursor (ECH: CSI X).
    pub fn erase_chars(&mut self, n: usize) {
        let row = self.cursor.row;
        let col = self.cursor.col;
        if row >= self.rows || col >= self.cols {
            return;
        }
        let count = n.max(1);
        let end = (col + count).min(self.cols);
        self.lines[row][col..end].fill(Cell::default());
        self.wrap_pending = false;
    }

    // INFO: Inserts N blank lines at cursor line, scrolling lower lines down within the active scroll region (IL: CSI L).
    pub fn insert_lines(&mut self, n: usize) {
        let row = self.cursor.row;
        if row < self.scroll_top || row > self.scroll_bottom {
            return;
        }
        let region_rows = self.scroll_bottom + 1 - row;
        let count = n.max(1).min(region_rows);
        self.lines[row..=self.scroll_bottom].rotate_right(count);
        self.line_wrapped[row..=self.scroll_bottom].rotate_right(count);
        for r in row..(row + count) {
            self.lines[r].fill(Cell::default());
            self.line_wrapped[r] = false;
        }
        self.wrap_pending = false;
    }

    // INFO: Deletes N lines at cursor line, scrolling lower lines up within the active scroll region (DL: CSI M).
    pub fn delete_lines(&mut self, n: usize) {
        let row = self.cursor.row;
        if row < self.scroll_top || row > self.scroll_bottom {
            return;
        }
        let region_rows = self.scroll_bottom + 1 - row;
        let count = n.max(1).min(region_rows);
        self.lines[row..=self.scroll_bottom].rotate_left(count);
        self.line_wrapped[row..=self.scroll_bottom].rotate_left(count);
        for r in (self.scroll_bottom + 1 - count)..=self.scroll_bottom {
            self.lines[r].fill(Cell::default());
            self.line_wrapped[r] = false;
        }
        self.wrap_pending = false;
    }

    // INFO: Saves active cursor position, pen attributes, origin mode, and wrap state (DECSC).
    pub fn save_cursor(&mut self) {
        self.saved_cursor = Some(SavedCursorState {
            row: self.cursor.row,
            col: self.cursor.col,
            pen: self.pen,
            origin_mode: self.origin_mode,
            wrap_pending: self.wrap_pending,
        });
    }

    // INFO: Restores previously saved cursor position, pen attributes, origin mode, and wrap state (DECRC).
    pub fn restore_cursor(&mut self) {
        if let Some(saved) = self.saved_cursor {
            self.pen = saved.pen;
            self.origin_mode = saved.origin_mode;
            self.move_cursor(saved.row, saved.col);
            self.wrap_pending = saved.wrap_pending;
        }
    }

    pub fn apply_sgr(&mut self, codes: &[u16]) {
        if codes.is_empty() {
            self.pen.reset();
            return;
        }

        let mut i = 0;
        while i < codes.len() {
            let code = codes[i];
            match code {
                0 => self.pen.reset(),
                1 => self.pen.bold = true,
                3 => self.pen.italic = true,
                7 => self.pen.inverse = true,
                22 => self.pen.bold = false,
                23 => self.pen.italic = false,
                27 => self.pen.inverse = false,
                30..=37 => self.pen.fg = Color::Indexed((code - 30) as u8),
                39 => self.pen.fg = Color::Default,
                40..=47 => self.pen.bg = Color::Indexed((code - 40) as u8),
                49 => self.pen.bg = Color::Default,
                90..=97 => self.pen.fg = Color::Indexed((code - 90 + 8) as u8),
                100..=107 => self.pen.bg = Color::Indexed((code - 100 + 8) as u8),
                38 | 48 => {
                    let is_fg = code == 38;
                    match codes.get(i + 1).copied() {
                        Some(2) => {
                            let r = codes.get(i + 2).copied().unwrap_or(0) as u8;
                            let g = codes.get(i + 3).copied().unwrap_or(0) as u8;
                            let b = codes.get(i + 4).copied().unwrap_or(0) as u8;
                            let c = Color::Rgb(r, g, b);
                            if is_fg {
                                self.pen.fg = c;
                            } else {
                                self.pen.bg = c;
                            }
                            i += 4;
                        }
                        Some(5) => {
                            let n = codes.get(i + 2).copied().unwrap_or(0) as u8;
                            let c = Color::Indexed(n);
                            if is_fg {
                                self.pen.fg = c;
                            } else {
                                self.pen.bg = c;
                            }
                            i += 2;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    // INFO: Returns currently selected text if an active selection exists.
    pub fn selected_text(&self) -> Option<String> {
        let sel = self.selection?;
        if sel.is_empty() {
            return None;
        }
        let vis = self.visible_lines();
        let owned_lines: Vec<Vec<Cell>> = vis.into_iter().cloned().collect();
        let wrapped = self.visible_line_wrapped();
        let text = sel.extract_text(&owned_lines, &wrapped);
        if text.is_empty() { None } else { Some(text) }
    }

    // INFO: Returns all text on the visible grid.
    pub fn all_text(&self) -> String {
        let mut result = String::new();
        let vis = self.visible_lines();
        let wrapped = self.visible_line_wrapped();
        for (i, row) in vis.iter().enumerate() {
            let mut s = String::with_capacity(row.len());
            for c in row.iter() {
                c.push_text_to(&mut s);
            }
            let trimmed = s.trim_end_matches([' ', '\0']);
            result.push_str(trimmed);
            let is_wrapped = wrapped.get(i).copied().unwrap_or(false);
            if !is_wrapped && i + 1 < vis.len() {
                result.push('\n');
            }
        }
        result
    }
}
