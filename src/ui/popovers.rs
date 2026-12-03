use egui::{
    Align2, Color32, Context, CursorIcon, FontId, Frame, Margin, Pos2, Rect, Response, RichText,
    Rounding, Sense, Stroke, Ui, Vec2,
};
use egui_material_icons::icons::{
    ICON_ARROW_RIGHT_ALT, ICON_CHECK_BOX_OUTLINE_BLANK, ICON_CROP, ICON_DRAW,
    ICON_HIGHLIGHT, ICON_HORIZONTAL_RULE, ICON_PHOTO_CAMERA,
    ICON_RADIO_BUTTON_UNCHECKED, ICON_TITLE,
};

use crate::state::ActiveTool;
pub use crate::ui::toolbar_state::{ToolbarOrientation, ToolbarPopoverSlot};

/// Types of screenshot operations supported by the legacy screenshot HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ScreenshotType {
    FullScreen,
    Region,
}

impl ScreenshotType {
    pub fn name(&self) -> &'static str {
        match self {
            Self::FullScreen => "Full Screen",
            Self::Region => "Region Snip",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::FullScreen => ICON_PHOTO_CAMERA,
            Self::Region => ICON_CROP,
        }
    }

    pub fn shortcut(&self) -> &'static str {
        match self {
            Self::FullScreen => "PrtScn",
            Self::Region => "Ctrl+Shift+4",
        }
    }
}

/// Result returned from popover interactions.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PopoverResponse {
    pub tool_changed: Option<ActiveTool>,
    pub shape_icon_changed: Option<&'static str>,
    pub width_changed: Option<f32>,
    pub screenshot_triggered: Option<ScreenshotType>,
    pub close_requested: bool,
    pub is_interacting: bool,
}

fn default_shape_icon() -> &'static str {
    ICON_CHECK_BOX_OUTLINE_BLANK
}

/// Slot morphing engine managing current slot icons, sub-tool selections, and popover active state.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SlotMorphEngine {
    pub active_slot: Option<ToolbarPopoverSlot>,
    pub current_drawing_tool: ActiveTool,
    pub current_shape_tool: ActiveTool,
    #[serde(skip, default = "default_shape_icon")]
    pub current_shape_icon: &'static str,
    #[serde(default)]
    pub current_screenshot_type: Option<ScreenshotType>,
    pub current_stroke_width: f32,
}

pub type PopoverState = SlotMorphEngine;

impl Default for SlotMorphEngine {
    fn default() -> Self {
        Self {
            active_slot: None,
            current_drawing_tool: ActiveTool::Pen,
            current_shape_tool: ActiveTool::Rectangle,
            current_shape_icon: ICON_CHECK_BOX_OUTLINE_BLANK,
            current_screenshot_type: Some(ScreenshotType::FullScreen),
            current_stroke_width: 4.0,
        }
    }
}

