use egui::{pos2, vec2, Pos2, Rect, Vec2};
use crate::state::ActiveTool;

pub const COLLAPSED_SIZE: Vec2 = vec2(44.0, 44.0);
pub const COLLAPSED_ROUNDING: f32 = 22.0;
pub const DEFAULT_ANIMATION_DURATION: f32 = 0.22;
pub const EXPANDED_HORIZONTAL_HEIGHT: f32 = 54.0;
pub const EXPANDED_VERTICAL_WIDTH: f32 = 76.0;

fn default_collapsed_pos() -> Pos2 {
    pos2(12.0, 12.0)
}

fn default_expanded_pos() -> Pos2 {
    pos2(100.0, 40.0)
}

// ============================================================================
// Easing Functions
// ============================================================================

/// Ease-out cubic curve: fast start with smooth deceleration towards the target.
/// Curve: f(t) = 1.0 - (1.0 - t)^3 for t in [0.0, 1.0].
#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    let inv = 1.0 - clamped;
    1.0 - inv * inv * inv
}

/// Ease-out quadratic curve.
/// Curve: f(t) = 1.0 - (1.0 - t)^2 for t in [0.0, 1.0].
#[inline]
pub fn ease_out_quad(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    let inv = 1.0 - clamped;
    1.0 - inv * inv
}

/// Ease-in cubic curve.
/// Curve: f(t) = t^3 for t in [0.0, 1.0].
#[inline]
pub fn ease_in_cubic(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    clamped * clamped * clamped
}

/// Standard S-curve ease-in-out cubic.
#[inline]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        let f = 2.0 * t - 2.0;
        0.5 * f * f * f + 1.0
    }
}

/// Default ease-out curve used across the application.
#[inline]
pub fn ease_out(t: f32) -> f32 {
    ease_out_cubic(t)
}

// ============================================================================
// Interpolation Utilities
// ============================================================================

#[inline]
pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

#[inline]
pub fn lerp_pos2(a: Pos2, b: Pos2, t: f32) -> Pos2 {
    let t = t.clamp(0.0, 1.0);
    pos2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

#[inline]
pub fn lerp_vec2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    let t = t.clamp(0.0, 1.0);
    vec2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

#[inline]
pub fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let t = t.clamp(0.0, 1.0);
    Rect::from_min_size(lerp_pos2(a.min, b.min, t), lerp_vec2(a.size(), b.size(), t))
}

/// Content alpha for toolbar items (buttons, swatches, separators).
/// At low progress (t <= 0.18), alpha is 0.0 so inner buttons do not clip or cram.
/// From t = 0.18 to 1.0, alpha smoothly ramps up from 0.0 to 1.0.
#[inline]
pub fn content_alpha(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.18 {
        0.0
    } else {
        ((t - 0.18) / (1.0 - 0.18)).clamp(0.0, 1.0)
    }
}

/// Snaps a position to the nearest screen edge with a given margin.
/// Used to park the 44px collapsed logo badge neatly at the edge of the screen.
pub fn snap_to_edge(pos: Pos2, screen_rect: Rect, badge_size: f32, margin: f32) -> Pos2 {
    let min_x = screen_rect.min.x + margin;
    let max_x = (screen_rect.max.x - badge_size - margin).max(min_x);
    let min_y = screen_rect.min.y + margin;
    let max_y = (screen_rect.max.y - badge_size - margin).max(min_y);

    let center_x = pos.x + badge_size / 2.0;
    let center_y = pos.y + badge_size / 2.0;

    let dist_left = (center_x - screen_rect.min.x).abs();
    let dist_right = (screen_rect.max.x - center_x).abs();
    let dist_top = (center_y - screen_rect.min.y).abs();
    let dist_bottom = (screen_rect.max.y - center_y).abs();

    let min_dist = dist_left.min(dist_right).min(dist_top.min(dist_bottom));

    if min_dist == dist_left {
        pos2(min_x, pos.y.clamp(min_y, max_y))
    } else if min_dist == dist_right {
        pos2(max_x, pos.y.clamp(min_y, max_y))
    } else if min_dist == dist_top {
        pos2(pos.x.clamp(min_x, max_x), min_y)
    } else {
        pos2(pos.x.clamp(min_x, max_x), max_y)
    }
}

// ============================================================================
// Animated Toolbar Geometry
// ============================================================================

