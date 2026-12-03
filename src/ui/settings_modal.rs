use egui::{
    pos2, vec2, Align, Align2, Color32, CursorIcon, FontId, Frame, Layout, Margin, Rect, Response,
    RichText, Rounding, Sense, Stroke, Ui, Vec2, Window,
};
use egui_material_icons::icons::{
    ICON_CHECK, ICON_CLOSE, ICON_DELETE, ICON_FOLDER_OPEN, ICON_FORMAT_PAINT, ICON_KEYBOARD,
    ICON_PALETTE, ICON_SAVE, ICON_SETTINGS, ICON_TUNE,
};
use crate::state::settings::{AppSettings, ScreenshotStorage, ToolbarOrientation};
use crate::ui::color_picker::THEME_ACCENTS;

// ============================================================================
// MATERIAL 3 EXPRESSIVE THEME SPECIFICATION
// ============================================================================

/// Google Material 3 Expressive dark tonal surface color tokens,
/// grounded directly in the reference design.
pub struct M3Expressive {
    pub surface: Color32,
    pub surface_container_lowest: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
}

impl M3Expressive {
    pub fn dark() -> Self {
        Self {
            surface: Color32::from_rgb(21, 22, 34),                  // #151622 outer dialog window
            surface_container_lowest: Color32::from_rgb(14, 15, 25), // #0E0F19 deep wells
            surface_container_low: Color32::from_rgb(29, 31, 47),    // #1D1F2F card container background
            surface_container: Color32::from_rgb(34, 36, 54),        // #222436 inactive chips/inputs
            surface_container_high: Color32::from_rgb(42, 45, 66),   // #2A2D42 hover state
            surface_container_highest: Color32::from_rgb(52, 55, 80),// #343750 focus/borders
            outline: Color32::from_rgb(58, 62, 88),                  // #3A3E58 chip & widget stroke
            outline_variant: Color32::from_rgb(44, 47, 68),          // #2C2F44 subtle card border
            on_surface: Color32::from_rgb(242, 244, 251),            // #F2F4FB primary high-contrast text
            on_surface_variant: Color32::from_rgb(152, 157, 180),    // #989DB4 secondary subtitle text
        }
    }
}

/// Active tabs available within the Settings modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Appearance,
    Shortcuts,
}

/// The 7 core application actions that can have custom keyboard shortcuts assigned.
pub const SHORTCUT_ACTIONS: [&str; 7] = [
    "Whiteboard",
    "Laser Pointer",
    "Undo",
    "Redo",
    "Clear All",
    "Pen",
    "Shapes",
];

/// Which canvas background surface pattern is currently selected in the pattern editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PatternSurface {
    #[default]
    Whiteboard,
    Blackboard,
}

/// Floating settings dialog with segmented controls, preferences toggles,
/// theme accent palette, and an interactive keyboard shortcut recorder.
pub struct SettingsModal {
    pub is_open: bool,
    pub active_tab: SettingsTab,
    pub recording_action: Option<String>,
    pub accent_picker: crate::ui::ColorPicker,
    pub whiteboard_color_picker: crate::ui::ColorPicker,
    pub blackboard_color_picker: crate::ui::ColorPicker,
    pub pattern_surface: PatternSurface,
    pub show_accent_picker: bool,
    pub show_whiteboard_picker: bool,
    pub show_blackboard_picker: bool,
}

impl Default for SettingsModal {
    fn default() -> Self {
        Self::new(
            Color32::from_rgb(76, 217, 100),
            Color32::from_rgb(252, 252, 254),
            Color32::from_rgb(20, 21, 28),
        )
    }
}

impl SettingsModal {
    /// Creates a new SettingsModal initialized with the provided theme accent color and canvas background colors.
    pub fn new(
        theme_accent_color: Color32,
        whiteboard_color: Color32,
        blackboard_color: Color32,
    ) -> Self {
        Self {
            is_open: false,
            active_tab: SettingsTab::General,
            recording_action: None,
            accent_picker: crate::ui::ColorPicker::new(theme_accent_color),
            whiteboard_color_picker: crate::ui::ColorPicker::new(whiteboard_color),
            blackboard_color_picker: crate::ui::ColorPicker::new(blackboard_color),
            pattern_surface: PatternSurface::Whiteboard,
            show_accent_picker: false,
            show_whiteboard_picker: false,
            show_blackboard_picker: false,
        }
    }

    /// Formats a pressed key and active modifiers into a standard combination string (e.g. "Ctrl+Shift+W").
    pub fn format_shortcut(key: egui::Key, modifiers: egui::Modifiers) -> String {
        let mut parts = Vec::new();
        if modifiers.ctrl || modifiers.command {
            parts.push("Ctrl".to_string());
        }
        if modifiers.alt {
            parts.push("Alt".to_string());
        }
        if modifiers.shift {
            parts.push("Shift".to_string());
        }

        let key_name = format!("{:?}", key);
        let clean_key = match key {
            egui::Key::Escape => "Esc".to_string(),
            egui::Key::Delete => "Delete".to_string(),
            egui::Key::Backspace => "Backspace".to_string(),
            egui::Key::Enter => "Enter".to_string(),
            egui::Key::Space => "Space".to_string(),
            egui::Key::Tab => "Tab".to_string(),
            _ => {
                if key_name.starts_with("Num") && key_name.len() > 3 {
                    key_name[3..].to_string()
                } else {
                    key_name
                }
            }
        };

        parts.push(clean_key);
        parts.join("+")
    }

