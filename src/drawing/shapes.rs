use egui::{Color32, Pos2, Rect, Stroke as EguiStroke, Vec2};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use super::geometry::dist_to_segment;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeKind {
    Line,
    Arrow,
    Rectangle,
    Ellipse,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShapeObject {
    pub id: Uuid,
    pub kind: ShapeKind,
    pub start: Pos2,
    pub end: Pos2,
    pub stroke_color: Color32,
    pub stroke_width: f32,
    pub fill_color: Option<Color32>,
}

impl ShapeObject {
    pub fn new(kind: ShapeKind, start: Pos2, end: Pos2, stroke_color: Color32, stroke_width: f32) -> Self {
        Self {
            id: Uuid::new_v4(),
            kind,
            start,
            end,
            stroke_color,
            stroke_width,
            fill_color: None,
        }
    }

    pub fn bounding_box(&self) -> Rect {
        let base = Rect::from_two_pos(self.start, self.end);
        let extra = match self.kind {
            ShapeKind::Arrow => (self.stroke_width * 4.0).max(18.0),
            _ => self.stroke_width * 0.5 + 4.0,
        };
        base.expand(extra)
    }

    pub fn translate(&mut self, delta: Vec2) {
        self.start += delta;
        self.end += delta;
    }

    pub fn hit_test(&self, pos: Pos2, tolerance: f32) -> bool {
        let tol = (self.stroke_width * 0.5 + tolerance).max(6.0);
        let bbox = self.bounding_box().expand(tolerance);
        if !bbox.contains(pos) {
            return false;
        }

        match self.kind {
            ShapeKind::Line => dist_to_segment(pos, self.start, self.end) <= tol,
            ShapeKind::Arrow => {
                if dist_to_segment(pos, self.start, self.end) <= tol {
                    return true;
                }
                // Also check near the arrowhead
                pos.distance(self.end) <= (self.stroke_width * 4.0).max(20.0)
            }
            ShapeKind::Rectangle => {
                let rect = Rect::from_two_pos(self.start, self.end);
                if let Some(_fill) = self.fill_color {
                    if rect.contains(pos) {
                        return true;
                    }
                }
                // Check 4 edges
                let top = dist_to_segment(pos, rect.left_top(), rect.right_top()) <= tol;
                let bottom = dist_to_segment(pos, rect.left_bottom(), rect.right_bottom()) <= tol;
                let left = dist_to_segment(pos, rect.left_top(), rect.left_bottom()) <= tol;
                let right = dist_to_segment(pos, rect.right_top(), rect.right_bottom()) <= tol;
                top || bottom || left || right
            }
            ShapeKind::Ellipse => {
                let rect = Rect::from_two_pos(self.start, self.end);
                let center = rect.center();
                let rx = (rect.width() * 0.5).max(1.0);
                let ry = (rect.height() * 0.5).max(1.0);
                let dx = (pos.x - center.x) / rx;
                let dy = (pos.y - center.y) / ry;
                let normalized_dist = (dx * dx + dy * dy).sqrt();

                if self.fill_color.is_some() && normalized_dist <= 1.0 {
                    return true;
                }
                // Perimeter band within tolerance
                let tol_norm = tol / rx.min(ry);
                (normalized_dist - 1.0).abs() <= tol_norm
            }
        }
    }

    pub fn render(&self, painter: &egui::Painter) {
        let stroke = EguiStroke::new(self.stroke_width, self.stroke_color);

        match self.kind {
            ShapeKind::Line => {
                painter.line_segment([self.start, self.end], stroke);
            }
            ShapeKind::Arrow => {
                painter.line_segment([self.start, self.end], stroke);

                // Compute sharp vector arrowhead
                let diff = self.end - self.start;
                let length = diff.length();
                if length > 2.0 {
                    let dir = diff / length;
                    let normal = Vec2::new(-dir.y, dir.x);
                    let head_len = (self.stroke_width * 3.5).clamp(12.0, 36.0);
                    let head_width = head_len * 0.5;

                    let base = self.end - dir * head_len;
                    let p1 = base + normal * head_width;
                    let p2 = base - normal * head_width;

                    // Draw arrowhead branches with stroke
                    painter.line_segment([self.end, p1], stroke);
                    painter.line_segment([self.end, p2], stroke);
                }
            }
            ShapeKind::Rectangle => {
                let rect = Rect::from_two_pos(self.start, self.end);
                if let Some(fill) = self.fill_color {
                    painter.rect_filled(rect, 0.0, fill);
                }
                painter.rect_stroke(rect, 0.0, stroke);
            }
            ShapeKind::Ellipse => {
                let rect = Rect::from_two_pos(self.start, self.end);
                let center = rect.center();
                let rx = rect.width() * 0.5;
                let ry = rect.height() * 0.5;

                // High-precision smooth 36-point closed polygon
                let num_segments = 36;
                let points: Vec<Pos2> = (0..num_segments)
                    .map(|i| {
                        let theta = i as f32 * std::f32::consts::TAU / num_segments as f32;
                        Pos2::new(center.x + rx * theta.cos(), center.y + ry * theta.sin())
                    })
                    .collect();

                if let Some(fill) = self.fill_color {
                    painter.add(egui::Shape::convex_polygon(points.clone(), fill, EguiStroke::NONE));
                }
                painter.add(egui::Shape::closed_line(points, stroke));
            }
        }
    }

    pub fn render_selection(&self, painter: &egui::Painter) {
        let bbox = self.bounding_box().expand(4.0);
        let border_stroke = EguiStroke::new(1.5_f32, Color32::from_rgb(0, 212, 255));
        painter.rect_stroke(bbox, 0.0, border_stroke);

        // Excalidraw-style 8-point handles (4 corners + 4 edge midpoints)
        let handle_size = 7.0_f32;
        let handles = [
            bbox.left_top(),
            Pos2::new(bbox.center().x, bbox.top()),
            bbox.right_top(),
            Pos2::new(bbox.right(), bbox.center().y),
            bbox.right_bottom(),
            Pos2::new(bbox.center().x, bbox.bottom()),
            bbox.left_bottom(),
            Pos2::new(bbox.left(), bbox.center().y),
        ];

        for &h in &handles {
            let h_rect = Rect::from_center_size(h, Vec2::splat(handle_size));
            painter.rect_filled(h_rect, 1.0_f32, Color32::WHITE);
            painter.rect_stroke(h_rect, 1.0_f32, EguiStroke::new(1.0_f32, Color32::from_rgb(0, 180, 220)));
        }
    }
}
