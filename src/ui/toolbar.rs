use std::collections::HashMap;
use egui::{
    vec2, Color32, CursorIcon, Frame, Margin, Rect, Response, RichText, Rounding, Sense, Stroke, Ui, Vec2,
};
use egui_material_icons::icons::{
    ICON_AUTO_AWESOME, ICON_CLOSE, ICON_DARK_MODE, ICON_DELETE, ICON_DELETE_SWEEP,
    ICON_DESKTOP_WINDOWS, ICON_DRAW, ICON_FOLDER_OPEN, ICON_LIGHT_MODE, ICON_MOUSE,
    ICON_PAN_TOOL_ALT, ICON_REDO, ICON_SAVE, ICON_SCREEN_ROTATION, ICON_SETTINGS,
    ICON_UNDO, ICON_VISIBILITY, ICON_VISIBILITY_OFF,
};
use crate::state::{ActiveTool, CanvasBackground, InteractionMode};
use crate::ui::popovers::{render_popover, render_slot_button, ScreenshotType};
use crate::ui::toolbar_state::{ToolbarOrientation, ToolbarPopoverSlot, ToolbarState};

pub struct ToolbarResponse {
    pub mode_changed: Option<InteractionMode>,
    pub tool_changed: Option<ActiveTool>,
    pub color_changed: Option<Color32>,
    pub width_changed: Option<f32>,
    pub bg_changed: Option<CanvasBackground>,
    pub undo: bool,
    pub redo: bool,
    pub clear: bool,
    pub toggle_visibility: bool,
    pub close: bool,
    pub drag_delta: Vec2,
    pub is_dragging: bool,
    pub save: bool,
    pub load: bool,
    pub orientation_changed: Option<ToolbarOrientation>,
    pub minimized_changed: Option<bool>,
    pub open_settings: bool,
    pub trigger_screenshot: bool,
    pub trigger_full_screenshot: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_toolbar(
    ui: &mut Ui,
    state: &mut ToolbarState,
    current_mode: InteractionMode,
    current_tool: ActiveTool,
    current_color: Color32,
    current_width: f32,
    current_bg: CanvasBackground,
    visible: bool,
    color_picker: &mut crate::ui::ColorPicker,
) -> ToolbarResponse {
    if color_picker.current_color != current_color {
        color_picker.set_color(current_color);
    }

    let mut response = ToolbarResponse {
        mode_changed: None,
        tool_changed: None,
        color_changed: None,
        width_changed: None,
        bg_changed: None,
        undo: false,
        redo: false,
        clear: false,
        toggle_visibility: false,
        close: false,
        drag_delta: Vec2::ZERO,
        is_dragging: false,
        save: false,
        load: false,
        orientation_changed: None,
        minimized_changed: None,
        open_settings: false,
        trigger_screenshot: false,
        trigger_full_screenshot: false,
    };

    // Smooth minimize / expand animation progress
    let anim_id = ui.make_persistent_id("screenink_toolbar_expand_animation");
    let target_expanded = !state.minimized;
    let raw_t = ui.ctx().animate_bool_with_time(
        anim_id,
        target_expanded,
        crate::ui::animation::DEFAULT_ANIMATION_DURATION,
    );
    state.animator.linear_progress = raw_t;
    let eased_t = crate::ui::animation::ease_out_cubic(raw_t);

    // 1. Minimized State: Single 44x44 circular squircle button with glowing accent ring
    if eased_t <= 0.005 {
        render_minimized_badge(ui, state, &mut response);
        return response;
    }

    let current_rounding = crate::ui::animation::lerp_f32(
        crate::ui::animation::COLLAPSED_ROUNDING,
        state.rounding,
        eased_t,
    );
    let alpha_factor = crate::ui::animation::content_alpha(eased_t);

    // 2. Expanded State: Markury Floating Pill Styling (#1e1e24 background, live opacity, rounding, and border)
    let bg_color = Color32::from_rgba_unmultiplied(30, 30, 36, (state.opacity as f32 * eased_t.max(0.6)) as u8);
    let accent_stroke = if state.border_visible {
        Stroke::new(crate::ui::animation::lerp_f32(1.8, 1.5, eased_t), state.theme_accent)
    } else {
        Stroke::NONE
    };

    let shadow = if state.blur_amount > 0.0 {
        egui::epaint::Shadow {
            offset: Vec2::new(0.0_f32, 2.0_f32),
            blur: (state.blur_amount * 1.5 * eased_t).clamp(4.0, 30.0),
            spread: (state.blur_amount * 0.5 * eased_t).clamp(1.0, 10.0),
            color: Color32::from_black_alpha((120.0 + (state.blur_amount * 5.0).min(100.0)) as u8),
        }
    } else {
        egui::epaint::Shadow {
            offset: Vec2::new(0.0_f32, 4.0_f32),
            blur: 8.0_f32 * eased_t,
            spread: 0.0_f32,
            color: Color32::from_black_alpha((100.0 * eased_t) as u8),
        }
    };

    let mut interactive_rects: Vec<Rect> = Vec::new();
    let mut slot_anchors: HashMap<ToolbarPopoverSlot, Rect> = HashMap::new();

    let inner_margin = match state.orientation {
        ToolbarOrientation::Horizontal => Margin::same(6.0_f32),
        ToolbarOrientation::Vertical => Margin::symmetric(8.0_f32, 8.0_f32),
    };

    let frame = Frame::none()
        .fill(bg_color)
        .stroke(accent_stroke)
        .rounding(Rounding::same(current_rounding))
        .inner_margin(inner_margin)
        .shadow(shadow);

    let frame_resp = frame.show(ui, |ui| {
        if alpha_factor < 0.05 {
            let (rect, badge_resp) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::click_and_drag());
            render_brand_logo_icon(ui, rect.center(), 24.0, state.theme_accent);
            if badge_resp.clicked() {
                state.minimized = false;
                response.minimized_changed = Some(false);
            }
            if badge_resp.dragged() {
                response.drag_delta = badge_resp.drag_delta();
                response.is_dragging = true;
            }
            return;
        }

        ui.multiply_opacity(alpha_factor);

        match state.orientation {
            ToolbarOrientation::Horizontal => {
                render_horizontal_toolbar(
                    ui,
                    state,
                    &mut response,
                    &mut interactive_rects,
                    &mut slot_anchors,
                    current_mode,
                    current_tool,
                    current_color,
                    current_width,
                    current_bg,
                    visible,
                    color_picker,
                );
            }
            ToolbarOrientation::Vertical => {
                ui.set_width(60.0);
                ui.set_max_width(60.0);
                render_vertical_toolbar(
                    ui,
                    state,
                    &mut response,
                    &mut interactive_rects,
                    &mut slot_anchors,
                    current_mode,
                    current_tool,
                    current_color,
                    current_width,
                    current_bg,
                    visible,
                    color_picker,
                );
            }
        }
    });