    /// Renders the Material 3 Expressive settings dialog. Returns `true` if any setting was modified.
    pub fn show(&mut self, ctx: &egui::Context, settings: &mut AppSettings) -> bool {
        if !self.is_open {
            return false;
        }

        let accent = settings.theme_accent_color();
        let m3 = M3Expressive::dark();
        let mut settings_modified = false;
        let mut close_modal = false;

        // 1. Keyboard Shortcut Recording Interceptor
        if let Some(ref action) = self.recording_action.clone() {
            let mut recorded_combo = None;
            let mut cancel_recording = false;

            ctx.input(|i| {
                if i.key_pressed(egui::Key::Escape) {
                    cancel_recording = true;
                } else {
                    for event in &i.events {
                        if let egui::Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } = event
                        {
                            if matches!(
                                key,
                                egui::Key::Escape
                                    | egui::Key::Enter
                                    | egui::Key::Tab
                                    | egui::Key::Backspace
                            ) {
                                cancel_recording = true;
                            } else {
                                recorded_combo = Some(Self::format_shortcut(*key, *modifiers));
                            }
                        }
                    }
                }
            });

            if cancel_recording {
                self.recording_action = None;
            } else if let Some(combo) = recorded_combo {
                settings.shortcuts.insert(action.clone(), combo);
                self.recording_action = None;
                settings_modified = true;
            }
        }

