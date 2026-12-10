use akssora_terminal_app::App;
use akssora_terminal_ui::CommandState;

#[test]
fn test_non_terminal_tabs_do_not_spawn_pty_blocks() {
    let mut app = App::new();

    let settings_id = app.open_settings_tab();
    assert!(
        app.get_block(settings_id).is_none(),
        "Settings tab must not spawn a PTY Block"
    );

    let editor_id = app.open_editor_tab("src/main.rs");
    assert!(
        app.get_block(editor_id).is_none(),
        "Editor tab must not spawn a PTY Block"
    );

    let api_id = app.open_api_tab("default");
    assert!(
        app.get_block(api_id).is_none(),
        "API Testing tab must not spawn a PTY Block"
    );

    let plugin_id = app.open_plugin_management_tab();
    assert!(
        app.get_block(plugin_id).is_none(),
        "Plugin Management tab must not spawn a PTY Block"
    );

    let term_id = app.open_terminal_tab();
    assert!(
        app.get_block(term_id).is_some(),
        "Terminal tab must own a live PTY Block"
    );
    assert_eq!(app.tab_count(), 5);

    // Close non-terminal tab cleanly without affecting terminal tab
    app.close_tab(0);
    assert_eq!(app.tab_count(), 4);
    assert!(app.get_block(term_id).is_some());
}

#[test]
fn test_osc_133_command_lifecycle_on_terminal_session() {
    let mut app = App::new();
    let term_id = app.open_terminal_tab();

    // Record a command as if submitted, then feed OSC 133;C ... output ... OSC 133;D;7
    let start_row = app
        .get_block(term_id)
        .expect("terminal block exists")
        .shell
        .abs_cursor_row();
    let cmd_id = app
        .command_history
        .record_command(term_id, "false".to_string(), None, start_row);

    {
        let block = app.get_block_mut(term_id).expect("terminal block exists");
        let mut parser_bytes = Vec::new();
        parser_bytes.extend_from_slice(b"\x1b]133;C\x07\r\nerr line\r\n\x1b]133;D;7\x07");
        // Advance through the terminal's parser/grid directly via pump-equivalent helper
        let mut parser = akssora_terminal_parser::TerminalParser::new();
        parser.advance(block.shell.grid_mut(), &parser_bytes);
        let events = parser.drain_shell_events();
        assert!(events.contains(&akssora_terminal_core::ShellEvent::CommandOutputStart));
        assert!(
            events.contains(&akssora_terminal_core::ShellEvent::CommandFinished {
                exit_code: Some(7),
            })
        );
    }

    app.command_history
        .complete_latest_command(term_id, Some(7));
    let recorded = app
        .command_history
        .get_block(cmd_id)
        .expect("command block exists");
    assert_eq!(recorded.state, CommandState::Completed(Some(7)));
    assert_eq!(recorded.exit_code, Some(7));
}
