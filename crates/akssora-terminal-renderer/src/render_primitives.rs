use akssora_terminal_ui::{SurfaceSpec, TactileButtonStyle};

use crate::quad::push_rounded_rect;
use crate::vertex::GlyphVertex;

// INFO: Renders a borderless Akssora UI surface using pure background-color hierarchy.
#[allow(clippy::too_many_arguments)]
pub fn render_surface(
    verts: &mut Vec<GlyphVertex>,
    spec: &SurfaceSpec,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    push_rounded_rect(
        verts,
        spec.x,
        spec.y,
        spec.x + spec.w,
        spec.y + spec.h,
        spec.radius,
        circle_uv,
        solid_uv,
        spec.role.background(),
        screen_w,
        screen_h,
    );
}

// INFO: Renders a borderless tactile Akssora UI button using surface-color contrast.
#[allow(clippy::too_many_arguments)]
pub fn render_tactile_button(
    verts: &mut Vec<GlyphVertex>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    style: &TactileButtonStyle,
    solid_uv: [f32; 2],
    circle_uv: [[f32; 2]; 2],
    screen_w: f32,
    screen_h: f32,
) {
    push_rounded_rect(
        verts,
        x,
        y,
        x + w,
        y + h,
        style.radius,
        circle_uv,
        solid_uv,
        style.bg,
        screen_w,
        screen_h,
    );
}

// INFO: Borderless no-op hairline divider preserved for API compatibility.
#[allow(clippy::too_many_arguments)]
pub fn render_hairline_h(
    _verts: &mut Vec<GlyphVertex>,
    _x0: f32,
    _y: f32,
    _x1: f32,
    _color: Option<[f32; 4]>,
    _solid_uv: [f32; 2],
    _screen_w: f32,
    _screen_h: f32,
) {
}
