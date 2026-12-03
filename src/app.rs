use std::time::Instant;
use egui::{Color32, Context, CursorIcon, Key, Modifiers, Pos2, Rect, Vec2, ViewportCommand};
use crate::document::{load_document_from_file, save_document_to_file, Document, DrawingObject};
use crate::drawing::{
    compute_resized_box, render_marquee, CanvasTextEditor, CursorSpotlight, LaserTrail,
    ResizeHandle, SelectionBox, ShapeKind, ShapeObject, Stroke,
};
use crate::history::{
    AddObjectCommand, BatchMoveObjectsCommand, ClearCanvasCommand, CommandStack,
    DeleteObjectsCommand, TransformObjectsCommand,
};
use crate::platform;
use crate::state::{ActiveTool, CanvasBackground, InteractionMode, ToolbarOrientation};
use crate::ui::toolbar::render_toolbar;
use uuid::Uuid;

pub struct ScreenInkApp {
    pub mode: InteractionMode,
    pub tool: ActiveTool,
    pub previous_tool: ActiveTool,
    color: Color32,
    stroke_width: f32,
    canvas_bg: CanvasBackground,
    annotations_visible: bool,

    doc: Document,
    current_stroke: Option<Stroke>,
    laser_trail: LaserTrail,
    shape_start: Option<Pos2>,
    active_text_input: Option<CanvasTextEditor>,

    // Multi-selection & Transformation state
    selected_indices: Vec<usize>,
    is_dragging_selection: bool,
    selection_drag_total: Vec2,
    active_resize_handle: Option<ResizeHandle>,
    resize_initial_bbox: Option<Rect>,
    resize_before_states: Vec<(Uuid, DrawingObject)>,
    marquee_start: Option<Pos2>,

    history: CommandStack,
    toolbar_pos: Pos2,
    toolbar_rect: Rect,
    pub toolbar_state: crate::ui::toolbar_state::ToolbarState,
    pub screenshot_hud: crate::ui::ScreenshotMarqueeHud,
    is_interacting_with_ui: bool,
    monitor: crate::diagnostics::ResourceMonitor,
    notification: Option<(String, Instant)>,
    hotkey_receiver: Option<crossbeam_channel::Receiver<crate::platform::hotkeys::GlobalHotkeyEvent>>,
    pub settings: crate::state::AppSettings,
    pub settings_modal: crate::ui::SettingsModal,
    pub color_picker: crate::ui::ColorPicker,
    pub window_visible: bool,
    pub tray_handle: Option<crate::platform::TrayHandle>,
    pub tray_receiver: Option<crossbeam_channel::Receiver<crate::platform::TrayCommand>>,
    pub is_quitting: bool,
}

impl Default for ScreenInkApp {
    fn default() -> Self {
        let settings = crate::state::AppSettings::load();
        let color = Color32::from_rgb(255, 60, 60);
        let color_picker = crate::ui::ColorPicker::new(color);
        let toolbar_state = crate::ui::toolbar_state::ToolbarState {
            theme_accent: settings.theme_accent_color(),
            orientation: settings.toolbar_orientation,
            border_visible: settings.toolbar_border_visible,
            rounding: settings.toolbar_rounding,
            opacity: settings.toolbar_opacity,
            blur_amount: settings.toolbar_blur_amount,
            ..Default::default()
        };
        let settings_modal = crate::ui::SettingsModal::new(
            settings.theme_accent_color(),
            settings.whiteboard_color(),
            settings.blackboard_color(),
        );

        let (tray_handle, tray_receiver) = crate::platform::start_tray_service(None);

        Self {
            mode: InteractionMode::Draw,
            tool: ActiveTool::Pen,
            previous_tool: ActiveTool::Pen,
            color,
            stroke_width: 4.0,
            canvas_bg: CanvasBackground::Transparent,
            annotations_visible: true,
            doc: Document::new(),
            current_stroke: None,
            laser_trail: LaserTrail::new(),
            shape_start: None,
            active_text_input: None,
            selected_indices: Vec::new(),
            is_dragging_selection: false,
            selection_drag_total: Vec2::ZERO,
            active_resize_handle: None,
            resize_initial_bbox: None,
            resize_before_states: Vec::new(),
            marquee_start: None,
            history: CommandStack::new(100),
            toolbar_pos: Pos2::new(100.0, 40.0),
            toolbar_rect: Rect::NOTHING,
            toolbar_state,
            screenshot_hud: crate::ui::ScreenshotMarqueeHud::new(),
            is_interacting_with_ui: false,
            monitor: crate::diagnostics::ResourceMonitor::new(),
            notification: None,
            hotkey_receiver: crate::platform::hotkeys::start_hotkey_daemon(),
            settings,
            settings_modal,
            color_picker,
            window_visible: true,
            tray_handle,
            tray_receiver: Some(tray_receiver),
            is_quitting: false,
        }
    }
}

