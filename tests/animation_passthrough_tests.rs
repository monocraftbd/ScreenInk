use egui::{pos2, vec2, Context, RawInput, Rect};
use screenink::app::ScreenInkApp;
use screenink::state::{ActiveTool, InteractionMode};
use screenink::ui::animation::{
    content_alpha, ease_out_cubic, lerp_pos2, lerp_vec2, snap_to_edge,
    COLLAPSED_ROUNDING, COLLAPSED_SIZE, DEFAULT_ANIMATION_DURATION,
};

#[test]
fn test_animation_progress_and_easing() {
    // 0.0 -> 0.0, 1.0 -> 1.0
    assert_eq!(ease_out_cubic(0.0), 0.0);
    assert_eq!(ease_out_cubic(1.0), 1.0);

    // Easing curve is ease-out (front-loaded deceleration)
    let half = ease_out_cubic(0.5);
    assert!(half > 0.5, "Ease-out must be front-loaded; got {}", half);
    assert_eq!(half, 0.875);

    // Quarter and three-quarters
    assert_eq!(ease_out_cubic(0.25), 1.0 - 0.75_f32.powi(3));
    assert_eq!(ease_out_cubic(0.75), 1.0 - 0.25_f32.powi(3));

    // Bounds clamping
    assert_eq!(ease_out_cubic(-0.5), 0.0);
    assert_eq!(ease_out_cubic(1.5), 1.0);
}

#[test]
fn test_intermediate_bounding_size_and_position_interpolation() {
    let collapsed_pos = pos2(12.0, 12.0);
    let expanded_pos = pos2(200.0, 40.0);
    let expanded_size = vec2(860.0, 54.0);

    // Frame at t = 0.0 (fully collapsed badge)
    let pos_0 = lerp_pos2(collapsed_pos, expanded_pos, ease_out_cubic(0.0));
    let size_0 = lerp_vec2(COLLAPSED_SIZE, expanded_size, ease_out_cubic(0.0));
    assert_eq!(pos_0, collapsed_pos);
    assert_eq!(size_0, COLLAPSED_SIZE);
    assert_eq!(size_0.x, 44.0);
    assert_eq!(size_0.y, 44.0);

    // Intermediate frame at t = 0.5 (progressing smoothly without jumps)
    let eased_half = ease_out_cubic(0.5);
    let pos_half = lerp_pos2(collapsed_pos, expanded_pos, eased_half);
    let size_half = lerp_vec2(COLLAPSED_SIZE, expanded_size, eased_half);
    assert!(pos_half.x > collapsed_pos.x && pos_half.x < expanded_pos.x);
    assert!(pos_half.y > collapsed_pos.y && pos_half.y < expanded_pos.y);
    assert!(size_half.x > COLLAPSED_SIZE.x && size_half.x < expanded_size.x);
    assert!(size_half.y > COLLAPSED_SIZE.y && size_half.y < expanded_size.y);

    // Frame at t = 1.0 (fully expanded dock)
    let pos_1 = lerp_pos2(collapsed_pos, expanded_pos, ease_out_cubic(1.0));
    let size_1 = lerp_vec2(COLLAPSED_SIZE, expanded_size, ease_out_cubic(1.0));
    assert_eq!(pos_1, expanded_pos);
    assert_eq!(size_1, expanded_size);
}

#[test]
fn test_content_alpha_clipping_and_thresholding() {
    // When progress <= 0.18, content alpha is zero to prevent button cramping
    assert_eq!(content_alpha(0.0), 0.0);
    assert_eq!(content_alpha(0.10), 0.0);
    assert_eq!(content_alpha(0.18), 0.0);

    // Smoothly rises from 0.0 to 1.0 above 0.18
    let mid_alpha = content_alpha(0.59);
    assert!(mid_alpha > 0.45 && mid_alpha < 0.55);

    assert_eq!(content_alpha(1.0), 1.0);
    assert_eq!(content_alpha(1.5), 1.0); // Clamped
}

#[test]
fn test_edge_snapping_for_collapsed_badge() {
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1080.0));
    let margin = 12.0;

    // Floating near top-left -> snaps to left edge
    let p1 = pos2(30.0, 300.0);
    let s1 = snap_to_edge(p1, screen, 44.0, margin);
    assert_eq!(s1.x, margin);
    assert_eq!(s1.y, 300.0);

    // Floating near top -> snaps to top edge
    let p2 = pos2(900.0, 20.0);
    let s2 = snap_to_edge(p2, screen, 44.0, margin);
    assert_eq!(s2.y, margin);
    assert_eq!(s2.x, 900.0);

    // Floating near bottom-right -> snaps to right or bottom whichever is closer
    let p3 = pos2(1900.0, 500.0);
    let s3 = snap_to_edge(p3, screen, 44.0, margin);
    assert_eq!(s3.x, 1920.0 - 44.0 - margin);
}

#[test]
fn test_app_passthrough_activation_and_restore_cycle() {
    let ctx = Context::default();
    let _ = ctx.run(RawInput::default(), |_| {});

    let mut app = ScreenInkApp::default();
    assert_eq!(app.mode, InteractionMode::Draw);
    assert_eq!(app.tool, ActiveTool::Pen);
    assert!(!app.toolbar_state.minimized);

    // 1. User selects Highlighter tool
    app.tool = ActiveTool::Highlighter;
    assert_eq!(app.tool, ActiveTool::Highlighter);

    // 2. Activate Pass-Through mode
    app.activate_passthrough(&ctx);
    assert_eq!(app.mode, InteractionMode::PassThrough);
    assert_eq!(app.previous_tool, ActiveTool::Highlighter);
    assert!(app.toolbar_state.minimized);
    assert!(!app.toolbar_state.animator.target_expanded);

    // 3. Deactivate Pass-Through mode (e.g. user clicked logo badge)
    app.deactivate_passthrough(&ctx);
    assert_eq!(app.mode, InteractionMode::Draw);
    // Verifies active drawing tool was restored to Highlighter!
    assert_eq!(app.tool, ActiveTool::Highlighter);
    assert!(!app.toolbar_state.minimized);
    assert!(app.toolbar_state.animator.target_expanded);
}

#[test]
fn test_animator_step_over_time() {
    let mut anim = screenink::ui::animation::ToolbarAnimator::new(false);
    assert_eq!(anim.linear_progress, 0.0);

    // Expand over duration
    anim.set_target_expanded(true);
    let half_time = DEFAULT_ANIMATION_DURATION / 2.0;
    anim.step(half_time);
    assert!((anim.linear_progress - 0.5).abs() < 1e-4);
    assert!(anim.is_animating());

    anim.step(half_time);
    assert_eq!(anim.linear_progress, 1.0);
    assert!(!anim.is_animating());

    // Frame rounding lerp
    assert_eq!(anim.current_rounding(16.0), 16.0);
    anim.linear_progress = 0.0;
    assert_eq!(anim.current_rounding(16.0), COLLAPSED_ROUNDING);
}
