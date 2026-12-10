use super::{App, AppEvent, UnsavedCloseAction};
use crate::state::WgpuState;
use akssora_terminal_renderer::{FontManager, GlyphRenderer};
use akssora_terminal_ui::Block;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{Modifiers, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

impl ApplicationHandler<AppEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_size = PhysicalSize::new(self.config.window.width, self.config.window.height);
        let window = match event_loop.create_window(
            Window::default_attributes()
                .with_title("Akssora")
                .with_decorations(false)
                .with_transparent(true)
                .with_inner_size(window_size),
        ) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("[akssora] failed to create application window: {e}");
                event_loop.exit();
                return;
            }
        };

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = match instance.create_surface(window.clone()) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("[akssora] failed to create wgpu surface: {e}");
                event_loop.exit();
                return;
            }
        };

        let adapter =
            match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("[akssora] failed to find compatible GPU adapter: {e}");
                    event_loop.exit();
                    return;
                }
            };

        let (device, queue) =
            match pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())) {
                Ok(pair) => pair,
                Err(e) => {
                    eprintln!("[akssora] failed to request wgpu device: {e}");
                    event_loop.exit();
                    return;
                }
            };

        let size = window.inner_size();
        let surface_caps = surface.get_capabilities(&adapter);
        let Some(&format) = surface_caps.formats.first() else {
            eprintln!("[akssora] wgpu surface reported no supported texture formats");
            event_loop.exit();
            return;
        };
        let alpha_mode = surface_caps
            .alpha_modes
            .iter()
            .copied()
            .find(|m| {
                matches!(
                    m,
                    wgpu::CompositeAlphaMode::PreMultiplied
                        | wgpu::CompositeAlphaMode::PostMultiplied
                )
            })
            .or_else(|| surface_caps.alpha_modes.first().copied());
        let Some(alpha_mode) = alpha_mode else {
            eprintln!("[akssora] wgpu surface reported no supported alpha modes");
            event_loop.exit();
            return;
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let mut fonts = FontManager::new();
        fonts.set_size(self.config.font.size);
        let mut ui_fonts = FontManager::new_ui(self.config.ui_font_weight);
        ui_fonts.set_size(self.config.ui_font_size);
        let glyphs = GlyphRenderer::new(&device, &queue, format);

        self.window = Some(window.clone());
        self.state = Some(WgpuState::new(
            surface, adapter, device, queue, config, glyphs,
        ));
        self.fonts = Some(fonts);
        self.ui_fonts = Some(ui_fonts);
        self.apply_theme_with_opacity();

        // Open initial default terminal tab (or restore persisted session state if enabled)
        if !(self.config.restore_session && self.restore_session_state()) {
            self.open_terminal_tab();
        }

        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = Modifiers::state(&mods);
            }

            WindowEvent::KeyboardInput { event, .. } => {
                self.handle_keyboard_input(event_loop, &event);
            }

            WindowEvent::Resized(new_size) => {
                if let Some(win) = self.window.as_ref() {
                    self.header.is_maximized = win.is_maximized();
                }
                if let Some(state) = self.state.as_mut() {
                    state.resize(new_size.width, new_size.height);
                }
                self.layout_blocks();
            }

            WindowEvent::MouseWheel { delta, .. } => {
                self.handle_mouse_wheel(delta);
            }

            WindowEvent::CursorMoved { position, .. } => {
                self.handle_cursor_moved(position);
            }

            WindowEvent::MouseInput { state, button, .. } => {
                self.handle_mouse_input(event_loop, state, button);
            }

            WindowEvent::RedrawRequested => {
                let mut should_exit = false;

                // Step F: UI thread non-blocking poll of background diff, workspace, and git intelligence workers
                self.poll_diff_worker();
                while let Some(git_resp) = self.background.git_worker.poll() {
                    match git_resp {
                        crate::app::git_worker::GitIntelResponse::RepoRefreshed {
                            generation,
                            overview,
                            branches,
                            remotes,
                            tags,
                            stashes,
                            worktrees,
                            history,
                            graph_rows,
                            contributors,
                            ..
                        } if generation == self.background.git_intel_generation => {
                            self.git_intel.overview = overview;
                            self.git_intel.branches = branches;
                            self.git_intel.remotes = remotes;
                            self.git_intel.tags = tags;
                            self.git_intel.stashes = stashes;
                            self.git_intel.worktrees = worktrees;
                            self.git_intel.history = history;
                            self.git_intel.graph_rows = graph_rows;
                            self.git_intel.contributors = contributors;
                        }
                        crate::app::git_worker::GitIntelResponse::FileBlamed {
                            generation,
                            file_path,
                            blame,
                        } if generation == self.background.git_intel_generation => {
                            self.git_intel.active_blame_path = Some(file_path);
                            self.git_intel.active_blame = blame;
                        }
                        crate::app::git_worker::GitIntelResponse::FileHistoryLoaded {
                            generation,
                            revisions,
                            ..
                        } if generation == self.background.git_intel_generation => {
                            self.git_intel.file_history = revisions;
                        }
                        crate::app::git_worker::GitIntelResponse::LineHistoryLoaded {
                            generation,
                            revisions,
                            ..
                        } if generation == self.background.git_intel_generation => {
                            self.git_intel.line_history = revisions;
                        }
                        crate::app::git_worker::GitIntelResponse::CommitDetailLoaded {
                            generation,
                            detail,
                        } if generation == self.background.git_intel_generation => {
                            self.git_intel.selected_commit = detail;
                        }
                        _ => {}
                    }
                }
                if let Some(resp) = self.background.workspace_worker.poll()
                    && resp.generation == self.background.workspace_generation
                {
                    if let Some(git_status) = resp.git_status
                        && resp.repo_root == self.explorer.tree.root_path
                    {
                        self.explorer.git_status = git_status;
                    }
                    self.background.cached_pane_states = resp.pane_states;
                    if !self.explorer_has_custom_root
                        && let Some(cwd) = resp.active_cwd
                        && self.explorer.tree.root_path != cwd
                        && self.explorer.tree.set_root(&cwd).is_ok()
                    {
                        self.refresh_git_status();
                    }
                    if self.config.tab_layout.show_sidebar() && self.sidebar.is_expanded {
                        self.background.cached_session_items = self.collect_session_items();
                    }
                }

                // Pump all terminal sessions with bounded batches
                let mut any_output = false;
                let mut any_more_buffered = false;
                for block in self.blocks.values_mut() {
                    let (changed, has_more) = block.shell.pump_batch();
                    if changed {
                        any_output = true;
                    }
                    if has_more {
                        any_more_buffered = true;
                    }
                }
                if any_output {
                    self.sync_command_block_outputs();
                    self.sync_code_review_with_active_terminal();
                }

                // Check closed terminal sessions
                let closed_ids: Vec<u64> = self
                    .blocks
                    .iter()
                    .filter(|(_, b)| b.shell.is_closed())
                    .map(|(id, _)| *id)
                    .collect();
                for id in closed_ids {
                    let is_split = self
                        .split_trees
                        .values()
                        .any(|t| t.contains_leaf(id) && t.all_leaf_ids().len() > 1);
                    if is_split {
                        self.close_split_pane(id);
                    } else {
                        if let Some(pos) = self.tab_manager.tabs().iter().position(|t| t.id == id) {
                            self.close_tab(pos);
                        } else {
                            let active = self.tab_manager.active_index();
                            self.close_tab(active);
                        }
                        if self.tab_manager.is_empty() {
                            should_exit = true;
                        }
                    }
                }

                if should_exit {
                    event_loop.exit();
                    return;
                }

                if let Some(win) = self.window.as_ref() {
                    self.header.is_maximized = win.is_maximized();
                }
                self.header.is_settings_active = self
                    .tab_manager
                    .active_tab()
                    .map(|t| matches!(t.kind, akssora_terminal_ui::TabKind::Settings))
                    .unwrap_or(false);

                let block_ids = self.active_tab_block_ids();
                let drop_indicator = self.split_manager.pane_drag.as_ref().and_then(|pd| {
                    pd.hover_target
                        .map(|(_, zone, (x, y, w, h))| zone.preview_rect(x, y, w, h))
                });
                let now = std::time::Instant::now();
                let should_poll_process = any_output
                    || self
                        .background
                        .last_process_poll
                        .map(|t| now.duration_since(t) >= std::time::Duration::from_millis(300))
                        .unwrap_or(true);
                let fs_changed = self
                    .explorer
                    .tree
                    .poll_filesystem_watch(std::time::Duration::from_millis(1500));
                let needs_git_refresh = fs_changed || self.explorer.git_status.is_none();

                if should_poll_process || needs_git_refresh {
                    self.background.last_process_poll = Some(now);
                    self.background.workspace_generation =
                        self.background.workspace_generation.wrapping_add(1);
                    let pane_pids: Vec<(u64, Option<u32>)> = self
                        .blocks
                        .iter()
                        .map(|(&id, b)| (id, b.shell.process_id()))
                        .collect();
                    self.background.workspace_worker.request(
                        crate::app::workspace_worker::WorkspaceRequest {
                            generation: self.background.workspace_generation,
                            repo_root: self.explorer.tree.root_path.clone(),
                            pane_pids,
                            active_pane_id: self.active_pane_id(),
                            refresh_git: needs_git_refresh,
                        },
                    );
                }

                let show_session_sidebar =
                    self.config.tab_layout.show_sidebar() && self.sidebar.is_expanded;
                if show_session_sidebar && self.background.cached_session_items.is_empty() {
                    self.background.cached_session_items = self.collect_session_items();
                }

                let session_items = if show_session_sidebar {
                    Some(self.background.cached_session_items.as_slice())
                } else {
                    None
                };
                let is_settings = self.header.is_settings_active;
                let is_code_review = self.is_code_review_open();
                let is_editor = self
                    .tab_manager
                    .active_tab()
                    .map(|t| matches!(t.kind, akssora_terminal_ui::TabKind::Editor { .. }))
                    .unwrap_or(false);
                let file_tabs = if is_editor {
                    self.collect_editor_file_tabs()
                } else {
                    Vec::new()
                };
                let active_editor = if is_editor {
                    if let Some(p) = &self.editor_active_file {
                        self.editor_documents.get(p)
                    } else if let Some(active_id) = self.tab_manager.active_id() {
                        self.editors.get(&active_id)
                    } else {
                        None
                    }
                } else if is_code_review {
                    self.code_review
                        .active_editing_file
                        .as_ref()
                        .and_then(|p| self.editor_documents.get(p))
                        .or_else(|| {
                            self.code_review
                                .diff
                                .files
                                .get(self.code_review.selected_file_idx)
                                .map(|f| self.code_review.repo_root.join(&f.path))
                                .and_then(|p| self.editor_documents.get(&p))
                        })
                } else {
                    None
                };

                if let (Some(state), Some(fonts), Some(ui_fonts)) = (
                    self.state.as_mut(),
                    self.fonts.as_ref(),
                    self.ui_fonts.as_ref(),
                ) {
                    let blocks: Vec<&Block> = block_ids
                        .into_iter()
                        .filter_map(|id| self.blocks.get(&id))
                        .collect();

                    let conflicts = if is_settings {
                        self.config.keybindings.find_conflicts()
                    } else {
                        Vec::new()
                    };
                    let unsaved_prompt =
                        self.unsaved_prompt_target
                            .as_ref()
                            .map(|target| match target {
                                UnsavedCloseAction::CloseSingle(idx) => self
                                    .editor_open_files
                                    .get(*idx)
                                    .and_then(|p| p.file_name())
                                    .map(|f| f.to_str().unwrap_or("Untitled"))
                                    .unwrap_or("Untitled"),
                                UnsavedCloseAction::CloseOthers(p) => {
                                    p.file_name().and_then(|f| f.to_str()).unwrap_or("file")
                                }
                                UnsavedCloseAction::CloseAll => "all modified files",
                            });
                    let ctx = akssora_terminal_renderer::RenderFrameContext {
                        fonts,
                        ui_fonts,
                        theme: &self.theme,
                        config: &self.config,
                        active_settings_tab: self.settings_ui.active_tab,
                        settings_search_query: &self.settings_ui.search_query,
                        settings_scroll_offset: self.settings_ui.scroll_offset,
                        settings_rebinding_action: self.settings_ui.rebinding_action,
                        settings_editing_color: self
                            .settings_ui
                            .editing_color
                            .as_ref()
                            .map(|(t, s)| (*t, s.as_str())),
                        settings_status_message: self.settings_ui.status_message.as_ref(),
                        conflicts: &conflicts,
                        header: &self.header,
                        blocks: &blocks,
                        sidebar: &self.sidebar,
                        tab_manager: &self.tab_manager,
                        tab_layout: self.config.tab_layout,
                        split_trees: &self.split_trees,
                        active_pane_id: self.split_manager.active_pane_id,
                        active_tooltip: self.active_tooltip.as_ref(),
                        hovered_setting_action: self.settings_ui.hovered_action,
                        layout_dropdown_open: self.settings_ui.layout_dropdown_open,
                        line_number_dropdown_open: self.settings_ui.line_number_dropdown_open,
                        confirm_exit: self.prompt_confirm_exit,
                        drop_indicator,
                        sessions: session_items,
                        context_menu: self.context_menu.as_ref(),
                        explorer: Some(&self.explorer),
                        editor_documents: &self.editor_documents,
                        active_editor,
                        file_tabs: &file_tabs,
                        hovered_file_tab: self.editor_hovered_tab,
                        hovered_file_close: self.editor_hovered_close,
                        hovered_file_toolbar: self.editor_hovered_toolbar,
                        quick_search: Some(&self.quick_search),
                        editor_scrollbars: Some((
                            &self.editor_v_scrollbar,
                            &self.editor_h_scrollbar,
                        )),
                        hovered_editor_gutter: self.editor_hovered_gutter,
                        unsaved_changes_prompt: unsaved_prompt,
                        code_review: Some(&self.code_review),
                        hovered_code_review_action: self.hovered_code_review_action.as_ref(),
                        command_history: Some(&self.command_history),
                        git_intel: Some(&self.git_intel),
                    };
                    state.render(&ctx);
                    self.last_render_time = Some(std::time::Instant::now());
                }

                if any_more_buffered && let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }

            _ => {}
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: AppEvent) {
        match event {
            AppEvent::PtyWake => {
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // INFO: Sleep until next periodic filesystem/diff check instead of spinning at full display refresh rate.
        let next_tick = std::time::Instant::now() + std::time::Duration::from_millis(1500);
        event_loop.set_control_flow(ControlFlow::WaitUntil(next_tick));
    }
}