        // Close on Escape when not recording
        if self.recording_action.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.is_open = false;
            return settings_modified;
        }

        // 2. Render Floating Centered Material 3 Expressive Dialog Window
        Window::new("Settings")
            .open(&mut self.is_open)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .fixed_size(vec2(500.0, 570.0))
            .frame(
                Frame::none()
                    .fill(m3.surface)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 46, 68)))
                    .rounding(Rounding::same(28.0)) // Authentic 28px M3 Dialog rounding
                    .inner_margin(Margin::same(18.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::Vec2::new(0.0_f32, 12.0_f32),
                        blur: 36.0_f32,
                        spread: 0.0_f32,
                        color: Color32::from_black_alpha(200),
                    }),
            )
            .show(ctx, |ui| {
                // Top Header: Stadium Navigation Tabs & Circular Close Button
                ui.horizontal(|ui| {
                    if m3_tab_button(
                        ui,
                        ICON_SETTINGS,
                        "General",
                        self.active_tab == SettingsTab::General,
                        accent,
                    )
                    .clicked()
                    {
                        self.active_tab = SettingsTab::General;
                    }

                    ui.add_space(4.0);

                    if m3_tab_button(
                        ui,
                        ICON_PALETTE,
                        "Appearance",
                        self.active_tab == SettingsTab::Appearance,
                        accent,
                    )
                    .clicked()
                    {
                        self.active_tab = SettingsTab::Appearance;
                    }

                    ui.add_space(4.0);

                    if m3_tab_button(
                        ui,
                        ICON_KEYBOARD,
                        "Shortcuts",
                        self.active_tab == SettingsTab::Shortcuts,
                        accent,
                    )
                    .clicked()
                    {
                        self.active_tab = SettingsTab::Shortcuts;
                    }

                    // Circular Close Button on Far Right (Matching reference)
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let size = Vec2::splat(34.0);
                        let (c_rect, c_resp) = ui.allocate_exact_size(size, Sense::click());
                        let (bg_col, icon_col, border) = if c_resp.hovered() {
                            (
                                Color32::from_rgb(60, 28, 36),
                                Color32::from_rgb(255, 110, 110),
                                Stroke::new(1.0_f32, Color32::from_rgb(180, 50, 70)),
                            )
                        } else {
                            (
                                m3.surface_container,
                                m3.on_surface_variant,
                                Stroke::new(1.0_f32, m3.outline_variant),
                            )
                        };

                        ui.painter().rect_filled(c_rect, Rounding::same(17.0), bg_col);
                        ui.painter().rect_stroke(c_rect, Rounding::same(17.0), border);
                        ui.painter().text(
                            c_rect.center(),
                            Align2::CENTER_CENTER,
                            ICON_CLOSE,
                            FontId::proportional(15.0),
                            icon_col,
                        );

                        if c_resp.clicked() {
                            close_modal = true;
                        }

                        c_resp.on_hover_cursor(CursorIcon::PointingHand);
                    });
                });

                ui.add_space(14.0);

                // Tab Content Area with Smooth Scroll
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.active_tab {
                            // ----------------------------------------------------
                            // TAB 1: GENERAL (PANEL 1 IN REFERENCE)
                            // ----------------------------------------------------
                            SettingsTab::General => {
                                // 1. Screenshot Destination Card
                                m3_card(ui, |ui| {
                                    m3_section_header(
                                        ui,
                                        ICON_SAVE,
                                        "Screenshot Destination",
                                        "Configure routing and storage for screen captures",
                                        accent,
                                    );

                                    ui.horizontal(|ui| {
                                        let is_clipboard = matches!(
                                            settings.screenshot_storage,
                                            ScreenshotStorage::Clipboard
                                        );
                                        if render_segmented_choice(ui, "Clipboard", is_clipboard, accent)
                                            .clicked()
                                        {
                                            settings.screenshot_storage = ScreenshotStorage::Clipboard;
                                            settings_modified = true;
                                        }

                                        let is_folder = matches!(
                                            settings.screenshot_storage,
                                            ScreenshotStorage::Folder(_)
                                        );
                                        if render_segmented_choice(ui, "Local Folder", is_folder, accent)
                                            .clicked()
                                        {
                                            settings.screenshot_storage =
                                                ScreenshotStorage::Folder("screenshots".to_string());
                                            settings_modified = true;
                                        }
                                    });

                                    if let ScreenshotStorage::Folder(ref mut path) = settings.screenshot_storage {
                                        ui.add_space(10.0);
                                        ui.horizontal(|ui| {
                                            let (f_rect, _) = ui.allocate_exact_size(vec2(24.0, 28.0), Sense::hover());
                                            ui.painter().text(
                                                f_rect.center(),
                                                Align2::CENTER_CENTER,
                                                ICON_FOLDER_OPEN,
                                                FontId::proportional(16.0),
                                                accent,
                                            );

                                            let text_edit = ui.add(
                                                egui::TextEdit::singleline(path)
                                                    .desired_width(360.0)
                                                    .font(FontId::monospace(12.0))
                                                    .margin(Margin::symmetric(10.0, 6.0)),
                                            );
                                            if text_edit.changed() {
                                                settings_modified = true;
                                            }
                                        });
                                    }
                                });

                                ui.add_space(14.0);

                                // 2. System Preferences Card
                                m3_card(ui, |ui| {
                                    m3_section_header(
                                        ui,
                                        ICON_SETTINGS,
                                        "System Preferences",
                                        "Annotation persistence and interaction behavior",
                                        accent,
                                    );

                                    if m3_switch(
                                        ui,
                                        &mut settings.remember_content_after_exit,
                                        "Remember drawings after exit",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    ui.add_space(6.0);

                                    if m3_switch(
                                        ui,
                                        &mut settings.show_cursor_highlight,
                                        "Highlight cursor with halo spotlight",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    ui.add_space(6.0);

                                    if m3_switch(
                                        ui,
                                        &mut settings.mouse_wheel_cycling,
                                        "Cycle through tools using mouse wheel",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    ui.add_space(6.0);

                                    if m3_switch(
                                        ui,
                                        &mut settings.start_on_login,
                                        "Launch ScreenInk automatically on login",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    ui.add_space(6.0);

                                    if m3_switch(
                                        ui,
                                        &mut settings.close_to_tray,
                                        "Close button minimizes to system tray",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }
                                });
                            }

                            // ----------------------------------------------------
                            // TAB 2: APPEARANCE (PANELS 2 & 3 IN REFERENCE)
                            // ----------------------------------------------------
                            SettingsTab::Appearance => {
                                // 1. Theme Color Card (Panel 2 Top)
                                m3_card(ui, |ui| {
                                    m3_section_header(
                                        ui,
                                        ICON_PALETTE,
                                        "Theme Color",
                                        "Choose an accent color for toolbars, badges, and focus",
                                        accent,
                                    );

                                    ui.horizontal(|ui| {
                                        for &(accent_col, name) in &THEME_ACCENTS {
                                            let is_active = settings.theme_accent
                                                == [accent_col.r(), accent_col.g(), accent_col.b()];

                                            if render_color_swatch_button(ui, accent_col, is_active, name).clicked() {
                                                settings.set_theme_accent(accent_col);
                                                self.accent_picker.set_color(accent_col);
                                                settings_modified = true;
                                            }
                                        }

                                        ui.add_space(6.0);

                                        let picker_active = self.show_accent_picker;
                                        if m3_chip_button(ui, "Custom Color...", picker_active, accent).clicked() {
                                            self.show_accent_picker = !self.show_accent_picker;
                                        }
                                    });

                                    if self.show_accent_picker {
                                        ui.add_space(10.0);
                                        if let Some(new_color) = self.accent_picker.render_inline_hsv_picker(ui) {
                                            settings.set_theme_accent(new_color);
                                            settings_modified = true;
                                        }
                                    }
                                });

                                ui.add_space(14.0);

                                // 2. Toolbar Customization Card (Panel 2 Bottom)
                                m3_card(ui, |ui| {
                                    m3_section_header(
                                        ui,
                                        ICON_TUNE,
                                        "Toolbar Customization",
                                        "Configure dock orientation, accent outline, corner rounding",
                                        accent,
                                    );

                                    // Orientation Segmented Buttons
                                    ui.horizontal(|ui| {
                                        let is_horiz = settings.toolbar_orientation
                                            == ToolbarOrientation::Horizontal;
                                        if render_segmented_choice(ui, "Horizontal Dock", is_horiz, accent).clicked() {
                                            settings.toolbar_orientation = ToolbarOrientation::Horizontal;
                                            settings_modified = true;
                                        }

                                        let is_vert = settings.toolbar_orientation
                                            == ToolbarOrientation::Vertical;
                                        if render_segmented_choice(ui, "Vertical Dock", is_vert, accent).clicked() {
                                            settings.toolbar_orientation = ToolbarOrientation::Vertical;
                                            settings_modified = true;
                                        }
                                    });

                                    ui.add_space(10.0);

                                    // Accent Border M3 Switch
                                    if m3_switch(
                                        ui,
                                        &mut settings.toolbar_border_visible,
                                        "Toolbar Accent Border",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    ui.add_space(8.0);

                                    // Corner Roundness M3 Slider
                                    if m3_slider(
                                        ui,
                                        &mut settings.toolbar_rounding,
                                        0.0,
                                        28.0,
                                        "Corner Rounding",
                                        "px",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    ui.add_space(8.0);

                                    // Opacity M3 Slider
                                    let mut opacity_f32 = settings.toolbar_opacity as f32;
                                    if m3_slider(
                                        ui,
                                        &mut opacity_f32,
                                        30.0,
                                        255.0,
                                        "Background Opacity",
                                        "%",
                                        accent,
                                    ) {
                                        settings.toolbar_opacity = opacity_f32.round() as u8;
                                        settings_modified = true;
                                    }

                                    ui.add_space(8.0);

                                    // Glassmorphism Blur M3 Slider
                                    if m3_slider(
                                        ui,
                                        &mut settings.toolbar_blur_amount,
                                        0.0,
                                        20.0,
                                        "Glass Effect / Blur",
                                        "",
                                        accent,
                                    ) {
                                        settings_modified = true;
                                    }

                                    #[cfg(not(target_os = "linux"))]
                                    {
                                        ui.add_space(8.0);
                                        if m3_switch(
                                            ui,
                                            &mut settings.background_blur,
                                            "Background Blur (Mica / Acrylic)",
                                            accent,
                                        ) {
                                            settings_modified = true;
                                            crate::platform::set_window_backdrop_blur(settings.background_blur);
                                        }
                                    }
                                });

                                ui.add_space(14.0);

                                // 3. Canvas Surfaces & Background Patterns Card (Panel 3 In Reference)
                                m3_card(ui, |ui| {
                                    m3_section_header(
                                        ui,
                                        ICON_FORMAT_PAINT,
                                        "Canvas Surfaces & Patterns",
                                        "Customize background colors and geometric patterns for Whiteboard and Blackboard",
                                        accent,
                                    );

                                    ui.horizontal(|ui| {
                                        let is_whiteboard = self.pattern_surface == PatternSurface::Whiteboard;
                                        if render_segmented_choice(ui, "Whiteboard Canvas", is_whiteboard, accent).clicked() {
                                            self.pattern_surface = PatternSurface::Whiteboard;
                                        }
                                        let is_blackboard = self.pattern_surface == PatternSurface::Blackboard;
                                        if render_segmented_choice(ui, "Blackboard Canvas", is_blackboard, accent).clicked() {
                                            self.pattern_surface = PatternSurface::Blackboard;
                                        }
                                    });

                                    ui.add_space(14.0);

                                    match self.pattern_surface {
                                        PatternSurface::Whiteboard => {
                                            ui.push_id("surface_whiteboard_panel", |ui| {
                                                // 1. Background Color Picker & Presets
                                                ui.label(
                                                    RichText::new("Whiteboard Background Color")
                                                        .size(13.0)
                                                        .strong()
                                                        .color(m3.on_surface),
                                                );
                                                ui.add_space(6.0);

                                                let current_wb_color = settings.whiteboard_color();
                                                let wb_presets = [
                                                    (Color32::from_rgb(252, 252, 254), "Matte Pure White"),
                                                    (Color32::from_rgb(250, 246, 238), "Warm Cream / Ivory"),
                                                    (Color32::from_rgb(240, 248, 244), "Soft Mint White"),
                                                    (Color32::from_rgb(245, 243, 250), "Light Lavender"),
                                                    (Color32::from_rgb(238, 242, 248), "Ice Blue White"),
                                                    (Color32::from_rgb(254, 242, 242), "Pastel Rose White"),
                                                ];

                                                ui.horizontal(|ui| {
                                                    for (preset_col, label) in wb_presets {
                                                        let is_sel = current_wb_color == preset_col;
                                                        if render_color_swatch_button(ui, preset_col, is_sel, label).clicked() {
                                                            settings.set_whiteboard_color(preset_col);
                                                            self.whiteboard_color_picker.set_color(preset_col);
                                                            settings_modified = true;
                                                        }
                                                    }

                                                    ui.add_space(6.0);
                                                    let is_active = self.show_whiteboard_picker;
                                                    if m3_chip_button(ui, "Custom Color...", is_active, accent).clicked() {
                                                        self.show_whiteboard_picker = !self.show_whiteboard_picker;
                                                    }
                                                });

                                                if self.show_whiteboard_picker {
                                                    ui.add_space(8.0);
                                                    if let Some(picked) = self.whiteboard_color_picker.render_inline_hsv_picker(ui) {
                                                        settings.set_whiteboard_color(picked);
                                                        settings_modified = true;
                                                    }
                                                }

                                                ui.add_space(14.0);

                                                // 2. Surface Pattern Grid (4 Columns matching reference)
                                                ui.label(
                                                    RichText::new("Whiteboard Surface Pattern")
                                                        .size(13.0)
                                                        .strong()
                                                        .color(m3.on_surface),
                                                );
                                                ui.add_space(8.0);

                                                let patterns = crate::state::background::BgPatternType::ALL;
                                                let cols = 4;
                                                let card_width = 104.0_f32;
                                                let card_height = 64.0_f32;
                                                let preview_height = 40.0_f32;

                                                egui::Grid::new("whiteboard_pattern_grid")
                                                    .spacing(vec2(8.0, 8.0))
                                                    .show(ui, |ui| {
                                                        for (idx, &pattern) in patterns.iter().enumerate() {
                                                            let is_active = pattern == settings.whiteboard_pattern;
                                                            let (card_rect, resp) = ui.allocate_exact_size(vec2(card_width, card_height), Sense::click());

                                                            let border_stroke = if is_active {
                                                                Stroke::new(2.0_f32, accent)
                                                            } else if resp.hovered() {
                                                                Stroke::new(1.2_f32, Color32::from_rgb(78, 82, 117))
                                                            } else {
                                                                Stroke::new(1.0_f32, m3.outline_variant)
                                                            };

                                                            let card_bg = if is_active {
                                                                Color32::from_rgba_premultiplied(accent.r() / 6, accent.g() / 6, accent.b() / 6, 220)
                                                            } else if resp.hovered() {
                                                                m3.surface_container_high
                                                            } else {
                                                                m3.surface_container_low
                                                            };

                                                            ui.painter().rect_filled(card_rect, Rounding::same(10.0), card_bg);
                                                            ui.painter().rect_stroke(card_rect, Rounding::same(10.0), border_stroke);

                                                            // Pattern Thumbnail Preview
                                                            let preview_rect = Rect::from_min_size(
                                                                card_rect.min + vec2(3.0, 3.0),
                                                                vec2(card_width - 6.0, preview_height),
                                                            );
                                                            crate::drawing::patterns::render_pattern_preview_with_bg(
                                                                ui.painter(),
                                                                preview_rect,
                                                                pattern,
                                                                settings.whiteboard_color(),
                                                            );

                                                            // Active Checkmark Badge in Top Right Corner (Matching reference)
                                                            if is_active {
                                                                let badge_center = preview_rect.right_top() + vec2(-8.0, 8.0);
                                                                ui.painter().circle_filled(badge_center, 7.5, accent);
                                                                let check_fg = if accent.r() as u32 + accent.g() as u32 * 2 + accent.b() as u32 > 450 {
                                                                    Color32::from_rgb(18, 20, 30)
                                                                } else {
                                                                    Color32::WHITE
                                                                };
                                                                ui.painter().text(
                                                                    badge_center,
                                                                    Align2::CENTER_CENTER,
                                                                    ICON_CHECK,
                                                                    FontId::proportional(10.0),
                                                                    check_fg,
                                                                );
                                                            }

                                                            // Dark Label Strip at Bottom of Card
                                                            let label_rect = Rect::from_min_max(
                                                                pos2(card_rect.min.x + 2.0, preview_rect.max.y + 1.0),
                                                                pos2(card_rect.max.x - 2.0, card_rect.max.y - 2.0),
                                                            );
                                                            let label_color = if is_active {
                                                                Color32::WHITE
                                                            } else if resp.hovered() {
                                                                m3.on_surface
                                                            } else {
                                                                m3.on_surface_variant
                                                            };
                                                            ui.painter().text(
                                                                label_rect.center(),
                                                                Align2::CENTER_CENTER,
                                                                pattern.label(),
                                                                FontId::proportional(10.5),
                                                                label_color,
                                                            );

                                                            if resp.clicked() {
                                                                settings.whiteboard_pattern = pattern;
                                                                settings_modified = true;
                                                            }

                                                            resp.on_hover_cursor(CursorIcon::PointingHand)
                                                                .on_hover_text(format!("Select {} pattern for Whiteboard", pattern.label()));

                                                            if (idx + 1) % cols == 0 {
                                                                ui.end_row();
                                                            }
                                                        }
                                                    });
                                            });
                                        }

                                        PatternSurface::Blackboard => {
                                            ui.push_id("surface_blackboard_panel", |ui| {
                                                // 1. Background Color Picker & Presets
                                                ui.label(
                                                    RichText::new("Blackboard Background Color")
                                                        .size(13.0)
                                                        .strong()
                                                        .color(m3.on_surface),
                                                );
                                                ui.add_space(6.0);

                                                let current_bb_color = settings.blackboard_color();
                                                let bb_presets = [
                                                    (Color32::from_rgb(20, 21, 28), "Deep Matte Charcoal"),
                                                    (Color32::from_rgb(28, 32, 44), "Midnight Slate"),
                                                    (Color32::from_rgb(20, 34, 26), "Forest Chalkboard Green"),
                                                    (Color32::from_rgb(17, 22, 38), "Cosmic Dark Navy"),
                                                    (Color32::from_rgb(32, 20, 30), "Dark Plum Violet"),
                                                    (Color32::from_rgb(12, 12, 14), "Pure Pitch Black"),
                                                ];

                                                ui.horizontal(|ui| {
                                                    for (preset_col, label) in bb_presets {
                                                        let is_sel = current_bb_color == preset_col;
                                                        if render_color_swatch_button(ui, preset_col, is_sel, label).clicked() {
                                                            settings.set_blackboard_color(preset_col);
                                                            self.blackboard_color_picker.set_color(preset_col);
                                                            settings_modified = true;
                                                        }
                                                    }

                                                    ui.add_space(6.0);
                                                    let is_active = self.show_blackboard_picker;
                                                    if m3_chip_button(ui, "Custom Color...", is_active, accent).clicked() {
                                                        self.show_blackboard_picker = !self.show_blackboard_picker;
                                                    }
                                                });

                                                if self.show_blackboard_picker {
                                                    ui.add_space(8.0);
                                                    if let Some(picked) = self.blackboard_color_picker.render_inline_hsv_picker(ui) {
                                                        settings.set_blackboard_color(picked);
                                                        settings_modified = true;
                                                    }
                                                }

                                                ui.add_space(14.0);

                                                // 2. Surface Pattern Grid (4 Columns matching reference)
                                                ui.label(
                                                    RichText::new("Blackboard Surface Pattern")
                                                        .size(13.0)
                                                        .strong()
                                                        .color(m3.on_surface),
                                                );
                                                ui.add_space(8.0);

                                                let patterns = crate::state::background::BgPatternType::ALL;
                                                let cols = 4;
                                                let card_width = 104.0_f32;
                                                let card_height = 64.0_f32;
                                                let preview_height = 40.0_f32;

                                                egui::Grid::new("blackboard_pattern_grid")
                                                    .spacing(vec2(8.0, 8.0))
                                                    .show(ui, |ui| {
                                                        for (idx, &pattern) in patterns.iter().enumerate() {
                                                            let is_active = pattern == settings.blackboard_pattern;
                                                            let (card_rect, resp) = ui.allocate_exact_size(vec2(card_width, card_height), Sense::click());

                                                            let border_stroke = if is_active {
                                                                Stroke::new(2.0_f32, accent)
                                                            } else if resp.hovered() {
                                                                Stroke::new(1.2_f32, Color32::from_rgb(78, 82, 117))
                                                            } else {
                                                                Stroke::new(1.0_f32, m3.outline_variant)
                                                            };

                                                            let card_bg = if is_active {
                                                                Color32::from_rgba_premultiplied(accent.r() / 6, accent.g() / 6, accent.b() / 6, 220)
                                                            } else if resp.hovered() {
                                                                m3.surface_container_high
                                                            } else {
                                                                m3.surface_container_low
                                                            };

                                                            ui.painter().rect_filled(card_rect, Rounding::same(10.0), card_bg);
                                                            ui.painter().rect_stroke(card_rect, Rounding::same(10.0), border_stroke);

                                                            // Pattern Thumbnail Preview
                                                            let preview_rect = Rect::from_min_size(
                                                                card_rect.min + vec2(3.0, 3.0),
                                                                vec2(card_width - 6.0, preview_height),
                                                            );
                                                            crate::drawing::patterns::render_pattern_preview_with_bg(
                                                                ui.painter(),
                                                                preview_rect,
                                                                pattern,
                                                                settings.blackboard_color(),
                                                            );

                                                            // Active Checkmark Badge in Top Right Corner (Matching reference)
                                                            if is_active {
                                                                let badge_center = preview_rect.right_top() + vec2(-8.0, 8.0);
                                                                ui.painter().circle_filled(badge_center, 7.5, accent);
                                                                let check_fg = if accent.r() as u32 + accent.g() as u32 * 2 + accent.b() as u32 > 450 {
                                                                    Color32::from_rgb(18, 20, 30)
                                                                } else {
                                                                    Color32::WHITE
                                                                };
                                                                ui.painter().text(
                                                                    badge_center,
                                                                    Align2::CENTER_CENTER,
                                                                    ICON_CHECK,
                                                                    FontId::proportional(10.0),
                                                                    check_fg,
                                                                );
                                                            }

                                                            // Dark Label Strip at Bottom of Card
                                                            let label_rect = Rect::from_min_max(
                                                                pos2(card_rect.min.x + 2.0, preview_rect.max.y + 1.0),
                                                                pos2(card_rect.max.x - 2.0, card_rect.max.y - 2.0),
                                                            );
                                                            let label_color = if is_active {
                                                                Color32::WHITE
                                                            } else if resp.hovered() {
                                                                m3.on_surface
                                                            } else {
                                                                m3.on_surface_variant
                                                            };
                                                            ui.painter().text(
                                                                label_rect.center(),
                                                                Align2::CENTER_CENTER,
                                                                pattern.label(),
                                                                FontId::proportional(10.5),
                                                                label_color,
                                                            );

                                                            if resp.clicked() {
                                                                settings.blackboard_pattern = pattern;
                                                                settings_modified = true;
                                                            }

                                                            resp.on_hover_cursor(CursorIcon::PointingHand)
                                                                .on_hover_text(format!("Select {} pattern for Blackboard", pattern.label()));

                                                            if (idx + 1) % cols == 0 {
                                                                ui.end_row();
                                                            }
                                                        }
                                                    });
                                            });
                                        }
                                    }
                                });
                            }

                            // ----------------------------------------------------
                            // TAB 3: KEYBOARD SHORTCUTS (PANEL 4 IN REFERENCE)
                            // ----------------------------------------------------
                            SettingsTab::Shortcuts => {
                                m3_card(ui, |ui| {
                                    m3_section_header(
                                        ui,
                                        ICON_KEYBOARD,
                                        "Keyboard Shortcuts",
                                        "Click any key chip to record a new custom hotkey combination",
                                        accent,
                                    );

                                    let mut action_to_clear = None;
                                    let mut action_to_record = None;

                                    for &action in &SHORTCUT_ACTIONS {
                                        let current_combo = settings.shortcuts.get(action).cloned();
                                        let is_recording_this = self.recording_action.as_deref() == Some(action);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(action)
                                                    .size(13.5)
                                                    .strong()
                                                    .color(m3.on_surface),
                                            );

                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                // Red Circular Delete Button on Far Right (Matching reference)
                                                if current_combo.is_some() {
                                                    if m3_delete_button(ui).clicked() {
                                                        action_to_clear = Some(action.to_string());
                                                    }
                                                    ui.add_space(4.0);
                                                }

                                                // Vibrant Teal Stadium Key Combo Chip (Matching reference)
                                                let chip_text = if is_recording_this {
                                                    "Press Keys... (Esc)".to_string()
                                                } else if let Some(ref combo) = current_combo {
                                                    combo.clone()
                                                } else {
                                                    "None (Assign)".to_string()
                                                };

                                                let teal_accent = Color32::from_rgb(0, 196, 180); // #00C4B4
                                                let (chip_bg, chip_stroke, chip_fg) = if is_recording_this {
                                                    (
                                                        Color32::from_rgba_premultiplied(accent.r() / 4, accent.g() / 4, accent.b() / 4, 220),
                                                        Stroke::new(1.8_f32, accent),
                                                        accent,
                                                    )
                                                } else if current_combo.is_some() {
                                                    (
                                                        teal_accent,
                                                        Stroke::NONE,
                                                        Color32::from_rgb(10, 25, 24),
                                                    )
                                                } else {
                                                    (
                                                        m3.surface_container,
                                                        Stroke::new(1.0_f32, m3.outline_variant),
                                                        m3.on_surface_variant,
                                                    )
                                                };

                                                let (c_rect, c_resp) = ui.allocate_exact_size(vec2(130.0, 28.0), Sense::click());
                                                ui.painter().rect_filled(c_rect, Rounding::same(14.0), chip_bg);
                                                if chip_stroke != Stroke::NONE {
                                                    ui.painter().rect_stroke(c_rect, Rounding::same(14.0), chip_stroke);
                                                }
                                                ui.painter().text(
                                                    c_rect.center(),
                                                    Align2::CENTER_CENTER,
                                                    chip_text,
                                                    FontId::proportional(12.0),
                                                    chip_fg,
                                                );

                                                if c_resp.clicked() {
                                                    action_to_record = Some(action.to_string());
                                                }

                                                c_resp.on_hover_cursor(CursorIcon::PointingHand)
                                                    .on_hover_text("Click to assign hotkey");
                                            });
                                        });

                                        ui.add_space(8.0);
                                    }

                                    if let Some(cleared_action) = action_to_clear {
                                        settings.shortcuts.remove(&cleared_action);
                                        settings_modified = true;
                                    }

                                    if let Some(act) = action_to_record {
                                        self.recording_action = Some(act);
                                    }
                                });
                            }
                        }
                    });
            });

        if close_modal {
            self.is_open = false;
        }

        if settings_modified {
            let _ = settings.save();
        }

        settings_modified
    }
}

