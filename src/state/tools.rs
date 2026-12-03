use egui_material_icons::icons::{
    ICON_ARROW_RIGHT_ALT, ICON_AUTO_AWESOME, ICON_CHECK_BOX_OUTLINE_BLANK,
    ICON_DELETE, ICON_DRAW, ICON_HIGHLIGHT, ICON_HORIZONTAL_RULE,
    ICON_RADIO_BUTTON_UNCHECKED, ICON_TITLE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ActiveTool {
    Pen,
    Highlighter,
    Eraser,
    Line,
    Arrow,
    Rectangle,
    Circle,
    Text,
    Laser,
}

impl ActiveTool {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Pen => "Pen",
            Self::Highlighter => "Highlighter",
            Self::Eraser => "Eraser",
            Self::Line => "Line",
            Self::Arrow => "Arrow",
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Text => "Text",
            Self::Laser => "Laser Pointer",
        }
    }

    pub fn shortcut_key(&self) -> &'static str {
        match self {
            Self::Pen => "P",
            Self::Highlighter => "H",
            Self::Eraser => "E",
            Self::Line => "L",
            Self::Arrow => "A",
            Self::Rectangle => "R",
            Self::Circle => "C",
            Self::Text => "T",
            Self::Laser => "K",
        }
    }

    pub fn is_drawing_tool(&self) -> bool {
        matches!(self, Self::Pen | Self::Highlighter | Self::Text)
    }

    pub fn is_shape_tool(&self) -> bool {
        matches!(
            self,
            Self::Line | Self::Arrow | Self::Rectangle | Self::Circle
        )
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Pen => ICON_DRAW,
            Self::Highlighter => ICON_HIGHLIGHT,
            Self::Text => ICON_TITLE,
            Self::Line => ICON_HORIZONTAL_RULE,
            Self::Arrow => ICON_ARROW_RIGHT_ALT,
            Self::Rectangle => ICON_CHECK_BOX_OUTLINE_BLANK,
            Self::Circle => ICON_RADIO_BUTTON_UNCHECKED,
            Self::Eraser => ICON_DELETE,
            Self::Laser => ICON_AUTO_AWESOME,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_drawing_tool() {
        assert!(ActiveTool::Pen.is_drawing_tool());
        assert!(ActiveTool::Highlighter.is_drawing_tool());
        assert!(ActiveTool::Text.is_drawing_tool());
        assert!(!ActiveTool::Eraser.is_drawing_tool());
        assert!(!ActiveTool::Line.is_drawing_tool());
        assert!(!ActiveTool::Arrow.is_drawing_tool());
        assert!(!ActiveTool::Rectangle.is_drawing_tool());
        assert!(!ActiveTool::Circle.is_drawing_tool());
        assert!(!ActiveTool::Laser.is_drawing_tool());
    }

    #[test]
    fn test_is_shape_tool() {
        assert!(ActiveTool::Line.is_shape_tool());
        assert!(ActiveTool::Arrow.is_shape_tool());
        assert!(ActiveTool::Rectangle.is_shape_tool());
        assert!(ActiveTool::Circle.is_shape_tool());
        assert!(!ActiveTool::Pen.is_shape_tool());
        assert!(!ActiveTool::Highlighter.is_shape_tool());
        assert!(!ActiveTool::Eraser.is_shape_tool());
        assert!(!ActiveTool::Text.is_shape_tool());
        assert!(!ActiveTool::Laser.is_shape_tool());
    }

    #[test]
    fn test_tool_icons() {
        assert_eq!(ActiveTool::Pen.icon(), ICON_DRAW);
        assert_eq!(ActiveTool::Highlighter.icon(), ICON_HIGHLIGHT);
        assert_eq!(ActiveTool::Text.icon(), ICON_TITLE);
        assert_eq!(ActiveTool::Line.icon(), ICON_HORIZONTAL_RULE);
        assert_eq!(ActiveTool::Arrow.icon(), ICON_ARROW_RIGHT_ALT);
        assert_eq!(ActiveTool::Rectangle.icon(), ICON_CHECK_BOX_OUTLINE_BLANK);
        assert_eq!(ActiveTool::Circle.icon(), ICON_RADIO_BUTTON_UNCHECKED);
        assert_eq!(ActiveTool::Eraser.icon(), ICON_DELETE);
        assert_eq!(ActiveTool::Laser.icon(), ICON_AUTO_AWESOME);
    }

    #[test]
    fn test_tool_names_and_shortcuts() {
        assert_eq!(ActiveTool::Pen.name(), "Pen");
        assert_eq!(ActiveTool::Pen.shortcut_key(), "P");
        assert_eq!(ActiveTool::Highlighter.name(), "Highlighter");
        assert_eq!(ActiveTool::Highlighter.shortcut_key(), "H");
        assert_eq!(ActiveTool::Text.name(), "Text");
        assert_eq!(ActiveTool::Text.shortcut_key(), "T");
        assert_eq!(ActiveTool::Line.name(), "Line");
        assert_eq!(ActiveTool::Line.shortcut_key(), "L");
        assert_eq!(ActiveTool::Rectangle.name(), "Rectangle");
        assert_eq!(ActiveTool::Rectangle.shortcut_key(), "R");
        assert_eq!(ActiveTool::Circle.name(), "Circle");
        assert_eq!(ActiveTool::Circle.shortcut_key(), "C");
        assert_eq!(ActiveTool::Arrow.name(), "Arrow");
        assert_eq!(ActiveTool::Arrow.shortcut_key(), "A");
    }
}
