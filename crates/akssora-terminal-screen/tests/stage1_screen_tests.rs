use akssora_terminal_screen::{SelectionRange, TerminalGrid, TerminalPoint};

#[test]
fn test_alternate_screen_1049_preserves_primary_and_scrollback() {
    let mut grid = TerminalGrid::new(4, 20);
    for ch in "primary line 1".chars() {
        grid.put_char(ch);
    }
    grid.newline();
    grid.move_cursor(1, 0);
    for ch in "primary line 2".chars() {
        grid.put_char(ch);
    }
    // Scroll once to populate scrollback
    for _ in 0..3 {
        grid.newline();
    }
    assert!(grid.scrollback_len() >= 1);
    let saved_sb_len = grid.scrollback_len();
    let saved_cursor = grid.cursor();

    // Enter alt screen (?1049h: clear + save cursor)
    grid.enter_alt_screen(true, true);
    assert!(grid.is_alt_screen());
    assert_eq!(grid.scrollback_len(), 0);
    assert_eq!(grid.cursor(), (0, 0));

    for ch in "vim buffer".chars() {
        grid.put_char(ch);
    }
    // Scrolling inside alt screen must NOT pollute primary scrollback
    for _ in 0..6 {
        grid.newline();
    }
    assert!(grid.all_text().contains("vim buffer") || grid.visible_line_count() == 4);

    // Exit alt screen (?1049l: restore primary + cursor)
    grid.exit_alt_screen(true);
    assert!(!grid.is_alt_screen());
    assert_eq!(grid.scrollback_len(), saved_sb_len);
    assert_eq!(grid.cursor(), saved_cursor);
    assert!(grid.all_text().contains("primary line 2"));
}

#[test]
fn test_decstbm_scrolling_region_and_insert_delete_lines() {
    let mut grid = TerminalGrid::new(5, 10);
    for r in 0..5 {
        grid.move_cursor(r, 0);
        grid.put_char((b'A' + r as u8) as char);
    }

    // Set scrolling region to rows 2..4 (1-based: top=2, bottom=4 -> 0-based 1..=3)
    grid.set_scroll_region(2, 4);
    assert_eq!(grid.scroll_region(), (1, 3));

    // Move to bottom of region (row 3) and newline -> only rows 1..=3 scroll up
    grid.move_cursor(3, 0);
    grid.newline();
    assert_eq!(grid.lines()[0][0].ch, 'A'); // Row 0 untouched
    assert_eq!(grid.lines()[1][0].ch, 'C'); // Row 2 shifted to row 1
    assert_eq!(grid.lines()[2][0].ch, 'D'); // Row 3 shifted to row 2
    assert_eq!(grid.lines()[3][0].ch, ' '); // Row 3 cleared
    assert_eq!(grid.lines()[4][0].ch, 'E'); // Row 4 untouched

    // Reverse index at top of region (row 1) -> scrolls region down
    grid.move_cursor(1, 0);
    grid.reverse_index();
    assert_eq!(grid.lines()[0][0].ch, 'A');
    assert_eq!(grid.lines()[1][0].ch, ' ');
    assert_eq!(grid.lines()[2][0].ch, 'C');
    assert_eq!(grid.lines()[4][0].ch, 'E');

    // Insert line at row 1 -> row 4 still untouched
    grid.move_cursor(1, 0);
    grid.put_char('X');
    grid.move_cursor(1, 0);
    grid.insert_lines(1);
    assert_eq!(grid.lines()[1][0].ch, ' ');
    assert_eq!(grid.lines()[2][0].ch, 'X');
    assert_eq!(grid.lines()[4][0].ch, 'E');

    // Delete line at row 1 -> restores X to row 1, row 4 still untouched
    grid.move_cursor(1, 0);
    grid.delete_lines(1);
    assert_eq!(grid.lines()[1][0].ch, 'X');
    assert_eq!(grid.lines()[4][0].ch, 'E');
}

#[test]
fn test_unicode_wide_chars_combining_and_selection() {
    let mut grid = TerminalGrid::new(3, 8);
    // Double-width CJK + ASCII + combining accent + emoji
    for ch in ['你', '好', 'e', '\u{0301}', '🚀'] {
        grid.put_char(ch);
    }

    assert_eq!(grid.lines()[0][0].ch, '你');
    assert_eq!(grid.lines()[0][0].width, 2);
    assert!(grid.lines()[0][1].is_wide_continuation());

    assert_eq!(grid.lines()[0][2].ch, '好');
    assert_eq!(grid.lines()[0][2].width, 2);
    assert!(grid.lines()[0][3].is_wide_continuation());

    assert_eq!(grid.lines()[0][4].ch, 'e');
    assert_eq!(grid.lines()[0][4].combining_len, 1);
    assert_eq!(grid.lines()[0][4].combining[0], '\u{0301}');

    assert_eq!(grid.lines()[0][5].ch, '🚀');
    assert_eq!(grid.lines()[0][5].width, 2);
    assert!(grid.lines()[0][6].is_wide_continuation());

    // Selection must skip width-0 spacer cells and preserve combining marks
    grid.set_selection(Some(SelectionRange::new(
        TerminalPoint::new(0, 0),
        TerminalPoint::new(0, 6),
    )));
    assert_eq!(grid.selected_text().as_deref(), Some("你好e\u{0301}🚀"));

    // Overwriting the second half of '你' (col 1) must clear the lead cell (col 0)
    grid.move_cursor(0, 1);
    grid.put_char('Z');
    assert_eq!(grid.lines()[0][0].ch, ' ');
    assert_eq!(grid.lines()[0][0].width, 1);
    assert_eq!(grid.lines()[0][1].ch, 'Z');
}

#[test]
fn test_unicode_wide_char_wraps_at_last_column() {
    let mut grid = TerminalGrid::new(2, 5);
    for ch in "abcd".chars() {
        grid.put_char(ch);
    }
    // Cursor is now at col 4 (only 1 column left on row 0); '你' needs 2 columns -> must wrap to row 1
    assert_eq!(grid.cursor(), (0, 4));
    grid.put_char('你');
    assert_eq!(grid.lines()[0][4].ch, ' ');
    assert_eq!(grid.lines()[1][0].ch, '你');
    assert_eq!(grid.lines()[1][0].width, 2);
    assert!(grid.lines()[1][1].is_wide_continuation());
    assert_eq!(grid.cursor(), (1, 2));
}
