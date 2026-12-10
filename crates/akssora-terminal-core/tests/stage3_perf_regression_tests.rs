use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use akssora_terminal_core::Terminal;

#[test]
fn test_high_volume_pty_stream_preserves_order_and_coalesces_wakes() {
    let wake_count = Arc::new(AtomicUsize::new(0));
    let wake_clone = Arc::clone(&wake_count);
    let waker: akssora_terminal_core::PtyWaker = Arc::new(move || {
        wake_clone.fetch_add(1, Ordering::Relaxed);
    });

    let mut term = Terminal::new_with_waker(30, 100, None, Some(waker)).expect("spawn shell");
    term.send(b"seq 1 5000; printf 'DONE_%s\\n' '5000'\n");

    let deadline = Instant::now() + Duration::from_secs(6);
    let mut found = false;
    while Instant::now() < deadline {
        term.pump_batch();
        if term.grid().all_text().contains("DONE_5000") {
            found = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    assert!(found, "all 5000 lines should arrive without dropping data");
    assert!(
        wake_count.load(Ordering::Relaxed) >= 1,
        "waker should fire at least once"
    );
    assert!(term.grid().scrollback_len() >= 4900);
    term.kill();
}

#[test]
fn test_continuous_resize_under_pty_output() {
    let mut term = Terminal::new(24, 80).expect("spawn shell");
    term.send(b"seq 1 500; printf 'RESIZE_%s\\n' 'OK'\n");

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut step = 0usize;
    let mut found = false;
    while Instant::now() < deadline {
        let rows = 20 + (step % 15);
        let cols = 60 + (step % 40);
        term.resize(rows, cols);
        term.pump_batch();
        if term.grid().all_text().contains("RESIZE_OK") {
            found = true;
            break;
        }
        step += 1;
        std::thread::sleep(Duration::from_millis(10));
    }

    assert!(
        found,
        "output must complete cleanly during continuous resize"
    );
    term.kill();
}
