use akssora_terminal_config::Color;

pub const MAX_COMBINING: usize = 3;

// INFO: Represents character content, grapheme combining marks, display width, and visual styling for a single terminal cell.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell {
    pub ch: char,
    pub combining: [char; MAX_COMBINING],
    pub combining_len: u8,
    pub width: u8,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            combining: ['\0'; MAX_COMBINING],
            combining_len: 0,
            width: 1,
            fg: Color::Default,
            bg: Color::Default,
            bold: false,
            italic: false,
        }
    }
}

impl Cell {
    pub fn new(ch: char) -> Self {
        Self {
            ch,
            ..Default::default()
        }
    }

    pub fn with_style(ch: char, fg: Color, bg: Color, bold: bool, italic: bool) -> Self {
        Self {
            ch,
            fg,
            bg,
            bold,
            italic,
            ..Default::default()
        }
    }

    pub fn wide_spacer(fg: Color, bg: Color, bold: bool, italic: bool) -> Self {
        Self {
            ch: ' ',
            width: 0,
            fg,
            bg,
            bold,
            italic,
            ..Default::default()
        }
    }

    pub fn push_combining(&mut self, ch: char) {
        let idx = self.combining_len as usize;
        if idx < MAX_COMBINING {
            self.combining[idx] = ch;
            self.combining_len += 1;
        }
    }

    pub fn is_wide_continuation(&self) -> bool {
        self.width == 0
    }

    pub fn push_text_to(&self, out: &mut String) {
        if self.width == 0 {
            return;
        }
        out.push(self.ch);
        for &c in &self.combining[..self.combining_len as usize] {
            if c != '\0' {
                out.push(c);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.width != 0 && (self.ch == ' ' || self.ch == '\0') && self.combining_len == 0
    }
}
