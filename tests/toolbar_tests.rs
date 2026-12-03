use egui::{Color32, Context, RawInput, Rect};
use screenink::state::{ActiveTool, CanvasBackground, InteractionMode};
use screenink::ui::color_picker::ColorPicker;
use screenink::ui::toolbar::render_toolbar;
use screenink::ui::toolbar_state::{ToolbarOrientation, ToolbarPopoverSlot, ToolbarState};

#[test]
fn test_toolbar_orientation_methods() {
    let mut orientation = ToolbarOrientation::Horizontal;
    assert!(orientation.is_horizontal());
    assert!(!orientation.is_vertical());

    orientation.toggle();
    assert!(orientation.is_vertical());
    assert!(!orientation.is_horizontal());

    orientation.toggle();
    assert!(orientation.is_horizontal());
}

#[test]
fn test_toolbar_state_defaults() {
    let mut state = ToolbarState::default();
    assert!(!state.minimized);
    assert_eq!(state.orientation, ToolbarOrientation::Horizontal);
    assert_eq!(state.theme_accent, Color32::from_rgb(76, 217, 100));
    assert_eq!(state.active_drawing_slot, ActiveTool::Pen);
    assert_eq!(state.active_shape_slot, ActiveTool::Rectangle);
    assert_eq!(state.open_popover, None);

    state.toggle_minimized();
    assert!(state.minimized);
    assert!(state.is_minimized());

    state.open_popover = Some(ToolbarPopoverSlot::Drawing);
    state.toggle_minimized();
    assert!(!state.minimized);

    state.toggle_minimized();
    assert!(state.minimized);
    assert_eq!(state.open_popover, None, "Minimizing closes any open popovers");
}

#[test]
fn test_toolbar_state_orientation_toggle() {
    let mut state = ToolbarState::default();
    assert!(state.is_horizontal());
    assert!(!state.is_vertical());

    state.toggle_orientation();
    assert!(state.is_vertical());
    assert!(!state.is_horizontal());

    state.toggle_orientation();
    assert!(state.is_horizontal());
}

#[test]
fn test_toolbar_serde_roundtrip() {
    let state = ToolbarState {
        minimized: true,
        orientation: ToolbarOrientation::Vertical,
        theme_accent: Color32::from_rgb(255, 220, 0),
        active_drawing_slot: ActiveTool::Laser,
        active_shape_slot: ActiveTool::Arrow,
        open_popover: Some(ToolbarPopoverSlot::Shape),
        ..Default::default()
    };

    let json = serde_json::to_string(&state).expect("serialize toolbar state");
    let deserialized: ToolbarState = serde_json::from_str(&json).expect("deserialize toolbar state");

    assert_eq!(state, deserialized);
}

#[test]
fn test_render_toolbar_minimized_mode() {
    let ctx = Context::default();
    let mut state = ToolbarState {
        minimized: true,
        ..ToolbarState::default()
    };

    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_min".into()).show(ctx, |ui| {
            let mut picker = ColorPicker::default();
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
            assert!(!resp.close);
        });
    });

    assert!(state.minimized);
}

#[test]
fn test_render_toolbar_horizontal_mode() {
    let ctx = Context::default();
    let mut state = ToolbarState {
        minimized: false,
        orientation: ToolbarOrientation::Horizontal,
        ..ToolbarState::default()
    };

    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_horiz".into()).show(ctx, |ui| {
            let mut picker = ColorPicker::default();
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
            assert!(!resp.close);
        });
    });

    assert!(state.orientation.is_horizontal());
    assert!(!state.minimized);
}

#[test]
fn test_render_toolbar_vertical_mode() {
    let ctx = Context::default();
    let mut state = ToolbarState {
        minimized: false,
        orientation: ToolbarOrientation::Vertical,
        ..ToolbarState::default()
    };

    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_vert".into()).show(ctx, |ui| {
            let mut picker = ColorPicker::default();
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
            assert!(!resp.close);
        });
    });

    assert!(state.orientation.is_vertical());
    assert!(!state.minimized);
}