    // Subtle frosted glass specular inner highlight when blur is enabled
    if state.blur_amount > 0.0 {
        let frame_rect = frame_resp.response.rect;
        let highlight_stroke = Stroke::new(
            1.0_f32,
            Color32::from_white_alpha((20.0 + state.blur_amount * 2.0).min(60.0) as u8),
        );
        let pad = state.rounding.min(8.0_f32);
        ui.painter().line_segment(
            [
                egui::Pos2::new(frame_rect.min.x + pad, frame_rect.min.y + 0.5),
                egui::Pos2::new(frame_rect.max.x - pad, frame_rect.min.y + 0.5),
            ],
            highlight_stroke,
        );
    }

    // 3. Render active Popover Menu if open (anchored to clicked slot)
    if let Some(open_slot) = state.open_popover {
        if let Some(&anchor_rect) = slot_anchors.get(&open_slot) {
            let pop_resp = render_popover(
                ui.ctx(),
                open_slot,
                anchor_rect,
                &state.morph_engine,
                current_color,
                state.orientation,
            );
            if let Some(tool) = pop_resp.tool_changed {
                response.tool_changed = Some(tool);
                response.mode_changed = Some(InteractionMode::Draw);
                state.morph_engine.set_tool(tool);
                state.active_drawing_slot = state.morph_engine.current_drawing_tool;
                state.active_shape_slot = state.morph_engine.current_shape_tool;
            }
            if let Some(icon) = pop_resp.shape_icon_changed {
                state.morph_engine.current_shape_icon = icon;
            }
            if let Some(w) = pop_resp.width_changed {
                response.width_changed = Some(w);
                state.morph_engine.current_stroke_width = w;
            }
            if let Some(snip) = pop_resp.screenshot_triggered {
                match snip {
                    ScreenshotType::FullScreen => response.trigger_full_screenshot = true,
                    ScreenshotType::Region => response.trigger_screenshot = true,
                }
            }
            if pop_resp.close_requested {
                state.open_popover = None;
            }
        }
    }

    // 3. Allow dragging the toolbar by clicking any empty space/padding on the toolbar frame
    let frame_rect = frame_resp.response.rect;
    let pointer = ui.input(|i| i.pointer.clone());

    if pointer.primary_down() {
        if let Some(press_origin) = pointer.press_origin() {
            if frame_rect.contains(press_origin) {
                let over_button = interactive_rects.iter().any(|r| r.contains(press_origin));
                if !over_button {
                    response.is_dragging = true;
                    let delta = pointer.delta();
                    if delta != Vec2::ZERO {
                        response.drag_delta = delta;
                    }
                }
            }
        }
    }

    if let Some(hover_pos) = pointer.hover_pos() {
        if frame_rect.contains(hover_pos) {
            let over_button = interactive_rects.iter().any(|r| r.contains(hover_pos));
            if !over_button {
                let cursor = if pointer.primary_down() {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::Grab
                };
                ui.ctx().set_cursor_icon(cursor);
            }
        }
    }

    response
}

static BRAND_LOGO_IMAGE: std::sync::OnceLock<egui::ColorImage> = std::sync::OnceLock::new();

fn get_brand_logo_image() -> &'static egui::ColorImage {
    BRAND_LOGO_IMAGE.get_or_init(|| {
        let png_bytes = include_bytes!("../../assets/logo_white_128.png");
        let img = image::load_from_memory(png_bytes)
            .expect("Failed to load embedded logo")
            .to_rgba8();
        let (w, h) = img.dimensions();
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw())
    })
}