impl SlotMorphEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self, slot: ToolbarPopoverSlot) -> bool {
        self.active_slot == Some(slot)
    }

    pub fn toggle(&mut self, slot: ToolbarPopoverSlot) {
        if self.active_slot == Some(slot) {
            self.active_slot = None;
        } else {
            self.active_slot = Some(slot);
        }
    }

    pub fn open(&mut self, slot: ToolbarPopoverSlot) {
        self.active_slot = Some(slot);
    }

    pub fn close(&mut self) {
        self.active_slot = None;
    }

    /// Dynamic morphing icon for a slot based on the active sub-tool.
    pub fn slot_icon(&self, slot: ToolbarPopoverSlot) -> &'static str {
        match slot {
            ToolbarPopoverSlot::Drawing => self.current_drawing_tool.icon(),
            ToolbarPopoverSlot::Shape => self.current_shape_icon,
            ToolbarPopoverSlot::Screenshot => self
                .current_screenshot_type
                .map(|s| s.icon())
                .unwrap_or(ICON_PHOTO_CAMERA),
            _ => "",
        }
    }

    /// Updates sub-tool state and morphs icons in response to popover actions.
    pub fn apply_response(&mut self, resp: &PopoverResponse) {
        if let Some(tool) = resp.tool_changed {
            if tool.is_drawing_tool() {
                self.current_drawing_tool = tool;
            } else if tool.is_shape_tool() {
                self.current_shape_tool = tool;
                if let Some(icon) = resp.shape_icon_changed {
                    self.current_shape_icon = icon;
                } else {
                    self.current_shape_icon = tool.icon();
                }
            }
        }
        if let Some(width) = resp.width_changed {
            self.current_stroke_width = width;
        }
        if let Some(snip) = resp.screenshot_triggered {
            self.current_screenshot_type = Some(snip);
        }
        if resp.close_requested {
            self.active_slot = None;
        }
    }

    /// Sets active tool directly (e.g. from keyboard shortcuts) and morphs slot icons.
    pub fn set_tool(&mut self, tool: ActiveTool) {
        if tool.is_drawing_tool() {
            self.current_drawing_tool = tool;
        } else if tool.is_shape_tool() {
            self.current_shape_tool = tool;
            self.current_shape_icon = tool.icon();
        }
    }
}

// ============================================================================
// UI STYLING CONSTANTS (Dark Glassmorphism)
// ============================================================================

const POPOVER_BG: Color32 = Color32::from_rgb(26, 26, 32);
const POPOVER_BORDER: Color32 = Color32::from_rgb(52, 58, 76);
const POPOVER_ROUNDING: f32 = 8.0_f32;

fn popover_frame() -> Frame {
    Frame::none()
        .fill(POPOVER_BG)
        .stroke(Stroke::new(1.0_f32, POPOVER_BORDER))
        .rounding(Rounding::same(POPOVER_ROUNDING))
        .inner_margin(Margin::same(6.0_f32))
        .shadow(egui::epaint::Shadow {
            offset: Vec2::new(0.0_f32, 4.0_f32),
            blur: 8.0_f32,
            spread: 0.0_f32,
            color: Color32::from_black_alpha(140),
        })
}

/// Renders a slot button in the toolbar with a morphing icon.
/// For buttons with popovers, renders a subtle 4px colored indicator dot on the top-right corner.
pub fn render_slot_button(
    ui: &mut Ui,
    icon: &str,
    is_active: bool,
    has_popover: bool,
    is_open: bool,
    tooltip: &str,
) -> Response {
    let (bg, fg) = if is_open {
        (Color32::from_rgb(0, 180, 216), Color32::BLACK)
    } else if is_active {
        (Color32::from_rgb(124, 58, 237), Color32::WHITE)
    } else {
        (Color32::from_rgb(35, 37, 52), Color32::from_rgb(190, 195, 215))
    };

    let btn = egui::Button::new(RichText::new(icon).size(18.0_f32).color(fg))
        .fill(bg)
        .min_size(Vec2::splat(28.0_f32))
        .rounding(Rounding::same(6.0_f32));

    let response = ui.add(btn).on_hover_text(tooltip);

    // Subtle 4px colored indicator dot on the top-right corner
    if has_popover {
        let dot_pos = egui::pos2(response.rect.right() - 4.0_f32, response.rect.top() + 4.0_f32);
        let accent_color = if is_open {
            Color32::from_rgb(0, 255, 255)
        } else if is_active {
            Color32::from_rgb(200, 150, 255)
        } else {
            Color32::from_rgb(130, 140, 175)
        };
        ui.painter().circle_filled(dot_pos, 2.0_f32, accent_color);
    }

    response
}

