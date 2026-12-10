use std::time::{Duration, Instant};

use akssora_terminal_core::Terminal;
use akssora_terminal_parser::TerminalParser;
use akssora_terminal_screen::{Cell, TerminalGrid};

fn bench_parser_and_grid_throughput() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(40, 120);
    // 10 MB of realistic mixed ASCII + SGR color + newlines
    let line = b"\x1b[32m[INFO]\x1b[0m \x1b[1;34makssora::renderer\x1b[0m frame prepared in 0.42ms (verts=4812)\r\n";
    let mut payload = Vec::with_capacity(10 * 1024 * 1024);
    while payload.len() < 10 * 1024 * 1024 {
        payload.extend_from_slice(line);
    }

    let start = Instant::now();
    parser.advance(&mut grid, &payload);
    let elapsed = start.elapsed();
    let mb_per_sec = (payload.len() as f64 / (1024.0 * 1024.0)) / elapsed.as_secs_f64();
    println!(
        "[BENCH] parser+grid 10MB SGR stream: {:.2} ms ({:.1} MB/s), scrollback_len={}",
        elapsed.as_secs_f64() * 1000.0,
        mb_per_sec,
        grid.scrollback_len()
    );
}

fn bench_grid_visible_traversal() {
    let mut parser = TerminalParser::new();
    let mut grid = TerminalGrid::new(50, 160);
    let line =
        b"0123456789abcdef_akssora_terminal_cell_benchmark_line_\xe4\xb8\xad\xe6\x96\x87\r\n";
    for _ in 0..12_000 {
        parser.advance(&mut grid, line);
    }

    let frames = 2_000;
    let start = Instant::now();
    let mut checksum = 0usize;
    for _ in 0..frames {
        let count = grid.visible_line_count();
        let active = grid.content_rows().min(count);
        for r in 0..active {
            if let Some(row) = grid.visible_line(r) {
                for cell in row {
                    if !cell.is_wide_continuation() && cell.ch != ' ' {
                        checksum = checksum.wrapping_add(cell.ch as usize);
                    }
                }
            }
        }
    }
    let elapsed = start.elapsed();
    println!(
        "[BENCH] grid traversal (2000 frames x 50x160): {:.2} ms ({:.3} ms/frame, checksum={})",
        elapsed.as_secs_f64() * 1000.0,
        elapsed.as_secs_f64() * 1000.0 / frames as f64,
        checksum
    );
}

fn bench_pty_throughput() {
    let mut term = Terminal::new(40, 120).expect("spawn shell");
    let start = Instant::now();
    // Generate 20,000 lines in a real PTY shell and emit a runtime-concatenated end marker
    term.send(b"seq 1 20000; printf 'PTY_%s_END\\n' 'BENCH'\n");
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut total_pumps = 0usize;
    while Instant::now() < deadline {
        let (changed, has_more) = term.pump_batch();
        if changed {
            total_pumps += 1;
            if term.grid().all_text().contains("PTY_BENCH_END") {
                break;
            }
        }
        if !has_more {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    let elapsed = start.elapsed();
    let sb = term.grid().scrollback_len();
    term.kill();
    println!(
        "[BENCH] real PTY 20k lines: {:.2} ms (pumps={}, scrollback={})",
        elapsed.as_secs_f64() * 1000.0,
        total_pumps,
        sb
    );
}

fn main() {
    println!(
        "[INFO] sizeof(Cell) = {} bytes",
        std::mem::size_of::<Cell>()
    );
    bench_parser_and_grid_throughput();
    bench_grid_visible_traversal();
    bench_pty_throughput();
}
