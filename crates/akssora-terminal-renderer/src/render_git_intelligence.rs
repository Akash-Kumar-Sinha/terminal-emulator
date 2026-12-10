use akssora_git::format_relative_time;
use akssora_terminal_config::Theme;
use akssora_terminal_ui::{GitIntelligenceUi, GitSidebarSection};

use crate::font::FontManager;
use crate::glyph::GlyphRenderer;
use crate::quad::{push_line, push_quad, push_rounded_rect};
use crate::vertex::GlyphVertex;

const LANE_COLORS: [[f32; 4]; 6] = [
    [0.42, 0.68, 0.94, 1.0],
    [0.52, 0.80, 0.56, 1.0],
    [0.86, 0.64, 0.36, 1.0],
    [0.74, 0.54, 0.86, 1.0],
    [0.44, 0.76, 0.76, 1.0],
    [0.85, 0.48, 0.56, 1.0],
];

// INFO: Renders the borderless GitLens-inspired Git repository sidebar.
#[allow(clippy::too_many_arguments)]
pub fn render_git_sidebar_panel(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    git_ui: &GitIntelligenceUi,
    panel_x: f32,
    top_offset: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if !git_ui.is_open || git_ui.width <= 0.0 {
        return;
    }
    let pw = git_ui.width;

    // Panel background (borderless)
    push_quad(
        verts,
        panel_x,
        top_offset,
        panel_x + pw,
        screen_h,
        solid_uv,
        solid_uv,
        theme.sidebar_background,
        screen_w,
        screen_h,
    );

    let hdr_h = GitIntelligenceUi::HEADER_HEIGHT;
    let viewport_y = top_offset + hdr_h;
    let viewport_h = (screen_h - viewport_y).max(0.0);
    let total_content_h = git_ui.total_sidebar_content_height();
    let max_scroll = git_ui.max_sidebar_scroll(viewport_h);
    let scroll_y = git_ui.scroll_y.clamp(0.0, max_scroll);

    let mut cur_y = viewport_y + 6.0 - scroll_y;
    let sec_h = GitIntelligenceUi::SECTION_HEADER_HEIGHT;
    let row_h = GitIntelligenceUi::ROW_HEIGHT;

    for &section in GitSidebarSection::ALL {
        let is_col = git_ui.is_collapsed(section);
        let count_str = match section {
            GitSidebarSection::Overview => String::new(),
            GitSidebarSection::Changes => git_ui
                .overview
                .as_ref()
                .map(|o| {
                    let total =
                        o.staged_count + o.unstaged_count + o.untracked_count + o.conflict_count;
                    format!("{total}")
                })
                .unwrap_or_default(),
            GitSidebarSection::Branches => format!("{}", git_ui.branches.len()),
            GitSidebarSection::Remotes => format!("{}", git_ui.remotes.len()),
            GitSidebarSection::Tags => format!("{}", git_ui.tags.len()),
            GitSidebarSection::Stashes => format!("{}", git_ui.stashes.len()),
            GitSidebarSection::Worktrees => format!("{}", git_ui.worktrees.len()),
            GitSidebarSection::History => format!("{}", git_ui.history.len()),
            GitSidebarSection::Contributors => format!("{}", git_ui.contributors.len()),
            GitSidebarSection::Activity => format!("{}", git_ui.activity_log.len()),
        };

        if cur_y + sec_h > viewport_y && cur_y < screen_h {
            if git_ui.hovered_section == Some(section) {
                push_rounded_rect(
                    verts,
                    panel_x + 6.0,
                    cur_y + 1.0,
                    panel_x + pw - 6.0,
                    cur_y + sec_h - 1.0,
                    4.0,
                    circle_uv,
                    solid_uv,
                    theme.tab_hover_background,
                    screen_w,
                    screen_h,
                );
            }

            {
                let mut sink = crate::icon_sink::VertexIconSink::new(
                    verts, solid_uv, circle_uv, screen_w, screen_h,
                );
                let chev_cx = panel_x + 14.0;
                let chev_cy = cur_y + sec_h * 0.5;
                if is_col {
                    akssora_icons::ChevronRightIcon::draw(
                        &mut sink,
                        chev_cx,
                        chev_cy,
                        1.2,
                        theme.text_secondary,
                    );
                } else {
                    akssora_icons::ChevronDownIcon::draw(
                        &mut sink,
                        chev_cx,
                        chev_cy,
                        1.2,
                        theme.text_secondary,
                    );
                }
                draw_section_icon(
                    &mut sink,
                    section,
                    panel_x + 28.0,
                    chev_cy,
                    theme.text_secondary,
                );
            }

            renderer.render_text(
                queue,
                fonts,
                verts,
                section.label(),
                panel_x + 40.0,
                cur_y + (sec_h - fonts.cell_h) * 0.5,
                pw - 80.0,
                theme.text_primary,
                true,
                screen_w,
                screen_h,
            );

            if !count_str.is_empty() {
                let cw = count_str.len() as f32 * fonts.cell_w;
                renderer.render_text(
                    queue,
                    fonts,
                    verts,
                    &count_str,
                    panel_x + pw - cw - 12.0,
                    cur_y + (sec_h - fonts.cell_h) * 0.5,
                    cw + 4.0,
                    theme.text_muted,
                    false,
                    screen_w,
                    screen_h,
                );
            }
        }
        cur_y += sec_h;

        if is_col {
            continue;
        }

        // Render section items (full list, scrollable)
        let items: Vec<(String, [f32; 4])> = match section {
            GitSidebarSection::Overview => {
                if let Some(ref ov) = git_ui.overview {
                    let mut list = vec![(
                        format!("HEAD {} · +{} -{}", ov.head_sha, ov.ahead, ov.behind),
                        theme.text_secondary,
                    )];
                    if !ov.last_commit_summary.is_empty() {
                        list.push((
                            format!(
                                "{} · {}",
                                ov.last_commit_author,
                                format_relative_time(ov.last_commit_time)
                            ),
                            theme.text_muted,
                        ));
                    }
                    list
                } else {
                    vec![("No Git repository".to_string(), theme.text_muted)]
                }
            }
            GitSidebarSection::Changes => {
                if let Some(ref ov) = git_ui.overview {
                    vec![
                        (
                            format!(
                                "Staged: {}  Unstaged: {}",
                                ov.staged_count, ov.unstaged_count
                            ),
                            theme.text_secondary,
                        ),
                        (
                            format!(
                                "Untracked: {}  Conflicts: {}",
                                ov.untracked_count, ov.conflict_count
                            ),
                            if ov.conflict_count > 0 {
                                theme.danger
                            } else {
                                theme.text_muted
                            },
                        ),
                    ]
                } else {
                    Vec::new()
                }
            }
            GitSidebarSection::Branches => git_ui
                .branches
                .iter()
                .map(|b| {
                    let prefix = if b.is_current { "● " } else { "  " };
                    let track = if b.ahead > 0 || b.behind > 0 {
                        format!(" ↑{} ↓{}", b.ahead, b.behind)
                    } else {
                        String::new()
                    };
                    let col = if b.is_current {
                        theme.text_primary
                    } else {
                        theme.text_secondary
                    };
                    (format!("{prefix}{}{track}", b.name), col)
                })
                .collect(),
            GitSidebarSection::Remotes => git_ui
                .remotes
                .iter()
                .map(|r| {
                    (
                        format!("{} ({})", r.name, r.fetch_url),
                        theme.text_secondary,
                    )
                })
                .collect(),
            GitSidebarSection::Tags => git_ui
                .tags
                .iter()
                .map(|t| (format!("{} · {}", t.name, t.sha), theme.text_secondary))
                .collect(),
            GitSidebarSection::Stashes => git_ui
                .stashes
                .iter()
                .map(|s| {
                    (
                        format!("{}: {}", s.ref_name, s.message),
                        theme.text_secondary,
                    )
                })
                .collect(),
            GitSidebarSection::Worktrees => git_ui
                .worktrees
                .iter()
                .map(|w| {
                    let b = w.branch.as_deref().unwrap_or("detached");
                    (
                        format!("{} [{}]", w.path.display(), b),
                        theme.text_secondary,
                    )
                })
                .collect(),
            GitSidebarSection::History => git_ui
                .history
                .iter()
                .map(|c| {
                    (
                        format!("{} {} · {}", c.short_sha, c.summary, c.author),
                        theme.text_secondary,
                    )
                })
                .collect(),
            GitSidebarSection::Contributors => git_ui
                .contributors
                .iter()
                .map(|c| {
                    (
                        format!("{} ({} commits)", c.name, c.commit_count),
                        theme.text_secondary,
                    )
                })
                .collect(),
            GitSidebarSection::Activity => git_ui
                .activity_log
                .iter()
                .map(|a| (format!("[{}] {}", a.kind, a.summary), theme.text_secondary))
                .collect(),
        };

        for (label, col) in items {
            if cur_y + row_h > viewport_y && cur_y < screen_h {
                let text = truncate_text(&label, pw - 42.0, fonts.cell_w);
                renderer.render_text(
                    queue,
                    fonts,
                    verts,
                    &text,
                    panel_x + 26.0,
                    cur_y + (row_h - fonts.cell_h) * 0.5,
                    pw - 42.0,
                    col,
                    false,
                    screen_w,
                    screen_h,
                );
            }
            cur_y += row_h;
        }
    }

    // Header rendered after scrollable list so scrolled items never bleed over it
    push_quad(
        verts,
        panel_x,
        top_offset,
        panel_x + pw,
        top_offset + hdr_h,
        solid_uv,
        solid_uv,
        theme.header_background,
        screen_w,
        screen_h,
    );

    let title = git_ui
        .overview
        .as_ref()
        .map(|o| format!("{} · {}", o.repo_name, o.branch))
        .unwrap_or_else(|| "Git Sidebar".to_string());
    renderer.render_text(
        queue,
        fonts,
        verts,
        &truncate_text(&title, pw - 40.0, fonts.cell_w),
        panel_x + 12.0,
        top_offset + (hdr_h - fonts.cell_h) * 0.5,
        pw - 44.0,
        theme.text_primary,
        true,
        screen_w,
        screen_h,
    );

    crate::render_code_review::render_vertical_scrollbar(
        verts,
        theme,
        panel_x,
        viewport_y,
        pw,
        viewport_h,
        total_content_h,
        scroll_y,
        solid_uv,
        circle_uv,
        screen_w,
        screen_h,
    );
}

