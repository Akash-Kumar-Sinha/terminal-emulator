use akssora_terminal_parser::{ShellEvent, TerminalParser};
use akssora_terminal_screen::TerminalGrid;

#[test]
fn test_parser_osc_133_shell_integration_events() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(4, 20);

    parser.advance(
        &mut grid,
        b"\x1b]133;A\x07$ \x1b]133;B\x07ls\x1b]133;C\x07\r\nfile.txt\r\n\x1b]133;D;0\x07",
    );
    let events = parser.drain_shell_events();
    assert_eq!(
        events,
        vec![
            ShellEvent::PromptStart,
            ShellEvent::CommandStart,
            ShellEvent::CommandOutputStart,
            ShellEvent::CommandFinished { exit_code: Some(0) },
        ]
    );
}

#[test]
fn test_parser_alt_screen_and_cursor_visibility() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(4, 20);

    parser.advance(&mut grid, b"primary");
    assert!(grid.cursor_visible());
    assert!(!grid.is_alt_screen());

    // Enter alt screen (?1049h) and hide cursor (?25l)
    parser.advance(&mut grid, b"\x1b[?1049h\x1b[?25lalt");
    assert!(grid.is_alt_screen());
    assert!(!grid.cursor_visible());
    assert!(grid.all_text().contains("alt"));

    // Exit alt screen (?1049l) and show cursor (?25h)
    parser.advance(&mut grid, b"\x1b[?25h\x1b[?1049l");
    assert!(!grid.is_alt_screen());
    assert!(grid.cursor_visible());
    assert!(grid.all_text().contains("primary"));
    assert_eq!(grid.cursor(), (0, 7));
}

#[test]
fn test_parser_decstbm_origin_mode_and_dsr_responses() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(6, 20);

    // Set scroll region 2..5 and enable origin mode (?6h)
    parser.advance(&mut grid, b"\x1b[2;5r\x1b[?6h");
    assert_eq!(grid.scroll_region(), (1, 4));
    assert!(grid.origin_mode());
    assert_eq!(grid.cursor(), (1, 0));

    // CSI 1;3H in origin mode -> row 1 (0-based), col 2
    parser.advance(&mut grid, b"\x1b[1;3H");
    assert_eq!(grid.cursor(), (1, 2));

    // DSR 6n (cursor position report) & DA (CSI c)
    parser.advance(&mut grid, b"\x1b[6n\x1b[c");
    let responses = parser.drain_responses();
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0], b"\x1b[2;3R");
    assert_eq!(responses[1], b"\x1b[?1;2c");
}

#[test]
fn test_parser_decsc_decrc_saves_and_restores_pen_and_cursor() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(4, 20);

    parser.advance(&mut grid, b"\x1b[31m\x1b[2;5H\x1b7");
    parser.advance(&mut grid, b"\x1b[0m\x1b[1;1H");
    assert_eq!(grid.cursor(), (0, 0));

    parser.advance(&mut grid, b"\x1b8X");
    assert_eq!(grid.cursor(), (1, 5));
    assert_eq!(
        grid.lines()[1][4].fg,
        akssora_terminal_config::Color::Indexed(1)
    );
}
