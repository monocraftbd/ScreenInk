use egui::{Color32, Painter, Pos2, Rect, Stroke};
use crate::state::background::BgPatternType;

/// Computes an optimal contrast stroke color for patterns overlaid on `bg_color`.
pub fn compute_pattern_stroke_color(bg_color: Color32) -> Color32 {
    let r = bg_color.r() as f32 / 255.0;
    let g = bg_color.g() as f32 / 255.0;
    let b = bg_color.b() as f32 / 255.0;
    // Standard relative luminance formula
    let lum = 0.299 * r + 0.587 * g + 0.114 * b;

    if lum > 0.5 {
        // Light background -> crisp, high-visibility slate/charcoal pattern lines
        Color32::from_rgba_unmultiplied(65, 75, 95, 145)
    } else {
        // Dark background -> luminous soft indigo/cyan chalk pattern lines
        Color32::from_rgba_unmultiplied(170, 185, 220, 135)
    }
}

/// Pins a coordinate to the nearest grid step greater than or equal to `min_val`,
/// relative to the reference `anchor_val`.
#[inline]
fn pin_coord(min_val: f32, anchor_val: f32, step: f32) -> f32 {
    let diff = min_val - anchor_val;
    let rem = diff.rem_euclid(step);
    if rem.abs() < 1e-4 {
        min_val
    } else {
        min_val + (step - rem)
    }
}

/// Renders an algorithmic canvas background pattern pinned to world coordinates (0, 0).
///
/// Designed for high-performance, non-jittering screen overlays across monitor bounds.
pub fn render_bg_pattern(
    painter: &Painter,
    rect: Rect,
    pattern: BgPatternType,
    stroke_color: Color32,
    spacing: f32,
) {
    render_bg_pattern_anchored(painter, rect, pattern, stroke_color, spacing, Pos2::ZERO);
}