#[test]
fn test_render_toolbar_promoted_shapes_and_styling() {
    let ctx = Context::default();
    let mut state = ToolbarState {
        minimized: false,
        orientation: ToolbarOrientation::Horizontal,
        border_visible: false,
        rounding: 24.0,
        opacity: 200,
        blur_amount: 10.0,
        ..ToolbarState::default()
    };

    // Render with Rectangle active
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_rect".into()).show(ctx, |ui| {
            let mut picker = ColorPicker::default();
            let resp = render_toolbar(
                ui,
                &mut state,
                InteractionMode::Draw,
                ActiveTool::Rectangle,
                Color32::GREEN,
                4.0,
                CanvasBackground::Transparent,
                true,
                &mut picker,
            );
            assert!(!resp.close);
        });
    });

    // Render with Circle (Ellipse) active
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_circle".into()).show(ctx, |ui| {
            let mut picker = ColorPicker::default();
            let resp = render_toolbar(
                ui,
                &mut state,
                InteractionMode::Draw,
                ActiveTool::Circle,
                Color32::GREEN,
                4.0,
                CanvasBackground::Transparent,
                true,
                &mut picker,
            );
            assert!(!resp.close);
        });
    });

    // Render with Line (More shapes) active in vertical mode
    state.orientation = ToolbarOrientation::Vertical;
    state.border_visible = true;
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::Area::new("test_toolbar_more_shapes".into()).show(ctx, |ui| {
            let mut picker = ColorPicker::default();
            let resp = render_toolbar(
                ui,
                &mut state,
                InteractionMode::Draw,
                ActiveTool::Line,
                Color32::GREEN,
                4.0,
                CanvasBackground::Transparent,
                true,
                &mut picker,
            );
            assert!(!resp.close);
        });
    });
}

#[test]
fn test_vertical_toolbar_two_column_render_all_modes() {
    let ctx = Context::default();
    let mut state = ToolbarState {
        orientation: ToolbarOrientation::Vertical,
        border_visible: true,
        rounding: 12.0,
        opacity: 230,
        ..Default::default()
    };

    let modes = [
        InteractionMode::Draw,
        InteractionMode::Select,
        InteractionMode::PassThrough,
    ];

    for mode in modes {
        let _ = ctx.run(RawInput::default(), |ctx| {
            egui::Area::new(format!("test_vertical_mode_{:?}", mode).into()).show(ctx, |ui| {
                let mut picker = ColorPicker::default();
                let resp = render_toolbar(
                    ui,
                    &mut state,
                    mode,
                    ActiveTool::Pen,
                    Color32::RED,
                    3.0,
                    CanvasBackground::Whiteboard,
                    true,
                    &mut picker,
                );
                assert!(!resp.close);
            });
        });
    }
}

#[test]
fn test_popover_positioning_orientation_flyout() {
    use screenink::ui::popovers::render_drawing_popover;

    let ctx = Context::default();
    let _ = ctx.run(RawInput::default(), |ctx| {
        // 1. Docked to left edge in vertical mode -> should flyout to the right of anchor
        let left_anchor = Rect::from_min_size(egui::pos2(12.0, 100.0), egui::vec2(28.0, 28.0));
        let resp_left = render_drawing_popover(ctx, left_anchor, ActiveTool::Pen, ToolbarOrientation::Vertical);
        assert!(!resp_left.close_requested);

        // 2. Docked to right edge in vertical mode -> should flyout to the left of anchor
        let right_anchor = Rect::from_min_size(egui::pos2(1800.0, 100.0), egui::vec2(28.0, 28.0));
        let resp_right = render_drawing_popover(ctx, right_anchor, ActiveTool::Pen, ToolbarOrientation::Vertical);
        assert!(!resp_right.close_requested);

        // 3. Top edge in horizontal mode -> should flyout below anchor
        let top_anchor = Rect::from_min_size(egui::pos2(500.0, 20.0), egui::vec2(28.0, 28.0));
        let resp_top = render_drawing_popover(ctx, top_anchor, ActiveTool::Pen, ToolbarOrientation::Horizontal);
        assert!(!resp_top.close_requested);
    });
}