/// Renders a single slot button in the toolbar displaying a colored circle dot matching current thickness and active color.
/// Clicking opens the Stroke Width presets popover.
pub fn render_stroke_width_button(
    ui: &mut Ui,
    current_width: f32,
    active_color: Color32,
    is_open: bool,
    tooltip: &str,
) -> Response {
    let size = Vec2::splat(28.0_f32);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let (bg, stroke) = if is_open {
        (Color32::from_rgb(0, 180, 216), Stroke::NONE)
    } else if response.hovered() {
        (
            Color32::from_rgb(45, 48, 65),
            Stroke::new(1.0_f32, Color32::from_rgb(70, 75, 100)),
        )
    } else {
        (Color32::from_rgb(35, 37, 52), Stroke::NONE)
    };

    ui.painter().rect_filled(rect, Rounding::same(6.0_f32), bg);
    if stroke != Stroke::NONE {
        ui.painter().rect_stroke(rect, Rounding::same(6.0_f32), stroke);
    }

    // Scale preview dot gracefully inside 28x28 slot:
    // 2px -> 2.5, 4px -> 3.5, 8px -> 5.5, 14px -> 7.5, 24px -> 10.0
    let dot_radius = (2.0_f32 + (current_width / 24.0_f32) * 8.0_f32).clamp(2.5_f32, 10.5_f32);
    let dot_center = rect.center();
    ui.painter().circle_filled(dot_center, dot_radius, active_color);
    ui.painter().circle_stroke(
        dot_center,
        dot_radius,
        Stroke::new(1.0_f32, Color32::from_white_alpha(80)),
    );

    // Subtle 4px colored indicator dot on the top-right corner to indicate popover
    let indicator_pos = egui::pos2(rect.right() - 4.0_f32, rect.top() + 4.0_f32);
    let accent_color = if is_open {
        Color32::from_rgb(0, 255, 255)
    } else {
        Color32::from_rgb(130, 140, 175)
    };
    ui.painter().circle_filled(indicator_pos, 2.0_f32, accent_color);

    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Computes an optimal popover position anchored to a slot button, staying on screen.
/// In Vertical mode, popovers fly out to the side of the toolbar without covering buttons.
fn compute_popover_pos(
    ctx: &Context,
    anchor_rect: Rect,
    estimated_size: Vec2,
    orientation: ToolbarOrientation,
) -> Pos2 {
    let screen = ctx.screen_rect();
    match orientation {
        ToolbarOrientation::Vertical => {
            // Side flyout
            let x = if anchor_rect.center().x < screen.center().x {
                // Docked to left side: flyout to the RIGHT of toolbar
                (anchor_rect.right() + 8.0_f32).min(screen.right() - estimated_size.x - 8.0_f32)
            } else {
                // Docked to right side: flyout to the LEFT of toolbar
                (anchor_rect.left() - estimated_size.x - 8.0_f32).max(8.0_f32)
            };
            let y = anchor_rect
                .top()
                .clamp(8.0_f32, (screen.bottom() - estimated_size.y - 8.0_f32).max(8.0_f32));
            Pos2::new(x, y)
        }
        ToolbarOrientation::Horizontal => {
            let mut x = anchor_rect.left();
            if x + estimated_size.x > screen.right() - 8.0_f32 {
                x = (screen.right() - estimated_size.x - 8.0_f32).max(8.0_f32);
            }

            let y = if anchor_rect.bottom() + estimated_size.y + 8.0_f32 <= screen.bottom() {
                anchor_rect.bottom() + 6.0_f32
            } else {
                (anchor_rect.top() - estimated_size.y - 6.0_f32).max(8.0_f32)
            };

            Pos2::new(x, y)
        }
    }
}

/// Padded popover menu item with hover highlight and optional shortcut or dot preview.
fn render_menu_item(
    ui: &mut Ui,
    icon: Option<&str>,
    label: &str,
    shortcut: Option<&str>,
    is_selected: bool,
    dot_preview: Option<(f32, Color32)>,
) -> Response {
    let item_size = Vec2::new(172.0_f32, 28.0_f32);
    let (rect, response) = ui.allocate_exact_size(item_size, Sense::click());

    let (bg, stroke) = if is_selected {
        (
            Color32::from_rgba_premultiplied(124, 58, 237, 85),
            Stroke::new(1.0_f32, Color32::from_rgb(147, 51, 234)),
        )
    } else if response.hovered() {
        (Color32::from_rgb(42, 45, 62), Stroke::NONE)
    } else {
        (Color32::TRANSPARENT, Stroke::NONE)
    };

    ui.painter().rect_filled(rect, Rounding::same(6.0_f32), bg);
    if stroke != Stroke::NONE {
        ui.painter().rect_stroke(rect, Rounding::same(6.0_f32), stroke);
    }

    if let Some(ic) = icon {
        let icon_pos = Pos2::new(rect.left() + 8.0_f32, rect.center().y);
        let icon_color = if is_selected {
            Color32::from_rgb(0, 212, 255)
        } else {
            Color32::from_rgb(210, 215, 235)
        };
        ui.painter().text(
            icon_pos,
            Align2::LEFT_CENTER,
            ic,
            FontId::proportional(16.0_f32),
            icon_color,
        );
    } else if let Some((radius, color)) = dot_preview {
        let preview_center = Pos2::new(rect.left() + 14.0_f32, rect.center().y);
        ui.painter().circle_filled(preview_center, radius, color);
        ui.painter().circle_stroke(
            preview_center,
            radius,
            Stroke::new(1.0_f32, Color32::from_white_alpha(80)),
        );
    }

    let text_x = if icon.is_some() || dot_preview.is_some() {
        rect.left() + 32.0_f32
    } else {
        rect.left() + 10.0_f32
    };
    let text_pos = Pos2::new(text_x, rect.center().y);
    let text_color = if is_selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(220, 225, 240)
    };
    ui.painter().text(
        text_pos,
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0_f32),
        text_color,
    );

    if let Some(sc) = shortcut {
        let sc_pos = Pos2::new(rect.right() - 8.0_f32, rect.center().y);
        let sc_color = Color32::from_rgb(130, 135, 160);
        ui.painter().text(
            sc_pos,
            Align2::RIGHT_CENTER,
            sc,
            FontId::proportional(11.0_f32),
            sc_color,
        );
    }

    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Detects clicks outside the popover rect (and outside anchor button) to auto-dismiss.