// ============================================================================
// MATERIAL 3 EXPRESSIVE HELPER WIDGETS
// ============================================================================

/// Renders an M3 Expressive Card container with 20px corner rounding matching reference.
fn m3_card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let m3 = M3Expressive::dark();
    Frame::none()
        .fill(m3.surface_container_low)
        .stroke(Stroke::new(1.0_f32, m3.outline_variant))
        .rounding(Rounding::same(20.0))
        .inner_margin(Margin::same(16.0))
        .show(ui, add_contents)
        .inner
}

/// Renders an M3 Expressive section header with circular icon badge, title, and supporting subtitle.
fn m3_section_header(ui: &mut Ui, icon: &str, title: &str, subtitle: &str, accent: Color32) {
    let m3 = M3Expressive::dark();
    ui.horizontal(|ui| {
        let badge_size = Vec2::splat(34.0);
        let (rect, _) = ui.allocate_exact_size(badge_size, Sense::hover());
        let badge_bg = Color32::from_rgba_premultiplied(accent.r() / 4, accent.g() / 4, accent.b() / 4, 180);
        ui.painter().rect_filled(rect, Rounding::same(17.0), badge_bg);
        ui.painter().rect_stroke(
            rect,
            Rounding::same(17.0),
            Stroke::new(1.0_f32, Color32::from_rgba_premultiplied(accent.r() / 2, accent.g() / 2, accent.b() / 2, 100)),
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon,
            FontId::proportional(17.0),
            accent,
        );

        ui.add_space(8.0);

        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(15.0).strong().color(m3.on_surface));
            ui.label(RichText::new(subtitle).size(11.5).color(m3.on_surface_variant));
        });
    });
    ui.add_space(10.0);
}

