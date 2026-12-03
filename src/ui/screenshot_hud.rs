use egui::{Color32, Context, CursorIcon, Key, Painter, Pos2, Rect, Stroke, Vec2};

/// Interactive screenshot marquee HUD for region capture.
/// Manages full-screen scrim overlay, drag-selection marquee with transparent cutout,
/// neon cyan stroke, live pixel dimension badge, and completion/cancel events.
#[derive(Debug, Clone, Default)]
pub struct ScreenshotMarqueeHud {
    pub is_active: bool,
    pub start_pos: Option<Pos2>,
    pub current_pos: Option<Pos2>,
}

impl ScreenshotMarqueeHud {
    pub fn new() -> Self {
        Self::default()
    }

    /// Activates region capture mode and resets selection points.
    pub fn start_region_capture(&mut self) {
        self.is_active = true;
        self.start_pos = None;
        self.current_pos = None;
    }

    /// Cancels region capture and hides HUD.
    pub fn cancel(&mut self) {
        self.is_active = false;
        self.start_pos = None;
        self.current_pos = None;
    }

    /// Updates HUD interaction state and renders the marquee overlay.
    /// Returns `Some(Rect)` when pointer release completes a valid selection rectangle.
    /// Returns `None` while active or when cancelled.
    pub fn update_and_render(&mut self, ctx: &Context, painter: &Painter) -> Option<Rect> {
        if !self.is_active {
            return None;
        }

        // Cancel on Escape key
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.cancel();
            return None;
        }

        // Set crosshair cursor across the entire capture HUD
        ctx.set_cursor_icon(CursorIcon::Crosshair);

        let screen_rect = ctx.screen_rect();
        let scrim_color = Color32::from_black_alpha(130);
        let neon_cyan = Color32::from_rgb(0, 212, 255);

