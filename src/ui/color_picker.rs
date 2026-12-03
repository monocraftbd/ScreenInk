use egui::{
    pos2, vec2, Color32, CursorIcon, Frame, Margin, Mesh, Order, Pos2, Rect, Rounding, Sense,
    Stroke, Ui, Vec2,
};
use egui_material_icons::icons::ICON_CLOSE;
use std::f32::consts::PI;

/// The 7 official Theme Accent colors supported across ScreenInk and Markury.
pub const THEME_ACCENTS: [(Color32, &str); 7] = [
    (Color32::from_rgb(76, 217, 100), "Lime Green"),
    (Color32::from_rgb(175, 82, 222), "Purple"),
    (Color32::from_rgb(0, 212, 255), "Cyan"),
    (Color32::from_rgb(255, 204, 0), "Yellow"),
    (Color32::from_rgb(255, 59, 48), "Pink/Red"),
    (Color32::from_rgb(255, 149, 0), "Orange"),
    (Color32::from_rgb(142, 142, 147), "Slate Gray"),
];

/// Converts HSV color representation to an `egui::Color32`.
/// - `h`: Hue angle in normalized range 0.0..=1.0 (corresponds to 0°..360°).
/// - `s`: Saturation in range 0.0..=1.0.
/// - `v`: Value/Brightness in range 0.0..=1.0.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color32 {
    let h_norm = h.rem_euclid(1.0);
    let s_clamped = s.clamp(0.0, 1.0);
    let v_clamped = v.clamp(0.0, 1.0);

    let c = v_clamped * s_clamped;
    let h_prime = h_norm * 6.0;
    let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
    let m = v_clamped - c;

    let (r, g, b) = match h_prime as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color32::from_rgb(
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

/// Converts an `egui::Color32` to HSV color representation.
/// Returns `(h, s, v)` where each component is normalized in the range 0.0..=1.0.
pub fn rgb_to_hsv(color: Color32) -> (f32, f32, f32) {
    let r = color.r() as f32 / 255.0;
    let g = color.g() as f32 / 255.0;
    let b = color.b() as f32 / 255.0;

    let cmax = r.max(g).max(b);
    let cmin = r.min(g).min(b);
    let delta = cmax - cmin;

    let v = cmax;
    let s = if cmax > 0.0 { delta / cmax } else { 0.0 };

    let h = if delta == 0.0 {
        0.0
    } else if (cmax - r).abs() < f32::EPSILON {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if (cmax - g).abs() < f32::EPSILON {
        (((b - r) / delta) + 2.0) / 6.0
    } else {
        (((r - g) / delta) + 4.0) / 6.0
    };

    (h, s, v)
}

/// Converts an `egui::Color32` to standard `#RRGGBB` hex string.
pub fn color_to_hex(color: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
}

/// Parses a `#RRGGBB` or `#RGB` hex string into an `egui::Color32`.
pub fn parse_hex(hex: &str) -> Option<Color32> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
        let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
        let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
        Some(Color32::from_rgb(r, g, b))
    } else if clean.len() == 3 {
        let r = u8::from_str_radix(&clean[0..1], 16).ok()? * 17;
        let g = u8::from_str_radix(&clean[1..2], 16).ok()? * 17;
        let b = u8::from_str_radix(&clean[2..3], 16).ok()? * 17;
        Some(Color32::from_rgb(r, g, b))
    } else {
        None
    }
}

/// Target element currently being dragged in the color picker wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragTarget {
    None,
    HueRing,
    SvSquare,
}

/// State and UI logic for the Markury Color System.
/// Features a compact 2x2 swatch grid, active color square, and a 360° Hue Wheel Popover.
pub struct ColorPicker {
    pub is_open: bool,
    pub current_color: Color32,
    pub presets: [Color32; 4],
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub hex_input: String,
    pub drag_target: DragTarget,
    pub popover_pos: Option<Pos2>,
}

impl Default for ColorPicker {
    fn default() -> Self {
        let default_color = Color32::from_rgb(255, 59, 48); // Pink/Red
        let (h, s, v) = rgb_to_hsv(default_color);
        Self {
            is_open: false,
            current_color: default_color,
            presets: [
                Color32::from_rgb(255, 59, 48),  // Pink/Red
                Color32::from_rgb(255, 204, 0), // Yellow
                Color32::from_rgb(76, 217, 100), // Lime Green
                Color32::from_rgb(0, 212, 255),  // Electric Cyan
            ],
            h,
            s,
            v,
            hex_input: color_to_hex(default_color),
            drag_target: DragTarget::None,
            popover_pos: None,
        }
    }
}