fn detect_outside_click(ctx: &Context, popover_rect: Rect, anchor_rect: Rect) -> bool {
    if ctx.input(|i| i.pointer.any_pressed()) {
        if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
            if !popover_rect.contains(pos) && !anchor_rect.contains(pos) {
                return true;
            }
        }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return true;
    }
    false
}

// ============================================================================
// POPOVER RENDERERS
// ============================================================================

/// Freehand (`ICON_DRAW`), Highlighter (`ICON_HIGHLIGHT`), Text (`ICON_TITLE`).
pub fn render_drawing_popover(
    ctx: &Context,
    anchor_rect: Rect,
    current_tool: ActiveTool,
    orientation: ToolbarOrientation,
) -> PopoverResponse {
    let mut response = PopoverResponse::default();
    let estimated_size = Vec2::new(184.0_f32, 108.0_f32);
    let pos = compute_popover_pos(ctx, anchor_rect, estimated_size, orientation);

    let area_id = egui::Id::new("screenink_popover_drawing");
    let area_res = egui::Area::new(area_id)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            popover_frame().show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0_f32, 2.0_f32);

                    let items = [
                        (ActiveTool::Pen, ICON_DRAW, "Freehand", "P"),
                        (ActiveTool::Highlighter, ICON_HIGHLIGHT, "Highlighter", "H"),
                        (ActiveTool::Text, ICON_TITLE, "Text", "T"),
                    ];

                    for (tool, icon, label, shortcut) in items {
                        let is_sel = current_tool == tool;
                        if render_menu_item(ui, Some(icon), label, Some(shortcut), is_sel, None)
                            .clicked()
                        {
                            response.tool_changed = Some(tool);
                            response.close_requested = true;
                        }
                    }
                });
            });
        });

    let popover_rect = area_res.response.rect;
    if let Some(ptr_pos) = ctx.input(|i| i.pointer.interact_pos()) {
        if popover_rect.contains(ptr_pos) {
            response.is_interacting = true;
        }
    }

    if detect_outside_click(ctx, popover_rect, anchor_rect) {
        response.close_requested = true;
    }

    response
}

