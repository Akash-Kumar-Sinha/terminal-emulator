use akssora_file_explorer::EntryKind;
use akssora_terminal_config::Theme;
use akssora_terminal_ui::{
    ExplorerContextAction, ExplorerContextMenu, ExplorerToolbarAction, ExplorerUi, InlineInputMode,
};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_pill_thumb, push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;
// INFO: Renders the hierarchical left-side file explorer panel including tree rows, toolbar, inline input, context menu, and confirmation dialogs.
#[allow(clippy::too_many_arguments)]
pub fn render_file_explorer_panel(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    explorer: &ExplorerUi,
    explorer_x: f32,
    top_offset: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if !explorer.is_expanded || explorer.width <= 0.0 {
        return;
    }

    let exp_w = explorer.width;

    // 1. Panel Background
    push_quad(
        verts,
        explorer_x,
        top_offset,
        explorer_x + exp_w,
        screen_h,
        solid_uv,
        solid_uv,
        theme.sidebar_background,
        screen_w,
        screen_h,
    );

    // INFO: 2. Toolbar Header (borderless design)
    let header_h = ExplorerUi::HEADER_HEIGHT;
    push_quad(
        verts,
        explorer_x,
        top_offset,
        explorer_x + exp_w,
        top_offset + header_h,
        solid_uv,
        solid_uv,
        theme.header_background,
        screen_w,
        screen_h,
    );

    // Root folder label (clicking opens ChangeRoot)
    let (rx, _ry, rw, _rh) =
        explorer.toolbar_button_rect(ExplorerToolbarAction::ChangeRoot, explorer_x, top_offset);
    if explorer.hovered_toolbar == Some(ExplorerToolbarAction::ChangeRoot) && rw > 12.0 {
        push_rounded_rect(
            verts,
            rx - 2.0,
            top_offset + 5.0,
            rx + rw,
            top_offset + header_h - 5.0,
            4.0,
            circle_uv,
            solid_uv,
            theme.tab_hover_background,
            screen_w,
            screen_h,
        );
    }

    let root_name = explorer
        .tree
        .root_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Workspace".to_string());

    if rw > 24.0 {
        let mut sink =
            crate::icon_sink::VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        let folder_y = top_offset + (header_h - akssora_icons::FolderIcon::HEIGHT) * 0.5;
        akssora_icons::FolderIcon::draw_open(
            &mut sink,
            rx + 2.0,
            folder_y,
            1.0,
            theme.explorer_directory_icon,
        );

        let label_x = rx + akssora_icons::FolderIcon::WIDTH + 8.0;
        let label_max_w = (rw - akssora_icons::FolderIcon::WIDTH - 10.0).max(0.0);
        let root_label = truncate_to_width(&root_name, label_max_w, fonts.cell_w);
        let text_y = top_offset + (header_h - fonts.cell_h) * 0.5;
        let label_col = if explorer.hovered_toolbar == Some(ExplorerToolbarAction::ChangeRoot) {
            theme.text_primary
        } else {
            theme.text_secondary
        };
        renderer.render_text(
            queue,
            fonts,
            verts,
            &root_label,
            label_x,
            text_y,
            label_max_w,
            label_col,
            true,
            screen_w,
            screen_h,
        );
    }

    // Right-aligned compact explorer toolbar icon buttons
    for action in [
        ExplorerToolbarAction::NewFile,
        ExplorerToolbarAction::NewFolder,
        ExplorerToolbarAction::ToggleHidden,
    ] {
        let (bx, by, bw, bh) = explorer.toolbar_button_rect(action, explorer_x, top_offset);
        if bx < explorer_x + 4.0 {
            continue;
        }
        let is_hovered = explorer.hovered_toolbar == Some(action);
        let is_active = action == ExplorerToolbarAction::ToggleHidden && explorer.tree.show_hidden;

        if is_hovered || is_active {
            let pill_bg = if is_hovered {
                theme.tab_hover_background
            } else {
                theme.selection_background
            };
            push_rounded_rect(
                verts,
                bx,
                by,
                bx + bw,
                by + bh,
                4.0,
                circle_uv,
                solid_uv,
                pill_bg,
                screen_w,
                screen_h,
            );
        }

        let icon_col = if is_hovered || is_active {
            theme.text_primary
        } else {
            theme.text_secondary
        };
        let cx = bx + bw * 0.5;
        let cy = by + bh * 0.5;
        let mut sink =
            crate::icon_sink::VertexIconSink::new(verts, solid_uv, circle_uv, screen_w, screen_h);
        match action {
            ExplorerToolbarAction::NewFile => {
                akssora_icons::NewFileIcon::draw(&mut sink, cx, cy, 13.0, icon_col);
            }
            ExplorerToolbarAction::NewFolder => {
                akssora_icons::NewFolderIcon::draw(&mut sink, cx, cy, 13.0, icon_col);
            }
            ExplorerToolbarAction::ToggleHidden => {
                akssora_icons::EyeIcon::draw(
                    &mut sink,
                    cx,
                    cy,
                    13.0,
                    explorer.tree.show_hidden,
                    icon_col,
                );
            }
            ExplorerToolbarAction::ChangeRoot => {}
        }
    }

    // 3. Tree Rows
    let rows = explorer.tree.flatten_rows();
    let viewport_h = (screen_h - top_offset - header_h).max(0.0);
    let total_content_h = rows.len() as f32 * ExplorerUi::ITEM_HEIGHT;
    let max_scroll = (total_content_h - viewport_h).max(0.0);
    let scroll_y = explorer.scroll_y.clamp(0.0, max_scroll);
    let content_start_y = top_offset + header_h - scroll_y;
    let item_h = ExplorerUi::ITEM_HEIGHT;

    for (idx, row) in rows.iter().enumerate() {
        let row_y = content_start_y + idx as f32 * item_h;
        if row_y + item_h < top_offset + header_h || row_y > screen_h {
            continue;
        }

        // Selection, Active editor file & Hover highlights
        let is_drop_target = explorer.tree.drop_target.as_ref() == Some(&row.path);
        let is_active_editor = explorer.active_editor_file.as_deref() == Some(&row.path);
        let is_selected = row.is_selected;
        let is_hovered = explorer.hovered_row == Some(idx);

        if is_drop_target {
            push_rounded_rect(
                verts,
                explorer_x + 6.0,
                row_y + 1.0,
                explorer_x + exp_w - 6.0,
                row_y + item_h - 1.0,
                4.0,
                circle_uv,
                solid_uv,
                theme.drop_highlight,
                screen_w,
                screen_h,
            );
        } else if is_active_editor {
            push_rounded_rect(
                verts,
                explorer_x + 6.0,
                row_y + 1.0,
                explorer_x + exp_w - 6.0,
                row_y + item_h - 1.0,
                4.0,
                circle_uv,
                solid_uv,
                theme.session_selected_background,
                screen_w,
                screen_h,
            );
        } else if is_selected {
            push_rounded_rect(
                verts,
                explorer_x + 6.0,
                row_y + 1.0,
                explorer_x + exp_w - 6.0,
                row_y + item_h - 1.0,
                4.0,
                circle_uv,
                solid_uv,
                theme.selection_background,
                screen_w,
                screen_h,
            );
        } else if is_hovered {
            push_rounded_rect(
                verts,
                explorer_x + 6.0,
                row_y + 1.0,
                explorer_x + exp_w - 6.0,
                row_y + item_h - 1.0,
                4.0,
                circle_uv,
                solid_uv,
                theme.tab_hover_background,
                screen_w,
                screen_h,
            );
        }

        // Git status lookup for this row
        let git_badge = explorer
            .git_status
            .as_ref()
            .and_then(|gs| gs.file_status(&explorer.tree.root_path, &row.path));

        // Indentation
        let indent = row.depth as f32 * 14.0 + 8.0;

        // Directory arrow toggle
        let mut cur_x = explorer_x + indent;
        if row.kind == EntryKind::Directory {
            let mut sink = crate::icon_sink::VertexIconSink::new(
                verts, solid_uv, circle_uv, screen_w, screen_h,
            );
            let chev_cx = cur_x + 5.0;
            let chev_cy = row_y + item_h * 0.5;
            if row.is_expanded {
                akssora_icons::ChevronDownIcon::draw(
                    &mut sink,
                    chev_cx,
                    chev_cy,
                    1.2,
                    theme.text_secondary,
                );
            } else {
                akssora_icons::ChevronRightIcon::draw(
                    &mut sink,
                    chev_cx,
                    chev_cy,
                    1.2,
                    theme.text_secondary,
                );
            }
            cur_x += 14.0;
        } else {
            cur_x += 14.0;
        }

        // File / Directory Icon (100% native vector geometry)
        let icon_col = match row.kind {
            EntryKind::Directory => theme.explorer_directory_icon,
            _ => theme.explorer_file_icon,
        };
        {
            let mut sink = crate::icon_sink::VertexIconSink::new(
                verts, solid_uv, circle_uv, screen_w, screen_h,
            );
            if row.kind == EntryKind::Directory {
                let ix = cur_x;
                let iy = row_y + (item_h - akssora_icons::FolderIcon::HEIGHT) * 0.5;
                if row.is_expanded {
                    akssora_icons::FolderIcon::draw_open(&mut sink, ix, iy, 1.0, icon_col);
                } else {
                    akssora_icons::FolderIcon::draw(&mut sink, ix, iy, 1.0, icon_col);
                }
            } else {
                let icx = cur_x + 6.0;
                let icy = row_y + item_h * 0.5;
                let dim_col = if row.is_hidden {
                    [icon_col[0], icon_col[1], icon_col[2], icon_col[3] * 0.65]
                } else {
                    icon_col
                };
                akssora_icons::draw_file_icon(
                    &mut sink,
                    &row.name,
                    row.kind == EntryKind::Symlink,
                    icx,
                    icy,
                    12.0,
                    dim_col,
                );
            }
        }
        cur_x += 18.0;

        // Entry Name Color (tinted with Git status if file/folder is modified/added/etc.)
        let name_col = if row.is_hidden {
            theme.text_secondary
        } else if is_active_editor || is_selected {
            theme.text_primary
        } else if let Some(ref st) = git_badge {
            st.text_color()
        } else {
            theme.foreground
        };

        let badge_reserve = if git_badge.is_some() { 22.0 } else { 0.0 };
        let max_text_w = (explorer_x + exp_w - cur_x - 10.0 - badge_reserve).max(0.0);
        let display_name = truncate_to_width(&row.name, max_text_w, fonts.cell_w);
        renderer.render_text(
            queue,
            fonts,
            verts,
            &display_name,
            cur_x,
            row_y + (item_h - fonts.cell_h) * 0.5,
            max_text_w,
            name_col,
            is_active_editor || is_selected,
            screen_w,
            screen_h,
        );

        // Render subtle Git status indicator badge on the right if available
        if let Some(status) = git_badge {
            let badge_x = explorer_x + exp_w - 20.0;
            let badge_str = status.badge_label();
            renderer.render_text(
                queue,
                fonts,
                verts,
                badge_str,
                badge_x,
                row_y + (item_h - fonts.cell_h) * 0.5,
                16.0,
                status.badge_color(),
                true,
                screen_w,
                screen_h,
            );
        }
    }

    // 3.1 Explorer Scrollbar if content exceeds viewport
    if total_content_h > viewport_h && viewport_h > 0.0 {
        let ratio = (viewport_h / total_content_h).clamp(0.05, 1.0);
        let thumb_h = (viewport_h * ratio).max(16.0).min(viewport_h);
        let travel = viewport_h - thumb_h;
        let norm = (scroll_y / max_scroll).clamp(0.0, 1.0);
        let thumb_y = top_offset + header_h + travel * norm;
        let sb_x = explorer_x + exp_w - 5.0;
        if theme.scrollbar_track[3] > 0.0 {
            push_quad(
                verts,
                sb_x,
                top_offset + header_h,
                sb_x + 3.0,
                top_offset + header_h + viewport_h,
                solid_uv,
                solid_uv,
                theme.scrollbar_track,
                screen_w,
                screen_h,
            );
        }

        push_pill_thumb(
            verts,
            sb_x,
            thumb_y,
            3.0,
            thumb_h,
            circle_uv,
            solid_uv,
            theme.scrollbar_thumb,
            screen_w,
            screen_h,
        );
    }

    // 4. Inline Text Input (New File / New Folder / Rename / ChangeRoot)
    if let Some(input) = &explorer.inline_input {
        let box_y = top_offset + header_h + 4.0;
        let box_h = 28.0;
        let box_w = exp_w - 16.0;
        let box_x = explorer_x + 8.0;

        push_rounded_rect(
            verts,
            box_x,
            box_y,
            box_x + box_w,
            box_y + box_h,
            3.0,
            circle_uv,
            solid_uv,
            theme.search_bar_background,
            screen_w,
            screen_h,
        );

        let prefix = match &input.mode {
            InlineInputMode::NewFile => "File: ",
            InlineInputMode::NewFolder => "Folder: ",
            InlineInputMode::Rename { .. } => "Rename: ",
            InlineInputMode::ChangeRoot => "Root: ",
        };

        let text_with_cursor = format!("{prefix}{}_", input.text);
        renderer.render_text(
            queue,
            fonts,
            verts,
            &text_with_cursor,
            box_x + 6.0,
            box_y + (box_h - fonts.cell_h) * 0.5,
            box_w - 12.0,
            theme.text_primary,
            true,
            screen_w,
            screen_h,
        );

        if let Some(err_msg) = &input.error {
            renderer.render_text(
                queue,
                fonts,
                verts,
                err_msg,
                box_x + 6.0,
                box_y + box_h + 3.0,
                box_w - 12.0,
                theme.danger,
                false,
                screen_w,
                screen_h,
            );
        }
    }

    // 5. Context Menu Modal
    if let Some(menu) = &explorer.context_menu {
        let (mx, my) = menu.clamped_origin(screen_w, screen_h);

        // Soft drop shadow (borderless)
        push_rounded_rect(
            verts,
            mx + 2.0,
            my + 4.0,
            mx + menu.width + 2.0,
            my + menu.height + 4.0,
            7.0,
            circle_uv,
            solid_uv,
            [0.0, 0.0, 0.0, 0.30],
            screen_w,
            screen_h,
        );

        // Menu background surface with rounded geometry
        push_rounded_rect(
            verts,
            mx,
            my,
            mx + menu.width,
            my + menu.height,
            6.0,
            circle_uv,
            solid_uv,
            theme.header_background,
            screen_w,
            screen_h,
        );

        for (i, action) in menu.items.iter().enumerate() {
            let iy = my + 4.0 + i as f32 * ExplorerContextMenu::ITEM_HEIGHT;
            let is_item_hovered = menu.hovered_idx == Some(i);

            if is_item_hovered {
                push_rounded_rect(
                    verts,
                    mx + 4.0,
                    iy,
                    mx + menu.width - 4.0,
                    iy + ExplorerContextMenu::ITEM_HEIGHT,
                    4.0,
                    circle_uv,
                    solid_uv,
                    theme.tab_hover_background,
                    screen_w,
                    screen_h,
                );
            }

            let item_col = if *action == ExplorerContextAction::Delete {
                theme.danger
            } else if is_item_hovered {
                theme.text_primary
            } else {
                theme.text_secondary
            };

            let icx = mx + 18.0;
            let icy = iy + ExplorerContextMenu::ITEM_HEIGHT * 0.5;
            {
                let mut sink = crate::icon_sink::VertexIconSink::new(
                    verts, solid_uv, circle_uv, screen_w, screen_h,
                );
                draw_explorer_context_icon(&mut sink, *action, icx, icy, item_col);
            }

            renderer.render_text(
                queue,
                fonts,
                verts,
                action.label(),
                mx + 32.0,
                iy + (ExplorerContextMenu::ITEM_HEIGHT - fonts.cell_h) * 0.5,
                menu.width - 42.0,
                item_col,
                false,
                screen_w,
                screen_h,
            );
        }
    }

    // 6. Delete Confirmation Modal
    if let Some(to_delete) = &explorer.confirm_delete {
        push_quad(
            verts,
            0.0,
            0.0,
            screen_w,
            screen_h,
            solid_uv,
            solid_uv,
            theme.modal_backdrop,
            screen_w,
            screen_h,
        );

        let (dx, dy, dw, dh) = ExplorerUi::confirm_dialog_rect(screen_w, screen_h);
        push_rounded_rect(
            verts,
            dx,
            dy,
            dx + dw,
            dy + dh,
            10.0,
            circle_uv,
            solid_uv,
            theme.modal_card_background,
            screen_w,
            screen_h,
        );

        let title = "Confirm Deletion";
        renderer.render_text(
            queue,
            fonts,
            verts,
            title,
            dx + 16.0,
            dy + 16.0,
            dw - 32.0,
            theme.danger,
            true,
            screen_w,
            screen_h,
        );

        let count_str = if to_delete.len() == 1 {
            let name = to_delete[0]
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            format!("Permanently delete \"{name}\"?")
        } else {
            format!("Permanently delete {} selected items?", to_delete.len())
        };

        renderer.render_text(
            queue,
            fonts,
            verts,
            &count_str,
            dx + 16.0,
            dy + 42.0,
            dw - 32.0,
            theme.text_secondary,
            false,
            screen_w,
            screen_h,
        );

        // Centered Buttons: Delete and Cancel
        let btn_y = dy + dh - 38.0;
        let btn_h = 28.0;
        let del_w = 90.0;
        let can_w = 90.0;
        let btn_gap = 14.0;
        let total_buttons_w = del_w + can_w + btn_gap;
        let start_btn_x = dx + (dw - total_buttons_w) / 2.0;

        // Delete button
        let del_x = start_btn_x;
        push_rounded_rect(
            verts,
            del_x,
            btn_y,
            del_x + del_w,
            btn_y + btn_h,
            6.0,
            circle_uv,
            solid_uv,
            theme.danger,
            screen_w,
            screen_h,
        );
        let del_text = "Delete";
        let del_text_w = del_text.len() as f32 * fonts.cell_w;
        let del_text_x = del_x + (del_w - del_text_w).max(0.0) / 2.0;
        renderer.render_text(
            queue,
            fonts,
            verts,
            del_text,
            del_text_x,
            btn_y + (btn_h - fonts.cell_h) * 0.5,
            del_w,
            [1.0, 1.0, 1.0, 1.0],
            true,
            screen_w,
            screen_h,
        );

        // Cancel button
        let can_x = del_x + del_w + btn_gap;
        push_rounded_rect(
            verts,
            can_x,
            btn_y,
            can_x + can_w,
            btn_y + btn_h,
            6.0,
            circle_uv,
            solid_uv,
            theme.modal_button_background,
            screen_w,
            screen_h,
        );
        let can_text = "Cancel";
        let can_text_w = can_text.len() as f32 * fonts.cell_w;
        let can_text_x = can_x + (can_w - can_text_w).max(0.0) / 2.0;
        renderer.render_text(
            queue,
            fonts,
            verts,
            can_text,
            can_text_x,
            btn_y + (btn_h - fonts.cell_h) * 0.5,
            can_w,
            theme.text_secondary,
            false,
            screen_w,
            screen_h,
        );
    }
}