impl ColorPicker {
    /// Creates a new ColorPicker initialized with the given starting color.
    pub fn new(initial_color: Color32) -> Self {
        let mut picker = Self::default();
        picker.set_color(initial_color);
        picker
    }

    /// Sets the active color and synchronizes HSV and Hex input fields.
    pub fn set_color(&mut self, color: Color32) {
        self.current_color = color;
        let (h, s, v) = rgb_to_hsv(color);
        self.h = h;
        self.s = s;
        self.v = v;
        self.hex_input = color_to_hex(color);
    }

    /// Renders the Markury Color System compact swatches:
    ///
    /// - 1 larger active swatch square (26x26)
    /// - 4 preset swatches in a 2x2 compact grid (12x12 each)
    ///
    /// Clicking the active swatch toggles the popover.
    /// Clicking a preset swatch switches to it; right-clicking overwrites the preset.
    /// Returns `Some(Color32)` when a color is selected or changed.
    pub fn render_swatches(&mut self, ui: &mut Ui) -> Option<Color32> {
        let mut changed_color = None;

        ui.horizontal(|ui| {
            // 1. Larger Active Swatch Square (28x28)
            let active_size = Vec2::splat(28.0);
            let (active_rect, active_resp) = ui.allocate_exact_size(active_size, Sense::click());

            let stroke = if self.is_open {
                Stroke::new(2.0_f32, Color32::WHITE)
            } else if active_resp.hovered() {
                Stroke::new(1.5_f32, Color32::from_rgb(210, 215, 235))
            } else {
                Stroke::new(1.0_f32, Color32::from_rgb(60, 65, 85))
            };

            ui.painter().rect_filled(active_rect, Rounding::same(6.0), self.current_color);
            ui.painter().rect_stroke(active_rect, Rounding::same(6.0), stroke);

            if active_resp.clicked() {
                self.is_open = !self.is_open;
                let screen = ui.ctx().screen_rect();
                if active_rect.center().x < 180.0 {
                    self.popover_pos = Some(pos2(
                        (active_rect.right() + 8.0_f32).min(screen.right() - 250.0_f32),
                        active_rect.top().clamp(8.0_f32, (screen.bottom() - 320.0_f32).max(8.0_f32)),
                    ));
                } else if active_rect.center().x > screen.right() - 180.0 {
                    self.popover_pos = Some(pos2(
                        (active_rect.left() - 250.0_f32).max(8.0_f32),
                        active_rect.top().clamp(8.0_f32, (screen.bottom() - 320.0_f32).max(8.0_f32)),
                    ));
                } else if active_rect.bottom() + 320.0_f32 <= screen.bottom() {
                    self.popover_pos = Some(active_rect.left_bottom() + vec2(0.0, 6.0));
                } else {
                    self.popover_pos = Some(pos2(active_rect.left(), (active_rect.top() - 320.0_f32).max(8.0_f32)));
                }
            }
            active_resp
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text("Active Color — Click to open 360° Hue Wheel Popover");

            ui.add_space(4.0);

            // 2. Preset Swatches in a 2x2 Compact Grid (28x28)
            let grid_size = Vec2::splat(28.0);
            let (grid_rect, _grid_resp) = ui.allocate_exact_size(grid_size, Sense::hover());
            let swatch_size = 13.0;
            let gap = 2.0;

            for i in 0..4 {
                let col = (i % 2) as f32;
                let row = (i / 2) as f32;
                let s_min = grid_rect.min + vec2(col * (swatch_size + gap), row * (swatch_size + gap));
                let s_rect = Rect::from_min_size(s_min, Vec2::splat(swatch_size));

                let s_resp = ui.interact(
                    s_rect,
                    ui.make_persistent_id(format!("color_preset_{}", i)),
                    Sense::click(),
                );

                let is_current = self.current_color == self.presets[i];
                let p_stroke = if is_current {
                    Stroke::new(1.5_f32, Color32::WHITE)
                } else if s_resp.hovered() {
                    Stroke::new(1.2_f32, Color32::from_rgb(200, 205, 225))
                } else {
                    Stroke::new(0.8_f32, Color32::from_rgb(50, 55, 75))
                };

                ui.painter().rect_filled(s_rect, Rounding::same(3.0), self.presets[i]);
                ui.painter().rect_stroke(s_rect, Rounding::same(3.0), p_stroke);

                if s_resp.clicked() {
                    self.set_color(self.presets[i]);
                    changed_color = Some(self.presets[i]);
                }
                if s_resp.secondary_clicked() {
                    self.presets[i] = self.current_color;
                }

                s_resp
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(format!(
                        "Preset {} ({}) — Click to select, Right-click to store current color",
                        i + 1,
                        color_to_hex(self.presets[i])
                    ));
            }
        });

        changed_color
    }