/// Renders the ScreenInk dynamic brand logo icon into the given rect, tinted with `color`.
pub fn render_brand_logo_icon(ui: &mut Ui, center: egui::Pos2, size: f32, color: Color32) {
    let texture_id = egui::Id::new("screenink_brand_logo_texture");
    let maybe_tex: Option<egui::TextureHandle> = ui.ctx().data(|d| d.get_temp(texture_id));
    let texture = match maybe_tex {
        Some(tex) => tex,
        None => {
            let tex = ui.ctx().load_texture(
                "screenink_brand_logo",
                get_brand_logo_image().clone(),
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(texture_id, tex.clone()));
            tex
        }
    };

    let icon_rect = Rect::from_center_size(center, Vec2::splat(size));
    ui.painter().image(
        texture.id(),
        icon_rect,
        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        color,
    );
}

/// Renders the single 44x44 circular badge when toolbar is minimized.
fn render_minimized_badge(
    ui: &mut Ui,
    state: &mut ToolbarState,
    response: &mut ToolbarResponse,
) {
    let size = Vec2::splat(44.0);
    let (rect, badge_resp) = ui.allocate_exact_size(size, Sense::click_and_drag());

    if badge_resp.clicked() {
        state.minimized = false;
        response.minimized_changed = Some(false);
    }
    if badge_resp.dragged() {
        response.drag_delta = badge_resp.drag_delta();
        response.is_dragging = true;
    }
    if badge_resp.is_pointer_button_down_on() {
        response.is_dragging = true;
    }

    let bg_color = if badge_resp.is_pointer_button_down_on() {
        Color32::from_rgb(45, 48, 65)
    } else if badge_resp.hovered() {
        Color32::from_rgb(38, 40, 54)
    } else {
        Color32::from_rgb(30, 30, 36)
    };

    let border_stroke = if badge_resp.hovered() {
        Stroke::new(2.0_f32, Color32::WHITE)
    } else {
        Stroke::new(1.8_f32, state.theme_accent)
    };

    // Circular squircle 44x44 badge
    ui.painter().rect_filled(rect, Rounding::same(22.0), bg_color);
    ui.painter().rect_stroke(rect, Rounding::same(22.0), border_stroke);

    // Custom ScreenInk brand logo icon
    let icon_color = if badge_resp.hovered() {
        Color32::WHITE
    } else {
        state.theme_accent
    };
    render_brand_logo_icon(ui, rect.center(), 24.0, icon_color);

    let cursor = if badge_resp.is_pointer_button_down_on() {
        CursorIcon::Grabbing
    } else {
        CursorIcon::PointingHand
    };

    badge_resp
        .on_hover_cursor(cursor)
        .on_hover_text("ScreenInk (Collapsed) - Click to expand toolbar, drag to reposition");
}

/// Renders the far-left / top 40x40 brand logo button. Clicking it minimizes the toolbar.
fn render_brand_logo_button(
    ui: &mut Ui,
    theme_accent: Color32,
    tooltip: &str,
) -> Response {
    let size = Vec2::splat(40.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());

    let bg_color = if resp.is_pointer_button_down_on() {
        Color32::from_rgb(45, 48, 65)
    } else if resp.hovered() {
        Color32::from_rgb(38, 40, 54)
    } else {
        Color32::from_rgb(24, 25, 34)
    };

    let border_color = if resp.hovered() {
        Color32::WHITE
    } else {
        theme_accent
    };

    // Circular squircle 40x40 button
    ui.painter().rect_filled(rect, Rounding::same(20.0), bg_color);
    ui.painter().rect_stroke(rect, Rounding::same(20.0), Stroke::new(1.5_f32, border_color));

    // Custom ScreenInk brand logo icon
    let icon_color = if resp.hovered() {
        Color32::WHITE
    } else {
        theme_accent
    };
    render_brand_logo_icon(ui, rect.center(), 22.0, icon_color);

    let cursor = if resp.is_pointer_button_down_on() {
        CursorIcon::Grabbing
    } else {
        CursorIcon::PointingHand
    };

    resp.on_hover_cursor(cursor).on_hover_text(tooltip)
}