/// Represents interpolated geometry and rendering attributes for the toolbar on a specific frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedToolbarGeometry {
    pub rect: Rect,
    pub rounding: f32,
    pub content_alpha: f32,
    pub is_fully_collapsed: bool,
    pub is_fully_expanded: bool,
    pub progress: f32,
}

impl AnimatedToolbarGeometry {
    pub fn compute(
        collapsed_rect: Rect,
        expanded_rect: Rect,
        progress: f32,
        expanded_rounding: f32,
    ) -> Self {
        let p = progress.clamp(0.0, 1.0);
        let eased = ease_out_cubic(p);
        let rect = lerp_rect(collapsed_rect, expanded_rect, eased);
        let rounding = lerp_f32(COLLAPSED_ROUNDING, expanded_rounding, eased);
        let alpha = content_alpha(eased);

        Self {
            rect,
            rounding,
            content_alpha: alpha,
            is_fully_collapsed: p <= 0.001,
            is_fully_expanded: p >= 0.999,
            progress: p,
        }
    }
}

// ============================================================================
// Toolbar Animator
// ============================================================================

/// State tracker for smooth minimize / expand transitions.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolbarAnimator {
    /// Normalized linear progress [0.0 = collapsed, 1.0 = expanded].
    pub linear_progress: f32,
    /// Duration of transition in seconds.
    pub duration: f32,
    /// Target state: true = expanded, false = collapsed.
    pub target_expanded: bool,
    /// Parked position when collapsed.
    #[serde(default = "default_collapsed_pos")]
    pub collapsed_pos: Pos2,
    /// Docked position when expanded.
    #[serde(default = "default_expanded_pos")]
    pub expanded_pos: Pos2,
}

impl Default for ToolbarAnimator {
    fn default() -> Self {
        Self {
            linear_progress: 1.0,
            duration: DEFAULT_ANIMATION_DURATION,
            target_expanded: true,
            collapsed_pos: default_collapsed_pos(),
            expanded_pos: default_expanded_pos(),
        }
    }
}

impl ToolbarAnimator {
    pub fn new(is_expanded: bool) -> Self {
        Self {
            linear_progress: if is_expanded { 1.0 } else { 0.0 },
            duration: DEFAULT_ANIMATION_DURATION,
            target_expanded: is_expanded,
            collapsed_pos: default_collapsed_pos(),
            expanded_pos: default_expanded_pos(),
        }
    }

    /// Sets target expanded state.
    pub fn set_target_expanded(&mut self, expanded: bool) {
        self.target_expanded = expanded;
    }

    /// Steps the animation forward by dt seconds (used in tests and simulation).
    /// Returns true if progress changed.
    pub fn step(&mut self, dt: f32) -> bool {
        let step_amount = if self.duration > 0.0 {
            dt / self.duration
        } else {
            1.0
        };

        let prev = self.linear_progress;
        if self.target_expanded {
            self.linear_progress = (self.linear_progress + step_amount).min(1.0);
        } else {
            self.linear_progress = (self.linear_progress - step_amount).max(0.0);
        }
        (self.linear_progress - prev).abs() > 1e-5
    }

    /// Returns non-linear eased progress in [0.0, 1.0].
    pub fn eased_progress(&self) -> f32 {
        ease_out_cubic(self.linear_progress)
    }

    /// Checks if currently animating between states.
    pub fn is_animating(&self) -> bool {
        if self.target_expanded {
            self.linear_progress < 1.0
        } else {
            self.linear_progress > 0.0
        }
    }

    /// Computes current animated position.
    pub fn current_pos(&self) -> Pos2 {
        lerp_pos2(self.collapsed_pos, self.expanded_pos, self.eased_progress())
    }

    /// Computes current animated size.
    pub fn current_size(&self, expanded_size: Vec2) -> Vec2 {
        lerp_vec2(COLLAPSED_SIZE, expanded_size, self.eased_progress())
    }

    /// Computes current animated frame rounding.
    pub fn current_rounding(&self, expanded_rounding: f32) -> f32 {
        lerp_f32(COLLAPSED_ROUNDING, expanded_rounding, self.eased_progress())
    }

    /// Computes current content alpha.
    pub fn content_alpha(&self) -> f32 {
        content_alpha(self.eased_progress())
    }

