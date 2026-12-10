use crate::color::rgb;

// INFO: Centralized Akssora UI design tokens (Void & Obsidian surfaces, Orthogonal Silk & Edge geometry, typography, spacing, and spring motion).
pub struct DesignTokens;

impl DesignTokens {
    // --- Void & Obsidian Surfaces (linear RGBA) ---
    pub const VOID_BG: [f32; 4] = rgb(0, 0, 0);
    pub const VOID_WELL: [f32; 4] = rgb(1, 1, 1);
    pub const OBSIDIAN_SURFACE: [f32; 4] = rgb(2, 2, 2);
    pub const OBSIDIAN_ELEVATED: [f32; 4] = rgb(4, 4, 4);
    pub const OBSIDIAN_CONTROL: [f32; 4] = rgb(5, 5, 5);
    pub const OBSIDIAN_HOVER: [f32; 4] = rgb(14, 14, 16);
    pub const OBSIDIAN_ACTIVE: [f32; 4] = rgb(22, 22, 26);

    // --- Orthogonal Edge & Silk Borders ---
    pub const EDGE_SUBTLE: [f32; 4] = [0.06, 0.06, 0.07, 1.0];
    pub const EDGE_CRISP: [f32; 4] = [0.14, 0.14, 0.16, 1.0];
    pub const EDGE_FOCUSED: [f32; 4] = [0.35, 0.35, 0.40, 1.0];
    pub const HAIRLINE_PX: f32 = 1.0;

    // --- Radii (Orthogonal Silk & Edge) ---
    pub const RADIUS_NONE: f32 = 0.0;
    pub const RADIUS_EDGE: f32 = 3.0;
    pub const RADIUS_SILK: f32 = 4.0;
    pub const RADIUS_MODAL: f32 = 6.0;

    // --- Spacing Grid (4px base unit) ---
    pub const SPACE_1: f32 = 4.0;
    pub const SPACE_2: f32 = 8.0;
    pub const SPACE_3: f32 = 12.0;
    pub const SPACE_4: f32 = 16.0;
    pub const SPACE_5: f32 = 20.0;
    pub const SPACE_6: f32 = 24.0;

    // --- Typography Scale ---
    pub const FONT_BODY: f32 = 14.0;
    pub const FONT_PALETTE: f32 = 12.0;
    pub const FONT_CAPTION: f32 = 11.0;

    // --- Spring Physics (stiffness, damping) ---
    pub const SPRING_TACTILE_STIFFNESS: f32 = 420.0;
    pub const SPRING_TACTILE_DAMPING: f32 = 30.0;
    pub const SPRING_PANEL_STIFFNESS: f32 = 320.0;
    pub const SPRING_PANEL_DAMPING: f32 = 28.0;
}

// INFO: Unified component interaction state used across buttons, tabs, rows, and inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InteractionState {
    #[default]
    Normal,
    Hovered,
    Active,
    Focused,
    Selected,
    Disabled,
}

// INFO: Surface hierarchy from Akssora UI (Void base vs Obsidian elevated planes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceRole {
    #[default]
    Void,
    Obsidian,
    ObsidianElevated,
    ObsidianControl,
}

impl SurfaceRole {
    pub fn background(self) -> [f32; 4] {
        match self {
            Self::Void => DesignTokens::VOID_BG,
            Self::Obsidian => DesignTokens::OBSIDIAN_SURFACE,
            Self::ObsidianElevated => DesignTokens::OBSIDIAN_ELEVATED,
            Self::ObsidianControl => DesignTokens::OBSIDIAN_CONTROL,
        }
    }

    pub fn border(self) -> [f32; 4] {
        match self {
            Self::Void => DesignTokens::EDGE_SUBTLE,
            Self::Obsidian | Self::ObsidianElevated => DesignTokens::EDGE_SUBTLE,
            Self::ObsidianControl => DesignTokens::EDGE_CRISP,
        }
    }
}
