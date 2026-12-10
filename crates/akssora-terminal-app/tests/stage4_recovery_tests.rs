use std::path::PathBuf;

use akssora_terminal_app::app::session_persist::{PersistedPane, PersistedState};
use akssora_terminal_config::Config;

#[test]
fn test_corrupted_config_recovers_to_safe_defaults() {
    let mut cfg = Config::default();
    cfg.apply_json("{corrupted:::not_valid_json\n\"font_size\": -999\n\"window_width\": 10");
    // Invalid values must be rejected/clamped without panicking
    assert!(cfg.font.size >= 6.0);
    assert!(cfg.window.width >= 400);
}

#[test]
fn test_session_persistence_atomic_roundtrip_and_corrupted_file() {
    let tmp_dir = std::env::temp_dir().join(format!("akssora_stage4_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let session_path = tmp_dir.join("session.json");

    let state = PersistedState {
        panes: vec![PersistedPane {
            pane_id: 101,
            tab_id: 101,
            name: "work".to_string(),
            custom_name: true,
            cwd: PathBuf::from("/tmp"),
        }],
        active_tab_id: Some(101),
    };
    state
        .save_to_file(&session_path)
        .expect("atomic save should succeed");
    assert!(!tmp_dir.join("session.json.tmp").exists());

    let loaded = PersistedState::load_from_file(&session_path).expect("should load saved state");
    assert_eq!(loaded, state);

    // Corrupted / truncated file returns None safely
    std::fs::write(
        &session_path,
        "{\"active_tab_id\": BROKEN\n{\"pane_id\": abc",
    )
    .expect("write corrupt");
    assert!(PersistedState::load_from_file(&session_path).is_none());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