/// Horizontal Toolbar Layout (Top / Bottom pill)
#[allow(clippy::too_many_arguments)]
fn render_horizontal_toolbar(
    ui: &mut Ui,
    state: &mut ToolbarState,
    response: &mut ToolbarResponse,
    interactive_rects: &mut Vec<Rect>,
    slot_anchors: &mut HashMap<ToolbarPopoverSlot, Rect>,
    current_mode: InteractionMode,
    current_tool: ActiveTool,
    current_color: Color32,
    current_width: f32,
    current_bg: CanvasBackground,
    visible: bool,
    color_picker: &mut crate::ui::ColorPicker,
) {
    ui.horizontal(|ui| {
        // 1. Brand Logo Button (40x40) - Far Left
        let brand_resp = render_brand_logo_button(
            ui,
            state.theme_accent,
            "ScreenInk - Click to collapse toolbar (Minimize), drag to reposition",
        );
        interactive_rects.push(brand_resp.rect);
        if brand_resp.clicked() {
            state.minimized = true;
            response.minimized_changed = Some(true);
        }
        if brand_resp.dragged() {
            response.drag_delta = brand_resp.drag_delta();
            response.is_dragging = true;
        }
        if brand_resp.is_pointer_button_down_on() {
            response.is_dragging = true;
        }

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 2. Interaction Mode Buttons
        let draw_active = current_mode == InteractionMode::Draw;
        let btn_draw = icon_mode_button(ui, ICON_DRAW, draw_active, "Draw Mode (P / Alt+D)");
        interactive_rects.push(btn_draw.rect);
        if btn_draw.clicked() {
            response.mode_changed = Some(InteractionMode::Draw);
        }

        let select_active = current_mode == InteractionMode::Select;
        let btn_select = icon_mode_button(ui, ICON_PAN_TOOL_ALT, select_active, "Select & Transform (V / Alt+S)");
        interactive_rects.push(btn_select.rect);
        if btn_select.clicked() {
            response.mode_changed = Some(InteractionMode::Select);
        }

        let passthrough_active = current_mode == InteractionMode::PassThrough;
        let btn_pass = icon_mode_button(ui, ICON_MOUSE, passthrough_active, "Pass-Through to Desktop (Space / Ctrl+Shift+A)");
        interactive_rects.push(btn_pass.rect);
        if btn_pass.clicked() {
            response.mode_changed = Some(InteractionMode::PassThrough);
        }

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // Contextual Mode Banners
        if current_mode == InteractionMode::PassThrough {
            ui.label(
                RichText::new("⚡ Desktop Active")
                    .color(Color32::from_rgb(0, 212, 255))
                    .strong(),
            );
            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
        } else if current_mode == InteractionMode::Select {
            ui.label(
                RichText::new("Select Mode")
                    .color(Color32::from_rgb(180, 205, 235)),
            );
            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
        }

        // 3. Clustered Drawing & Shape Tools (when in Draw Mode)
        if current_mode == InteractionMode::Draw {
            // 3.1 Drawing Tools Slot (Freehand, Highlighter, Text) with dynamic morphing icon
            let is_draw_open = state.open_popover == Some(ToolbarPopoverSlot::Drawing);
            let is_draw_tool_active = current_tool.is_drawing_tool();
            let draw_icon = state.morph_engine.slot_icon(ToolbarPopoverSlot::Drawing);
            let btn_draw_slot = render_slot_button(
                ui,
                draw_icon,
                is_draw_tool_active,
                true,
                is_draw_open,
                "Drawing Tools (Freehand, Highlighter, Text) - Click to activate, click again or right-click for sub-tools",
            );
            interactive_rects.push(btn_draw_slot.rect);
            slot_anchors.insert(ToolbarPopoverSlot::Drawing, btn_draw_slot.rect);
            if btn_draw_slot.clicked() {
                if !is_draw_tool_active {
                    response.tool_changed = Some(state.morph_engine.current_drawing_tool);
                } else {
                    state.open_popover = if is_draw_open { None } else { Some(ToolbarPopoverSlot::Drawing) };
                }
            }
            if btn_draw_slot.secondary_clicked() {
                state.open_popover = if is_draw_open { None } else { Some(ToolbarPopoverSlot::Drawing) };
            }

            // 3.2 Unified Shapes Dropdown Slot (Line, Rectangle, Circle, Ellipse, Arrow)
            let is_shape_open = state.open_popover == Some(ToolbarPopoverSlot::Shape);
            let is_shape_active = current_tool.is_shape_tool();
            let shape_icon = state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape);
            let btn_shape_slot = render_slot_button(
                ui,
                shape_icon,
                is_shape_active,
                true,
                is_shape_open,
                "Shapes (Line, Rectangle, Circle, Arrow) - Click to activate, click again or right-click for options",
            );
            interactive_rects.push(btn_shape_slot.rect);
            slot_anchors.insert(ToolbarPopoverSlot::Shape, btn_shape_slot.rect);
            if btn_shape_slot.clicked() {
                if !is_shape_active {
                    response.tool_changed = Some(state.morph_engine.current_shape_tool);
                } else {
                    state.open_popover = if is_shape_open { None } else { Some(ToolbarPopoverSlot::Shape) };
                }
            }
            if btn_shape_slot.secondary_clicked() {
                state.open_popover = if is_shape_open { None } else { Some(ToolbarPopoverSlot::Shape) };
            }

            // 3.3 Ephemeral Laser Pointer Button
            let is_laser_active = current_tool == ActiveTool::Laser;
            let btn_laser = icon_tool_button(ui, ICON_AUTO_AWESOME, is_laser_active, "Ephemeral Laser Pointer (K)");
            interactive_rects.push(btn_laser.rect);
            if btn_laser.clicked() {
                response.tool_changed = Some(ActiveTool::Laser);
            }

            // 3.4 Eraser Button
            let is_eraser_active = current_tool == ActiveTool::Eraser;
            let btn_eraser = icon_tool_button(ui, ICON_DELETE, is_eraser_active, "Eraser (E)");
            interactive_rects.push(btn_eraser.rect);
            if btn_eraser.clicked() {
                response.tool_changed = Some(ActiveTool::Eraser);
            }

            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
        }

        // 4. Markury Color System: 1 Larger Active Swatch + 2x2 Preset Swatches
        if current_mode == InteractionMode::Draw || current_mode == InteractionMode::Select {
            if let Some(color) = color_picker.render_swatches(ui) {
                response.color_changed = Some(color);
            }

            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);

            // 5. Unified Stroke Width Dropdown Slot (2px, 4px, 8px, 14px, 24px)
            let is_width_open = state.open_popover == Some(ToolbarPopoverSlot::StrokeWidth);
            let btn_width = crate::ui::popovers::render_stroke_width_button(
                ui,
                current_width,
                current_color,
                is_width_open,
                "Stroke Width (2px, 4px, 8px, 14px, 24px) - Click for presets [ [ / ] ]",
            );
            interactive_rects.push(btn_width.rect);
            slot_anchors.insert(ToolbarPopoverSlot::StrokeWidth, btn_width.rect);
            if btn_width.clicked() || btn_width.secondary_clicked() {
                state.open_popover = if is_width_open { None } else { Some(ToolbarPopoverSlot::StrokeWidth) };
            }

            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
        }

        // 7. History & Document Controls
        let undo_btn = icon_action_button(ui, ICON_UNDO, "Undo (Ctrl+Z)");
        interactive_rects.push(undo_btn.rect);
        if undo_btn.clicked() {
            response.undo = true;
        }

        let redo_btn = icon_action_button(ui, ICON_REDO, "Redo (Ctrl+Y)");
        interactive_rects.push(redo_btn.rect);
        if redo_btn.clicked() {
            response.redo = true;
        }

        let clear_btn = icon_action_button(ui, ICON_DELETE_SWEEP, "Clear All Annotations (Ctrl+Shift+Delete)");
        interactive_rects.push(clear_btn.rect);
        if clear_btn.clicked() {
            response.clear = true;
        }

        let (eye_icon, eye_tooltip) = if visible {
            (ICON_VISIBILITY, "Hide Annotations (Ctrl+Shift+H)")
        } else {
            (ICON_VISIBILITY_OFF, "Show Annotations (Ctrl+Shift+H)")
        };
        let eye_btn = icon_action_button(ui, eye_icon, eye_tooltip);
        interactive_rects.push(eye_btn.rect);
        if eye_btn.clicked() {
            response.toggle_visibility = true;
        }

        let save_btn = icon_action_button(ui, ICON_SAVE, "Save Annotations (Ctrl+S)");
        interactive_rects.push(save_btn.rect);
        if save_btn.clicked() {
            response.save = true;
        }

        let load_btn = icon_action_button(ui, ICON_FOLDER_OPEN, "Load Annotations from JSON");
        interactive_rects.push(load_btn.rect);
        if load_btn.clicked() {
            response.load = true;
        }

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 8. Canvas Background Switcher
        let desk_active = current_bg == CanvasBackground::Transparent;
        let desk_btn = icon_bg_button(ui, ICON_DESKTOP_WINDOWS, desk_active, "Transparent Desktop Overlay (Ctrl+Shift+D)");
        interactive_rects.push(desk_btn.rect);
        if desk_btn.clicked() {
            response.bg_changed = Some(CanvasBackground::Transparent);
        }

        let white_active = current_bg == CanvasBackground::Whiteboard;
        let white_btn = icon_bg_button(ui, ICON_LIGHT_MODE, white_active, "Opaque Whiteboard Canvas (Ctrl+Shift+W)");
        interactive_rects.push(white_btn.rect);
        if white_btn.clicked() {
            response.bg_changed = Some(CanvasBackground::Whiteboard);
        }

        let black_active = current_bg == CanvasBackground::Blackboard;
        let black_btn = icon_bg_button(ui, ICON_DARK_MODE, black_active, "Opaque Blackboard Canvas (Ctrl+Shift+B)");
        interactive_rects.push(black_btn.rect);
        if black_btn.clicked() {
            response.bg_changed = Some(CanvasBackground::Blackboard);
        }

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 9. Orientation Toggle Button
        let orient_btn = icon_action_button(
            ui,
            ICON_SCREEN_ROTATION,
            "Switch to Vertical Toolbar (Dock to Side)",
        );
        interactive_rects.push(orient_btn.rect);
        if orient_btn.clicked() {
            state.toggle_orientation();
            response.orientation_changed = Some(state.orientation);
        }

        ui.add_space(3.0);

        // Settings Button
        let settings_btn = icon_action_button(
            ui,
            ICON_SETTINGS,
            "Settings & Hotkeys",
        );
        interactive_rects.push(settings_btn.rect);
        if settings_btn.clicked() {
            response.open_settings = true;
        }

        ui.add_space(5.0);
        ui.separator();
        ui.add_space(5.0);

        // 10. Close Button
        let close_resp = render_close_button(ui);
        interactive_rects.push(close_resp.rect);
        if close_resp.clicked() {
            response.close = true;
        }
    });
}