/// Renders an authentic Material 3 Switch with enlarged thumb on active state.
fn m3_switch(ui: &mut Ui, value: &mut bool, label: &str, accent: Color32) -> bool {
    let m3 = M3Expressive::dark();
    let mut changed = false;

    let total_width = ui.available_width().min(450.0);
    let (row_rect, row_resp) = ui.allocate_exact_size(vec2(total_width, 36.0), Sense::click());

    if row_resp.clicked() {
        *value = !*value;
        changed = true;
    }

    // Label on left
    let text_col = if *value { m3.on_surface } else { m3.on_surface_variant };
    ui.painter().text(
        pos2(row_rect.min.x + 4.0, row_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        text_col,
    );

    // M3 Switch track on right: 48x26px
    let track_size = vec2(48.0, 26.0);
    let track_rect = Rect::from_min_size(
        pos2(row_rect.max.x - track_size.x - 4.0, row_rect.center().y - track_size.y / 2.0),
        track_size,
    );

    let (track_bg, track_stroke, knob_center, knob_radius, knob_col) = if *value {
        // Active
        let knob_x = track_rect.max.x - 13.0;
        let knob_center = pos2(knob_x, track_rect.center().y);
        (
            accent,
            Stroke::NONE,
            knob_center,
            9.5,
            Color32::from_rgb(18, 20, 30),
        )
    } else {
        // Inactive
        let knob_x = track_rect.min.x + 13.0;
        let knob_center = pos2(knob_x, track_rect.center().y);
        let border = if row_resp.hovered() { m3.on_surface_variant } else { m3.outline };
        (
            m3.surface_container,
            Stroke::new(1.2_f32, border),
            knob_center,
            7.0,
            m3.on_surface_variant,
        )
    };

    ui.painter().rect_filled(track_rect, Rounding::same(13.0), track_bg);
    if track_stroke != Stroke::NONE {
        ui.painter().rect_stroke(track_rect, Rounding::same(13.0), track_stroke);
    }

    // Knob
    ui.painter().circle_filled(knob_center, knob_radius, knob_col);

    if *value {
        ui.painter().text(
            knob_center,
            Align2::CENTER_CENTER,
            ICON_CHECK,
            FontId::proportional(10.5),
            accent,
        );
    }

    row_resp.on_hover_cursor(CursorIcon::PointingHand);
    changed
}

/// Renders a Material 3 Expressive Slider with thick rounded pill track,
/// primary active fill, expressive thumb, and live value chip.
fn m3_slider(
    ui: &mut Ui,
    value: &mut f32,
    min: f32,
    max: f32,
    label: &str,
    unit: &str,
    accent: Color32,
) -> bool {
    let m3 = M3Expressive::dark();
    let mut changed = false;

    let available_w = ui.available_width().min(450.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);

        // Label on left
        ui.label(RichText::new(label).size(13.0).color(m3.on_surface));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Live value pill badge on far right (matching reference image)
            let val_str = if unit == "%" {
                format!("{:.0}%", (*value / max) * 100.0)
            } else if unit == "px" {
                format!("{:.0} px", *value)
            } else {
                format!("{:.1}", *value)
            };

            let badge_size = vec2(48.0, 24.0);
            let (b_rect, _) = ui.allocate_exact_size(badge_size, Sense::hover());
            ui.painter().rect_filled(b_rect, Rounding::same(12.0), m3.surface_container);
            ui.painter().rect_stroke(b_rect, Rounding::same(12.0), Stroke::new(1.0_f32, m3.outline_variant));
            ui.painter().text(
                b_rect.center(),
                Align2::CENTER_CENTER,
                val_str,
                FontId::proportional(11.5),
                m3.on_surface,
            );

            // Slider interactive area
            let slider_w = (available_w - 200.0).max(140.0);
            let (slider_rect, resp) = ui.allocate_exact_size(vec2(slider_w, 28.0), Sense::click_and_drag());

            let track_h = 6.0;
            let track_rect = Rect::from_min_size(
                pos2(slider_rect.min.x, slider_rect.center().y - track_h / 2.0),
                vec2(slider_rect.width(), track_h),
            );

            // Handle interaction
            if resp.dragged() || resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let norm = ((pos.x - track_rect.min.x) / track_rect.width()).clamp(0.0, 1.0);
                    *value = min + norm * (max - min);
                    changed = true;
                }
            }

            let normalized = ((*value - min) / (max - min)).clamp(0.0, 1.0);
            let thumb_x = track_rect.min.x + normalized * track_rect.width();
            let thumb_center = pos2(thumb_x, track_rect.center().y);

            // Inactive track (right)
            ui.painter().rect_filled(track_rect, Rounding::same(3.0), m3.surface_container);

            // Active track (left)
            let active_rect = Rect::from_min_max(
                track_rect.min,
                pos2(thumb_x, track_rect.max.y),
            );
            if active_rect.width() > 0.0 {
                ui.painter().rect_filled(active_rect, Rounding::same(3.0), accent);
            }

            // Thumb
            let thumb_radius = if resp.is_pointer_button_down_on() {
                9.5
            } else if resp.hovered() {
                8.5
            } else {
                7.5
            };

            // Thumb drop shadow
            ui.painter().circle_filled(
                thumb_center + vec2(0.0, 1.5),
                thumb_radius + 0.5,
                Color32::from_rgba_unmultiplied(0, 0, 0, 100),
            );
            // Thumb body
            ui.painter().circle_filled(thumb_center, thumb_radius, Color32::WHITE);
            // Thumb center accent dot
            ui.painter().circle_filled(thumb_center, 2.5, accent);

            resp.on_hover_cursor(CursorIcon::ResizeHorizontal);
        });
    });

    changed
}