// INFO: Renders the borderless interactive Commit Graph overlay modal.
#[allow(clippy::too_many_arguments)]
pub fn render_commit_graph_overlay(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    git_ui: &GitIntelligenceUi,
    ws_x: f32,
    ws_y: f32,
    ws_w: f32,
    ws_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    if !git_ui.graph_modal_open || ws_w <= 120.0 || ws_h <= 120.0 {
        return;
    }

    // Borderless full-workspace surface
    push_quad(
        verts,
        ws_x,
        ws_y,
        ws_x + ws_w,
        ws_y + ws_h,
        solid_uv,
        solid_uv,
        theme.background,
        screen_w,
        screen_h,
    );

    let hdr_h = 36.0;
    push_quad(
        verts,
        ws_x,
        ws_y,
        ws_x + ws_w,
        ws_y + hdr_h,
        solid_uv,
        solid_uv,
        theme.header_background,
        screen_w,
        screen_h,
    );

    renderer.render_text(
        queue,
        fonts,
        verts,
        "Commit Graph",
        ws_x + 16.0,
        ws_y + (hdr_h - fonts.cell_h) * 0.5,
        200.0,
        theme.text_primary,
        true,
        screen_w,
        screen_h,
    );

    let rows = git_ui.filtered_graph_rows();
    let row_h = 28.0;
    let list_y = ws_y + hdr_h + 6.0;
    let lane_step = 14.0;

    for (idx, grow) in rows.iter().enumerate() {
        let ry = list_y + idx as f32 * row_h - git_ui.graph_scroll_y;
        if ry + row_h < list_y || ry > ws_y + ws_h {
            continue;
        }

        if git_ui.selected_graph_idx == Some(idx) {
            push_rounded_rect(
                verts,
                ws_x + 8.0,
                ry + 1.0,
                ws_x + ws_w - 8.0,
                ry + row_h - 1.0,
                4.0,
                circle_uv,
                solid_uv,
                theme.session_selected_background,
                screen_w,
                screen_h,
            );
        }

        let cy = ry + row_h * 0.5;
        let graph_x0 = ws_x + 24.0;

        // Draw passing lanes
        for &pl in &grow.passing_lanes {
            let lx = graph_x0 + pl as f32 * lane_step;
            let lcol = LANE_COLORS[pl % LANE_COLORS.len()];
            push_line(
                verts,
                lx,
                ry,
                lx,
                ry + row_h,
                1.5,
                solid_uv,
                lcol,
                screen_w,
                screen_h,
            );
        }

        // Draw commit-to-parent connections
        let cx = graph_x0 + grow.lane as f32 * lane_step;
        let node_col = LANE_COLORS[grow.lane % LANE_COLORS.len()];
        for &pl in &grow.parent_lanes {
            let px = graph_x0 + pl as f32 * lane_step;
            push_line(
                verts,
                cx,
                cy,
                px,
                ry + row_h,
                1.5,
                solid_uv,
                node_col,
                screen_w,
                screen_h,
            );
        }

        // Draw commit node
        let r = if grow.is_head { 4.5 } else { 3.5 };
        push_rounded_rect(
            verts,
            cx - r,
            cy - r,
            cx + r,
            cy + r,
            r,
            circle_uv,
            solid_uv,
            node_col,
            screen_w,
            screen_h,
        );

        let text_x = graph_x0 + grow.max_lanes.max(2) as f32 * lane_step + 14.0;
        let meta = format!(
            "{}  {}  ·  {}  ·  {}",
            grow.commit.short_sha,
            grow.commit.summary,
            grow.commit.author,
            format_relative_time(grow.commit.timestamp)
        );
        let max_w = (ws_x + ws_w - text_x - 16.0).max(20.0);
        renderer.render_text(
            queue,
            fonts,
            verts,
            &truncate_text(&meta, max_w, fonts.cell_w),
            text_x,
            ry + (row_h - fonts.cell_h) * 0.5,
            max_w,
            if grow.is_head {
                theme.text_primary
            } else {
                theme.text_secondary
            },
            grow.is_head,
            screen_w,
            screen_h,
        );
    }
}