    /// Renders the inline HSV picker directly inside the current `Ui` layout without spawning an `Area` or floating window.
    ///
    /// Includes:
    /// - 360° circular Hue wheel with draggable handle
    /// - Central Saturation/Value (SV) gradient square with draggable handle
    /// - Preview swatch, editable Hex input field, and "Copy" button
    /// - 7 official Theme Accent swatches
    ///
    /// Handles mouse dragging on `DragTarget::HueRing` and `DragTarget::SvSquare` accurately
    /// using local coordinates within the allocated ui rect.
    /// Returns `Some(Color32)` when a color is picked or modified.
    pub fn render_inline_hsv_picker(&mut self, ui: &mut Ui) -> Option<Color32> {
        let mut changed_color = None;

        // 360° Circular Hue Ring + Central SV Square
        ui.vertical_centered(|ui| {
            let wheel_size = Vec2::splat(168.0);
            let (wheel_rect, wheel_resp) = ui.allocate_exact_size(wheel_size, Sense::drag());
            let center = wheel_rect.center();
            let outer_r = 82.0;
            let inner_r = 62.0;
            let sv_size = 76.0;
            let sv_rect = Rect::from_center_size(center, Vec2::splat(sv_size));

            // Interactive Drag Tracking
            let pointer_pos = wheel_resp
                .interact_pointer_pos()
                .or_else(|| ui.input(|i| i.pointer.latest_pos()));

            if wheel_resp.drag_started() || (wheel_resp.clicked() && pointer_pos.is_some()) {
                if let Some(pos) = pointer_pos {
                    if sv_rect.contains(pos) {
                        self.drag_target = DragTarget::SvSquare;
                    } else {
                        let dist = (pos - center).length();
                        if dist >= inner_r - 8.0 && dist <= outer_r + 8.0 {
                            self.drag_target = DragTarget::HueRing;
                        }
                    }
                }
            }

            if !wheel_resp.dragged() && !wheel_resp.is_pointer_button_down_on() {
                self.drag_target = DragTarget::None;
            }

            if let Some(pos) = pointer_pos {
                match self.drag_target {
                    DragTarget::HueRing => {
                        let dir = pos - center;
                        let angle = dir.y.atan2(dir.x);
                        let norm_angle = if angle < 0.0 {
                            angle + 2.0 * PI
                        } else {
                            angle
                        };
                        self.h = (norm_angle / (2.0 * PI)).clamp(0.0, 1.0);
                        self.current_color = hsv_to_rgb(self.h, self.s, self.v);
                        self.hex_input = color_to_hex(self.current_color);
                        changed_color = Some(self.current_color);
                    }
                    DragTarget::SvSquare => {
                        self.s = ((pos.x - sv_rect.min.x) / sv_rect.width()).clamp(0.0, 1.0);
                        self.v = (1.0 - (pos.y - sv_rect.min.y) / sv_rect.height()).clamp(0.0, 1.0);
                        self.current_color = hsv_to_rgb(self.h, self.s, self.v);
                        self.hex_input = color_to_hex(self.current_color);
                        changed_color = Some(self.current_color);
                    }
                    DragTarget::None => {}
                }
            }

            let painter = ui.painter();

            // 1. Render 360° Circular Hue Ring
            let segments = 72;
            for i in 0..segments {
                let a0 = (i as f32 / segments as f32) * 2.0 * PI;
                let a1 = ((i + 1) as f32 / segments as f32) * 2.0 * PI;
                let hue = (i as f32 + 0.5) / segments as f32;
                let seg_col = hsv_to_rgb(hue, 1.0, 1.0);

                let p0 = center + vec2(inner_r * a0.cos(), inner_r * a0.sin());
                let p1 = center + vec2(outer_r * a0.cos(), outer_r * a0.sin());
                let p2 = center + vec2(outer_r * a1.cos(), outer_r * a1.sin());
                let p3 = center + vec2(inner_r * a1.cos(), inner_r * a1.sin());

                painter.add(egui::Shape::convex_polygon(
                    vec![p0, p1, p2, p3],
                    seg_col,
                    Stroke::NONE,
                ));
            }

            // Subtle Ring Outlines
            painter.circle_stroke(
                center,
                outer_r,
                Stroke::new(1.0_f32, Color32::from_rgb(55, 60, 85)),
            );
            painter.circle_stroke(
                center,
                inner_r,
                Stroke::new(1.0_f32, Color32::from_rgb(55, 60, 85)),
            );

            // Draggable Circular Handle on Hue Ring
            let hue_angle = self.h * 2.0 * PI;
            let mid_r = (inner_r + outer_r) * 0.5;
            let hue_handle_pos =
                center + vec2(mid_r * hue_angle.cos(), mid_r * hue_angle.sin());

            painter.circle_stroke(
                hue_handle_pos,
                8.0,
                Stroke::new(1.5_f32, Color32::from_black_alpha(180)),
            );
            painter.circle_stroke(
                hue_handle_pos,
                7.0,
                Stroke::new(2.5_f32, Color32::WHITE),
            );
            painter.circle_filled(
                hue_handle_pos,
                5.0,
                hsv_to_rgb(self.h, 1.0, 1.0),
            );

            // 2. Render Central Saturation/Value Gradient Square
            let steps = 10;
            let mut sv_mesh = Mesh::default();
            for iy in 0..=steps {
                for ix in 0..=steps {
                    let s = ix as f32 / steps as f32;
                    let v = 1.0 - (iy as f32 / steps as f32);
                    let pos = pos2(
                        sv_rect.min.x + s * sv_rect.width(),
                        sv_rect.min.y + (1.0 - v) * sv_rect.height(),
                    );
                    let col = hsv_to_rgb(self.h, s, v);
                    sv_mesh.vertices.push(egui::epaint::Vertex {
                        pos,
                        uv: egui::epaint::WHITE_UV,
                        color: col,
                    });
                }
            }
            for iy in 0..steps {
                for ix in 0..steps {
                    let i0 = (iy * (steps + 1) + ix) as u32;
                    let i1 = i0 + 1;
                    let i2 = ((iy + 1) * (steps + 1) + ix) as u32;
                    let i3 = i2 + 1;
                    sv_mesh.indices.extend_from_slice(&[i0, i1, i2]);
                    sv_mesh.indices.extend_from_slice(&[i1, i3, i2]);
                }
            }
            painter.add(egui::Shape::mesh(sv_mesh));
            painter.rect_stroke(
                sv_rect,
                Rounding::same(2.0),
                Stroke::new(1.0_f32, Color32::from_rgb(60, 65, 85)),
            );

            // Draggable Circular Handle on SV Square
            let sv_handle_pos = pos2(
                sv_rect.min.x + self.s * sv_rect.width(),
                sv_rect.min.y + (1.0 - self.v) * sv_rect.height(),
            );
            painter.circle_stroke(
                sv_handle_pos,
                7.0,
                Stroke::new(1.5_f32, Color32::from_black_alpha(180)),
            );
            painter.circle_stroke(
                sv_handle_pos,
                6.0,
                Stroke::new(2.5_f32, Color32::WHITE),
            );
            painter.circle_filled(sv_handle_pos, 4.0, self.current_color);
        });

        ui.add_space(10.0);

        // 3. Live Hex Code Display with Preview Swatch
        ui.horizontal(|ui| {
            let preview_size = vec2(22.0, 22.0);
            let (p_rect, _) = ui.allocate_exact_size(preview_size, Sense::hover());
            ui.painter().rect_filled(
                p_rect,
                Rounding::same(5.0),
                self.current_color,
            );
            ui.painter().rect_stroke(
                p_rect,
                Rounding::same(5.0),
                Stroke::new(1.0_f32, Color32::from_rgb(70, 75, 100)),
            );

            ui.add_space(4.0);

            let hex_resp = ui.add(
                egui::TextEdit::singleline(&mut self.hex_input)
                    .desired_width(85.0)
                    .font(egui::TextStyle::Monospace),
            );
            if hex_resp.lost_focus() || hex_resp.changed() {
                if let Some(parsed) = parse_hex(&self.hex_input) {
                    self.current_color = parsed;
                    let (h, s, v) = rgb_to_hsv(parsed);
                    self.h = h;
                    self.s = s;
                    self.v = v;
                    changed_color = Some(parsed);
                }
            }

            if ui
                .button("Copy")
                .on_hover_text("Copy Hex to Clipboard")
                .clicked()
            {
                ui.ctx().copy_text(self.hex_input.clone());
            }
        });

        ui.add_space(8.0);

        // 4. 7 Theme Accent Color Swatches
        ui.label(
            egui::RichText::new("Theme Accents")
                .size(11.0)
                .color(Color32::from_rgb(145, 150, 170)),
        );
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            for &(accent_col, name) in &THEME_ACCENTS {
                let swatch_size = vec2(20.0, 20.0);
                let (rect, resp) =
                    ui.allocate_exact_size(swatch_size, Sense::click());
                let is_active = self.current_color == accent_col;

                ui.painter()
                    .circle_filled(rect.center(), 9.0, accent_col);

                if is_active {
                    ui.painter().circle_stroke(
                        rect.center(),
                        10.0,
                        Stroke::new(2.0_f32, Color32::WHITE),
                    );
                    ui.painter().circle_filled(
                        rect.center(),
                        2.5,
                        Color32::WHITE,
                    );
                } else if resp.hovered() {
                    ui.painter().circle_stroke(
                        rect.center(),
                        10.0,
                        Stroke::new(1.5_f32, Color32::from_rgb(200, 205, 225)),
                    );
                } else {
                    ui.painter().circle_stroke(
                        rect.center(),
                        9.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(60, 65, 85)),
                    );
                }

                if resp.clicked() {
                    self.set_color(accent_col);
                    changed_color = Some(accent_col);
                }

                resp.on_hover_text(name);
            }
        });

        changed_color
    }

    /// Renders the "Pick a Color" modal popover window with 360° circular Hue ring,
    /// central SV square, draggable circular handles, live hex display, and 7 theme accents.
    pub fn show_popover(&mut self, ctx: &egui::Context) -> Option<Color32> {
        if !self.is_open {
            return None;
        }

        let mut changed_color = None;
        let mut close_popover = false;

        let screen_rect = ctx.screen_rect();
        let popover_width = 240.0;
        let popover_height = 345.0;

        let target_pos = self.popover_pos.unwrap_or_else(|| pos2(120.0, 100.0));
        let clamped_pos = pos2(
            target_pos
                .x
                .clamp(8.0, (screen_rect.max.x - popover_width - 8.0).max(8.0)),
            target_pos
                .y
                .clamp(8.0, (screen_rect.max.y - popover_height - 8.0).max(8.0)),
        );

        let area_id = egui::Id::new("screenink_color_picker_popover");
        egui::Area::new(area_id)
            .order(Order::Foreground)
            .fixed_pos(clamped_pos)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(Color32::from_rgba_premultiplied(22, 24, 36, 252))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(55, 60, 85)))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(14.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0_f32, 6.0_f32),
                        blur: 16.0_f32,
                        spread: 0.0_f32,
                        color: Color32::from_black_alpha(150),
                    })
                    .show(ui, |ui| {
                        ui.set_width(popover_width - 28.0);

                        // Header with Title and Close Button
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Pick a Color")
                                    .strong()
                                    .size(14.0)
                                    .color(Color32::WHITE),
                            );

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (close_rect, close_resp) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                let close_color = if close_resp.hovered() {
                                    Color32::from_rgb(255, 100, 100)
                                } else {
                                    Color32::from_rgb(140, 145, 165)
                                };
                                ui.painter().text(
                                    close_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    ICON_CLOSE,
                                    egui::FontId::proportional(16.0),
                                    close_color,
                                );
                                if close_resp.clicked() {
                                    close_popover = true;
                                }
                            });
                        });

                        ui.add_space(8.0);

                        if let Some(col) = self.render_inline_hsv_picker(ui) {
                            changed_color = Some(col);
                        }
                    });
            });

        if close_popover {
            self.is_open = false;
        }

        changed_color
    }

    /// Complete helper: renders the swatches in the provided `Ui` and shows the popover if open.
    pub fn show(&mut self, ui: &mut Ui) -> Option<Color32> {
        let swatch_color = self.render_swatches(ui);
        let popover_color = self.show_popover(ui.ctx());
        swatch_color.or(popover_color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_hsv_conversions() {
        // Red
        let red = Color32::from_rgb(255, 0, 0);
        let (h, s, v) = rgb_to_hsv(red);
        assert!((h - 0.0).abs() < 1e-4);
        assert!((s - 1.0).abs() < 1e-4);
        assert!((v - 1.0).abs() < 1e-4);
        assert_eq!(hsv_to_rgb(h, s, v), red);

        // Green
        let green = Color32::from_rgb(0, 255, 0);
        let (h, s, v) = rgb_to_hsv(green);
        assert!((h - 1.0 / 3.0).abs() < 1e-4);
        assert!((s - 1.0).abs() < 1e-4);
        assert!((v - 1.0).abs() < 1e-4);
        assert_eq!(hsv_to_rgb(h, s, v), green);

        // Blue
        let blue = Color32::from_rgb(0, 0, 255);
        let (h, s, v) = rgb_to_hsv(blue);
        assert!((h - 2.0 / 3.0).abs() < 1e-4);
        assert!((s - 1.0).abs() < 1e-4);
        assert!((v - 1.0).abs() < 1e-4);
        assert_eq!(hsv_to_rgb(h, s, v), blue);

        // White & Black
        let white = Color32::from_rgb(255, 255, 255);
        let (h, s, v) = rgb_to_hsv(white);
        assert!((s - 0.0).abs() < 1e-4);
        assert!((v - 1.0).abs() < 1e-4);
        assert_eq!(hsv_to_rgb(h, s, v), white);

        let black = Color32::from_rgb(0, 0, 0);
        let (h, s, v) = rgb_to_hsv(black);
        assert!((v - 0.0).abs() < 1e-4);
        assert_eq!(hsv_to_rgb(h, s, v), black);
    }

    #[test]
    fn test_parse_hex() {
        assert_eq!(parse_hex("#FF0000"), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(parse_hex("00FF00"), Some(Color32::from_rgb(0, 255, 0)));
        assert_eq!(parse_hex("#00F"), Some(Color32::from_rgb(0, 0, 255)));
        assert_eq!(parse_hex("invalid"), None);
    }

    #[test]
    fn test_theme_accents_count_and_colors() {
        assert_eq!(THEME_ACCENTS.len(), 7);
        // Verify default Lime Green
        assert_eq!(THEME_ACCENTS[0].0, Color32::from_rgb(76, 217, 100));
        assert_eq!(THEME_ACCENTS[0].1, "Lime Green");
    }

    #[test]
    fn test_render_inline_hsv_picker() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut picker = ColorPicker::new(Color32::from_rgb(0, 212, 255));
                let res = picker.render_inline_hsv_picker(ui);
                // When run headlessly without clicks/drags, returns None
                assert_eq!(res, None);
                assert_eq!(picker.current_color, Color32::from_rgb(0, 212, 255));
                assert_eq!(picker.hex_input, "#00D4FF");
                assert_eq!(picker.drag_target, DragTarget::None);
            });
        });
    }

    #[test]
    fn test_color_picker_state_transitions() {
        let mut picker = ColorPicker::default();
        assert_eq!(picker.current_color, Color32::from_rgb(255, 59, 48));

        // Set to Cyan theme accent
        picker.set_color(Color32::from_rgb(0, 212, 255));
        assert_eq!(picker.current_color, Color32::from_rgb(0, 212, 255));
        assert_eq!(picker.hex_input, "#00D4FF");
        assert!((picker.h - rgb_to_hsv(Color32::from_rgb(0, 212, 255)).0).abs() < 1e-4);

        // Parse hex update
        picker.hex_input = "#4CD964".to_string();
        if let Some(c) = parse_hex(&picker.hex_input) {
            picker.set_color(c);
        }
        assert_eq!(picker.current_color, Color32::from_rgb(76, 217, 100));
        assert_eq!(picker.hex_input, "#4CD964");
    }
}