        let (pressed, _down, released, ptr_pos) = ctx.input(|i| (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()),
        ));

        // State machine for marquee selection
        if self.start_pos.is_none() {
            if pressed {
                if let Some(pos) = ptr_pos {
                    self.start_pos = Some(pos);
                    self.current_pos = Some(pos);
                }
            }
        } else {
            // Dragging: update current pos
            if let Some(pos) = ptr_pos {
                self.current_pos = Some(pos);
            }

            // Pointer release: finalize selection
            if released {
                if let (Some(start), Some(curr)) = (self.start_pos, self.current_pos) {
                    let min_x = start.x.min(curr.x);
                    let max_x = start.x.max(curr.x);
                    let min_y = start.y.min(curr.y);
                    let max_y = start.y.max(curr.y);
                    let rect = Rect::from_min_max(Pos2::new(min_x, min_y), Pos2::new(max_x, max_y));

                    self.cancel();

                    if rect.width() >= 2.0 && rect.height() >= 2.0 {
                        return Some(rect);
                    }
                    return None;
                }
            }
        }

        // Render scrim overlay and cutout
        if let (Some(start), Some(curr)) = (self.start_pos, self.current_pos) {
            let sel_rect = Rect::from_two_pos(start, curr);
            let clamped_min_x = sel_rect.min.x.clamp(screen_rect.min.x, screen_rect.max.x);
            let clamped_max_x = sel_rect.max.x.clamp(screen_rect.min.x, screen_rect.max.x);
            let clamped_min_y = sel_rect.min.y.clamp(screen_rect.min.y, screen_rect.max.y);
            let clamped_max_y = sel_rect.max.y.clamp(screen_rect.min.y, screen_rect.max.y);

            let has_area = (clamped_max_x - clamped_min_x) > 0.0 && (clamped_max_y - clamped_min_y) > 0.0;

            if has_area {
                // 1. Top scrim (full width above selection)
                if clamped_min_y > screen_rect.min.y {
                    painter.rect_filled(
                        Rect::from_min_max(screen_rect.min, Pos2::new(screen_rect.max.x, clamped_min_y)),
                        0.0,
                        scrim_color,
                    );
                }
                // 2. Bottom scrim (full width below selection)
                if clamped_max_y < screen_rect.max.y {
                    painter.rect_filled(
                        Rect::from_min_max(Pos2::new(screen_rect.min.x, clamped_max_y), screen_rect.max),
                        0.0,
                        scrim_color,
                    );
                }
                // 3. Left scrim (between top & bottom, to left of selection)
                if clamped_min_x > screen_rect.min.x {
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(screen_rect.min.x, clamped_min_y),
                            Pos2::new(clamped_min_x, clamped_max_y),
                        ),
                        0.0,
                        scrim_color,
                    );
                }
                // 4. Right scrim (between top & bottom, to right of selection)
                if clamped_max_x < screen_rect.max.x {
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(clamped_max_x, clamped_min_y),
                            Pos2::new(screen_rect.max.x, clamped_max_y),
                        ),
                        0.0,
                        scrim_color,
                    );
                }

                // Neon cyan border around selected rect
                painter.rect_stroke(sel_rect, 0.0, Stroke::new(1.5_f32, neon_cyan));

                // Live Pixel Dimension Tooltip: floating dark pill badge
                let w = sel_rect.width().round() as u32;
                let h = sel_rect.height().round() as u32;
                let dimension_text = format!("{w} × {h}");

                let font_id = egui::FontId::new(12.0, egui::FontFamily::Proportional);
                let galley = painter.layout_no_wrap(dimension_text.clone(), font_id.clone(), Color32::WHITE);
                let text_size = galley.size();
                let padding = Vec2::new(8.0, 4.0);
                let badge_size = text_size + padding * 2.0;

                // Position right next to cursor crosshair (e.g. curr.x + 16.0, curr.y + 16.0)
                let mut badge_pos = Pos2::new(curr.x + 16.0, curr.y + 16.0);
                if badge_pos.x + badge_size.x > screen_rect.max.x {
                    badge_pos.x = (curr.x - badge_size.x - 16.0).max(screen_rect.min.x);
                }
                if badge_pos.y + badge_size.y > screen_rect.max.y {
                    badge_pos.y = (curr.y - badge_size.y - 16.0).max(screen_rect.min.y);
                }

                let badge_rect = Rect::from_min_size(badge_pos, badge_size);
                painter.rect_filled(badge_rect, 4.0, Color32::from_black_alpha(220));
                painter.rect_stroke(badge_rect, 4.0, Stroke::new(1.0_f32, Color32::from_white_alpha(50)));

                // Bold text centered in pill badge
                let center = badge_rect.center();
                painter.text(center, egui::Align2::CENTER_CENTER, &dimension_text, font_id.clone(), Color32::WHITE);
                painter.text(center + Vec2::new(0.5, 0.0), egui::Align2::CENTER_CENTER, &dimension_text, font_id, Color32::WHITE);
            } else {
                painter.rect_filled(screen_rect, 0.0, scrim_color);
            }
        } else {
            // Full darkened scrim overlay before drag starts
            painter.rect_filled(screen_rect, 0.0, scrim_color);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Pos2, RawInput, Rect};

    #[test]
    fn test_hud_lifecycle() {
        let mut hud = ScreenshotMarqueeHud::new();
        assert!(!hud.is_active);
        assert!(hud.start_pos.is_none());
        assert!(hud.current_pos.is_none());

        hud.start_region_capture();
        assert!(hud.is_active);

        hud.cancel();
        assert!(!hud.is_active);
    }

    #[test]
    fn test_hud_escape_cancels() {
        let ctx = Context::default();
        let mut hud = ScreenshotMarqueeHud::new();
        hud.start_region_capture();

        let mut input = RawInput::default();
        input.events.push(Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        });

        let mut completed = None;
        let _ = ctx.run(input, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            completed = hud.update_and_render(ctx, &painter);
        });

        assert!(completed.is_none());
        assert!(!hud.is_active);
    }

    #[test]
    fn test_hud_drag_selection() {
        let ctx = Context::default();
        let mut hud = ScreenshotMarqueeHud::new();
        hud.start_region_capture();

        // 1. Mouse down at (50, 50)
        let mut input1 = RawInput::default();
        input1.events.push(Event::PointerMoved(Pos2::new(50.0, 50.0)));
        input1.events.push(Event::PointerButton {
            pos: Pos2::new(50.0, 50.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });

        let _ = ctx.run(input1, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let res = hud.update_and_render(ctx, &painter);
            assert!(res.is_none());
        });
        assert_eq!(hud.start_pos, Some(Pos2::new(50.0, 50.0)));

        // 2. Drag to (150, 120)
        let mut input2 = RawInput::default();
        input2.events.push(Event::PointerMoved(Pos2::new(150.0, 120.0)));

        let _ = ctx.run(input2, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let res = hud.update_and_render(ctx, &painter);
            assert!(res.is_none());
        });
        assert_eq!(hud.current_pos, Some(Pos2::new(150.0, 120.0)));

        // 3. Mouse release
        let mut input3 = RawInput::default();
        input3.events.push(Event::PointerButton {
            pos: Pos2::new(150.0, 120.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });

        let mut final_rect = None;
        let _ = ctx.run(input3, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            final_rect = hud.update_and_render(ctx, &painter);
        });

        assert_eq!(
            final_rect,
            Some(Rect::from_min_max(Pos2::new(50.0, 50.0), Pos2::new(150.0, 120.0)))
        );
        assert!(!hud.is_active);
    }
}
