use crate::state::ActiveTool;
use egui::Color32;

/// Orientation of the floating toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ToolbarOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ToolbarOrientation {
    #[inline]
    pub fn is_vertical(&self) -> bool {
        matches!(self, Self::Vertical)
    }

    #[inline]
    pub fn is_horizontal(&self) -> bool {
        matches!(self, Self::Horizontal)
    }

    pub fn toggle(&mut self) {
        *self = match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        };
    }
}



fn default_border_visible() -> bool {
    true
}

fn default_rounding() -> f32 {
    16.0
}

fn default_opacity() -> u8 {
    255
}

/// Identifies which sub-tool popover menu is currently open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ToolbarPopoverSlot {
    Drawing,
    Shape,
    StrokeWidth,
    Color,
    CanvasBackground,
    Screenshot,
}

impl ToolbarPopoverSlot {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Drawing => "Drawing Tools",
            Self::Shape => "Shape Tools",
            Self::StrokeWidth => "Stroke Width",
            Self::Color => "Colors",
            Self::CanvasBackground => "Canvas Background",
            Self::Screenshot => "Screenshot",
        }
    }
}

/// Persistent and runtime state of the floating toolbar.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolbarState {
    /// Collapsed into brand circle badge when true.
    pub minimized: bool,
    /// Orientation of the toolbar layout (Horizontal or Vertical).
    pub orientation: ToolbarOrientation,
    /// Dynamic accent color used for glow, outlines, and active tool indicators.
    pub theme_accent: Color32,
    /// Last chosen drawing sub-tool (Pen, Highlighter, Laser, Text).
    pub active_drawing_slot: ActiveTool,
    /// Last chosen shape sub-tool (Rectangle, Circle, Line, Arrow).
    pub active_shape_slot: ActiveTool,
    /// Currently active popover menu slot, if any.
    pub open_popover: Option<ToolbarPopoverSlot>,
    /// Slot morphing engine managing dynamic slot icons and sub-tool state.
    #[serde(default)]
    pub morph_engine: crate::ui::popovers::SlotMorphEngine,
    /// Whether the accent border is shown.
    #[serde(default = "default_border_visible")]
    pub border_visible: bool,
    /// Corner rounding of the toolbar frame (0.0 to 28.0).
    #[serde(default = "default_rounding")]
    pub rounding: f32,
    /// Opacity/alpha of the toolbar background fill (0 to 255).
    #[serde(default = "default_opacity")]
    pub opacity: u8,
    /// Simulated frosted glass blur amount (0.0 to 20.0).
    #[serde(default)]
    pub blur_amount: f32,
    /// Smooth minimize/expand animation tracker.
    #[serde(default)]
    pub animator: crate::ui::animation::ToolbarAnimator,
}

impl Default for ToolbarState {
    fn default() -> Self {
        Self {
            minimized: false,
            orientation: ToolbarOrientation::Horizontal,
            theme_accent: Color32::from_rgb(76, 217, 100),
            active_drawing_slot: ActiveTool::Pen,
            active_shape_slot: ActiveTool::Rectangle,
            open_popover: None,
            morph_engine: crate::ui::popovers::SlotMorphEngine::default(),
            border_visible: true,
            rounding: 16.0,
            opacity: 255,
            blur_amount: 0.0,
            animator: crate::ui::animation::ToolbarAnimator::default(),
        }
    }
}

impl ToolbarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle_minimized(&mut self) {
        self.minimized = !self.minimized;
        self.animator.set_target_expanded(!self.minimized);
        if self.minimized {
            self.open_popover = None;
        }
    }

    pub fn toggle_orientation(&mut self) {
        self.orientation.toggle();
    }

    pub fn is_minimized(&self) -> bool {
        self.minimized
    }

    pub fn is_vertical(&self) -> bool {
        self.orientation.is_vertical()
    }

    pub fn is_horizontal(&self) -> bool {
        self.orientation.is_horizontal()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toolbar_state_defaults() {
        let state = ToolbarState::default();
        assert!(state.border_visible);
        assert_eq!(state.rounding, 16.0);
        assert_eq!(state.opacity, 255);
        assert_eq!(state.blur_amount, 0.0);
    }

    #[test]
    fn test_toolbar_state_serde_defaults() {
        let json = r#"{
            "minimized": false,
            "orientation": "Horizontal",
            "theme_accent": [76, 217, 100, 255],
            "active_drawing_slot": "Pen",
            "active_shape_slot": "Rectangle",
            "open_popover": null
        }"#;

        let state: ToolbarState = serde_json::from_str(json).expect("Should deserialize legacy toolbar state");
        assert!(state.border_visible);
        assert_eq!(state.rounding, 16.0);
        assert_eq!(state.opacity, 255);
        assert_eq!(state.blur_amount, 0.0);
    }
}