/// Vertical Toolbar Layout (Left / Right side dock)
#[allow(clippy::too_many_arguments)]
fn render_vertical_toolbar(
    ui: &mut Ui,
    state: &mut ToolbarState,
    response: &mut ToolbarResponse,
    interactive_rects: &mut Vec<Rect>,
    slot_anchors: &mut HashMap<ToolbarPopoverSlot, Rect>,
    current_mode: InteractionMode,
    current_tool: ActiveTool,
    current_color: Color32,
    current_width: f32,
    current_bg: CanvasBackground,
    visible: bool,
    color_picker: &mut crate::ui::ColorPicker,
) {
    ui.set_width(60.0);
    ui.set_max_width(60.0);
    ui.vertical_centered(|ui| {
        ui.set_width(60.0);
        ui.set_max_width(60.0);

        // 1. Brand Logo Button (40x40) - Centered Top
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            let brand_resp = render_brand_logo_button(
                ui,
                state.theme_accent,
                "ScreenInk - Click to collapse toolbar (Minimize), drag to reposition",
            );
            interactive_rects.push(brand_resp.rect);
            if brand_resp.clicked() {
                state.minimized = true;
                response.minimized_changed = Some(true);
            }
            if brand_resp.dragged() {
                response.drag_delta = brand_resp.drag_delta();
                response.is_dragging = true;
            }
            if brand_resp.is_pointer_button_down_on() {
                response.is_dragging = true;
            }
        });

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 2. Interaction Modes (2x2 Compact Cluster)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let draw_active = current_mode == InteractionMode::Draw;
            let btn_draw = icon_mode_button(ui, ICON_DRAW, draw_active, "Draw Mode (P / Alt+D)");
            interactive_rects.push(btn_draw.rect);
            if btn_draw.clicked() {
                response.mode_changed = Some(InteractionMode::Draw);
            }

            let select_active = current_mode == InteractionMode::Select;
            let btn_select = icon_mode_button(ui, ICON_PAN_TOOL_ALT, select_active, "Select & Transform (V / Alt+S)");
            interactive_rects.push(btn_select.rect);
            if btn_select.clicked() {
                response.mode_changed = Some(InteractionMode::Select);
            }
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let passthrough_active = current_mode == InteractionMode::PassThrough;
            let btn_pass = icon_mode_button(ui, ICON_MOUSE, passthrough_active, "Pass-Through to Desktop (Space / Ctrl+Shift+A)");
            interactive_rects.push(btn_pass.rect);
            if btn_pass.clicked() {
                response.mode_changed = Some(InteractionMode::PassThrough);
            }

            let is_laser_active = current_tool == ActiveTool::Laser;
            let btn_laser = icon_tool_button(ui, ICON_AUTO_AWESOME, is_laser_active, "Ephemeral Laser Pointer (K)");
            interactive_rects.push(btn_laser.rect);
            if btn_laser.clicked() {
                response.tool_changed = Some(ActiveTool::Laser);
            }
        });

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 3. Drawing & Shape Tools
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            // 3.1 Drawing Slot
            let is_draw_open = state.open_popover == Some(ToolbarPopoverSlot::Drawing);
            let is_draw_tool_active = current_tool.is_drawing_tool();
            let draw_icon = state.morph_engine.slot_icon(ToolbarPopoverSlot::Drawing);
            let btn_draw_slot = render_slot_button(
                ui,
                draw_icon,
                is_draw_tool_active,
                true,
                is_draw_open,
                "Drawing Tools (Freehand, Highlighter, Text) [Right-click for options]",
            );
            interactive_rects.push(btn_draw_slot.rect);
            slot_anchors.insert(ToolbarPopoverSlot::Drawing, btn_draw_slot.rect);
            if btn_draw_slot.clicked() {
                if !is_draw_tool_active {
                    response.tool_changed = Some(state.morph_engine.current_drawing_tool);
                } else {
                    state.open_popover = if is_draw_open { None } else { Some(ToolbarPopoverSlot::Drawing) };
                }
            }
            if btn_draw_slot.secondary_clicked() {
                state.open_popover = if is_draw_open { None } else { Some(ToolbarPopoverSlot::Drawing) };
            }

            // Eraser Button
            let is_eraser_active = current_tool == ActiveTool::Eraser;
            let btn_eraser = icon_tool_button(ui, ICON_DELETE, is_eraser_active, "Eraser (E)");
            interactive_rects.push(btn_eraser.rect);
            if btn_eraser.clicked() {
                response.tool_changed = Some(ActiveTool::Eraser);
            }
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            // Unified Shapes Slot
            let is_shape_open = state.open_popover == Some(ToolbarPopoverSlot::Shape);
            let is_shape_active = current_tool.is_shape_tool();
            let shape_icon = state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape);
            let btn_shape_slot = render_slot_button(
                ui,
                shape_icon,
                is_shape_active,
                true,
                is_shape_open,
                "Shapes (Line, Rectangle, Circle, Arrow) [Right-click for options]",
            );
            interactive_rects.push(btn_shape_slot.rect);
            slot_anchors.insert(ToolbarPopoverSlot::Shape, btn_shape_slot.rect);
            if btn_shape_slot.clicked() {
                if !is_shape_active {
                    response.tool_changed = Some(state.morph_engine.current_shape_tool);
                } else {
                    state.open_popover = if is_shape_open { None } else { Some(ToolbarPopoverSlot::Shape) };
                }
            }
            if btn_shape_slot.secondary_clicked() {
                state.open_popover = if is_shape_open { None } else { Some(ToolbarPopoverSlot::Shape) };
            }

            // Unified Stroke Width Slot
            let is_width_open = state.open_popover == Some(ToolbarPopoverSlot::StrokeWidth);
            let btn_width = crate::ui::popovers::render_stroke_width_button(
                ui,
                current_width,
                current_color,
                is_width_open,
                "Stroke Width (2px, 4px, 8px, 14px, 24px) [Right-click for presets]",
            );
            interactive_rects.push(btn_width.rect);
            slot_anchors.insert(ToolbarPopoverSlot::StrokeWidth, btn_width.rect);
            if btn_width.clicked() || btn_width.secondary_clicked() {
                state.open_popover = if is_width_open { None } else { Some(ToolbarPopoverSlot::StrokeWidth) };
            }
        });

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 4. Color Swatches
        if let Some(color) = color_picker.render_swatches(ui) {
            response.color_changed = Some(color);
        }

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 5. History & Document Controls
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let undo_btn = icon_action_button(ui, ICON_UNDO, "Undo (Ctrl+Z)");
            interactive_rects.push(undo_btn.rect);
            if undo_btn.clicked() {
                response.undo = true;
            }

            let redo_btn = icon_action_button(ui, ICON_REDO, "Redo (Ctrl+Y)");
            interactive_rects.push(redo_btn.rect);
            if redo_btn.clicked() {
                response.redo = true;
            }
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let clear_btn = icon_action_button(ui, ICON_DELETE_SWEEP, "Clear All Annotations (Ctrl+Shift+Delete)");
            interactive_rects.push(clear_btn.rect);
            if clear_btn.clicked() {
                response.clear = true;
            }

            let (eye_icon, eye_tooltip) = if visible {
                (ICON_VISIBILITY, "Hide Annotations (Ctrl+Shift+H)")
            } else {
                (ICON_VISIBILITY_OFF, "Show Annotations (Ctrl+Shift+H)")
            };
            let eye_btn = icon_action_button(ui, eye_icon, eye_tooltip);
            interactive_rects.push(eye_btn.rect);
            if eye_btn.clicked() {
                response.toggle_visibility = true;
            }
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let save_btn = icon_action_button(ui, ICON_SAVE, "Save Annotations (Ctrl+S)");
            interactive_rects.push(save_btn.rect);
            if save_btn.clicked() {
                response.save = true;
            }

            let load_btn = icon_action_button(ui, ICON_FOLDER_OPEN, "Load Annotations from JSON");
            interactive_rects.push(load_btn.rect);
            if load_btn.clicked() {
                response.load = true;
            }
        });

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 6. Canvas Backgrounds
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let white_active = current_bg == CanvasBackground::Whiteboard;
            let white_btn = icon_bg_button(ui, ICON_LIGHT_MODE, white_active, "Whiteboard (Ctrl+Shift+W)");
            interactive_rects.push(white_btn.rect);
            if white_btn.clicked() {
                response.bg_changed = Some(CanvasBackground::Whiteboard);
            }

            let black_active = current_bg == CanvasBackground::Blackboard;
            let black_btn = icon_bg_button(ui, ICON_DARK_MODE, black_active, "Blackboard (Ctrl+Shift+B)");
            interactive_rects.push(black_btn.rect);
            if black_btn.clicked() {
                response.bg_changed = Some(CanvasBackground::Blackboard);
            }
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let desk_active = current_bg == CanvasBackground::Transparent;
            let desk_btn = icon_bg_button(ui, ICON_DESKTOP_WINDOWS, desk_active, "Desktop Overlay (Ctrl+Shift+D)");
            interactive_rects.push(desk_btn.rect);
            if desk_btn.clicked() {
                response.bg_changed = Some(CanvasBackground::Transparent);
            }

            // Orientation Toggle Button
            let orient_btn = icon_action_button(
                ui,
                ICON_SCREEN_ROTATION,
                "Switch to Horizontal Toolbar (Top/Bottom Pill)",
            );
            interactive_rects.push(orient_btn.rect);
            if orient_btn.clicked() {
                state.toggle_orientation();
                response.orientation_changed = Some(state.orientation);
            }
        });

        ui.add_space(3.0);
        ui.separator();
        ui.add_space(3.0);

        // 7. Settings & Close
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let settings_btn = icon_action_button(
                ui,
                ICON_SETTINGS,
                "Settings & Hotkeys",
            );
            interactive_rects.push(settings_btn.rect);
            if settings_btn.clicked() {
                response.open_settings = true;
            }

            let close_resp = render_close_button(ui);
            interactive_rects.push(close_resp.rect);
            if close_resp.clicked() {
                response.close = true;
            }
        });
    });
}

