use egui::{Color32, Context, Key, Modifiers, RawInput};
use screenink::state::settings::{AppSettings, ScreenshotStorage, ToolbarOrientation};
use screenink::ui::color_picker::{
    color_to_hex, hsv_to_rgb, parse_hex, rgb_to_hsv, ColorPicker, THEME_ACCENTS,
};
use screenink::ui::settings_modal::{SettingsModal, SettingsTab, SHORTCUT_ACTIONS};

#[test]
fn test_hsv_rgb_roundtrip_precision() {
    let test_colors = [
        Color32::from_rgb(255, 0, 0),     // Pure Red
        Color32::from_rgb(0, 255, 0),     // Pure Green
        Color32::from_rgb(0, 0, 255),     // Pure Blue
        Color32::from_rgb(255, 255, 0),   // Pure Yellow
        Color32::from_rgb(0, 255, 255),   // Pure Cyan
        Color32::from_rgb(255, 0, 255),   // Pure Magenta
        Color32::from_rgb(255, 255, 255), // Pure White
        Color32::from_rgb(0, 0, 0),       // Pure Black
        Color32::from_rgb(128, 128, 128), // Middle Gray
        Color32::from_rgb(76, 217, 100),  // Lime Green
        Color32::from_rgb(175, 82, 222),  // Purple
        Color32::from_rgb(255, 149, 0),   // Orange
    ];

    for color in test_colors {
        let (h, s, v) = rgb_to_hsv(color);
        assert!((0.0..=1.0).contains(&h), "Hue {} out of range", h);
        assert!((0.0..=1.0).contains(&s), "Saturation {} out of range", s);
        assert!((0.0..=1.0).contains(&v), "Value {} out of range", v);

        let reconstructed = hsv_to_rgb(h, s, v);
        // Allow at most 1 unit rounding difference due to integer discretization
        assert!(
            (color.r() as i32 - reconstructed.r() as i32).abs() <= 1,
            "Red mismatch: expected {}, got {}",
            color.r(),
            reconstructed.r()
        );
        assert!(
            (color.g() as i32 - reconstructed.g() as i32).abs() <= 1,
            "Green mismatch: expected {}, got {}",
            color.g(),
            reconstructed.g()
        );
        assert!(
            (color.b() as i32 - reconstructed.b() as i32).abs() <= 1,
            "Blue mismatch: expected {}, got {}",
            color.b(),
            reconstructed.b()
        );
    }
}

#[test]
fn test_hex_conversion_and_parsing() {
    let red = Color32::from_rgb(255, 0, 0);
    assert_eq!(color_to_hex(red), "#FF0000");
    assert_eq!(parse_hex("#FF0000"), Some(red));
    assert_eq!(parse_hex("FF0000"), Some(red));
    assert_eq!(parse_hex("#ff0000"), Some(red));
    assert_eq!(parse_hex("#F00"), Some(red));

    let lime = Color32::from_rgb(76, 217, 100);
    assert_eq!(color_to_hex(lime), "#4CD964");
    assert_eq!(parse_hex("#4CD964"), Some(lime));

    assert_eq!(parse_hex("invalid"), None);
    assert_eq!(parse_hex("#12"), None);
    assert_eq!(parse_hex("#1234567"), None);
}

#[test]
fn test_theme_accents_specification() {
    assert_eq!(THEME_ACCENTS.len(), 7);
    let names: Vec<&str> = THEME_ACCENTS.iter().map(|(_, name)| *name).collect();
    assert_eq!(
        names,
        vec![
            "Lime Green",
            "Purple",
            "Cyan",
            "Yellow",
            "Pink/Red",
            "Orange",
            "Slate Gray"
        ]
    );

    // Lime Green matches default AppSettings theme_accent
    assert_eq!(THEME_ACCENTS[0].0, Color32::from_rgb(76, 217, 100));
}

#[test]
fn test_color_picker_presets_and_popover_state() {
    let mut picker = ColorPicker::default();
    assert!(!picker.is_open);
    assert_eq!(picker.presets.len(), 4);

    let initial = picker.current_color;
    // Set color to yellow
    let yellow = Color32::from_rgb(255, 204, 0);
    picker.set_color(yellow);
    assert_eq!(picker.current_color, yellow);
    assert_eq!(color_to_hex(picker.current_color), "#FFCC00");

    // Toggle popover state
    picker.is_open = true;
    assert!(picker.is_open);
    picker.set_color(initial);
    assert_eq!(picker.current_color, initial);
}

