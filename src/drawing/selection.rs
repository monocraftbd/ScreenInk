use egui::{Color32, CursorIcon, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeHandle {
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
}

impl ResizeHandle {
    pub fn cursor_icon(&self) -> CursorIcon {
        match self {
            Self::TopLeft | Self::BottomRight => CursorIcon::ResizeNwSe,
            Self::TopRight | Self::BottomLeft => CursorIcon::ResizeNeSw,
            Self::Top | Self::Bottom => CursorIcon::ResizeVertical,
            Self::Left | Self::Right => CursorIcon::ResizeHorizontal,
        }
    }
}

pub struct SelectionBox {
    pub bbox: Rect,
}

impl SelectionBox {
    pub fn from_rect(bbox: Rect) -> Self {
        Self { bbox }
    }

    pub fn handle_positions(&self) -> [(ResizeHandle, Pos2); 8] {
        let b = self.bbox;
        [
            (ResizeHandle::TopLeft, b.left_top()),
            (ResizeHandle::Top, Pos2::new(b.center().x, b.top())),
            (ResizeHandle::TopRight, b.right_top()),
            (ResizeHandle::Right, Pos2::new(b.right(), b.center().y)),
            (ResizeHandle::BottomRight, b.right_bottom()),
            (ResizeHandle::Bottom, Pos2::new(b.center().x, b.bottom())),
            (ResizeHandle::BottomLeft, b.left_bottom()),
            (ResizeHandle::Left, Pos2::new(b.left(), b.center().y)),
        ]
    }

    /// Tests if a pointer position is over any of the 8 resize handles.
    pub fn hit_test_handle(&self, pos: Pos2, radius: f32) -> Option<ResizeHandle> {
        let r_sq = radius * radius;
        for (handle, h_pos) in self.handle_positions() {
            if h_pos.distance_sq(pos) <= r_sq {
                return Some(handle);
            }
        }
        None
    }

    /// Renders the Excalidraw-style selection rectangle and 8 handles.
    pub fn render(&self, painter: &Painter) {
        if !self.bbox.is_positive() {
            return;
        }

        let border_stroke = Stroke::new(1.5_f32, Color32::from_rgb(0, 212, 255));
        painter.rect_stroke(self.bbox, 0.0, border_stroke);

        let handle_size = 7.5_f32;
        let inner_color = Color32::WHITE;
        let handle_border = Stroke::new(1.0_f32, Color32::from_rgb(0, 180, 220));

        for (_handle, h_pos) in self.handle_positions() {
            let h_rect = Rect::from_center_size(h_pos, Vec2::splat(handle_size));
            painter.rect_filled(h_rect, 1.0_f32, inner_color);
            painter.rect_stroke(h_rect, 1.0_f32, handle_border);
        }
    }
}

/// Renders a translucent marquee selection box while dragging.
pub fn render_marquee(painter: &Painter, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    let fill = Color32::from_rgba_unmultiplied(0, 180, 240, 28);
    let border = Stroke::new(1.0_f32, Color32::from_rgb(0, 212, 255));
    painter.rect_filled(rect, 2.0_f32, fill);
    painter.rect_stroke(rect, 2.0_f32, border);
}

/// Computes the new bounding box given a resize handle and current pointer position.
pub fn compute_resized_box(orig: Rect, handle: ResizeHandle, mouse_pos: Pos2) -> Rect {
    let mut min = orig.min;
    let mut max = orig.max;

    match handle {
        ResizeHandle::TopLeft => {
            min.x = mouse_pos.x.min(max.x - 5.0);
            min.y = mouse_pos.y.min(max.y - 5.0);
        }
        ResizeHandle::Top => {
            min.y = mouse_pos.y.min(max.y - 5.0);
        }
        ResizeHandle::TopRight => {
            max.x = mouse_pos.x.max(min.x + 5.0);
            min.y = mouse_pos.y.min(max.y - 5.0);
        }
        ResizeHandle::Right => {
            max.x = mouse_pos.x.max(min.x + 5.0);
        }
        ResizeHandle::BottomRight => {
            max.x = mouse_pos.x.max(min.x + 5.0);
            max.y = mouse_pos.y.max(min.y + 5.0);
        }
        ResizeHandle::Bottom => {
            max.y = mouse_pos.y.max(min.y + 5.0);
        }
        ResizeHandle::BottomLeft => {
            min.x = mouse_pos.x.min(max.x - 5.0);
            max.y = mouse_pos.y.max(min.y + 5.0);
        }
        ResizeHandle::Left => {
            min.x = mouse_pos.x.min(max.x - 5.0);
        }
    }

    Rect::from_min_max(min, max)
}
