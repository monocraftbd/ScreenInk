use egui::{Color32, Pos2, Rect, Stroke as EguiStroke, Vec2};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use super::geometry::{catmull_rom_spline, dist_to_segment_sq};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stroke {
    pub id: Uuid,
    pub points: Vec<Pos2>,
    #[serde(skip)]
    pub smoothed_points: Vec<Pos2>,
    pub color: Color32,
    pub width: f32,
    pub is_highlighter: bool,
    #[serde(skip)]
    pub cached_bbox: Option<Rect>,
    #[serde(skip)]
    pub is_horizontal_locked: bool,
}

impl Stroke {
    pub fn new(color: Color32, width: f32, is_highlighter: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            points: Vec::new(),
            smoothed_points: Vec::new(),
            color,
            width,
            is_highlighter,
            cached_bbox: None,
            is_horizontal_locked: false,
        }
    }

    pub fn add_point(&mut self, point: Pos2) {
        self.add_point_snapped(point, false);
    }

    /// Adds a point with optional horizontal straight-line snapping.
    ///
    /// When Shift is held or when highlighter horizontal movement dominates (dx.abs() > dy.abs() * 2.5),
    /// snaps Y to lock horizontal lines for highlighting text neatly.
    pub fn add_point_snapped(&mut self, mut point: Pos2, shift_held: bool) {
        let mut should_lock = shift_held;

        // Automatically trigger horizontal snap mode for highlighters when horizontal movement dominates
        if !should_lock && self.is_highlighter && !self.points.is_empty() {
            let start = self.points[0];
            let dx = point.x - start.x;
            let dy = point.y - start.y;
            if dx.abs() > 6.0 && dx.abs() > dy.abs() * 2.5 {
                should_lock = true;
            }
        }

        if self.points.is_empty() {
            if shift_held {
                self.is_horizontal_locked = true;
            }
            self.points.push(point);
            return;
        }

        if should_lock || self.is_horizontal_locked {
            let start_y = self.points[0].y;
            point.y = start_y;

            if !self.is_horizontal_locked {
                self.is_horizontal_locked = true;
                // Retroactively align earlier points to ensure a crisp horizontal line from start
                for p in &mut self.points {
                    p.y = start_y;
                }
                // Refresh cached bounding box with horizontally aligned points
                let pad = self.width * 0.5 + 4.0;
                let mut min_x = self.points[0].x;
                let mut max_x = self.points[0].x;
                for p in &self.points {
                    min_x = min_x.min(p.x);
                    max_x = max_x.max(p.x);
                }
                self.cached_bbox = Some(Rect::from_min_max(
                    Pos2::new(min_x - pad, start_y - pad),
                    Pos2::new(max_x + pad, start_y + pad),
                ));
            }
        }

        if let Some(&last) = self.points.last() {
            // Filter redundant sub-pixel events (within 1.5px) to optimize performance
            if last.distance_sq(point) < 2.25 {
                return;
            }
        }
        self.points.push(point);
        if let Some(ref mut b) = self.cached_bbox {
            let pad = self.width * 0.5 + 4.0;
            b.extend_with(Pos2::new(point.x - pad, point.y - pad));
            b.extend_with(Pos2::new(point.x + pad, point.y + pad));
        }
    }

    /// Recomputes Catmull-Rom spline smoothed points for high-quality rendering.
    pub fn compute_smoothing(&mut self) {
        if self.is_horizontal_locked {
            if self.points.len() >= 2 {
                let start_y = self.points[0].y;
                let mut min_x = self.points[0].x;
                let mut max_x = self.points[0].x;
                for p in &self.points {
                    min_x = min_x.min(p.x);
                    max_x = max_x.max(p.x);
                }
                self.smoothed_points = vec![Pos2::new(min_x, start_y), Pos2::new(max_x, start_y)];
            } else {
                self.smoothed_points = self.points.clone();
            }
        } else if self.points.len() >= 3 {
            let subdivisions = if self.is_highlighter { 6 } else { 4 };
            self.smoothed_points = catmull_rom_spline(&self.points, subdivisions);
        } else {
            self.smoothed_points = self.points.clone();
        }

        if self.points.is_empty() {
            self.cached_bbox = Some(Rect::NOTHING);
        } else {
            let mut min = self.points[0];
            let mut max = self.points[0];
            for &p in &self.points[1..] {
                min.x = min.x.min(p.x);
                min.y = min.y.min(p.y);
                max.x = max.x.max(p.x);
                max.y = max.y.max(p.y);
            }
            self.cached_bbox = Some(Rect::from_min_max(min, max).expand(self.width * 0.5 + 4.0));
        }
    }

    pub fn translate(&mut self, delta: Vec2) {
        for p in &mut self.points {
            *p += delta;
        }
        for p in &mut self.smoothed_points {
            *p += delta;
        }
        if let Some(b) = self.cached_bbox {
            self.cached_bbox = Some(b.translate(delta));
        }
    }

    pub fn bounding_box(&self) -> Rect {
        if let Some(b) = self.cached_bbox {
            return b;
        }
        if self.points.is_empty() {
            return Rect::NOTHING;
        }
        let mut min = self.points[0];
        let mut max = self.points[0];
        for &p in &self.points[1..] {
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
        }
        Rect::from_min_max(min, max).expand(self.width * 0.5 + 4.0)
    }

    pub fn hit_test(&self, pos: Pos2, tolerance: f32) -> bool {
        let bbox = self.bounding_box().expand(tolerance);
        if !bbox.contains(pos) {
            return false;
        }

        let total_tol = self.width * 0.5 + tolerance;
        let total_tol_sq = total_tol * total_tol;

        if self.points.len() == 1 {
            return self.points[0].distance_sq(pos) <= total_tol_sq;
        }

        let pts = if !self.smoothed_points.is_empty() {
            &self.smoothed_points
        } else {
            &self.points
        };

        for window in pts.windows(2) {
            let p0 = window[0];
            let p1 = window[1];

            // Fast segment bounding box rejection
            let min_x = p0.x.min(p1.x) - total_tol;
            let max_x = p0.x.max(p1.x) + total_tol;
            if pos.x < min_x || pos.x > max_x {
                continue;
            }
            let min_y = p0.y.min(p1.y) - total_tol;
            let max_y = p0.y.max(p1.y) + total_tol;
            if pos.y < min_y || pos.y > max_y {
                continue;
            }

            if dist_to_segment_sq(pos, p0, p1) <= total_tol_sq {
                return true;
            }
        }
        false
    }

    /// Constructs the continuous uniform path shape for highlighter strokes.
    pub fn to_path_shape(&self) -> Option<egui::epaint::PathShape> {
        let pts = if !self.smoothed_points.is_empty() {
            &self.smoothed_points
        } else {
            &self.points
        };
        if pts.len() < 2 {
            return None;
        }
        let render_color = if self.is_highlighter {
            Color32::from_rgba_unmultiplied(self.color.r(), self.color.g(), self.color.b(), 100)
        } else {
            self.color
        };
        let stroke = EguiStroke::new(self.width, render_color);
        Some(egui::epaint::PathShape::line(pts.to_vec(), stroke))
    }

    pub fn render(&self, painter: &egui::Painter) {
        let pts = if !self.smoothed_points.is_empty() {
            &self.smoothed_points
        } else {
            &self.points
        };

        if pts.len() < 2 {
            if let Some(&p) = pts.first() {
                let color = if self.is_highlighter {
                    Color32::from_rgba_unmultiplied(self.color.r(), self.color.g(), self.color.b(), 100)
                } else {
                    self.color
                };
                painter.circle_filled(p, self.width * 0.5, color);
            }
            return;
        }

        let render_color = if self.is_highlighter {
            Color32::from_rgba_unmultiplied(self.color.r(), self.color.g(), self.color.b(), 100)
        } else {
            self.color
        };

        let stroke = EguiStroke::new(self.width, render_color);
        if self.is_highlighter {
            let path = egui::epaint::PathShape::line(pts.to_vec(), stroke);
            painter.add(egui::Shape::Path(path));
        } else {
            // Render continuous smoothed segments with round caps
            for window in pts.windows(2) {
                painter.line_segment([window[0], window[1]], stroke);
            }
        }
    }

    pub fn render_selection(&self, painter: &egui::Painter) {
        let bbox = self.bounding_box().expand(4.0);
        let border_stroke = EguiStroke::new(1.5_f32, Color32::from_rgb(0, 212, 255));
        painter.rect_stroke(bbox, 0.0, border_stroke);

        // Draw Excalidraw-style handles at the 4 corners
        let handle_size = 7.0_f32;
        let corners = [
            bbox.left_top(),
            bbox.right_top(),
            bbox.right_bottom(),
            bbox.left_bottom(),
        ];

        for &corner in &corners {
            let h_rect = Rect::from_center_size(corner, Vec2::splat(handle_size));
            painter.rect_filled(h_rect, 1.0_f32, Color32::WHITE);
            painter.rect_stroke(h_rect, 1.0_f32, EguiStroke::new(1.0_f32, Color32::from_rgb(0, 180, 220)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_highlighter_uniform_rendering_path() {
        let mut stroke = Stroke::new(Color32::from_rgb(255, 235, 59), 24.0, true);
        assert!(stroke.is_highlighter);

        // Add curved points
        stroke.add_point(Pos2::new(10.0, 10.0));
        stroke.add_point(Pos2::new(30.0, 20.0));
        stroke.add_point(Pos2::new(50.0, 40.0));
        stroke.compute_smoothing();

        assert!(stroke.smoothed_points.len() > 3);

        // Verify to_path_shape() constructs a line PathShape with uniform alpha 100
        let path = stroke.to_path_shape().expect("PathShape should be constructed");
        assert_eq!(path.points.len(), stroke.smoothed_points.len());
        assert_eq!(path.stroke.width, 24.0);
        let egui::epaint::ColorMode::Solid(c) = path.stroke.color else {
            panic!("Expected solid color in PathStroke");
        };
        assert_eq!(c.a(), 100);
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        assert_eq!(a, 100);
        assert!((r as i32 - 255).abs() <= 1);
        assert!((g as i32 - 235).abs() <= 1);
        assert!((b as i32 - 59).abs() <= 1);

        // Test rendering via egui::Painter
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let painter = ui.painter();
                stroke.render(painter);

                let mut path_found = false;
                painter.for_each_shape(|clipped| {
                    if let egui::Shape::Path(ref p) = clipped.shape {
                        assert_eq!(p.points.len(), stroke.smoothed_points.len());
                        assert_eq!(p.stroke.width, 24.0);
                        if let egui::epaint::ColorMode::Solid(c) = p.stroke.color {
                            assert_eq!(c.a(), 100);
                        }
                        path_found = true;
                    }
                });
                assert!(path_found, "Highlighter must render as a single uniform Shape::Path");
            });
        });
    }

    #[test]
    fn test_highlighter_horizontal_snap_mode() {
        let mut stroke = Stroke::new(Color32::YELLOW, 20.0, true);
        // Start text highlight at (100.0, 250.0)
        stroke.add_point(Pos2::new(100.0, 250.0));
        assert!(!stroke.is_horizontal_locked);

        // User moves horizontally along text with small vertical hand jitter
        stroke.add_point(Pos2::new(103.0, 250.8));
        stroke.add_point(Pos2::new(130.0, 251.5)); // dx=30, dy=1.5 -> dx.abs() > dy.abs() * 2.5 triggers snap!

        assert!(stroke.is_horizontal_locked);
        // Verify all points have Y locked to 250.0
        for p in &stroke.points {
            assert_eq!(p.y, 250.0, "Point {:?} should have Y snapped to 250.0", p);
        }

        // Additional points continue to be locked to 250.0
        stroke.add_point(Pos2::new(200.0, 254.0));
        stroke.add_point(Pos2::new(350.0, 246.0));
        for p in &stroke.points {
            assert_eq!(p.y, 250.0);
        }

        // After smoothing, smoothed_points forms a crisp 2-point segment from min_x to max_x
        stroke.compute_smoothing();
        assert_eq!(stroke.smoothed_points.len(), 2);
        assert_eq!(stroke.smoothed_points[0], Pos2::new(100.0, 250.0));
        assert_eq!(stroke.smoothed_points[1], Pos2::new(350.0, 250.0));
    }

    #[test]
    fn test_horizontal_snap_with_shift_key() {
        let mut stroke = Stroke::new(Color32::BLACK, 4.0, false); // Pen tool
        stroke.add_point_snapped(Pos2::new(50.0, 100.0), true);
        stroke.add_point_snapped(Pos2::new(120.0, 115.0), true);
        stroke.add_point_snapped(Pos2::new(200.0, 95.0), true);

        assert!(stroke.is_horizontal_locked);
        for p in &stroke.points {
            assert_eq!(p.y, 100.0);
        }
        stroke.compute_smoothing();
        assert_eq!(stroke.smoothed_points.len(), 2);
        assert_eq!(stroke.smoothed_points[0], Pos2::new(50.0, 100.0));
        assert_eq!(stroke.smoothed_points[1], Pos2::new(200.0, 100.0));
    }

    #[test]
    fn test_highlighter_freehand_vertical_no_snap() {
        let mut stroke = Stroke::new(Color32::GREEN, 20.0, true);
        // Vertical margin highlight or arrow: vertical movement dominates
        stroke.add_point(Pos2::new(100.0, 100.0));
        stroke.add_point(Pos2::new(101.0, 130.0));
        stroke.add_point(Pos2::new(103.0, 180.0));
        stroke.add_point(Pos2::new(102.0, 240.0));

        assert!(!stroke.is_horizontal_locked);
        assert_eq!(stroke.points[1].y, 130.0);
        assert_eq!(stroke.points[2].y, 180.0);
        assert_eq!(stroke.points[3].y, 240.0);

        stroke.compute_smoothing();
        assert!(stroke.smoothed_points.len() > stroke.points.len());
    }

    #[test]
    fn test_bounding_box_and_hit_testing() {
        let mut stroke = Stroke::new(Color32::YELLOW, 20.0, true);
        stroke.add_point(Pos2::new(100.0, 200.0));
        stroke.add_point(Pos2::new(300.0, 200.0));
        stroke.compute_smoothing();

        let bbox = stroke.bounding_box();
        let pad = 20.0 * 0.5 + 4.0;
        assert_eq!(bbox.min, Pos2::new(100.0 - pad, 200.0 - pad));
        assert_eq!(bbox.max, Pos2::new(300.0 + pad, 200.0 + pad));

        // Hit test on the stroke
        assert!(stroke.hit_test(Pos2::new(100.0, 200.0), 0.0));
        assert!(stroke.hit_test(Pos2::new(200.0, 200.0), 0.0));
        assert!(stroke.hit_test(Pos2::new(300.0, 200.0), 0.0));
        assert!(stroke.hit_test(Pos2::new(200.0, 208.0), 0.0)); // Within half-width (10.0)

        // Hit test outside stroke
        assert!(!stroke.hit_test(Pos2::new(200.0, 250.0), 0.0));
        assert!(!stroke.hit_test(Pos2::new(50.0, 200.0), 0.0));
        assert!(!stroke.hit_test(Pos2::new(400.0, 200.0), 0.0));

        // Hit test with tolerance
        assert!(stroke.hit_test(Pos2::new(200.0, 215.0), 8.0));
    }

    #[test]
    fn test_smoothing_edge_cases() {
        // Edge case 0: Empty stroke
        let mut stroke0 = Stroke::new(Color32::RED, 4.0, false);
        stroke0.compute_smoothing();
        assert!(stroke0.smoothed_points.is_empty());
        assert_eq!(stroke0.bounding_box(), Rect::NOTHING);
        assert!(!stroke0.hit_test(Pos2::new(0.0, 0.0), 10.0));

        // Edge case 1: Single point stroke (dot)
        let mut stroke1 = Stroke::new(Color32::RED, 10.0, false);
        stroke1.add_point(Pos2::new(50.0, 50.0));
        stroke1.compute_smoothing();
        assert_eq!(stroke1.smoothed_points.len(), 1);
        assert!(stroke1.bounding_box().is_positive());
        assert!(stroke1.hit_test(Pos2::new(50.0, 50.0), 0.0));
        assert!(stroke1.hit_test(Pos2::new(53.0, 50.0), 0.0)); // within 5px radius
        assert!(!stroke1.hit_test(Pos2::new(70.0, 50.0), 0.0));

        // Edge case 2: 2 points stroke (straight line)
        let mut stroke2 = Stroke::new(Color32::RED, 4.0, false);
        stroke2.add_point(Pos2::new(10.0, 10.0));
        stroke2.add_point(Pos2::new(50.0, 50.0));
        stroke2.compute_smoothing();
        assert_eq!(stroke2.smoothed_points.len(), 2);
        assert!(stroke2.hit_test(Pos2::new(30.0, 30.0), 2.0));

        // Edge case N: Multiple points with Catmull-Rom spline
        let mut stroke_n = Stroke::new(Color32::RED, 4.0, false);
        stroke_n.add_point(Pos2::new(0.0, 0.0));
        stroke_n.add_point(Pos2::new(20.0, 40.0));
        stroke_n.add_point(Pos2::new(40.0, 10.0));
        stroke_n.add_point(Pos2::new(60.0, 50.0));
        stroke_n.compute_smoothing();
        assert!(stroke_n.smoothed_points.len() > stroke_n.points.len());
        // Verify no NaNs or Infinities
        for p in &stroke_n.smoothed_points {
            assert!(!p.x.is_nan() && !p.y.is_nan());
            assert!(!p.x.is_infinite() && !p.y.is_infinite());
        }
        // First and last points match control points
        assert_eq!(stroke_n.smoothed_points.first(), stroke_n.points.first());
        assert_eq!(stroke_n.smoothed_points.last(), stroke_n.points.last());
    }

    #[test]
    fn test_single_point_highlighter_render() {
        let stroke = Stroke::new(Color32::YELLOW, 20.0, true);
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let painter = ui.painter();
                // 0 points: does nothing
                stroke.render(painter);

                // 1 point
                let mut stroke1 = Stroke::new(Color32::YELLOW, 20.0, true);
                stroke1.add_point(Pos2::new(40.0, 40.0));
                let mut before = 0;
                painter.for_each_shape(|_| before += 1);
                stroke1.render(painter);
                let mut after = 0;
                painter.for_each_shape(|_| after += 1);
                assert_eq!(after, before + 1);
            });
        });
    }
}