impl ScreenInkApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_material_icons::initialize(&cc.egui_ctx);
        let mut app = Self::default();
        // Start tray service passing egui_ctx for reactive wakeup
        let (tray_handle, tray_receiver) = crate::platform::start_tray_service(Some(cc.egui_ctx.clone()));
        app.tray_handle = tray_handle;
        app.tray_receiver = Some(tray_receiver);
        crate::platform::set_window_backdrop_blur(app.settings.background_blur);
        app
    }

    fn notify(&mut self, message: impl Into<String>) {
        self.notification = Some((message.into(), Instant::now()));
    }

    fn selection_bounding_box(&self) -> Option<Rect> {
        if self.selected_indices.is_empty() {
            return None;
        }
        let mut bbox: Option<Rect> = None;
        for &idx in &self.selected_indices {
            if let Some(obj) = self.doc.objects.get(idx) {
                let b = obj.bounding_box();
                bbox = Some(bbox.map_or(b, |acc| acc.union(b)));
            }
        }
        bbox
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        if self.active_text_input.is_some() {
            return;
        }

        let input = ctx.input(|i| i.clone());

        if self.screenshot_hud.is_active {
            if input.key_pressed(Key::Escape) {
                self.screenshot_hud.cancel();
            }
            return;
        }

        if input.key_pressed(Key::Escape) {
            if self.settings.close_to_tray {
                self.window_visible = false;
                if let Some(ref handle) = self.tray_handle {
                    handle.set_window_visible(false);
                }
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                self.notify("ScreenInk minimized to system tray");
            } else {
                self.is_quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }

        if input.key_pressed(Key::Space) {
            if self.mode == InteractionMode::PassThrough {
                self.deactivate_passthrough(ctx);
            } else {
                self.activate_passthrough(ctx);
            }
        }

        // Screenshot shortcuts: Ctrl+Shift+S or Ctrl+Shift+4 (Region Snip), F10 (Full Screen)
        if input.modifiers.matches_exact(Modifiers::CTRL | Modifiers::SHIFT)
            && (input.key_pressed(Key::S) || input.key_pressed(Key::Num4))
        {
            self.screenshot_hud.start_region_capture();
            return;
        }
        if input.modifiers.is_none() && input.key_pressed(Key::F10) {
            self.capture_and_save_rect(ctx.screen_rect());
            return;
        }

        // Alt shortcuts: Alt+D (Draw Mode / Pen), Alt+S (Select Mode)
        if input.modifiers.alt && !input.modifiers.ctrl {
            if input.key_pressed(Key::D) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Pen;
                self.toolbar_state.morph_engine.set_tool(ActiveTool::Pen);
                self.toolbar_state.active_drawing_slot = ActiveTool::Pen;
                self.notify("Draw Mode (Pen)");
            } else if input.key_pressed(Key::S) {
                self.set_mode(ctx, InteractionMode::Select);
                self.notify("Select Mode");
            }
        }

        // Ctrl shortcuts: Ctrl+S (Save), Ctrl+Z (Undo), Ctrl+Y (Redo), Ctrl+A (Select All in Select Mode)
        if input.modifiers.matches_exact(Modifiers::CTRL) {
            if input.key_pressed(Key::S) {
                self.save_annotations();
            } else if input.key_pressed(Key::Z) {
                self.undo();
            } else if input.key_pressed(Key::Y) {
                self.redo();
            } else if input.key_pressed(Key::A) && self.mode == InteractionMode::Select {
                self.selected_indices = (0..self.doc.objects.len()).collect();
                self.notify(format!("Selected all objects ({})", self.selected_indices.len()));
            }
        }

        // Background canvas shortcuts: Ctrl+Shift+W (Whiteboard), Ctrl+Shift+B (Blackboard), Ctrl+Shift+D (Desktop)
        if input.modifiers.matches_exact(Modifiers::CTRL | Modifiers::SHIFT) {
            if input.key_pressed(Key::W) {
                self.canvas_bg = if self.canvas_bg == CanvasBackground::Whiteboard {
                    CanvasBackground::Transparent
                } else {
                    CanvasBackground::Whiteboard
                };
                self.notify(format!("Canvas: {}", self.canvas_bg.label()));
            } else if input.key_pressed(Key::B) {
                self.canvas_bg = if self.canvas_bg == CanvasBackground::Blackboard {
                    CanvasBackground::Transparent
                } else {
                    CanvasBackground::Blackboard
                };
                self.notify(format!("Canvas: {}", self.canvas_bg.label()));
            } else if input.key_pressed(Key::D) {
                self.canvas_bg = CanvasBackground::Transparent;
                self.notify("Canvas: Desktop Overlay");
            }
        }

        // Single-key shortcuts (no Ctrl/Alt modifiers active)
        if !input.modifiers.ctrl && !input.modifiers.alt {
            let prev_tool = self.tool;
            if input.key_pressed(Key::P) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Pen;
            } else if input.key_pressed(Key::H) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Highlighter;
            } else if input.key_pressed(Key::E) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Eraser;
            } else if input.key_pressed(Key::L) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Line;
            } else if input.key_pressed(Key::A) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Arrow;
            } else if input.key_pressed(Key::R) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Rectangle;
            } else if input.key_pressed(Key::C) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Circle;
            } else if input.key_pressed(Key::T) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Text;
            } else if input.key_pressed(Key::K) {
                self.set_mode(ctx, InteractionMode::Draw);
                self.tool = ActiveTool::Laser;
            } else if input.key_pressed(Key::V) {
                self.set_mode(ctx, InteractionMode::Select);
            }

            if self.tool != prev_tool {
                self.toolbar_state.morph_engine.set_tool(self.tool);
                self.toolbar_state.active_drawing_slot = self.toolbar_state.morph_engine.current_drawing_tool;
                self.toolbar_state.active_shape_slot = self.toolbar_state.morph_engine.current_shape_tool;
            }

            // Stroke width adjustments: [ and ] (clamped between 1.0 and 48.0)
            if input.key_pressed(Key::OpenBracket) {
                let new_w = (self.stroke_width - 1.0).clamp(1.0, 48.0);
                self.apply_stroke_width(new_w);
                self.notify(format!("Stroke Width: {:.0}px", self.stroke_width));
            } else if input.key_pressed(Key::CloseBracket) {
                let new_w = (self.stroke_width + 1.0).clamp(1.0, 48.0);
                self.apply_stroke_width(new_w);
                self.notify(format!("Stroke Width: {:.0}px", self.stroke_width));
            }

            // Color palette selection (1-6)
            let color_palette = if input.key_pressed(Key::Num1) {
                Some((Color32::from_rgb(255, 60, 60), "Red"))
            } else if input.key_pressed(Key::Num2) {
                Some((Color32::from_rgb(255, 220, 0), "Neon Yellow"))
            } else if input.key_pressed(Key::Num3) {
                Some((Color32::from_rgb(0, 212, 255), "Electric Cyan"))
            } else if input.key_pressed(Key::Num4) {
                Some((Color32::from_rgb(76, 217, 100), "Fresh Green"))
            } else if input.key_pressed(Key::Num5) {
                Some((Color32::from_rgb(255, 255, 255), "White"))
            } else if input.key_pressed(Key::Num6) {
                Some((Color32::from_rgb(30, 30, 30), "Dark Slate"))
            } else {
                None
            };

            if let Some((color, name)) = color_palette {
                self.apply_color(color);
                self.notify(format!("Color: {}", name));
            }
        }

        // Delete all selected objects
        if self.mode == InteractionMode::Select
            && (input.key_pressed(Key::Delete) || input.key_pressed(Key::Backspace))
            && !self.selected_indices.is_empty()
        {
            let mut sorted = self.selected_indices.clone();
            sorted.sort_unstable_by(|a, b| b.cmp(a));
            let mut deleted = Vec::new();

            for idx in sorted {
                if idx < self.doc.objects.len() {
                    let obj = self.doc.objects.remove(idx);
                    deleted.push((idx, obj));
                }
            }
            deleted.reverse();

            if !deleted.is_empty() {
                self.history.push_executed(Box::new(DeleteObjectsCommand::new(deleted)));
                self.notify("Deleted selection");
                self.selected_indices.clear();
            }
        }
    }

    fn apply_color(&mut self, color: Color32) {
        self.color = color;
        self.color_picker.set_color(color);
        if let Some(ref mut editor) = self.active_text_input {
            editor.color = color;
        }
        if self.mode == InteractionMode::Select && !self.selected_indices.is_empty() {
            let before: Vec<(Uuid, DrawingObject)> = self
                .selected_indices
                .iter()
                .filter_map(|&i| self.doc.objects.get(i).map(|o| (o.id(), o.clone())))
                .collect();

            for &idx in &self.selected_indices {
                if let Some(obj) = self.doc.objects.get_mut(idx) {
                    match obj {
                        DrawingObject::Stroke(s) => s.color = color,
                        DrawingObject::Shape(s) => s.stroke_color = color,
                        DrawingObject::Text(t) => t.color = color,
                    }
                }
            }

            let after: Vec<(Uuid, DrawingObject)> = self
                .selected_indices
                .iter()
                .filter_map(|&i| self.doc.objects.get(i).map(|o| (o.id(), o.clone())))
                .collect();

            self.history.push_executed(Box::new(TransformObjectsCommand::new(before, after)));
            self.notify("Recolored selected annotation(s)");
        }
    }

    fn apply_stroke_width(&mut self, width: f32) {
        let width = width.clamp(1.0, 48.0);
        self.stroke_width = width;
        if let Some(ref mut editor) = self.active_text_input {
            editor.set_stroke_width(width);
        }
        if self.mode == InteractionMode::Select && !self.selected_indices.is_empty() {
            let before: Vec<(Uuid, DrawingObject)> = self
                .selected_indices
                .iter()
                .filter_map(|&i| self.doc.objects.get(i).map(|o| (o.id(), o.clone())))
                .collect();

            for &idx in &self.selected_indices {
                if let Some(obj) = self.doc.objects.get_mut(idx) {
                    match obj {
                        DrawingObject::Stroke(s) => s.width = width,
                        DrawingObject::Shape(s) => s.stroke_width = width,
                        DrawingObject::Text(_) => {}
                    }
                }
            }

            let after: Vec<(Uuid, DrawingObject)> = self
                .selected_indices
                .iter()
                .filter_map(|&i| self.doc.objects.get(i).map(|o| (o.id(), o.clone())))
                .collect();

            self.history.push_executed(Box::new(TransformObjectsCommand::new(before, after)));
            self.notify("Adjusted stroke width");
        }
    }

    pub fn activate_passthrough(&mut self, ctx: &Context) {
        if self.mode != InteractionMode::PassThrough {
            self.previous_tool = self.tool;
        }
        self.mode = InteractionMode::PassThrough;
        self.selected_indices.clear();
        self.marquee_start = None;
        self.active_resize_handle = None;
        self.toolbar_state.minimized = true;
        self.toolbar_state.animator.set_target_expanded(false);

        let screen_rect = ctx.screen_rect();
        let collapsed_pos = crate::ui::animation::snap_to_edge(
            self.toolbar_pos,
            screen_rect,
            crate::ui::animation::COLLAPSED_SIZE.x,
            12.0,
        );
        self.toolbar_state.animator.collapsed_pos = collapsed_pos;
        self.toolbar_state.animator.expanded_pos = self.toolbar_pos;

        platform::set_mouse_passthrough(ctx, true);
        self.notify("Pass-Through Mode (Click logo badge to resume)");
    }

    pub fn deactivate_passthrough(&mut self, ctx: &Context) {
        self.mode = InteractionMode::Draw;
        self.tool = self.previous_tool;
        self.toolbar_state.morph_engine.set_tool(self.previous_tool);
        self.toolbar_state.active_drawing_slot = self.toolbar_state.morph_engine.current_drawing_tool;
        self.toolbar_state.active_shape_slot = self.toolbar_state.morph_engine.current_shape_tool;
        self.toolbar_state.minimized = false;
        self.toolbar_state.animator.set_target_expanded(true);

        platform::set_mouse_passthrough(ctx, false);
        self.notify(format!("Resumed {}", self.tool.name()));
    }

    fn set_mode(&mut self, ctx: &Context, new_mode: InteractionMode) {
        if self.mode == new_mode {
            return;
        }
        if new_mode == InteractionMode::PassThrough {
            self.activate_passthrough(ctx);
            return;
        } else if self.mode == InteractionMode::PassThrough {
            self.deactivate_passthrough(ctx);
        }

        self.mode = new_mode;
        if self.mode != InteractionMode::Select {
            self.selected_indices.clear();
            self.marquee_start = None;
            self.active_resize_handle = None;
        }
        let is_passthrough = self.mode == InteractionMode::PassThrough;
        platform::set_mouse_passthrough(ctx, is_passthrough);
    }

    fn undo(&mut self) {
        if self.history.undo(&mut self.doc) {
            self.selected_indices.clear();
        }
    }

    fn redo(&mut self) {
        if self.history.redo(&mut self.doc) {
            self.selected_indices.clear();
        }
    }

    fn clear_all(&mut self) {
        self.laser_trail.clear();
        if !self.doc.objects.is_empty() {
            let cleared = self.doc.clear();
            self.history.push_executed(Box::new(ClearCanvasCommand::new(cleared)));
            self.selected_indices.clear();
            self.notify("Cleared canvas");
        }
    }

    fn save_annotations(&mut self) {
        match save_document_to_file(&self.doc, "screenink_annotations.json") {
            Ok(()) => self.notify(format!("Saved {} objects to screenink_annotations.json", self.doc.objects.len())),
            Err(e) => self.notify(format!("Failed to save: {}", e)),
        }
    }

    fn load_annotations(&mut self) {
        match load_document_from_file("screenink_annotations.json") {
            Ok(loaded_doc) => {
                let count = loaded_doc.objects.len();
                self.doc = loaded_doc;
                self.history.clear();
                self.selected_indices.clear();
                self.notify(format!("Loaded {} objects from screenink_annotations.json", count));
            }
            Err(e) => self.notify(format!("Failed to load: {}", e)),
        }
    }

    fn commit_text_input(&mut self) {
        if let Some(mut editor) = self.active_text_input.take() {
            editor.color = self.color;
            if let Some(text_obj) = editor.into_text_object() {
                let drawing_obj = DrawingObject::Text(text_obj);
                self.history.push_executed(Box::new(AddObjectCommand::new(drawing_obj.clone())));
                self.doc.add_object(drawing_obj);
            }
        }
    }

    pub fn capture_and_save_rect(&mut self, rect: Rect) {
        match crate::platform::screenshot::capture_screen_rect(rect) {
            Ok(image) => {
                let w = image.width;
                let h = image.height;
                let mut msgs = Vec::new();
                match crate::platform::screenshot::copy_image_to_clipboard(&image) {
                    Ok(()) => msgs.push(format!("Copied {}×{} snip to clipboard", w, h)),
                    Err(e) => msgs.push(format!("Clipboard error: {}", e)),
                }

                if let crate::state::ScreenshotStorage::Folder(ref dir) = self.settings.screenshot_storage {
                    let secs = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let path = format!("{}/screenink_{}.png", dir, secs);
                    match crate::platform::screenshot::save_image_to_png(&image, &path) {
                        Ok(()) => msgs.push(format!("Saved to {}", path)),
                        Err(e) => msgs.push(format!("Save error: {}", e)),
                    }
                }
                self.notify(msgs.join(" | "));
            }
            Err(e) => self.notify(format!("Screenshot capture failed: {}", e)),
        }
    }
}

