use std::time::{Duration, Instant};
use egui::{Color32, Pos2};
use egui_material_icons::icons::ICON_AUTO_AWESOME;
use screenink::drawing::{
    calculate_alpha, render_spotlight, CursorSpotlight, LaserStroke, LaserTrail, TRAIL_LIFETIME,
};
use screenink::state::ActiveTool;

#[test]
fn test_laser_trail_new_and_empty() {
    let mut trail = LaserTrail::new();
    assert!(trail.is_empty());
    assert_eq!(trail.len(), 0);
    assert_eq!(trail.points().len(), 0);

    // clear on empty trail should remain empty
    trail.clear();
    assert!(trail.is_empty());
    assert_eq!(trail.len(), 0);
}

#[test]
fn test_laser_trail_add_and_clear_points() {
    let mut trail = LaserTrail::new();

    let p1 = Pos2::new(100.0, 150.0);
    trail.add_point(p1);

    assert!(!trail.is_empty());
    assert_eq!(trail.len(), 1);
    assert_eq!(trail.points()[0].0, p1);
    assert!(trail.points()[0].1.elapsed() < Duration::from_secs(1));

    let p2 = Pos2::new(120.0, 180.0);
    trail.add_point(p2);
    assert_eq!(trail.len(), 2);
    assert_eq!(trail.points()[1].0, p2);

    trail.clear();
    assert!(trail.is_empty());
    assert_eq!(trail.len(), 0);
}

#[test]
fn test_laser_trail_age_pruning() {
    let mut trail = LaserTrail::with_lifetime(Duration::from_millis(1500));

    let now = Instant::now();
    // Point 1: 2500ms ago (> 1500ms lifetime => should be pruned)
    let expired_instant_1 = now - Duration::from_millis(2500);
    // Point 2: 1800ms ago (> 1500ms lifetime => should be pruned)
    let expired_instant_2 = now - Duration::from_millis(1800);
    // Point 3: 500ms ago (< 1500ms lifetime => should be retained)
    let valid_instant = now - Duration::from_millis(500);
    // Point 4: 0ms ago (fresh => should be retained)
    let fresh_instant = now;

    let mut stroke = LaserStroke::with_lifetime(Color32::RED, 4.0, Duration::from_millis(1500));
    stroke.add_point_with_timestamp(Pos2::new(10.0, 10.0), expired_instant_1);
    stroke.add_point_with_timestamp(Pos2::new(20.0, 20.0), expired_instant_2);
    stroke.add_point_with_timestamp(Pos2::new(30.0, 30.0), valid_instant);
    stroke.add_point_with_timestamp(Pos2::new(40.0, 40.0), fresh_instant);
    trail.add_stroke(stroke);

    assert_eq!(trail.len(), 4);

    trail.update();

    assert_eq!(trail.len(), 2);
    assert_eq!(trail.points()[0].0, Pos2::new(30.0, 30.0));
    assert_eq!(trail.points()[1].0, Pos2::new(40.0, 40.0));

    // Artificially age the remaining points past lifetime
    for stroke in trail.strokes_mut() {
        for point in &mut stroke.points {
            point.timestamp = Instant::now() - Duration::from_millis(1600);
        }
    }

    trail.update();
    assert!(trail.is_empty());
    assert_eq!(trail.len(), 0);
}

#[test]
fn test_laser_alpha_decay_calculations() {
    assert_eq!(TRAIL_LIFETIME, Duration::from_millis(1800));

    // Instant 0ms elapsed => Alpha 255 (full intensity)
    let alpha_start = calculate_alpha(Duration::ZERO);
    assert_eq!(alpha_start, 255);

    // 900ms elapsed => Exactly half lifetime => ~127 alpha
    let alpha_mid = calculate_alpha(Duration::from_millis(900));
    assert_eq!(alpha_mid, 127);

    // 1800ms elapsed (lifetime boundary) => Alpha 0 (completely faded)
    let alpha_end = calculate_alpha(Duration::from_millis(1800));
    assert_eq!(alpha_end, 0);

    // Beyond lifetime (e.g. 2500ms) => clamped to Alpha 0
    let alpha_overflow = calculate_alpha(Duration::from_millis(2500));
    assert_eq!(alpha_overflow, 0);

    // Monotonic decay verification
    let steps = [0, 200, 450, 900, 1200, 1500, 1800];
    let mut prev_alpha = 255;
    for &ms in &steps {
        let alpha = calculate_alpha(Duration::from_millis(ms));
        assert!(
            alpha <= prev_alpha,
            "Alpha at {}ms ({}) must be <= previous alpha ({})",
            ms,
            alpha,
            prev_alpha
        );
        prev_alpha = alpha;
    }
}

#[test]
fn test_active_tool_laser_properties() {
    let tool = ActiveTool::Laser;
    assert_eq!(tool.name(), "Laser Pointer");
    assert_eq!(tool.shortcut_key(), "K");
    assert_eq!(tool.icon(), ICON_AUTO_AWESOME);
    assert!(!tool.is_drawing_tool());
    assert!(!tool.is_shape_tool());
}

#[test]
fn test_laser_render_and_spotlight_execution() {
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let painter = ui.painter();

            // 1. Render empty trail
            let empty_trail = LaserTrail::new();
            empty_trail.render(painter, Color32::RED, 4.0);

            // 2. Render single point trail
            let mut single_trail = LaserTrail::new();
            single_trail.add_point(Pos2::new(50.0, 50.0));
            single_trail.render(painter, Color32::RED, 4.0);

            // 3. Render multi-point trail
            let mut multi_trail = LaserTrail::new();
            multi_trail.add_point(Pos2::new(10.0, 10.0));
            multi_trail.add_point(Pos2::new(20.0, 25.0));
            multi_trail.add_point(Pos2::new(35.0, 40.0));
            multi_trail.render(painter, Color32::from_rgb(0, 212, 255), 6.0);

            // 4. Render spotlight via struct and standalone function
            CursorSpotlight::render_spotlight(
                painter,
                Pos2::new(100.0, 100.0),
                Color32::from_rgb(255, 60, 60),
                1.5,
            );
            render_spotlight(
                painter,
                Pos2::new(150.0, 150.0),
                Color32::from_rgb(255, 220, 0),
                2.75,
            );
        });
    });
}
