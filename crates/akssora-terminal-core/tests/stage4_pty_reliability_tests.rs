use std::time::{Duration, Instant};

use akssora_terminal_core::Terminal;
use akssora_terminal_pty::PtySession;

#[test]
fn test_pty_unexpected_shell_termination_and_broken_pipe() {
    let mut term = Terminal::new(24, 80).expect("spawn shell");
    // Terminate the shell abruptly with non-zero status
    term.send(b"exit 42\n");

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        term.pump_batch();
        if term.is_closed() {
            break;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    assert!(
        term.is_closed(),
        "unexpected shell exit must mark terminal closed"
    );

    // Writing to a closed session must not panic
    term.send(b"echo after_exit\n");
}

#[test]
fn test_pty_rapid_creation_and_destruction_reaps_cleanly() {
    for _ in 0..8 {
        let mut pty = PtySession::spawn(20, 60).expect("spawn pty");
        let _ = pty.write_input(b"echo quick\n");
        assert!(pty.process_id().is_some());
        pty.kill();
        assert!(!pty.is_alive());
    }
}