/// Unified Shapes Popover:
/// Line (`ICON_HORIZONTAL_RULE`), Rectangle (`ICON_CHECK_BOX_OUTLINE_BLANK`), Circle (`ICON_RADIO_BUTTON_UNCHECKED`), Arrow (`ICON_ARROW_RIGHT_ALT`).
pub fn render_shape_popover(
    ctx: &Context,
    anchor_rect: Rect,
    current_tool: ActiveTool,
    _current_shape_icon: &'static str,
    orientation: ToolbarOrientation,
) -> PopoverResponse {
    let mut response = PopoverResponse::default();
    let estimated_size = Vec2::new(184.0_f32, 138.0_f32);
    let pos = compute_popover_pos(ctx, anchor_rect, estimated_size, orientation);

    let area_id = egui::Id::new("screenink_popover_shape");
    let area_res = egui::Area::new(area_id)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            popover_frame().show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0_f32, 2.0_f32);

                    let items = [
                        (ActiveTool::Line, ICON_HORIZONTAL_RULE, "Line", "L"),
                        (ActiveTool::Rectangle, ICON_CHECK_BOX_OUTLINE_BLANK, "Rectangle", "R"),
                        (ActiveTool::Circle, ICON_RADIO_BUTTON_UNCHECKED, "Circle", "C"),
                        (ActiveTool::Arrow, ICON_ARROW_RIGHT_ALT, "Arrow", "A"),
                    ];

                    for (tool, icon, label, shortcut) in items {
                        let is_sel = current_tool == tool;

                        if render_menu_item(ui, Some(icon), label, Some(shortcut), is_sel, None)
                            .clicked()
                        {
                            response.tool_changed = Some(tool);
                            response.shape_icon_changed = Some(icon);
                            response.close_requested = true;
                        }
                    }
                });
            });
        });

    let popover_rect = area_res.response.rect;
    if let Some(ptr_pos) = ctx.input(|i| i.pointer.interact_pos()) {
        if popover_rect.contains(ptr_pos) {
            response.is_interacting = true;
        }
    }

    if detect_outside_click(ctx, popover_rect, anchor_rect) {
        response.close_requested = true;
    }

    response
}

/// Legacy screenshot popover (Full Screen, Region Snip).
pub fn render_screenshot_popover(
    ctx: &Context,
    anchor_rect: Rect,
    current_type: ScreenshotType,
    orientation: ToolbarOrientation,
) -> PopoverResponse {
    let mut response = PopoverResponse::default();
    let estimated_size = Vec2::new(184.0_f32, 78.0_f32);
    let pos = compute_popover_pos(ctx, anchor_rect, estimated_size, orientation);

    let area_id = egui::Id::new("screenink_popover_screenshot");
    let area_res = egui::Area::new(area_id)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            popover_frame().show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0_f32, 2.0_f32);

                    let items = [
                        (
                            ScreenshotType::FullScreen,
                            ICON_PHOTO_CAMERA,
                            "Full Screen",
                            "PrtScn",
                        ),
                        (ScreenshotType::Region, ICON_CROP, "Region Snip", "Ctrl+Shift+4"),
                    ];

                    for (snip_type, icon, label, shortcut) in items {
                        let is_sel = current_type == snip_type;
                        if render_menu_item(ui, Some(icon), label, Some(shortcut), is_sel, None)
                            .clicked()
                        {
                            response.screenshot_triggered = Some(snip_type);
                            response.close_requested = true;
                        }
                    }
                });
            });
        });

    let popover_rect = area_res.response.rect;
    if let Some(ptr_pos) = ctx.input(|i| i.pointer.interact_pos()) {
        if popover_rect.contains(ptr_pos) {
            response.is_interacting = true;
        }
    }

    if detect_outside_click(ctx, popover_rect, anchor_rect) {
        response.close_requested = true;
    }

    response
}

