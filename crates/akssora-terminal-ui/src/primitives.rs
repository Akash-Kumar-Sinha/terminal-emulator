use akssora_terminal_config::{DesignTokens, InteractionState, SurfaceRole};

// INFO: 2D geometry and colored rectangular primitives for window chrome and decorations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromeRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [f32; 4],
}

// INFO: Styled text element specification for window titlebar labels.
#[derive(Clone, Debug, PartialEq)]
pub struct ChromeText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: [f32; 4],
    pub bold: bool,
}

// INFO: Reusable Void/Obsidian surface geometry descriptor with Orthogonal Edge border styling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceSpec {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub radius: f32,
    pub role: SurfaceRole,
    pub border_width: f32,
}

impl SurfaceSpec {
    pub fn obsidian_modal(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            radius: DesignTokens::RADIUS_MODAL,
            role: SurfaceRole::Obsidian,
            border_width: DesignTokens::HAIRLINE_PX,
        }
    }

    pub fn obsidian_control(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            radius: DesignTokens::RADIUS_SILK,
            role: SurfaceRole::ObsidianControl,
            border_width: DesignTokens::HAIRLINE_PX,
        }
    }
}

// INFO: Tactile button state resolver mapping InteractionState to Akssora UI surface colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TactileButtonStyle {
    pub bg: [f32; 4],
    pub border: [f32; 4],
    pub radius: f32,
}

impl TactileButtonStyle {
    pub fn resolve(state: InteractionState, accent: [f32; 4]) -> Self {
        match state {
            InteractionState::Normal => Self {
                bg: DesignTokens::OBSIDIAN_CONTROL,
                border: DesignTokens::EDGE_SUBTLE,
                radius: DesignTokens::RADIUS_EDGE,
            },
            InteractionState::Hovered => Self {
                bg: DesignTokens::OBSIDIAN_HOVER,
                border: DesignTokens::EDGE_CRISP,
                radius: DesignTokens::RADIUS_EDGE,
            },
            InteractionState::Active => Self {
                bg: DesignTokens::OBSIDIAN_ACTIVE,
                border: DesignTokens::EDGE_FOCUSED,
                radius: DesignTokens::RADIUS_EDGE,
            },
            InteractionState::Focused => Self {
                bg: DesignTokens::OBSIDIAN_CONTROL,
                border: accent,
                radius: DesignTokens::RADIUS_EDGE,
            },
            InteractionState::Selected => Self {
                bg: DesignTokens::OBSIDIAN_ACTIVE,
                border: accent,
                radius: DesignTokens::RADIUS_EDGE,
            },
            InteractionState::Disabled => Self {
                bg: DesignTokens::VOID_WELL,
                border: DesignTokens::EDGE_SUBTLE,
                radius: DesignTokens::RADIUS_EDGE,
            },
        }
    }
}
