#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractionMode {
    /// Pointer events are captured for drawing annotations.
    Draw,
    /// Pointer events select and transform existing objects.
    Select,
    /// Clicks pass through annotations directly into underlying applications.
    PassThrough,
}

impl InteractionMode {
    #[allow(dead_code)]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draw => "Draw",
            Self::Select => "Select",
            Self::PassThrough => "Pass-Through",
        }
    }
}