/// Compact Material Icon Button for Interaction Modes (Draw, Select, Pass-Through)
fn icon_mode_button(ui: &mut Ui, icon: &str, active: bool, tooltip: &str) -> Response {
    let (bg, fg) = if active {
        (Color32::from_rgb(0, 180, 216), Color32::BLACK)
    } else {
        (Color32::from_rgb(40, 43, 60), Color32::from_rgb(220, 225, 240))
    };

    let btn = egui::Button::new(RichText::new(icon).size(18.0).color(fg))
        .fill(bg)
        .min_size(Vec2::splat(28.0))
        .rounding(Rounding::same(6.0_f32));
    ui.add(btn).on_hover_text(tooltip)
}

/// Compact Material Icon Button for Tools and Stroke Widths
fn icon_tool_button(ui: &mut Ui, icon: &str, active: bool, tooltip: &str) -> Response {
    let (bg, fg) = if active {
        (Color32::from_rgb(124, 58, 237), Color32::WHITE)
    } else {
        (Color32::from_rgb(35, 37, 52), Color32::from_rgb(190, 195, 215))
    };

    let btn = egui::Button::new(RichText::new(icon).size(18.0).color(fg))
        .fill(bg)
        .min_size(Vec2::splat(28.0))
        .rounding(Rounding::same(6.0_f32));
    ui.add(btn).on_hover_text(tooltip)
}