impl eframe::App for ScreenInkApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        match self.canvas_bg {
            CanvasBackground::Transparent => [0.0, 0.0, 0.0, 0.0],
            CanvasBackground::Whiteboard => [
                self.settings.whiteboard_color[0] as f32 / 255.0,
                self.settings.whiteboard_color[1] as f32 / 255.0,
                self.settings.whiteboard_color[2] as f32 / 255.0,
                1.0,
            ],
            CanvasBackground::Blackboard => [
                self.settings.blackboard_color[0] as f32 / 255.0,
                self.settings.blackboard_color[1] as f32 / 255.0,
                self.settings.blackboard_color[2] as f32 / 255.0,
                1.0,
            ],
        }
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Intercept native close requests and minimize to system tray if configured
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.is_quitting || !self.settings.close_to_tray {
                self.is_quitting = true;
                // Allow the application to exit cleanly (do not call CancelClose)
            } else {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.window_visible = false;
                if let Some(ref handle) = self.tray_handle {
                    handle.set_window_visible(false);
                }
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                self.notify("ScreenInk minimized to system tray");
            }
        }

        // Drain system tray events from background tray daemon
        let tray_events: Vec<crate::platform::TrayCommand> = if let Some(ref rx) = self.tray_receiver {
            rx.try_iter().collect()
        } else {
            Vec::new()
        };

        for cmd in tray_events {
            match cmd {
                crate::platform::TrayCommand::Show => {
                    self.window_visible = true;
                    if let Some(ref handle) = self.tray_handle {
                        handle.set_window_visible(true);
                    }
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.notify("ScreenInk Restored");
                }
                crate::platform::TrayCommand::Hide => {
                    self.window_visible = false;
                    if let Some(ref handle) = self.tray_handle {
                        handle.set_window_visible(false);
                    }
                    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                }
                crate::platform::TrayCommand::Toggle => {
                    self.window_visible = !self.window_visible;
                    if let Some(ref handle) = self.tray_handle {
                        handle.set_window_visible(self.window_visible);
                    }
                    ctx.send_viewport_cmd(ViewportCommand::Visible(self.window_visible));
                    if self.window_visible {
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                        self.notify("ScreenInk Restored");
                    }
                }
                crate::platform::TrayCommand::ClearCanvas => {
                    self.clear_all();
                }
                crate::platform::TrayCommand::OpenSettings => {
                    self.window_visible = true;
                    if let Some(ref handle) = self.tray_handle {
                        handle.set_window_visible(true);
                    }
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.settings_modal.is_open = true;
                }
                crate::platform::TrayCommand::Quit => {
                    self.is_quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
            ctx.request_repaint();
        }

        // Drain global hotkey events from background daemon thread
        let hotkey_events: Vec<crate::platform::hotkeys::GlobalHotkeyEvent> = if let Some(ref rx) = self.hotkey_receiver {
            rx.try_iter().collect()
        } else {
            Vec::new()
        };

        for event in hotkey_events {
            match event {
                crate::platform::hotkeys::GlobalHotkeyEvent::ToggleAnnotationMode => {
                    if self.mode == InteractionMode::PassThrough {
                        self.deactivate_passthrough(ctx);
                    } else {
                        self.activate_passthrough(ctx);
                    }
                }
                crate::platform::hotkeys::GlobalHotkeyEvent::SelectDrawMode => {
                    self.set_mode(ctx, InteractionMode::Draw);
                    self.notify("Mode: Draw");
                }
                crate::platform::hotkeys::GlobalHotkeyEvent::SelectSelectMode => {
                    self.set_mode(ctx, InteractionMode::Select);
                    self.notify("Mode: Select");
                }
                crate::platform::hotkeys::GlobalHotkeyEvent::ToggleVisibility => {
                    self.annotations_visible = !self.annotations_visible;
                    self.notify(if self.annotations_visible {
                        "Annotations: Visible"
                    } else {
                        "Annotations: Hidden"
                    });
                }
                crate::platform::hotkeys::GlobalHotkeyEvent::ClearCanvas => {
                    self.clear_all();
                }
            }
            ctx.request_repaint();
        }

        self.handle_shortcuts(ctx);

        self.laser_trail.update();
        if !self.laser_trail.is_empty()
            || (self.mode == InteractionMode::Draw && self.tool == ActiveTool::Laser)
        {
            ctx.request_repaint();
        }

        // Interactive Region Screenshot Marquee HUD
        let top_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("screenshot_hud_layer"),
        ));
        if let Some(rect) = self.screenshot_hud.update_and_render(ctx, &top_painter) {
            self.capture_and_save_rect(rect);
        }

        let total_points: usize = self.doc.objects.iter().map(|o| {
            match o {
                DrawingObject::Stroke(s) => s.points.len(),
                DrawingObject::Shape(_) => 2,
                DrawingObject::Text(_) => 1,
            }
        }).sum();
        self.monitor.update(self.doc.objects.len(), total_points);

        let painter = ctx.layer_painter(egui::LayerId::background());

        // 0. Render Whiteboard / Blackboard surface with configured algorithmic background pattern
        let screen_rect = ctx.screen_rect();
        let maybe_bg = match self.canvas_bg {
            CanvasBackground::Transparent => None,
            CanvasBackground::Whiteboard => Some((
                self.settings.whiteboard_color(),
                self.settings.whiteboard_pattern,
            )),
            CanvasBackground::Blackboard => Some((
                self.settings.blackboard_color(),
                self.settings.blackboard_pattern,
            )),
        };

        if let Some((bg_color, pattern)) = maybe_bg {
            painter.rect_filled(screen_rect, 0.0, bg_color);
            let stroke_color = crate::drawing::patterns::compute_pattern_stroke_color(bg_color);
            crate::drawing::patterns::render_bg_pattern(&painter, screen_rect, pattern, stroke_color, 32.0);
        }

        // 1. Render all committed vector objects
        if self.annotations_visible {
            for obj in &self.doc.objects {
                obj.render(&painter);
            }

            // Render Excalidraw unified selection bounding box and 8 handles
            if self.mode == InteractionMode::Select {
                if let Some(bbox) = self.selection_bounding_box() {
                    SelectionBox::from_rect(bbox).render(&painter);
                }

                // Render live marquee selection box
                if let (Some(start), Some(curr_pos)) = (self.marquee_start, ctx.input(|i| i.pointer.hover_pos())) {
                    render_marquee(&painter, Rect::from_two_pos(start, curr_pos));
                }
            }

            // Live stroke preview
            if let Some(ref current) = self.current_stroke {
                current.render(&painter);
            }

            // Live shape preview while dragging
            if let (Some(start), Some(curr_pos)) = (self.shape_start, ctx.input(|i| i.pointer.hover_pos())) {
                let shape_kind = match self.tool {
                    ActiveTool::Line => Some(ShapeKind::Line),
                    ActiveTool::Arrow => Some(ShapeKind::Arrow),
                    ActiveTool::Rectangle => Some(ShapeKind::Rectangle),
                    ActiveTool::Circle => Some(ShapeKind::Ellipse),
                    _ => None,
                };
                if let Some(kind) = shape_kind {
                    let end = if self.tool == ActiveTool::Circle {
                        let dx = curr_pos.x - start.x;
                        let dy = curr_pos.y - start.y;
                        let r = dx.abs().max(dy.abs());
                        Pos2::new(start.x + r * dx.signum(), start.y + r * dy.signum())
                    } else {
                        curr_pos
                    };
                    let preview = ShapeObject::new(kind, start, end, self.color, self.stroke_width);
                    preview.render(&painter);
                }
            }

            // Ephemeral Laser Pointer Trail
            if !self.laser_trail.is_empty() {
                self.laser_trail.render(&painter, self.color, self.stroke_width);
            }
        }

        // Render transient notification toast
        if let Some((ref msg, time)) = self.notification {
            if time.elapsed().as_secs_f32() < 3.0 {
                let screen_rect = ctx.screen_rect();
                let toast_pos = Pos2::new(screen_rect.center().x, screen_rect.height() - 40.0);
                painter.text(
                    toast_pos,
                    egui::Align2::CENTER_CENTER,
                    msg,
                    egui::FontId::proportional(14.0),
                    Color32::from_rgb(0, 212, 255),
                );
            }
        }

        // 2. Render Inline Text Editor
        if let Some(ref mut editor) = self.active_text_input {
            // Keep color in sync with active palette in real-time
            editor.color = self.color;

            // Ensure continuous redraw for cursor blink animation
            ctx.request_repaint();

            let mut should_commit = false;

            egui::Area::new("inline_canvas_text_area".into())
                .fixed_pos(editor.pos)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let response = editor.show_flat_text_edit(ui);
                    response.request_focus();
                });

            // Commit on Escape key
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                should_commit = true;
            }

            // Commit if user clicked outside text bounding box & toolbar
            if ctx.input(|i| i.pointer.primary_pressed()) {
                if let Some(ptr_pos) = ctx.pointer_interact_pos() {
                    let bbox = editor.bounding_box();
                    if !bbox.contains(ptr_pos) && !self.toolbar_rect.contains(ptr_pos) {
                        should_commit = true;
                    }
                }
            }

            if should_commit {
                self.commit_text_input();
            }
        }

        // Clamp toolbar to stay within visible screen and drive smooth transitions
        let screen_rect = ctx.screen_rect();

        let anim_id = egui::Id::new("screenink_toolbar_expand_animation");
        let target_expanded = !self.toolbar_state.minimized;
        let raw_t = ctx.animate_bool_with_time(
            anim_id,
            target_expanded,
            crate::ui::animation::DEFAULT_ANIMATION_DURATION,
        );
        self.toolbar_state.animator.linear_progress = raw_t;
        let eased_t = crate::ui::animation::ease_out_cubic(raw_t);

        if screen_rect.width() > 100.0 && screen_rect.height() > 100.0 {
            let (max_w, max_h) = if self.toolbar_state.orientation.is_vertical() {
                (76.0, 480.0)
            } else {
                (860.0, 56.0)
            };
            self.toolbar_pos.x = self.toolbar_pos.x.clamp(8.0, (screen_rect.width() - max_w - 8.0).max(8.0));
            self.toolbar_pos.y = self.toolbar_pos.y.clamp(8.0, (screen_rect.height() - max_h - 8.0).max(8.0));
            self.toolbar_state.animator.expanded_pos = self.toolbar_pos;

            if self.toolbar_state.minimized {
                self.toolbar_state.animator.collapsed_pos = crate::ui::animation::snap_to_edge(
                    self.toolbar_state.animator.collapsed_pos,
                    screen_rect,
                    crate::ui::animation::COLLAPSED_SIZE.x,
                    12.0,
                );
            }
        }

        let anim_pos = crate::ui::animation::lerp_pos2(
            self.toolbar_state.animator.collapsed_pos,
            self.toolbar_state.animator.expanded_pos,
            eased_t,
        );
        let expanded_size = if self.toolbar_state.orientation.is_vertical() {
            egui::vec2(76.0, 480.0)
        } else {
            egui::vec2(860.0, 54.0)
        };
        let anim_size = crate::ui::animation::lerp_vec2(
            crate::ui::animation::COLLAPSED_SIZE,
            expanded_size,
            eased_t,
        );

        // Synchronize live appearance and orientation settings to toolbar state
        if self.toolbar_state.orientation != self.settings.toolbar_orientation {
            self.toolbar_state.orientation = self.settings.toolbar_orientation;
        }
        self.toolbar_state.border_visible = self.settings.toolbar_border_visible;
        self.toolbar_state.rounding = self.settings.toolbar_rounding;
        self.toolbar_state.opacity = self.settings.toolbar_opacity;
        self.toolbar_state.blur_amount = self.settings.toolbar_blur_amount;
        self.toolbar_state.theme_accent = self.settings.theme_accent_color();

        // 3. Render Floating Toolbar Window
        let mut is_dragging_toolbar = false;
        let window_response = egui::Window::new("ScreenInk_Toolbar")
            .fixed_pos(anim_pos)
            .fixed_size(anim_size)
            .title_bar(false)
            .resizable(false)
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let resp = render_toolbar(
                    ui,
                    &mut self.toolbar_state,
                    self.mode,
                    self.tool,
                    self.color,
                    self.stroke_width,
                    self.canvas_bg,
                    self.annotations_visible,
                    &mut self.color_picker,
                );

                if resp.is_dragging {
                    is_dragging_toolbar = true;
                }

                if resp.drag_delta != egui::Vec2::ZERO {
                    if self.toolbar_state.minimized {
                        self.toolbar_state.animator.collapsed_pos += resp.drag_delta;
                        let screen = ctx.screen_rect();
                        self.toolbar_state.animator.collapsed_pos = crate::ui::animation::snap_to_edge(
                            self.toolbar_state.animator.collapsed_pos,
                            screen,
                            crate::ui::animation::COLLAPSED_SIZE.x,
                            12.0,
                        );
                        self.toolbar_pos = self.toolbar_state.animator.collapsed_pos;
                    } else {
                        self.toolbar_pos += resp.drag_delta;
                        self.toolbar_state.animator.expanded_pos = self.toolbar_pos;
                    }
                    ctx.request_repaint();

                    // Automatic Horizontal <-> Vertical Orientation Switching based on screen edge proximity
                    let screen = ctx.screen_rect();
                    if screen.width() > 300.0 && screen.height() > 300.0 {
                        let curr_w = if self.toolbar_state.orientation.is_vertical() { 74.0 } else { 820.0 };
                        let curr_h = if self.toolbar_state.orientation.is_vertical() { 450.0 } else { 54.0 };
                        let center_x = self.toolbar_pos.x + curr_w / 2.0;
                        let center_y = self.toolbar_pos.y + curr_h / 2.0;

                        let dist_left = center_x;
                        let dist_right = screen.width() - center_x;
                        let dist_top = center_y;
                        let dist_bottom = screen.height() - center_y;

                        let min_side = dist_left.min(dist_right);
                        let min_tb = dist_top.min(dist_bottom);

                        // Dock to vertical when closer to left or right sides (< 160px from screen edge)
                        if min_side < 160.0
                            && min_side < min_tb
                            && self.toolbar_state.orientation != ToolbarOrientation::Vertical
                        {
                            self.toolbar_state.orientation = ToolbarOrientation::Vertical;
                            self.settings.toolbar_orientation = ToolbarOrientation::Vertical;
                            let _ = self.settings.save();
                            if dist_left < dist_right {
                                self.toolbar_pos.x = 10.0;
                            } else {
                                self.toolbar_pos.x = (screen.width() - 84.0).max(10.0);
                            }
                        } else if min_tb < 140.0
                            && min_tb <= min_side
                            && self.toolbar_state.orientation != ToolbarOrientation::Horizontal
                        {
                            self.toolbar_state.orientation = ToolbarOrientation::Horizontal;
                            self.settings.toolbar_orientation = ToolbarOrientation::Horizontal;
                            let _ = self.settings.save();
                            if dist_top < dist_bottom {
                                self.toolbar_pos.y = 10.0;
                            } else {
                                self.toolbar_pos.y = (screen.height() - 66.0).max(10.0);
                            }
                        }
                    }
                }
                if let Some(orient) = resp.orientation_changed {
                    self.toolbar_state.orientation = orient;
                    self.settings.toolbar_orientation = orient;
                    let _ = self.settings.save();

                    // Intelligently dock to appropriate screen edge on orientation toggle
                    let screen = ctx.screen_rect();
                    if orient.is_vertical() {
                        let is_right_half = self.toolbar_pos.x + 400.0 > screen.width() / 2.0;
                        if is_right_half {
                            self.toolbar_pos.x = (screen.width() - 84.0).max(10.0);
                        } else {
                            self.toolbar_pos.x = 10.0;
                        }
                        self.toolbar_pos.y = self.toolbar_pos.y.clamp(10.0, (screen.height() - 480.0).max(10.0));
                    } else {
                        let is_bottom_half = self.toolbar_pos.y + 200.0 > screen.height() / 2.0;
                        if is_bottom_half {
                            self.toolbar_pos.y = (screen.height() - 66.0).max(10.0);
                        } else {
                            self.toolbar_pos.y = 10.0;
                        }
                        self.toolbar_pos.x = self.toolbar_pos.x.clamp(10.0, (screen.width() - 860.0).max(10.0));
                    }
                }
                if let Some(min) = resp.minimized_changed {
                    if !min && self.mode == InteractionMode::PassThrough {
                        self.deactivate_passthrough(ctx);
                    } else {
                        self.toolbar_state.minimized = min;
                        self.toolbar_state.animator.set_target_expanded(!min);
                        if min {
                            let screen = ctx.screen_rect();
                            let col = crate::ui::animation::snap_to_edge(
                                self.toolbar_pos,
                                screen,
                                crate::ui::animation::COLLAPSED_SIZE.x,
                                12.0,
                            );
                            self.toolbar_state.animator.collapsed_pos = col;
                            self.toolbar_state.animator.expanded_pos = self.toolbar_pos;
                        }
                    }
                }
                if resp.close {
                    if self.settings.close_to_tray {
                        self.window_visible = false;
                        if let Some(ref handle) = self.tray_handle {
                            handle.set_window_visible(false);
                        }
                        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                        self.notify("ScreenInk minimized to system tray");
                    } else {
                        self.is_quitting = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
                if let Some(bg) = resp.bg_changed {
                    self.canvas_bg = bg;
                    match bg {
                        CanvasBackground::Transparent => self.notify("Switched to Desktop Overlay"),
                        CanvasBackground::Whiteboard => {
                            self.notify("Switched to Whiteboard");
                            if self.color == Color32::WHITE {
                                self.color = Color32::from_rgb(30, 30, 30);
                            }
                        }
                        CanvasBackground::Blackboard => {
                            self.notify("Switched to Blackboard");
                            if self.color == Color32::from_rgb(30, 30, 30) {
                                self.color = Color32::WHITE;
                            }
                        }
                    }
                }
                if let Some(mode) = resp.mode_changed {
                    if mode == InteractionMode::PassThrough {
                        self.activate_passthrough(ctx);
                    } else {
                        if self.mode == InteractionMode::PassThrough {
                            self.deactivate_passthrough(ctx);
                        }
                        self.set_mode(ctx, mode);
                    }
                }
                if let Some(tool) = resp.tool_changed {
                    self.tool = tool;
                    self.toolbar_state.morph_engine.set_tool(tool);
                    self.toolbar_state.active_drawing_slot = self.toolbar_state.morph_engine.current_drawing_tool;
                    self.toolbar_state.active_shape_slot = self.toolbar_state.morph_engine.current_shape_tool;
                }
                if resp.trigger_screenshot {
                    self.screenshot_hud.start_region_capture();
                }
                if resp.trigger_full_screenshot {
                    let screen_rect = ctx.screen_rect();
                    self.capture_and_save_rect(screen_rect);
                }
                if let Some(color) = resp.color_changed {
                    self.apply_color(color);
                }
                if let Some(width) = resp.width_changed {
                    self.apply_stroke_width(width);
                }
                if resp.undo {
                    self.undo();
                }
                if resp.redo {
                    self.redo();
                }
                if resp.clear {
                    self.clear_all();
                }
                if resp.toggle_visibility {
                    self.annotations_visible = !self.annotations_visible;
                }
                if resp.save {
                    self.save_annotations();
                }
                if resp.load {
                    self.load_annotations();
                }
                if resp.open_settings {
                    self.settings_modal.is_open = true;
                }
            });

        if let Some(inner) = window_response {
            self.toolbar_rect = inner.response.rect;
        }

        // Active pass-through input management
        if self.mode == InteractionMode::PassThrough {
            // Continuously request repaints for smooth cursor tracking over the badge
            ctx.request_repaint_after(std::time::Duration::from_millis(16));

            let cursor_pos = platform::get_global_cursor_pos()
                .or_else(|| ctx.input(|i| i.pointer.latest_pos()));

            let is_over_badge = cursor_pos.is_some_and(|pos| {
                self.toolbar_rect.expand(6.0).contains(pos)
            });

            if is_over_badge {
                // Temporarily disable pass-through so egui can receive clicks and hover on the logo badge
                platform::set_mouse_passthrough(ctx, false);
            } else {
                // Pass-through active for underlying desktop window clicks
                platform::set_mouse_passthrough(ctx, true);
            }
        }

        // 360° Hue Wheel Popover & Floating Settings Modal
        if let Some(c) = self.color_picker.show_popover(ctx) {
            self.apply_color(c);
        }
        if self.settings_modal.show(ctx, &mut self.settings) {
            self.toolbar_state.theme_accent = self.settings.theme_accent_color();
            self.toolbar_state.orientation = self.settings.toolbar_orientation;
            self.toolbar_state.border_visible = self.settings.toolbar_border_visible;
            self.toolbar_state.rounding = self.settings.toolbar_rounding;
            self.toolbar_state.opacity = self.settings.toolbar_opacity;
            self.toolbar_state.blur_amount = self.settings.toolbar_blur_amount;
            crate::platform::set_window_backdrop_blur(self.settings.background_blur);
        }

        let pointer = ctx.input(|i| i.pointer.clone());
        let pointer_pos = pointer.interact_pos();
        let is_over_toolbar = pointer_pos
            .is_some_and(|pos| self.toolbar_rect.expand(8.0).contains(pos));

        if self.mode == InteractionMode::Draw && self.tool == ActiveTool::Laser && !is_over_toolbar && !self.screenshot_hud.is_active {
            if let Some(pos) = pointer_pos {
                CursorSpotlight::render_spotlight(&painter, pos, self.color, ctx.input(|i| i.time as f32));
            }
        }

        if pointer.primary_pressed()
            && (ctx.wants_pointer_input() || is_over_toolbar || is_dragging_toolbar || self.screenshot_hud.is_active)
        {
            self.is_interacting_with_ui = true;
            self.current_stroke = None;
            self.shape_start = None;
            self.marquee_start = None;
        }
        if pointer.primary_released() {
            self.is_interacting_with_ui = false;
        }

        // ==========================================
        // 4. SELECT MODE: Excalidraw Multi-Selection, Marquee & 8-Point Resizing
        // ==========================================
        if self.mode == InteractionMode::Select && !self.is_interacting_with_ui && !is_over_toolbar && !self.screenshot_hud.is_active {
            if let Some(pos) = pointer_pos {
                let selection_bbox = self.selection_bounding_box();
                let handle_hit = selection_bbox.and_then(|b| SelectionBox::from_rect(b).hit_test_handle(pos, 8.0));

                // 4.1 Cursor feedback
                if let Some(h) = handle_hit {
                    ctx.set_cursor_icon(h.cursor_icon());
                } else if let Some(b) = selection_bbox {
                    if b.expand(4.0).contains(pos) {
                        ctx.set_cursor_icon(CursorIcon::Move);
                    } else if self.doc.objects.iter().any(|o| o.hit_test(pos, 8.0)) {
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                } else if self.doc.objects.iter().any(|o| o.hit_test(pos, 8.0)) {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                } else {
                    ctx.set_cursor_icon(CursorIcon::Crosshair);
                }

                // 4.2 Primary button press
                if pointer.primary_pressed() {
                    if let Some(h) = handle_hit {
                        // Start Resizing via Handle
                        self.active_resize_handle = Some(h);
                        self.resize_initial_bbox = selection_bbox;
                        self.resize_before_states = self
                            .selected_indices
                            .iter()
                            .filter_map(|&i| self.doc.objects.get(i).map(|o| (o.id(), o.clone())))
                            .collect();
                    } else {
                        // Check if an object was clicked
                        let hit_obj = self.doc.objects.iter().rposition(|o| o.hit_test(pos, 8.0));
                        let is_shift = ctx.input(|i| i.modifiers.shift);

                        if let Some(idx) = hit_obj {
                            if is_shift {
                                if let Some(p) = self.selected_indices.iter().position(|&x| x == idx) {
                                    self.selected_indices.remove(p);
                                } else {
                                    self.selected_indices.push(idx);
                                }
                            } else if !self.selected_indices.contains(&idx) {
                                self.selected_indices = vec![idx];
                            }
                            self.is_dragging_selection = true;
                            self.selection_drag_total = Vec2::ZERO;
                        } else if let Some(b) = selection_bbox {
                            if b.expand(4.0).contains(pos) {
                                // Clicked inside selection bounding box: drag whole selection
                                self.is_dragging_selection = true;
                                self.selection_drag_total = Vec2::ZERO;
                            } else {
                                // Clicked blank canvas: clear and start box marquee
                                if !is_shift {
                                    self.selected_indices.clear();
                                }
                                self.marquee_start = Some(pos);
                            }
                        } else {
                            if !is_shift {
                                self.selected_indices.clear();
                            }
                            self.marquee_start = Some(pos);
                        }
                    }
                }

                // 4.3 Pointer dragging
                if pointer.primary_down() {
                    // Resizing via 8-point handle
                    if let (Some(handle), Some(orig_box)) = (self.active_resize_handle, self.resize_initial_bbox) {
                        let new_box = compute_resized_box(orig_box, handle, pos);
                        for &idx in &self.selected_indices {
                            if let Some(obj) = self.doc.objects.get_mut(idx) {
                                obj.scale_from_box(orig_box, new_box);
                            }
                        }
                        self.resize_initial_bbox = Some(new_box);
                        ctx.request_repaint();
                    }
                    // Translating selected object(s)
                    else if self.is_dragging_selection {
                        let delta = pointer.delta();
                        if delta != egui::Vec2::ZERO {
                            self.selection_drag_total += delta;
                            for &idx in &self.selected_indices {
                                if let Some(obj) = self.doc.objects.get_mut(idx) {
                                    obj.translate(delta);
                                }
                            }
                            ctx.request_repaint();
                        }
                    }
                    // Marquee Box Selection
                    else if let Some(start) = self.marquee_start {
                        let marquee_rect = Rect::from_two_pos(start, pos);
                        self.selected_indices = self
                            .doc
                            .objects
                            .iter()
                            .enumerate()
                            .filter(|(_, o)| marquee_rect.intersects(o.bounding_box()))
                            .map(|(i, _)| i)
                            .collect();
                        ctx.request_repaint();
                    }
                }

                // 4.4 Pointer release
                if pointer.primary_released() {
                    if self.active_resize_handle.is_some() {
                        self.active_resize_handle = None;
                        self.resize_initial_bbox = None;

                        let after_states: Vec<(Uuid, DrawingObject)> = self
                            .selected_indices
                            .iter()
                            .filter_map(|&i| self.doc.objects.get(i).map(|o| (o.id(), o.clone())))
                            .collect();

                        if !self.resize_before_states.is_empty() {
                            self.history.push_executed(Box::new(TransformObjectsCommand::new(
                                std::mem::take(&mut self.resize_before_states),
                                after_states,
                            )));
                        }
                    }

                    if self.is_dragging_selection {
                        self.is_dragging_selection = false;
                        if self.selection_drag_total.length_sq() > 1.0 {
                            let ids: Vec<Uuid> = self
                                .selected_indices
                                .iter()
                                .filter_map(|&i| self.doc.objects.get(i).map(|o| o.id()))
                                .collect();
                            self.history.push_executed(Box::new(BatchMoveObjectsCommand::new(
                                ids,
                                self.selection_drag_total,
                            )));
                        }
                    }

                    self.marquee_start = None;
                }
            }
        }

        // ==========================================
        // 5. DRAW MODE: Pen, Highlighter, Shapes, Text, and Eraser
        // ==========================================
        if self.mode == InteractionMode::Draw && !self.is_interacting_with_ui && !ctx.wants_pointer_input() && !is_over_toolbar && !self.screenshot_hud.is_active {
            match self.tool {
                ActiveTool::Pen | ActiveTool::Highlighter => {
                    if pointer.primary_down() {
                        if let Some(pos) = pointer_pos {
                            if self.current_stroke.is_none() {
                                let is_high = self.tool == ActiveTool::Highlighter;
                                let stroke_w = if is_high { self.stroke_width * 2.5 } else { self.stroke_width };
                                self.current_stroke = Some(Stroke::new(self.color, stroke_w, is_high));
                            }
                            if let Some(ref mut stroke) = self.current_stroke {
                                let is_shift = ctx.input(|i| i.modifiers.shift);
                                stroke.add_point_snapped(pos, is_shift);
                            }
                        }
                    } else if pointer.primary_released() {
                        if let Some(mut stroke) = self.current_stroke.take() {
                            if !stroke.points.is_empty() {
                                stroke.compute_smoothing();
                                let drawing_obj = DrawingObject::Stroke(stroke);
                                self.history.push_executed(Box::new(AddObjectCommand::new(drawing_obj.clone())));
                                self.doc.add_object(drawing_obj);
                            }
                        }
                    }
                }
                ActiveTool::Line | ActiveTool::Arrow | ActiveTool::Rectangle | ActiveTool::Circle => {
                    if pointer.primary_pressed() {
                        if let Some(pos) = pointer_pos {
                            self.shape_start = Some(pos);
                        }
                    } else if pointer.primary_released() {
                        if let (Some(start), Some(end)) = (self.shape_start.take(), pointer_pos) {
                            if start.distance(end) > 2.0 {
                                let kind = match self.tool {
                                    ActiveTool::Line => ShapeKind::Line,
                                    ActiveTool::Arrow => ShapeKind::Arrow,
                                    ActiveTool::Rectangle => ShapeKind::Rectangle,
                                    ActiveTool::Circle => ShapeKind::Ellipse,
                                    _ => ShapeKind::Line,
                                };
                                let actual_end = if self.tool == ActiveTool::Circle {
                                    let dx = end.x - start.x;
                                    let dy = end.y - start.y;
                                    let r = dx.abs().max(dy.abs());
                                    Pos2::new(start.x + r * dx.signum(), start.y + r * dy.signum())
                                } else {
                                    end
                                };
                                let shape = ShapeObject::new(kind, start, actual_end, self.color, self.stroke_width);
                                let drawing_obj = DrawingObject::Shape(shape);
                                self.history.push_executed(Box::new(AddObjectCommand::new(drawing_obj.clone())));
                                self.doc.add_object(drawing_obj);
                            }
                        }
                    }
                }
                ActiveTool::Text => {
                    if pointer.primary_pressed() {
                        if let Some(pos) = pointer_pos {
                            self.commit_text_input();
                            let font_size = CanvasTextEditor::font_size_from_stroke_width(self.stroke_width);
                            self.active_text_input = Some(CanvasTextEditor::new(pos, font_size, self.color));
                        }
                    }
                }
                ActiveTool::Eraser => {
                    if pointer.primary_down() {
                        if let Some(pos) = pointer_pos {
                            let eraser_radius = 16.0;
                            let mut deleted: Vec<(usize, DrawingObject)> = Vec::new();
                            let mut i = 0;
                            while i < self.doc.objects.len() {
                                let obj = &self.doc.objects[i];
                                if obj.hit_test(pos, eraser_radius) {
                                    let removed = self.doc.objects.remove(i);
                                    deleted.push((i, removed));
                                } else {
                                    i += 1;
                                }
                            }
                            if !deleted.is_empty() {
                                self.history.push_executed(Box::new(DeleteObjectsCommand::new(deleted)));
                                self.selected_indices.clear();
                            }
                        }
                    }
                }
                ActiveTool::Laser => {
                    if pointer.primary_down() {
                        if let Some(pos) = pointer_pos {
                            self.laser_trail.set_default_style(self.color, self.stroke_width);
                            self.laser_trail.add_point(pos);
                        }
                    } else if pointer.primary_released() {
                        self.laser_trail.finish_current_stroke();
                    }
                }
            }
        }
    }
}