fn truncate_to_width(text: &str, max_w: f32, cell_w: f32) -> String {
    let char_limit = (max_w / cell_w.max(1.0)).floor() as usize;
    if text.chars().count() > char_limit && char_limit > 3 {
        let truncated: String = text.chars().take(char_limit - 3).collect();
        format!("{truncated}...")
    } else {
        text.to_string()
    }
}

fn draw_explorer_context_icon<S: akssora_icons::IconSink>(
    sink: &mut S,
    action: ExplorerContextAction,
    cx: f32,
    cy: f32,
    color: [f32; 4],
) {
    match action {
        ExplorerContextAction::OpenInEditor => {
            akssora_icons::EditorSessionIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::OpenInSplit => {
            akssora_icons::SplitPaneIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::OpenTerminalHere => {
            akssora_icons::TerminalSessionIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::NewFile => {
            akssora_icons::NewFileIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::NewFolder => {
            akssora_icons::NewFolderIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::Rename => {
            akssora_icons::RenameIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::Copy | ExplorerContextAction::CopyPath => {
            akssora_icons::CopyIcon::draw(
                sink,
                cx - akssora_icons::CopyIcon::SIZE * 0.5,
                cy - akssora_icons::CopyIcon::SIZE * 0.5,
                1.1,
                color,
            );
        }
        ExplorerContextAction::RevealInFileManager => {
            akssora_icons::FolderIcon::draw_open(
                sink,
                cx - akssora_icons::FolderIcon::WIDTH * 0.5,
                cy - akssora_icons::FolderIcon::HEIGHT * 0.5,
                1.0,
                color,
            );
        }
        ExplorerContextAction::Delete => {
            akssora_icons::TrashIcon::draw(sink, cx, cy, 12.0, color);
        }
        ExplorerContextAction::ToggleHidden => {
            akssora_icons::EyeIcon::draw(sink, cx, cy, 12.0, true, color);
        }
    }
}