fn draw_section_icon<S: akssora_icons::IconSink>(
    sink: &mut S,
    section: GitSidebarSection,
    cx: f32,
    cy: f32,
    color: [f32; 4],
) {
    match section {
        GitSidebarSection::Overview | GitSidebarSection::Branches => {
            akssora_icons::GitBranchIcon::draw(sink, cx - 5.0, cy - 5.0, 1.1, color);
        }
        GitSidebarSection::Changes => {
            akssora_icons::GitMergeIcon::draw(sink, cx, cy, 11.0, color);
        }
        GitSidebarSection::Remotes => {
            akssora_icons::GitRemoteIcon::draw(sink, cx, cy, 11.0, color);
        }
        GitSidebarSection::Tags => {
            akssora_icons::GitTagIcon::draw(sink, cx, cy, 11.0, color);
        }
        GitSidebarSection::Stashes => {
            akssora_icons::GitStashIcon::draw(sink, cx, cy, 11.0, color);
        }
        GitSidebarSection::Worktrees => {
            akssora_icons::GitWorktreeIcon::draw(sink, cx, cy, 11.0, color);
        }
        GitSidebarSection::History | GitSidebarSection::Activity => {
            akssora_icons::GitHistoryIcon::draw(sink, cx, cy, 11.0, color);
        }
        GitSidebarSection::Contributors => {
            akssora_icons::GitContributorIcon::draw(sink, cx, cy, 11.0, color);
        }
    }
}