#[test]
fn test_app_settings_full_cycle() {
    let mut settings = AppSettings::default();
    assert_eq!(settings.theme_accent, [76, 217, 100]);
    assert_eq!(settings.screenshot_storage, ScreenshotStorage::Clipboard);
    assert_eq!(settings.toolbar_orientation, ToolbarOrientation::Horizontal);
    assert!(!settings.remember_content_after_exit);
    assert!(!settings.show_cursor_highlight);
    assert!(settings.mouse_wheel_cycling);
    assert!(!settings.start_on_login);

    // Modify settings
    settings.screenshot_storage = ScreenshotStorage::Folder("/custom/path".to_string());
    settings.remember_content_after_exit = true;
    settings.show_cursor_highlight = true;
    settings.start_on_login = true;
    settings.toolbar_orientation = ToolbarOrientation::Vertical;
    settings.set_theme_accent(Color32::from_rgb(0, 212, 255));
    settings
        .shortcuts
        .insert("Whiteboard".to_string(), "Ctrl+W".to_string());

    // Serialize to JSON and deserialize back
    let json = serde_json::to_string(&settings).expect("Serialization failed");
    let loaded: AppSettings = serde_json::from_str(&json).expect("Deserialization failed");

    assert_eq!(settings, loaded);
    assert_eq!(loaded.theme_accent_color(), Color32::from_rgb(0, 212, 255));
    assert_eq!(
        loaded.screenshot_storage,
        ScreenshotStorage::Folder("/custom/path".to_string())
    );
    assert!(loaded.remember_content_after_exit);
    assert!(loaded.show_cursor_highlight);
    assert!(loaded.start_on_login);
    assert_eq!(loaded.toolbar_orientation, ToolbarOrientation::Vertical);
    assert_eq!(loaded.shortcuts.get("Whiteboard").unwrap(), "Ctrl+W");
}

#[test]
fn test_shortcut_formatting_combinations() {
    // Single key without modifiers
    let empty_mods = Modifiers::default();
    assert_eq!(SettingsModal::format_shortcut(Key::P, empty_mods), "P");
    assert_eq!(SettingsModal::format_shortcut(Key::L, empty_mods), "L");

    // Single key with Ctrl
    let ctrl_mods = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    assert_eq!(SettingsModal::format_shortcut(Key::Z, ctrl_mods), "Ctrl+Z");
    assert_eq!(SettingsModal::format_shortcut(Key::Y, ctrl_mods), "Ctrl+Y");

    // Key with Ctrl + Shift
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };
    assert_eq!(
        SettingsModal::format_shortcut(Key::W, ctrl_shift),
        "Ctrl+Shift+W"
    );
    assert_eq!(
        SettingsModal::format_shortcut(Key::Delete, ctrl_shift),
        "Ctrl+Shift+Delete"
    );

    // Key with Alt
    let alt_mods = Modifiers {
        alt: true,
        ..Default::default()
    };
    assert_eq!(SettingsModal::format_shortcut(Key::D, alt_mods), "Alt+D");

    // Digits
    assert_eq!(SettingsModal::format_shortcut(Key::Num1, empty_mods), "1");
    assert_eq!(SettingsModal::format_shortcut(Key::Num9, empty_mods), "9");
}

#[test]
fn test_shortcut_actions_count_and_names() {
    assert_eq!(SHORTCUT_ACTIONS.len(), 7);
    assert_eq!(
        SHORTCUT_ACTIONS,
        [
            "Whiteboard",
            "Laser Pointer",
            "Undo",
            "Redo",
            "Clear All",
            "Pen",
            "Shapes",
        ]
    );
}

#[test]
fn test_settings_modal_tabs_and_recording() {
    let mut modal = SettingsModal::default();
    assert_eq!(modal.active_tab, SettingsTab::General);
    assert!(!modal.is_open);
    assert!(modal.recording_action.is_none());

    modal.active_tab = SettingsTab::Appearance;
    assert_eq!(modal.active_tab, SettingsTab::Appearance);

    modal.active_tab = SettingsTab::Shortcuts;
    assert_eq!(modal.active_tab, SettingsTab::Shortcuts);

    modal.recording_action = Some("Laser Pointer".to_string());
    assert_eq!(modal.recording_action.as_deref(), Some("Laser Pointer"));
}

#[test]
fn test_render_color_picker_and_settings_modal_in_egui_context() {
    let ctx = Context::default();
    let mut settings = AppSettings::default();
    let mut modal = SettingsModal {
        is_open: true,
        active_tab: SettingsTab::General,
        recording_action: None,
        ..SettingsModal::default()
    };
    let mut picker = ColorPicker {
        is_open: true,
        ..Default::default()
    };

    let _ = ctx.run(RawInput::default(), |ctx| {
        // Render popover
        let _ = picker.show_popover(ctx);
        // Render modal
        let _ = modal.show(ctx, &mut settings);
    });

    assert!(modal.is_open);
    assert!(picker.is_open);
}

#[test]
fn test_settings_modal_appearance_tab_rendering() {
    let ctx = Context::default();
    let mut settings = AppSettings::default();
    let mut modal = SettingsModal::new(
        settings.theme_accent_color(),
        settings.whiteboard_color(),
        settings.blackboard_color(),
    );
    modal.is_open = true;
    modal.active_tab = SettingsTab::Appearance;

    let _ = ctx.run(RawInput::default(), |ctx| {
        let _ = modal.show(ctx, &mut settings);
    });

    assert!(modal.is_open);
    assert_eq!(modal.active_tab, SettingsTab::Appearance);
    assert_eq!(modal.pattern_surface, screenink::ui::settings_modal::PatternSurface::Whiteboard);
}