    /// Computes complete animated geometry for current frame.
    pub fn geometry(&self, expanded_size: Vec2, expanded_rounding: f32) -> AnimatedToolbarGeometry {
        let collapsed_rect = Rect::from_min_size(self.collapsed_pos, COLLAPSED_SIZE);
        let expanded_rect = Rect::from_min_size(self.expanded_pos, expanded_size);
        AnimatedToolbarGeometry::compute(
            collapsed_rect,
            expanded_rect,
            self.linear_progress,
            expanded_rounding,
        )
    }
}

// ============================================================================
// Pass-Through State Manager Helper
// ============================================================================

/// Manages pass-through transition lifecycle and previous tool restoration.
#[derive(Debug, Clone, PartialEq)]
pub struct PassThroughManager {
    pub is_passthrough: bool,
    pub previous_tool: ActiveTool,
}

impl Default for PassThroughManager {
    fn default() -> Self {
        Self {
            is_passthrough: false,
            previous_tool: ActiveTool::Pen,
        }
    }
}

impl PassThroughManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Activates pass-through mode, capturing the currently active tool.
    pub fn activate(&mut self, current_tool: ActiveTool) {
        if !self.is_passthrough {
            self.previous_tool = current_tool;
            self.is_passthrough = true;
        }
    }

    /// Deactivates pass-through mode and returns the tool to restore.
    pub fn deactivate(&mut self) -> ActiveTool {
        self.is_passthrough = false;
        self.previous_tool
    }

    /// Toggles pass-through mode given the current tool.
    /// Returns (new_passthrough_state, tool_to_restore).
    pub fn toggle(&mut self, current_tool: ActiveTool) -> (bool, ActiveTool) {
        if self.is_passthrough {
            let restored = self.deactivate();
            (false, restored)
        } else {
            self.activate(current_tool);
            (true, current_tool)
        }
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_easing_bounds_and_monotony() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);

        // Ease-out curve should have higher initial velocity: f(0.5) > 0.5
        let mid = ease_out_cubic(0.5);
        assert!(mid > 0.5, "Ease-out should be front-loaded, got {}", mid);
        assert_eq!(mid, 0.875);

        // Strictly monotonic
        let mut prev = 0.0;
        for i in 1..=20 {
            let t = i as f32 / 20.0;
            let val = ease_out_cubic(t);
            assert!(val >= prev, "Monotony violated at t={}: {} < {}", t, val, prev);
            prev = val;
        }

        // Clamp checks
        assert_eq!(ease_out_cubic(-1.0), 0.0);
        assert_eq!(ease_out_cubic(2.0), 1.0);
    }

    #[test]
    fn test_other_easings() {
        assert_eq!(ease_out_quad(0.0), 0.0);
        assert_eq!(ease_out_quad(1.0), 1.0);
        assert_eq!(ease_out_quad(0.5), 0.75);

        assert_eq!(ease_in_cubic(0.0), 0.0);
        assert_eq!(ease_in_cubic(1.0), 1.0);
        assert_eq!(ease_in_cubic(0.5), 0.125);

        assert_eq!(ease_in_out_cubic(0.0), 0.0);
        assert_eq!(ease_in_out_cubic(1.0), 1.0);
        assert_eq!(ease_in_out_cubic(0.5), 0.5);
    }

    #[test]
    fn test_lerp_functions() {
        assert_eq!(lerp_f32(10.0, 20.0, 0.0), 10.0);
        assert_eq!(lerp_f32(10.0, 20.0, 1.0), 20.0);
        assert_eq!(lerp_f32(10.0, 20.0, 0.5), 15.0);

        let p1 = pos2(0.0, 100.0);
        let p2 = pos2(200.0, 300.0);
        assert_eq!(lerp_pos2(p1, p2, 0.5), pos2(100.0, 200.0));

        let v1 = vec2(44.0, 44.0);
        let v2 = vec2(840.0, 54.0);
        assert_eq!(lerp_vec2(v1, v2, 0.0), v1);
        assert_eq!(lerp_vec2(v1, v2, 1.0), v2);
    }

    #[test]
    fn test_content_alpha() {
        assert_eq!(content_alpha(0.0), 0.0);
        assert_eq!(content_alpha(0.10), 0.0);
        assert_eq!(content_alpha(0.18), 0.0);
        assert!(content_alpha(0.5) > 0.0);
        assert_eq!(content_alpha(1.0), 1.0);
    }

    #[test]
    fn test_snap_to_edge() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1080.0));
        let badge_size = 44.0;
        let margin = 10.0;

        // Position close to left edge
        let p_left = pos2(50.0, 400.0);
        let snapped_l = snap_to_edge(p_left, screen, badge_size, margin);
        assert_eq!(snapped_l.x, 10.0);
        assert_eq!(snapped_l.y, 400.0);

        // Position close to top edge
        let p_top = pos2(800.0, 30.0);
        let snapped_t = snap_to_edge(p_top, screen, badge_size, margin);
        assert_eq!(snapped_t.y, 10.0);
        assert_eq!(snapped_t.x, 800.0);

        // Position close to right edge
        let p_right = pos2(1890.0, 500.0);
        let snapped_r = snap_to_edge(p_right, screen, badge_size, margin);
        assert_eq!(snapped_r.x, 1920.0 - 44.0 - 10.0);

        // Position close to bottom edge
        let p_bottom = pos2(600.0, 1060.0);
        let snapped_b = snap_to_edge(p_bottom, screen, badge_size, margin);
        assert_eq!(snapped_b.y, 1080.0 - 44.0 - 10.0);
    }

    #[test]
    fn test_toolbar_animator_stepping() {
        let mut anim = ToolbarAnimator::new(false); // start collapsed
        assert_eq!(anim.linear_progress, 0.0);
        assert!(!anim.is_animating());

        anim.set_target_expanded(true);
        assert!(anim.is_animating());

        // Step by half duration
        let changed = anim.step(anim.duration / 2.0);
        assert!(changed);
        assert!((anim.linear_progress - 0.5).abs() < 1e-4);
        assert!(anim.is_animating());

        // Step to completion
        anim.step(anim.duration / 2.0);
        assert_eq!(anim.linear_progress, 1.0);
        assert!(!anim.is_animating());

        // Step further should clamp at 1.0
        let changed = anim.step(0.1);
        assert!(!changed);
        assert_eq!(anim.linear_progress, 1.0);

        // Reverse to collapse
        anim.set_target_expanded(false);
        assert!(anim.is_animating());
        anim.step(anim.duration);
        assert_eq!(anim.linear_progress, 0.0);
        assert!(!anim.is_animating());
    }

    #[test]
    fn test_animated_geometry() {
        let mut anim = ToolbarAnimator::new(true);
        anim.collapsed_pos = pos2(10.0, 10.0);
        anim.expanded_pos = pos2(200.0, 20.0);
        let expanded_size = vec2(800.0, 54.0);
        let expanded_rounding = 16.0;

        // Fully expanded
        let geom_exp = anim.geometry(expanded_size, expanded_rounding);
        assert!(geom_exp.is_fully_expanded);
        assert!(!geom_exp.is_fully_collapsed);
        assert_eq!(geom_exp.rect.min, pos2(200.0, 20.0));
        assert_eq!(geom_exp.rect.size(), expanded_size);
        assert_eq!(geom_exp.rounding, 16.0);
        assert_eq!(geom_exp.content_alpha, 1.0);

        // Fully collapsed
        anim.linear_progress = 0.0;
        anim.target_expanded = false;
        let geom_col = anim.geometry(expanded_size, expanded_rounding);
        assert!(geom_col.is_fully_collapsed);
        assert!(!geom_col.is_fully_expanded);
        assert_eq!(geom_col.rect.min, pos2(10.0, 10.0));
        assert_eq!(geom_col.rect.size(), COLLAPSED_SIZE);
        assert_eq!(geom_col.rounding, COLLAPSED_ROUNDING);
        assert_eq!(geom_col.content_alpha, 0.0);
    }

    #[test]
    fn test_passthrough_manager_restore() {
        let mut mgr = PassThroughManager::new();
        assert!(!mgr.is_passthrough);
        assert_eq!(mgr.previous_tool, ActiveTool::Pen);

        // User is drawing with Highlighter and activates pass-through
        mgr.activate(ActiveTool::Highlighter);
        assert!(mgr.is_passthrough);
        assert_eq!(mgr.previous_tool, ActiveTool::Highlighter);

        // Deactivating pass-through restores the previous tool
        let restored = mgr.deactivate();
        assert!(!mgr.is_passthrough);
        assert_eq!(restored, ActiveTool::Highlighter);

        // Test toggle
        let (pt, tool) = mgr.toggle(ActiveTool::Laser);
        assert!(pt);
        assert_eq!(tool, ActiveTool::Laser);

        let (pt2, tool2) = mgr.toggle(ActiveTool::Laser);
        assert!(!pt2);
        assert_eq!(tool2, ActiveTool::Laser);
    }
}