fn truncate_text(text: &str, max_w: f32, cell_w: f32) -> String {
    let limit = (max_w / cell_w.max(1.0)).floor() as usize;
    if text.chars().count() > limit && limit > 3 {
        let s: String = text.chars().take(limit - 3).collect();
        format!("{s}...")
    } else {
        text.to_string()
    }
}

// INFO: Renders inline current-line blame, optional full-file blame/heatmap, and CodeLens header in the editor.
#[allow(clippy::too_many_arguments)]
pub fn render_editor_blame_annotations(
    renderer: &mut GlyphRenderer,
    queue: &wgpu::Queue,
    fonts: &FontManager,
    theme: &Theme,
    blame: &akssora_git::FileBlame,
    cfg: &akssora_terminal_config::GitIntelligenceConfig,
    cursor_row: usize,
    scroll_row: usize,
    visible_rows: usize,
    line_len_fn: impl Fn(usize) -> usize,
    text_x: f32,
    src_y: f32,
    src_w: f32,
    line_h: f32,
    verts: &mut Vec<GlyphVertex>,
    solid_uv: [f32; 2],
    screen_w: f32,
    screen_h: f32,
) {
    let alpha = cfg.annotation_opacity.clamp(0.15, 0.95);
    let muted_col = [
        theme.text_muted[0],
        theme.text_muted[1],
        theme.text_muted[2],
        alpha,
    ];

    // 1. Optional Git Heatmap gutter/line tint
    if cfg.heatmap_enabled {
        for vrow in 0..visible_rows {
            let line_idx = scroll_row + vrow;
            if line_idx >= blame.lines.len() {
                break;
            }
            let intensity = blame.heatmap_intensity(line_idx);
            let y0 = src_y + vrow as f32 * line_h;
            let heat_col = [
                theme.accent[0],
                theme.accent[1],
                theme.accent[2],
                intensity * 0.14 * alpha,
            ];
            push_quad(
                verts,
                text_x - 6.0,
                y0,
                text_x - 3.0,
                y0 + line_h,
                solid_uv,
                solid_uv,
                heat_col,
                screen_w,
                screen_h,
            );
        }
    }

    // 2. Full-file or current-line inline blame
    for vrow in 0..visible_rows {
        let line_idx = scroll_row + vrow;
        let show_line = cfg.full_file_blame || (cfg.current_line_blame && line_idx == cursor_row);
        if !show_line {
            continue;
        }
        let Some(entry) = blame.line(line_idx) else {
            continue;
        };
        let line_chars = line_len_fn(line_idx);
        let ann_x = text_x + (line_chars as f32 + 4.0) * fonts.cell_w;
        let max_w = (text_x + src_w - ann_x - 16.0).max(0.0);
        if max_w < 60.0 {
            continue;
        }
        let text = if entry.is_uncommitted {
            "You, Uncommitted changes".to_string()
        } else {
            format!(
                "{}, {} · {} ({})",
                entry.author,
                format_relative_time(entry.timestamp),
                entry.summary,
                entry.short_sha
            )
        };
        let y0 = src_y + vrow as f32 * line_h + (line_h - fonts.cell_h) * 0.5;
        renderer.render_text(
            queue,
            fonts,
            verts,
            &truncate_text(&text, max_w, fonts.cell_w),
            ann_x,
            y0,
            max_w,
            muted_col,
            false,
            screen_w,
            screen_h,
        );
    }

    // 3. CodeLens summary on top-right when enabled
    if cfg.codelens_enabled
        && let Some(latest) = blame.latest_commit()
    {
        let contributors = blame.unique_authors.len();
        let lens = format!(
            "{} · {} · {} ({} contributor{})",
            latest.author,
            format_relative_time(latest.timestamp),
            latest.summary,
            contributors,
            if contributors == 1 { "" } else { "s" }
        );
        let max_w = (src_w * 0.45).max(80.0);
        let truncated = truncate_text(&lens, max_w, fonts.cell_w);
        let lw = truncated.len() as f32 * fonts.cell_w;
        let lx = (text_x + src_w - lw - 16.0).max(text_x);
        renderer.render_text(
            queue,
            fonts,
            verts,
            &truncated,
            lx,
            src_y + 2.0,
            max_w,
            muted_col,
            false,
            screen_w,
            screen_h,
        );
    }
}