/// Compact Material Icon Button for Actions (Undo, Redo, Clear, Save, Load, Visibility, Orientation)
fn icon_action_button(ui: &mut Ui, icon: &str, tooltip: &str) -> Response {
    let btn = egui::Button::new(RichText::new(icon).size(17.0).color(Color32::from_rgb(180, 185, 205)))
        .fill(Color32::from_rgb(35, 37, 52))
        .min_size(Vec2::splat(26.0))
        .rounding(Rounding::same(6.0_f32));
    ui.add(btn).on_hover_text(tooltip)
}

/// Compact Material Icon Button for Canvas Backgrounds (Desktop, Whiteboard, Blackboard)
fn icon_bg_button(ui: &mut Ui, icon: &str, active: bool, tooltip: &str) -> Response {
    let (bg, fg, stroke) = if active {
        (
            Color32::from_rgb(0, 180, 216),
            Color32::BLACK,
            Stroke::NONE,
        )
    } else {
        (
            Color32::from_rgb(35, 37, 52),
            Color32::from_rgb(175, 180, 200),
            Stroke::NONE,
        )
    };

    let btn = egui::Button::new(RichText::new(icon).size(17.0).color(fg))
        .fill(bg)
        .stroke(stroke)
        .min_size(Vec2::splat(26.0))
        .rounding(Rounding::same(6.0_f32));
    ui.add(btn).on_hover_text(tooltip)
}