/// Unified Stroke Width Popover with 5 presets matching demo software:
/// • X-Small (2px)
/// • Small (4px)
/// • Medium (8px)
/// • Large (14px)
/// • X-Large (24px)
pub fn render_stroke_width_popover(
    ctx: &Context,
    anchor_rect: Rect,
    current_width: f32,
    preview_color: Color32,
    orientation: ToolbarOrientation,
) -> PopoverResponse {
    let mut response = PopoverResponse::default();
    let estimated_size = Vec2::new(184.0_f32, 168.0_f32);
    let pos = compute_popover_pos(ctx, anchor_rect, estimated_size, orientation);

    let area_id = egui::Id::new("screenink_popover_strokewidth");
    let area_res = egui::Area::new(area_id)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            popover_frame().show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0_f32, 2.0_f32);

                    let presets: [(f32, &str, f32, &str); 5] = [
                        (2.0_f32, "X-Small (2px)", 2.0_f32, "["),
                        (4.0_f32, "Small (4px)", 3.5_f32, ""),
                        (8.0_f32, "Medium (8px)", 5.5_f32, ""),
                        (14.0_f32, "Large (14px)", 8.0_f32, ""),
                        (24.0_f32, "X-Large (24px)", 10.5_f32, "]"),
                    ];

                    for (width, label, dot_radius, shortcut) in presets {
                        let is_sel = (current_width - width).abs() < 1.0_f32;
                        let sc = if shortcut.is_empty() {
                            None
                        } else {
                            Some(shortcut)
                        };
                        let dot = Some((dot_radius, preview_color));

                        if render_menu_item(ui, None, label, sc, is_sel, dot).clicked() {
                            response.width_changed = Some(width);
                            response.close_requested = true;
                        }
                    }
                });
            });
        });

    let popover_rect = area_res.response.rect;
    if let Some(ptr_pos) = ctx.input(|i| i.pointer.interact_pos()) {
        if popover_rect.contains(ptr_pos) {
            response.is_interacting = true;
        }
    }

    if detect_outside_click(ctx, popover_rect, anchor_rect) {
        response.close_requested = true;
    }

    response
}