/// Core pattern rendering implementation with configurable anchor origin.
pub fn render_bg_pattern_anchored(
    painter: &Painter,
    rect: Rect,
    pattern: BgPatternType,
    stroke_color: Color32,
    spacing: f32,
    anchor: Pos2,
) {
    if !rect.is_finite()
        || !rect.is_positive()
        || spacing <= 0.5
        || !spacing.is_finite()
        || pattern == BgPatternType::None
    {
        return;
    }

    let step = spacing.clamp(4.0, 500.0);
    let stroke = Stroke::new(1.0_f32, stroke_color);

    match pattern {
        BgPatternType::None => {}

        BgPatternType::DotsGrid => {
            let start_x = pin_coord(rect.min.x, anchor.x, step);
            let start_y = pin_coord(rect.min.y, anchor.y, step);
            let radius = 1.2_f32;
            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                let mut x = start_x;
                while x <= rect.max.x + 0.1 {
                    painter.circle_filled(Pos2::new(x, y), radius, stroke_color);
                    x += step;
                }
                y += step;
            }
        }

        BgPatternType::GraphPaper => {
            let start_x = pin_coord(rect.min.x, anchor.x, step);
            let mut x = start_x;
            while x <= rect.max.x + 0.1 {
                painter.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], stroke);
                x += step;
            }

            let start_y = pin_coord(rect.min.y, anchor.y, step);
            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                painter.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], stroke);
                y += step;
            }
        }

        BgPatternType::GraphPaperDashed => {
            let dash_len = (step * 0.16).clamp(2.5, 5.0);
            let gap_len = dash_len;
            let dash_step = dash_len + gap_len;

            let start_x = pin_coord(rect.min.x, anchor.x, step);
            let mut x = start_x;
            while x <= rect.max.x + 0.1 {
                let start_dash_y = pin_coord(rect.min.y, anchor.y, dash_step);
                let mut y = start_dash_y;
                while y < rect.max.y {
                    let y_end = (y + dash_len).min(rect.max.y);
                    painter.line_segment([Pos2::new(x, y), Pos2::new(x, y_end)], stroke);
                    y += dash_step;
                }
                x += step;
            }

            let start_y = pin_coord(rect.min.y, anchor.y, step);
            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                let start_dash_x = pin_coord(rect.min.x, anchor.x, dash_step);
                let mut x = start_dash_x;
                while x < rect.max.x {
                    let x_end = (x + dash_len).min(rect.max.x);
                    painter.line_segment([Pos2::new(x, y), Pos2::new(x_end, y)], stroke);
                    x += dash_step;
                }
                y += step;
            }
        }

        BgPatternType::CrossPlus => {
            let arm = (step * 0.12).clamp(2.0, 3.5);
            let start_x = pin_coord(rect.min.x, anchor.x, step);
            let start_y = pin_coord(rect.min.y, anchor.y, step);
            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                let mut x = start_x;
                while x <= rect.max.x + 0.1 {
                    let x1 = (x - arm).max(rect.min.x);
                    let x2 = (x + arm).min(rect.max.x);
                    let y1 = (y - arm).max(rect.min.y);
                    let y2 = (y + arm).min(rect.max.y);
                    if x1 < x2 {
                        painter.line_segment([Pos2::new(x1, y), Pos2::new(x2, y)], stroke);
                    }
                    if y1 < y2 {
                        painter.line_segment([Pos2::new(x, y1), Pos2::new(x, y2)], stroke);
                    }
                    x += step;
                }
                y += step;
            }
        }

        BgPatternType::DiamondGrid => {
            // Diagonal Family 1: y - x = c
            let min_c = rect.min.y - rect.max.x;
            let max_c = rect.max.y - rect.min.x;
            let start_c = pin_coord(min_c, anchor.y - anchor.x, step);
            let mut c = start_c;
            while c <= max_c + 0.1 {
                let x1 = rect.min.x.max(rect.min.y - c);
                let x2 = rect.max.x.min(rect.max.y - c);
                if x1 < x2 {
                    painter.line_segment([Pos2::new(x1, x1 + c), Pos2::new(x2, x2 + c)], stroke);
                }
                c += step;
            }

            // Diagonal Family 2: y + x = d
            let min_d = rect.min.x + rect.min.y;
            let max_d = rect.max.x + rect.max.y;
            let start_d = pin_coord(min_d, anchor.y + anchor.x, step);
            let mut d = start_d;
            while d <= max_d + 0.1 {
                let x1 = rect.min.x.max(d - rect.max.y);
                let x2 = rect.max.x.min(d - rect.min.y);
                if x1 < x2 {
                    painter.line_segment([Pos2::new(x1, d - x1), Pos2::new(x2, d - x2)], stroke);
                }
                d += step;
            }
        }

        BgPatternType::DiagonalLines => {
            // 45° Parallel diagonal lines
            let min_c = rect.min.y - rect.max.x;
            let max_c = rect.max.y - rect.min.x;
            let start_c = pin_coord(min_c, anchor.y - anchor.x, step);
            let mut c = start_c;
            while c <= max_c + 0.1 {
                let x1 = rect.min.x.max(rect.min.y - c);
                let x2 = rect.max.x.min(rect.max.y - c);
                if x1 < x2 {
                    painter.line_segment([Pos2::new(x1, x1 + c), Pos2::new(x2, x2 + c)], stroke);
                }
                c += step;
            }
        }

        BgPatternType::HorizontalLines => {
            let start_y = pin_coord(rect.min.y, anchor.y, step);
            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                painter.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], stroke);
                y += step;
            }
        }

        BgPatternType::CarbonFiber => {
            let half = step * 0.5;
            let fill_color = Color32::from_rgba_unmultiplied(
                stroke_color.r(),
                stroke_color.g(),
                stroke_color.b(),
                (stroke_color.a() as f32 * 0.35) as u8,
            );
            let cell_stroke = Stroke::new(
                0.8_f32,
                Color32::from_rgba_unmultiplied(
                    stroke_color.r(),
                    stroke_color.g(),
                    stroke_color.b(),
                    (stroke_color.a() as f32 * 0.65) as u8,
                ),
            );

            let start_x = pin_coord(rect.min.x, anchor.x, step);
            let start_y = pin_coord(rect.min.y, anchor.y, step);

            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                let mut x = start_x;
                while x <= rect.max.x + 0.1 {
                    // Quadrant A (Top-Left): filled block with subtle border
                    let r_a = Rect::from_min_max(Pos2::new(x, y), Pos2::new(x + half, y + half))
                        .intersect(rect);
                    if r_a.is_positive() {
                        painter.rect(r_a, 1.0_f32, fill_color, cell_stroke);
                    }

                    // Quadrant B (Bottom-Right): filled block with subtle border
                    let r_b = Rect::from_min_max(
                        Pos2::new(x + half, y + half),
                        Pos2::new(x + step, y + step),
                    )
                    .intersect(rect);
                    if r_b.is_positive() {
                        painter.rect(r_b, 1.0_f32, fill_color, cell_stroke);
                    }

                    // Quadrant C (Top-Right): outlined block
                    let r_c = Rect::from_min_max(
                        Pos2::new(x + half, y),
                        Pos2::new(x + step, y + half),
                    )
                    .intersect(rect);
                    if r_c.is_positive() {
                        painter.rect_stroke(r_c, 1.0_f32, cell_stroke);
                    }

                    // Quadrant D (Bottom-Left): outlined block
                    let r_d = Rect::from_min_max(
                        Pos2::new(x, y + half),
                        Pos2::new(x + half, y + step),
                    )
                    .intersect(rect);
                    if r_d.is_positive() {
                        painter.rect_stroke(r_d, 1.0_f32, cell_stroke);
                    }

                    x += step;
                }
                y += step;
            }
        }

        BgPatternType::Crosshatch => {
            let hatch_step = (step * 0.55).max(6.0);
            let hatch_stroke = Stroke::new(
                0.8_f32,
                Color32::from_rgba_unmultiplied(
                    stroke_color.r(),
                    stroke_color.g(),
                    stroke_color.b(),
                    (stroke_color.a() as f32 * 0.85) as u8,
                ),
            );

            // Pass 1: 45° diagonals
            let min_c = rect.min.y - rect.max.x;
            let max_c = rect.max.y - rect.min.x;
            let start_c = pin_coord(min_c, anchor.y - anchor.x, hatch_step);
            let mut c = start_c;
            while c <= max_c + 0.1 {
                let x1 = rect.min.x.max(rect.min.y - c);
                let x2 = rect.max.x.min(rect.max.y - c);
                if x1 < x2 {
                    painter.line_segment([Pos2::new(x1, x1 + c), Pos2::new(x2, x2 + c)], hatch_stroke);
                }
                c += hatch_step;
            }

            // Pass 2: 135° diagonals
            let min_d = rect.min.x + rect.min.y;
            let max_d = rect.max.x + rect.max.y;
            let start_d = pin_coord(min_d, anchor.y + anchor.x, hatch_step);
            let mut d = start_d;
            while d <= max_d + 0.1 {
                let x1 = rect.min.x.max(d - rect.max.y);
                let x2 = rect.max.x.min(d - rect.min.y);
                if x1 < x2 {
                    painter.line_segment([Pos2::new(x1, d - x1), Pos2::new(x2, d - x2)], hatch_stroke);
                }
                d += hatch_step;
            }
        }

        BgPatternType::PolkaHalftone => {
            let radius = 2.0_f32;
            let start_y = pin_coord(rect.min.y, anchor.y, step);
            let mut y = start_y;
            while y <= rect.max.y + 0.1 {
                let row_idx = (((y - anchor.y) / step).round()) as i64;
                let x_offset = if row_idx.rem_euclid(2) != 0 {
                    step * 0.5
                } else {
                    0.0
                };
                let start_x = pin_coord(rect.min.x, anchor.x + x_offset, step);
                let mut x = start_x;
                while x <= rect.max.x + 0.1 {
                    painter.circle_filled(Pos2::new(x, y), radius, stroke_color);
                    x += step;
                }
                y += step;
            }
        }

        BgPatternType::Honeycomb => {
            let radius = (step * 0.5).max(4.0);
            let width_step = 1.7320508 * radius;
            let height_step = 1.5 * radius;

            let min_row = (((rect.min.y - anchor.y - radius) / height_step).floor()) as i64;
            let max_row = (((rect.max.y - anchor.y + radius) / height_step).ceil()) as i64;

            for r in min_row..=max_row {
                let cy = anchor.y + (r as f32) * height_step;
                let x_offset = if r.rem_euclid(2) != 0 {
                    width_step * 0.5
                } else {
                    0.0
                };

                let min_col = (((rect.min.x - anchor.x - x_offset - width_step) / width_step).floor()) as i64;
                let max_col = (((rect.max.x - anchor.x - x_offset + width_step) / width_step).ceil()) as i64;

                for c in min_col..=max_col {
                    let cx = anchor.x + x_offset + (c as f32) * width_step;
                    let v_top = Pos2::new(cx, cy - radius);
                    let v_top_right = Pos2::new(cx + 0.8660254 * radius, cy - 0.5 * radius);
                    let v_bot_right = Pos2::new(cx + 0.8660254 * radius, cy + 0.5 * radius);
                    let v_bot = Pos2::new(cx, cy + radius);

                    // Draw 3 non-redundant tessellation edges per hexagon
                    painter.line_segment([v_top, v_top_right], stroke);
                    painter.line_segment([v_top_right, v_bot_right], stroke);
                    painter.line_segment([v_bot_right, v_bot], stroke);
                }
            }
        }
    }
}

