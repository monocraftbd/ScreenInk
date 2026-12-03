pub mod geometry;
pub mod laser;
pub mod patterns;
pub mod selection;
pub mod shapes;
pub mod stroke;
pub mod text;

pub use geometry::{catmull_rom_spline, dist_to_segment, dist_to_segment_sq, simplify_points};
pub use laser::{
    calculate_alpha, calculate_alpha_with_lifetime, render_spotlight, CursorSpotlight, LaserPoint,
    LaserStroke, LaserTrail, TRAIL_LIFETIME,
};
pub use patterns::*;
pub use selection::{compute_resized_box, render_marquee, ResizeHandle, SelectionBox};
pub use shapes::{ShapeKind, ShapeObject};
pub use stroke::Stroke;
pub use text::{CanvasTextEditOutcome, CanvasTextEditor, TextObject};