/// Dispatches popover rendering for the active slot.
pub fn render_popover(
    ctx: &Context,
    slot: ToolbarPopoverSlot,
    anchor_rect: Rect,
    state: &SlotMorphEngine,
    current_color: Color32,
    orientation: ToolbarOrientation,
) -> PopoverResponse {
    match slot {
        ToolbarPopoverSlot::Drawing => {
            render_drawing_popover(ctx, anchor_rect, state.current_drawing_tool, orientation)
        }
        ToolbarPopoverSlot::Shape => render_shape_popover(
            ctx,
            anchor_rect,
            state.current_shape_tool,
            state.current_shape_icon,
            orientation,
        ),
        ToolbarPopoverSlot::StrokeWidth => render_stroke_width_popover(
            ctx,
            anchor_rect,
            state.current_stroke_width,
            current_color,
            orientation,
        ),
        _ => PopoverResponse::default(),
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slot_morph_initial_icons() {
        let engine = SlotMorphEngine::new();
        assert_eq!(engine.slot_icon(ToolbarPopoverSlot::Drawing), ICON_DRAW);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_CHECK_BOX_OUTLINE_BLANK
        );
        assert_eq!(engine.current_stroke_width, 4.0);
    }

    #[test]
    fn test_slot_morphing_drawing_tool() {
        let mut engine = SlotMorphEngine::new();
        let resp = PopoverResponse {
            tool_changed: Some(ActiveTool::Highlighter),
            close_requested: true,
            ..Default::default()
        };
        engine.apply_response(&resp);
        assert_eq!(engine.current_drawing_tool, ActiveTool::Highlighter);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Drawing),
            ICON_HIGHLIGHT
        );
        assert_eq!(engine.active_slot, None);

        let resp2 = PopoverResponse {
            tool_changed: Some(ActiveTool::Text),
            close_requested: true,
            ..Default::default()
        };
        engine.apply_response(&resp2);
        assert_eq!(engine.current_drawing_tool, ActiveTool::Text);
        assert_eq!(engine.slot_icon(ToolbarPopoverSlot::Drawing), ICON_TITLE);
    }

    #[test]
    fn test_slot_morphing_shape_tool() {
        let mut engine = SlotMorphEngine::new();
        assert_eq!(engine.current_shape_tool, ActiveTool::Rectangle);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_CHECK_BOX_OUTLINE_BLANK
        );

        let resp = PopoverResponse {
            tool_changed: Some(ActiveTool::Arrow),
            shape_icon_changed: Some(ICON_ARROW_RIGHT_ALT),
            close_requested: true,
            ..Default::default()
        };
        engine.apply_response(&resp);
        assert_eq!(engine.current_shape_tool, ActiveTool::Arrow);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_ARROW_RIGHT_ALT
        );

        let resp2 = PopoverResponse {
            tool_changed: Some(ActiveTool::Circle),
            shape_icon_changed: Some(ICON_RADIO_BUTTON_UNCHECKED),
            close_requested: true,
            ..Default::default()
        };
        engine.apply_response(&resp2);
        assert_eq!(engine.current_shape_tool, ActiveTool::Circle);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_RADIO_BUTTON_UNCHECKED
        );

        let resp4 = PopoverResponse {
            tool_changed: Some(ActiveTool::Line),
            shape_icon_changed: Some(ICON_HORIZONTAL_RULE),
            close_requested: true,
            ..Default::default()
        };
        engine.apply_response(&resp4);
        assert_eq!(engine.current_shape_tool, ActiveTool::Line);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_HORIZONTAL_RULE
        );
    }

    #[test]
    fn test_slot_morphing_stroke_width() {
        let mut engine = SlotMorphEngine::new();
        assert_eq!(engine.current_stroke_width, 4.0);

        engine.apply_response(&PopoverResponse {
            width_changed: Some(2.0_f32),
            ..Default::default()
        });
        assert_eq!(engine.current_stroke_width, 2.0);

        engine.apply_response(&PopoverResponse {
            width_changed: Some(8.0_f32),
            ..Default::default()
        });
        assert_eq!(engine.current_stroke_width, 8.0);

        engine.apply_response(&PopoverResponse {
            width_changed: Some(14.0_f32),
            ..Default::default()
        });
        assert_eq!(engine.current_stroke_width, 14.0);

        engine.apply_response(&PopoverResponse {
            width_changed: Some(24.0_f32),
            ..Default::default()
        });
        assert_eq!(engine.current_stroke_width, 24.0);
    }

    #[test]
    fn test_toggle_slot() {
        let mut engine = SlotMorphEngine::new();
        assert_eq!(engine.active_slot, None);

        engine.toggle(ToolbarPopoverSlot::Drawing);
        assert_eq!(engine.active_slot, Some(ToolbarPopoverSlot::Drawing));
        assert!(engine.is_open(ToolbarPopoverSlot::Drawing));

        engine.toggle(ToolbarPopoverSlot::Drawing);
        assert_eq!(engine.active_slot, None);
        assert!(!engine.is_open(ToolbarPopoverSlot::Drawing));

        engine.toggle(ToolbarPopoverSlot::Shape);
        assert_eq!(engine.active_slot, Some(ToolbarPopoverSlot::Shape));

        engine.close();
        assert_eq!(engine.active_slot, None);
    }

    #[test]
    fn test_set_tool_direct() {
        let mut engine = SlotMorphEngine::new();
        engine.set_tool(ActiveTool::Highlighter);
        assert_eq!(engine.current_drawing_tool, ActiveTool::Highlighter);
        assert_eq!(engine.slot_icon(ToolbarPopoverSlot::Drawing), ICON_HIGHLIGHT);

        engine.set_tool(ActiveTool::Text);
        assert_eq!(engine.current_drawing_tool, ActiveTool::Text);
        assert_eq!(engine.slot_icon(ToolbarPopoverSlot::Drawing), ICON_TITLE);

        engine.set_tool(ActiveTool::Arrow);
        assert_eq!(engine.current_shape_tool, ActiveTool::Arrow);
        assert_eq!(engine.slot_icon(ToolbarPopoverSlot::Shape), ICON_ARROW_RIGHT_ALT);

        engine.set_tool(ActiveTool::Circle);
        assert_eq!(engine.current_shape_tool, ActiveTool::Circle);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_RADIO_BUTTON_UNCHECKED
        );

        engine.set_tool(ActiveTool::Line);
        assert_eq!(engine.current_shape_tool, ActiveTool::Line);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_HORIZONTAL_RULE
        );

        engine.set_tool(ActiveTool::Rectangle);
        assert_eq!(engine.current_shape_tool, ActiveTool::Rectangle);
        assert_eq!(
            engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_CHECK_BOX_OUTLINE_BLANK
        );
    }

    #[test]
    fn test_render_shape_popover() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let anchor = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(32.0, 32.0));
            let resp = render_shape_popover(
                ctx,
                anchor,
                ActiveTool::Line,
                ICON_HORIZONTAL_RULE,
                ToolbarOrientation::Horizontal,
            );
            assert_eq!(resp.tool_changed, None);
            assert!(!resp.close_requested);
        });
    }

    #[test]
    fn test_render_stroke_width_popover() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let anchor = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(32.0, 32.0));
            let resp = render_stroke_width_popover(
                ctx,
                anchor,
                4.0,
                Color32::RED,
                ToolbarOrientation::Horizontal,
            );
            assert_eq!(resp.width_changed, None);
            assert!(!resp.close_requested);
        });
    }

    #[test]
    fn test_render_stroke_width_button() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let resp = render_stroke_width_button(
                    ui,
                    4.0,
                    Color32::from_rgb(255, 60, 60),
                    false,
                    "Stroke Width",
                );
                assert_eq!(resp.rect.width(), 28.0);
                assert_eq!(resp.rect.height(), 28.0);
            });
        });
    }

    #[test]
    fn test_render_drawing_popover() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let anchor = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(32.0, 32.0));
            let resp = render_drawing_popover(
                ctx,
                anchor,
                ActiveTool::Text,
                ToolbarOrientation::Horizontal,
            );
            assert_eq!(resp.tool_changed, None);
            assert!(!resp.close_requested);
        });
    }

    #[test]
    fn test_toolbar_popover_slot_names() {
        assert_eq!(ToolbarPopoverSlot::Drawing.name(), "Drawing Tools");
        assert_eq!(ToolbarPopoverSlot::Shape.name(), "Shape Tools");
        assert_eq!(ToolbarPopoverSlot::StrokeWidth.name(), "Stroke Width");
        assert_eq!(ToolbarPopoverSlot::Screenshot.name(), "Screenshot");
    }

    #[test]
    fn test_screenshot_type_properties() {
        assert_eq!(ScreenshotType::FullScreen.name(), "Full Screen");
        assert_eq!(ScreenshotType::FullScreen.icon(), ICON_PHOTO_CAMERA);
        assert_eq!(ScreenshotType::FullScreen.shortcut(), "PrtScn");

        assert_eq!(ScreenshotType::Region.name(), "Region Snip");
        assert_eq!(ScreenshotType::Region.icon(), ICON_CROP);
        assert_eq!(ScreenshotType::Region.shortcut(), "Ctrl+Shift+4");
    }
}
