use akssora_terminal_screen::TerminalGrid;

fn next_lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

#[test]
fn test_property_grid_invariants_under_randomized_operations() {
    let mut grid = TerminalGrid::new(12, 30);
    let mut rng = 0x1234_5678_9ABC_DEF0u64;
    let sample_chars = ['a', 'b', ' ', '你', '好', '🚀', '\u{0301}', 'Z'];

    for _ in 0..5_000 {
        let op = next_lcg(&mut rng) % 12;
        match op {
            0..=4 => {
                let ch = sample_chars[(next_lcg(&mut rng) as usize) % sample_chars.len()];
                grid.put_char(ch);
            }
            5 => grid.newline(),
            6 => {
                let r = (next_lcg(&mut rng) as usize) % 20;
                let c = (next_lcg(&mut rng) as usize) % 40;
                grid.move_cursor(r, c);
            }
            7 => {
                let rows = 2 + ((next_lcg(&mut rng) as usize) % 20);
                let cols = 2 + ((next_lcg(&mut rng) as usize) % 50);
                grid.resize(rows, cols);
            }
            8 => {
                if grid.is_alt_screen() {
                    grid.exit_alt_screen(true);
                } else {
                    grid.enter_alt_screen(true, true);
                }
            }
            9 => {
                let top = 1 + ((next_lcg(&mut rng) as usize) % grid.rows());
                let bottom = 1 + ((next_lcg(&mut rng) as usize) % grid.rows());
                grid.set_scroll_region(top, bottom);
            }
            10 => grid.delete_chars(1 + ((next_lcg(&mut rng) as usize) % 5)),
            _ => {
                grid.insert_lines(1);
                grid.delete_lines(1);
            }
        }

        // Core invariants that must NEVER be violated
        let (r, c) = grid.cursor();
        assert!(r < grid.rows(), "cursor row {r} >= rows {}", grid.rows());
        assert!(c < grid.cols(), "cursor col {c} >= cols {}", grid.cols());
        let (top, bottom) = grid.scroll_region();
        assert!(top < bottom && bottom < grid.rows());
        assert!(grid.visible_line_count() <= grid.rows());
        assert!(grid.scrollback_len() <= 10_000);
    }
}
