use egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CanvasBackground {
    #[default]
    Transparent,
    Whiteboard,
    Blackboard,
}

impl CanvasBackground {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Transparent => "Desktop",
            Self::Whiteboard => "Whiteboard",
            Self::Blackboard => "Blackboard",
        }
    }

    pub fn color(&self) -> Option<Color32> {
        match self {
            Self::Transparent => None,
            Self::Whiteboard => Some(Color32::from_rgb(252, 252, 254)), // Matte off-white
            Self::Blackboard => Some(Color32::from_rgb(20, 21, 28)),    // Deep matte chalkboard
        }
    }
}

/// Geometric background pattern types for Whiteboard and Blackboard surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BgPatternType {
    None,
    #[default]
    DotsGrid,
    GraphPaper,
    GraphPaperDashed,
    CrossPlus,
    DiamondGrid,
    DiagonalLines,
    HorizontalLines,
    CarbonFiber,
    Crosshatch,
    PolkaHalftone,
    Honeycomb,
}

impl BgPatternType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::None => "None",
            Self::DotsGrid => "Dots Grid",
            Self::GraphPaper => "Graph Paper",
            Self::GraphPaperDashed => "Graph Paper Dashed",
            Self::CrossPlus => "Cross Plus",
            Self::DiamondGrid => "Diamond Grid",
            Self::DiagonalLines => "Diagonal Lines",
            Self::HorizontalLines => "Horizontal Lines",
            Self::CarbonFiber => "Carbon Fiber",
            Self::Crosshatch => "Crosshatch",
            Self::PolkaHalftone => "Polka Halftone",
            Self::Honeycomb => "Honeycomb",
        }
    }

    pub const ALL: [BgPatternType; 12] = [
        Self::None,
        Self::DotsGrid,
        Self::GraphPaper,
        Self::GraphPaperDashed,
        Self::CrossPlus,
        Self::DiamondGrid,
        Self::DiagonalLines,
        Self::HorizontalLines,
        Self::CarbonFiber,
        Self::Crosshatch,
        Self::PolkaHalftone,
        Self::Honeycomb,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bg_pattern_default_is_dots_grid() {
        assert_eq!(BgPatternType::default(), BgPatternType::DotsGrid);
        assert_eq!(BgPatternType::DotsGrid.label(), "Dots Grid");
    }

    #[test]
    fn test_bg_pattern_labels() {
        for pattern in BgPatternType::ALL {
            assert!(!pattern.label().is_empty());
        }
    }

    #[test]
    fn test_bg_pattern_serde() {
        for pattern in BgPatternType::ALL {
            let json = serde_json::to_string(&pattern).unwrap();
            let parsed: BgPatternType = serde_json::from_str(&json).unwrap();
            assert_eq!(pattern, parsed);
        }
    }
}