/// Renders a Material 3 Stadium Navigation Tab.
fn m3_tab_button(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    is_active: bool,
    accent: Color32,
) -> Response {
    let m3 = M3Expressive::dark();
    let size = vec2(118.0, 34.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    let (bg, text_color, border_stroke) = if is_active {
        let text_col = if accent.r() as u32 + accent.g() as u32 * 2 + accent.b() as u32 > 450 {
            Color32::from_rgb(18, 20, 30)
        } else {
            Color32::WHITE
        };
        (
            accent,
            text_col,
            Stroke::NONE,
        )
    } else if resp.hovered() {
        (
            m3.surface_container_high,
            m3.on_surface,
            Stroke::new(1.0_f32, m3.outline),
        )
    } else {
        (
            m3.surface_container,
            m3.on_surface_variant,
            Stroke::new(1.0_f32, m3.outline_variant),
        )
    };

    ui.painter().rect_filled(rect, Rounding::same(17.0), bg); // Stadium pill
    if border_stroke != Stroke::NONE {
        ui.painter().rect_stroke(rect, Rounding::same(17.0), border_stroke);
    }

    let content_text = format!("{}  {}", icon, label);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        content_text,
        FontId::proportional(13.0),
        text_color,
    );

    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Renders a Material 3 Expressive Segmented Choice Stadium Button.
fn render_segmented_choice(
    ui: &mut Ui,
    label: &str,
    is_active: bool,
    accent: Color32,
) -> Response {
    let m3 = M3Expressive::dark();
    let text = if is_active {
        format!("{} {}", ICON_CHECK, label)
    } else {
        label.to_string()
    };

    let text_len = text.len() as f32;
    let width = (text_len * 7.5 + 32.0).max(110.0);
    let size = vec2(width, 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    let (bg, text_color, border_stroke) = if is_active {
        (
            Color32::from_rgba_premultiplied(accent.r() / 5, accent.g() / 5, accent.b() / 5, 230),
            Color32::WHITE,
            Stroke::new(1.6_f32, accent),
        )
    } else if resp.hovered() {
        (
            m3.surface_container_high,
            m3.on_surface,
            Stroke::new(1.0_f32, m3.outline),
        )
    } else {
        (
            m3.surface_container,
            m3.on_surface_variant,
            Stroke::new(1.0_f32, m3.outline_variant),
        )
    };

    ui.painter().rect_filled(rect, Rounding::same(16.0), bg);
    ui.painter().rect_stroke(rect, Rounding::same(16.0), border_stroke);

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.5),
        text_color,
    );

    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Renders a Material 3 Stadium Chip Button (e.g. "Custom Color...").
fn m3_chip_button(ui: &mut Ui, label: &str, is_active: bool, accent: Color32) -> Response {
    let m3 = M3Expressive::dark();
    let text_len = label.len() as f32;
    let width = (text_len * 7.0 + 24.0).max(105.0);
    let size = vec2(width, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    let (bg, text_color, border_stroke) = if is_active {
        (
            Color32::from_rgba_premultiplied(accent.r() / 4, accent.g() / 4, accent.b() / 4, 220),
            accent,
            Stroke::new(1.4_f32, accent),
        )
    } else if resp.hovered() {
        (
            m3.surface_container_high,
            m3.on_surface,
            Stroke::new(1.0_f32, m3.outline),
        )
    } else {
        (
            m3.surface_container,
            m3.on_surface_variant,
            Stroke::new(1.0_f32, m3.outline_variant),
        )
    };

    ui.painter().rect_filled(rect, Rounding::same(14.0), bg);
    ui.painter().rect_stroke(rect, Rounding::same(14.0), border_stroke);

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.5),
        text_color,
    );

    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Renders a Circular Red Reset/Delete Button for keyboard shortcuts.
fn m3_delete_button(ui: &mut Ui) -> Response {
    let size = Vec2::splat(28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if resp.hovered() {
        Color32::from_rgb(255, 110, 110)
    } else {
        Color32::from_rgb(235, 75, 75)
    };

    ui.painter().rect_filled(rect, Rounding::same(14.0), bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        ICON_DELETE,
        FontId::proportional(14.0),
        Color32::WHITE,
    );

    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Reset shortcut")
}

/// Renders a circular color swatch button with concentric active ring.
fn render_color_swatch_button(
    ui: &mut Ui,
    color: Color32,
    is_active: bool,
    tooltip: &str,
) -> Response {
    let m3 = M3Expressive::dark();
    let size = Vec2::splat(26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    ui.painter().circle_filled(rect.center(), 11.0, color);

    if is_active {
        // Double concentric ring matching reference
        ui.painter().circle_stroke(
            rect.center(),
            13.5,
            Stroke::new(2.2_f32, Color32::WHITE),
        );
    } else if resp.hovered() {
        ui.painter().circle_stroke(
            rect.center(),
            13.0,
            Stroke::new(1.4_f32, Color32::from_rgb(200, 205, 225)),
        );
    } else {
        ui.painter().circle_stroke(
            rect.center(),
            11.5,
            Stroke::new(1.0_f32, m3.outline),
        );
    }

    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}
