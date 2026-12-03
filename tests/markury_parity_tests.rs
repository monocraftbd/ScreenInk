use egui::{Color32, Context, Key, Pos2, RawInput, Rect};
use screenink::drawing::LaserTrail;
use screenink::state::{ActiveTool, AppSettings, CanvasBackground, InteractionMode};
use screenink::ui::color_picker::ColorPicker;
use screenink::ui::screenshot_hud::ScreenshotMarqueeHud;
use screenink::ui::toolbar::render_toolbar;
use screenink::ui::toolbar_state::{ToolbarPopoverSlot, ToolbarState};

#[test]
fn test_toolbar_slot_morphing_integration() {
    let mut state = ToolbarState::default();

    // Default icons
    assert_eq!(
        state.morph_engine.slot_icon(ToolbarPopoverSlot::Drawing),
        ActiveTool::Pen.icon()
    );
    assert_eq!(
        state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape),
        ActiveTool::Rectangle.icon()
    );

    // Switch tool to Highlighter
    state.morph_engine.set_tool(ActiveTool::Highlighter);
    assert_eq!(
        state.morph_engine.slot_icon(ToolbarPopoverSlot::Drawing),
        ActiveTool::Highlighter.icon()
    );

    // Switch tool to Arrow
    state.morph_engine.set_tool(ActiveTool::Arrow);
    assert_eq!(
        state.morph_engine.slot_icon(ToolbarPopoverSlot::Shape),
        ActiveTool::Arrow.icon()
    );
}

#[test]
fn test_screenshot_marquee_hud_lifecycle() {
    let ctx = Context::default();
    let mut hud = ScreenshotMarqueeHud::new();
    assert!(!hud.is_active);

    hud.start_region_capture();
    assert!(hud.is_active);

    // Escape cancels HUD
    let _ = ctx.run(
        RawInput {
            events: vec![egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let res = hud.update_and_render(ctx, &painter);
            assert_eq!(res, None);
        },
    );
    assert!(!hud.is_active);

    // Re-activate and perform drag selection
    hud.start_region_capture();
    let _ = ctx.run(
        RawInput {
            events: vec![egui::Event::PointerButton {
                pos: Pos2::new(100.0, 100.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let res = hud.update_and_render(ctx, &painter);
            assert_eq!(res, None, "Still dragging, no rect yet");
        },
    );

    // Release at (300, 250)
    let _ = ctx.run(
        RawInput {
            events: vec![egui::Event::PointerButton {
                pos: Pos2::new(300.0, 250.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let res = hud.update_and_render(ctx, &painter);
            assert_eq!(
                res,
                Some(Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(300.0, 250.0)))
            );
        },
    );
    assert!(!hud.is_active, "HUD deactivated after completion");
}

#[test]
fn test_laser_trail_ephemeral_physics() {
    let mut trail = LaserTrail::new();
    assert!(trail.is_empty());

    trail.add_point(Pos2::new(50.0, 50.0));
    trail.add_point(Pos2::new(60.0, 60.0));
    assert_eq!(trail.len(), 2);
    assert!(!trail.is_empty());

    trail.update();
    assert_eq!(trail.len(), 2, "Points remain active immediately after adding");

    trail.clear();
    assert!(trail.is_empty());
}

#[test]
fn test_settings_theme_accent_propagation() {
    let mut settings = AppSettings::default();
    assert_eq!(settings.theme_accent_color(), Color32::from_rgb(76, 217, 100));

    // Change theme accent to Electric Cyan
    settings.set_theme_accent(Color32::from_rgb(0, 212, 255));
    assert_eq!(settings.theme_accent_color(), Color32::from_rgb(0, 212, 255));

    // Propagate to toolbar
    let toolbar_state = ToolbarState {
        theme_accent: settings.theme_accent_color(),
        ..Default::default()
    };
    assert_eq!(toolbar_state.theme_accent, Color32::from_rgb(0, 212, 255));
}

#[test]
fn test_render_toolbar_screenshot_response() {
    let ctx = Context::default();
    let mut state = ToolbarState::default();
    let mut picker = ColorPicker::default();

    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_snip".into()).show(ctx, |ui| {
            let resp = render_toolbar(
                ui,
                &mut state,
                InteractionMode::Draw,
                ActiveTool::Pen,
                Color32::RED,
                4.0,
                CanvasBackground::Transparent,
                true,
                &mut picker,
            );
            // Default frame has no click triggered
            assert!(!resp.trigger_screenshot);
            assert!(!resp.trigger_full_screenshot);
        });
    });
}
