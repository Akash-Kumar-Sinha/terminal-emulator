use std::time::{Duration, Instant};

use akssora_terminal_core::Terminal;

fn pump_until(
    term: &mut Terminal,
    timeout: Duration,
    mut pred: impl FnMut(&Terminal) -> bool,
) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        term.pump_batch();
        if pred(term) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    false
}

#[test]
fn test_pty_alt_screen_unicode_and_clean_exit() {
    let mut term = Terminal::new(10, 40).expect("spawn shell");
    term.send(b"printf 'PRIMARY_LINE\\r\\n'\n");
    assert!(pump_until(&mut term, Duration::from_secs(3), |t| {
        t.grid().all_text().contains("PRIMARY_LINE")
    }));

    // Enter alt screen, print CJK + emoji, then exit alt screen
    term.send(b"printf '\\033[?1049hALT_CJK_\\344\\275\\240\\345\\245\\275'\n");
    assert!(pump_until(&mut term, Duration::from_secs(3), |t| {
        t.is_alt_screen() && t.grid().all_text().contains("ALT_CJK_你好")
    }));

    term.send(b"printf '\\033[?1049l'\n");
    assert!(pump_until(&mut term, Duration::from_secs(3), |t| {
        !t.is_alt_screen() && t.grid().all_text().contains("PRIMARY_LINE")
    }));

    // Resize while running
    term.resize(15, 60);
    assert_eq!(term.grid().size(), (15, 60));

    // Exit shell cleanly and verify closed detection
    term.send(b"exit\n");
    assert!(pump_until(&mut term, Duration::from_secs(3), |t| {
        t.is_closed()
    }));
}

#[test]
fn test_pty_concurrent_independent_sessions() {
    let mut t1 = Terminal::new(10, 40).expect("spawn shell 1");
    let mut t2 = Terminal::new(10, 40).expect("spawn shell 2");

    t1.send(b"echo SESSION_ONE_TOKEN\n");
    t2.send(b"echo SESSION_TWO_TOKEN\n");

    assert!(pump_until(&mut t1, Duration::from_secs(3), |t| {
        t.grid().all_text().contains("SESSION_ONE_TOKEN")
    }));
    assert!(pump_until(&mut t2, Duration::from_secs(3), |t| {
        t.grid().all_text().contains("SESSION_TWO_TOKEN")
    }));

    assert!(!t1.grid().all_text().contains("SESSION_TWO_TOKEN"));
    assert!(!t2.grid().all_text().contains("SESSION_ONE_TOKEN"));

    t1.kill();
    t2.kill();
    assert!(t1.is_closed());
    assert!(t2.is_closed());
}