/// Renders a Material X close button (ICON_CLOSE)
fn render_close_button(ui: &mut Ui) -> Response {
    let size = Vec2::splat(28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let bg_color = if response.is_pointer_button_down_on() {
        Color32::from_rgb(190, 30, 45)
    } else if response.hovered() {
        Color32::from_rgb(140, 25, 35)
    } else {
        Color32::from_rgb(55, 25, 30)
    };

    let x_color = if response.hovered() {
        Color32::WHITE
    } else {
        Color32::from_rgb(255, 120, 120)
    };

    ui.painter().rect_filled(rect, Rounding::same(6.0_f32), bg_color);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        ICON_CLOSE,
        egui::FontId::proportional(17.0),
        x_color,
    );

    response.on_hover_text("Close ScreenInk (Esc)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_material_icons::icons::{
        ICON_ARROW_RIGHT_ALT, ICON_CHECK_BOX_OUTLINE_BLANK, ICON_HORIZONTAL_RULE,
        ICON_RADIO_BUTTON_UNCHECKED, ICON_TITLE,
    };

    #[test]
    fn test_render_horizontal_toolbar() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut state = ToolbarState {
                    orientation: ToolbarOrientation::Horizontal,
                    ..Default::default()
                };
                let mut color_picker = crate::ui::ColorPicker::default();

                let resp = render_toolbar(
                    ui,
                    &mut state,
                    InteractionMode::Draw,
                    ActiveTool::Pen,
                    Color32::RED,
                    4.0,
                    CanvasBackground::Transparent,
                    true,
                    &mut color_picker,
                );

                assert!(!resp.close);
                assert!(!resp.trigger_screenshot);
            });
        });
    }

    #[test]
    fn test_render_vertical_toolbar() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut state = ToolbarState {
                    orientation: ToolbarOrientation::Vertical,
                    ..Default::default()
                };
                let mut color_picker = crate::ui::ColorPicker::default();

                let resp = render_toolbar(
                    ui,
                    &mut state,
                    InteractionMode::Draw,
                    ActiveTool::Text,
                    Color32::BLUE,
                    8.0,
                    CanvasBackground::Whiteboard,
                    true,
                    &mut color_picker,
                );

                assert!(!resp.close);
                assert!(!resp.trigger_screenshot);
            });
        });
    }

    #[test]
    fn test_drawing_slot_text_tool_morphing() {
        let mut state = ToolbarState::default();
        state.morph_engine.set_tool(ActiveTool::Text);
        assert_eq!(state.morph_engine.current_drawing_tool, ActiveTool::Text);
        assert_eq!(
            state.morph_engine.slot_icon(ToolbarPopoverSlot::Drawing),
            ICON_TITLE
        );
    }

    #[test]
    fn test_shapes_slot_morphing() {
        let mut state = ToolbarState::default();

        state.morph_engine.set_tool(ActiveTool::Rectangle);
        assert_eq!(
            state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_CHECK_BOX_OUTLINE_BLANK
        );

        state.morph_engine.set_tool(ActiveTool::Circle);
        assert_eq!(
            state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_RADIO_BUTTON_UNCHECKED
        );

        state.morph_engine.set_tool(ActiveTool::Line);
        assert_eq!(
            state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_HORIZONTAL_RULE
        );

        state.morph_engine.set_tool(ActiveTool::Arrow);
        assert_eq!(
            state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape),
            ICON_ARROW_RIGHT_ALT
        );
    }

    #[test]
    fn test_no_screenshot_in_toolbar() {
        let mut state = ToolbarState::default();
        assert_eq!(state.open_popover, None);
        state.open_popover = Some(ToolbarPopoverSlot::StrokeWidth);
        assert_eq!(state.open_popover, Some(ToolbarPopoverSlot::StrokeWidth));
    }
}