/// Miniature high-aesthetic preview inside a small rect (e.g. 54x36) for Settings cards.
pub fn render_pattern_preview(
    painter: &Painter,
    rect: Rect,
    pattern: BgPatternType,
    is_dark: bool,
) {
    let bg_color = if is_dark {
        Color32::from_rgb(20, 21, 28)
    } else {
        Color32::from_rgb(252, 252, 254)
    };
    render_pattern_preview_with_bg(painter, rect, pattern, bg_color);
}

/// Renders a miniature card preview of the specified pattern with a custom background color.
pub fn render_pattern_preview_with_bg(
    painter: &Painter,
    rect: Rect,
    pattern: BgPatternType,
    bg_color: Color32,
) {
    if !rect.is_finite() || !rect.is_positive() {
        return;
    }

    let preview_painter = painter.with_clip_rect(rect);
    let stroke_color = compute_pattern_stroke_color(bg_color);
    let border_color = Color32::from_rgba_unmultiplied(120, 125, 145, 90);

    // Draw the rounded thumbnail card
    preview_painter.rect(rect, 4.0_f32, bg_color, Stroke::new(1.0_f32, border_color));

    if pattern == BgPatternType::None {
        return;
    }

    // Scaled-down spacing for thumbnail previews (e.g. ~11.5px for a 36px card)
    let preview_spacing = (rect.height() * 0.32).clamp(9.0, 14.0);

    // Anchor to rect.min so preview elements remain consistently positioned
    let inner_rect = rect.shrink(1.0);
    render_bg_pattern_anchored(
        &preview_painter,
        inner_rect,
        pattern,
        stroke_color,
        preview_spacing,
        rect.min,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Vec2;

    fn create_test_painter() -> (egui::Context, Painter) {
        let ctx = egui::Context::default();
        let painter = ctx.layer_painter(egui::LayerId::background());
        (ctx, painter)
    }

    #[test]
    fn test_pin_coord_math() {
        // Positive coordinates
        assert_eq!(pin_coord(100.0, 0.0, 30.0), 120.0);
        assert_eq!(pin_coord(90.0, 0.0, 30.0), 90.0);

        // Negative coordinates
        assert_eq!(pin_coord(-50.0, 0.0, 30.0), -30.0);
        assert_eq!(pin_coord(-60.0, 0.0, 30.0), -60.0);

        // Offset anchor
        assert_eq!(pin_coord(55.0, 10.0, 20.0), 70.0);
        assert_eq!(pin_coord(10.0, 10.0, 20.0), 10.0);
    }

    #[test]
    fn test_render_all_patterns_normal_bounds() {
        let (_ctx, painter) = create_test_painter();
        let rect = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(1920.0, 1080.0));
        let color = Color32::from_rgba_unmultiplied(100, 100, 100, 80);

        for pattern in BgPatternType::ALL {
            render_bg_pattern(&painter, rect, pattern, color, 32.0);
        }
    }

    #[test]
    fn test_render_all_patterns_empty_and_zero_bounds() {
        let (_ctx, painter) = create_test_painter();
        let color = Color32::from_rgba_unmultiplied(100, 100, 100, 80);

        for pattern in BgPatternType::ALL {
            // Empty rect
            render_bg_pattern(&painter, Rect::ZERO, pattern, color, 32.0);
            render_bg_pattern(&painter, Rect::NOTHING, pattern, color, 32.0);

            // Inverted rect
            let inverted = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(10.0, 10.0));
            render_bg_pattern(&painter, inverted, pattern, color, 32.0);

            // Zero / negative / extreme spacing
            let normal_rect = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(200.0, 200.0));
            render_bg_pattern(&painter, normal_rect, pattern, color, 0.0);
            render_bg_pattern(&painter, normal_rect, pattern, color, -15.0);
            render_bg_pattern(&painter, normal_rect, pattern, color, 0.1);
            render_bg_pattern(&painter, normal_rect, pattern, color, 10_000.0);
        }
    }

    #[test]
    fn test_render_all_patterns_negative_multi_monitor_bounds() {
        let (_ctx, painter) = create_test_painter();
        let rect = Rect::from_min_max(Pos2::new(-1920.0, -1080.0), Pos2::new(1920.0, 1080.0));
        let color = Color32::from_rgba_unmultiplied(100, 100, 100, 80);

        for pattern in BgPatternType::ALL {
            render_bg_pattern(&painter, rect, pattern, color, 32.0);
        }
    }

    #[test]
    fn test_render_all_patterns_large_8k_bounds() {
        let (_ctx, painter) = create_test_painter();
        let rect = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(7680.0, 4320.0));
        let color = Color32::from_rgba_unmultiplied(100, 100, 100, 80);

        for pattern in BgPatternType::ALL {
            render_bg_pattern(&painter, rect, pattern, color, 40.0);
        }
    }

    #[test]
    fn test_render_pattern_preview_all_variants() {
        let (_ctx, painter) = create_test_painter();
        let card_rect = Rect::from_min_size(Pos2::new(20.0, 40.0), Vec2::new(54.0, 36.0));

        for pattern in BgPatternType::ALL {
            // Test light mode preview
            render_pattern_preview(&painter, card_rect, pattern, false);

            // Test dark mode preview
            render_pattern_preview(&painter, card_rect, pattern, true);
        }

        // Test empty preview bounds safety
        render_pattern_preview(&painter, Rect::ZERO, BgPatternType::DotsGrid, true);
    }
}
