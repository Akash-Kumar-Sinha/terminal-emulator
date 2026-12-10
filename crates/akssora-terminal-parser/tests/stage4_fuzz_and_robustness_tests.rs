use akssora_terminal_parser::TerminalParser;
use akssora_terminal_screen::TerminalGrid;

fn next_lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

#[test]
fn test_fuzz_arbitrary_byte_streams_never_panic() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(24, 80);
    let mut rng = 0xDEADBEEF_CAFEBABEu64;

    let mut payload = Vec::with_capacity(512 * 1024);
    for _ in 0..payload.capacity() {
        let byte = (next_lcg(&mut rng) >> 24) as u8;
        payload.push(byte);
    }

    // Feed in varying chunk sizes (including 1-byte fragments)
    let mut offset = 0usize;
    while offset < payload.len() {
        let step = ((next_lcg(&mut rng) % 127) + 1) as usize;
        let end = (offset + step).min(payload.len());
        parser.advance(&mut grid, &payload[offset..end]);
        let _ = parser.drain_responses();
        let _ = parser.drain_shell_events();
        offset = end;
    }

    let (r, c) = grid.cursor();
    assert!(r < grid.rows());
    assert!(c < grid.cols());
    assert!(grid.visible_line_count() <= grid.rows());
}

#[test]
fn test_malformed_incomplete_and_oversized_escape_sequences() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(10, 40);

    // Oversized 64KB CSI parameter list + oversized OSC title + incomplete sequences
    let mut huge_csi = Vec::from(b"\x1b[".as_slice());
    for _ in 0..8000 {
        huge_csi.extend_from_slice(b"99999;");
    }
    huge_csi.push(b'm');
    parser.advance(&mut grid, &huge_csi);

    let mut huge_osc = Vec::from(b"\x1b]0;".as_slice());
    huge_osc.resize(huge_osc.len() + 65536, b'A');
    huge_osc.push(0x07);
    parser.advance(&mut grid, &huge_osc);

    // Fragmented 1-byte-at-a-time UTF-8 CJK + OSC 133 + Alt Screen + DECSTBM
    let stream =
        b"\x1b[?1049h\x1b[2;8r\x1b]133;A\x07\xe4\xb8\xad\xe6\x96\x87\x1b]133;D;0\x07\x1b[?1049lOK";
    for &b in stream {
        parser.advance(&mut grid, &[b]);
    }
    assert!(!grid.is_alt_screen());
    assert!(grid.all_text().contains("OK"));
}
