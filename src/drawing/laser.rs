use std::time::{Duration, Instant};
use egui::{Color32, Painter, Pos2, Stroke};

/// Default lifetime for ephemeral laser pointer trail points (1.8 seconds).
pub const TRAIL_LIFETIME: Duration = Duration::from_millis(1800);

/// Calculates alpha transparency [0..255] based on elapsed duration over a given lifetime.
#[inline]
pub fn calculate_alpha_with_lifetime(elapsed: Duration, lifetime: Duration) -> u8 {
    let max_secs = lifetime.as_secs_f32();
    if max_secs <= 0.0 {
        return 0;
    }
    let progress = (elapsed.as_secs_f32() / max_secs).clamp(0.0, 1.0);
    ((1.0 - progress) * 255.0) as u8
}

/// Calculates alpha transparency [0..255] based on elapsed duration over [`TRAIL_LIFETIME`].
#[inline]
pub fn calculate_alpha(elapsed: Duration) -> u8 {
    calculate_alpha_with_lifetime(elapsed, TRAIL_LIFETIME)
}

/// A single timestamped point sample in an ephemeral laser stroke.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaserPoint {
    pub pos: Pos2,
    pub timestamp: Instant,
}

impl LaserPoint {
    #[inline]
    pub fn new(pos: Pos2) -> Self {
        Self {
            pos,
            timestamp: Instant::now(),
        }
    }

    #[inline]
    pub fn with_timestamp(pos: Pos2, timestamp: Instant) -> Self {
        Self { pos, timestamp }
    }
}

impl From<(Pos2, Instant)> for LaserPoint {
    fn from((pos, timestamp): (Pos2, Instant)) -> Self {
        Self { pos, timestamp }
    }
}

impl From<LaserPoint> for (Pos2, Instant) {
    fn from(p: LaserPoint) -> Self {
        (p.pos, p.timestamp)
    }
}

/// An independent laser stroke consisting of multiple sequential points with its own styling.
#[derive(Debug, Clone)]
pub struct LaserStroke {
    pub points: Vec<LaserPoint>,
    pub color: Color32,
    pub width: f32,
    pub lifetime: Duration,
    pub created_at: Instant,
}

impl LaserStroke {
    /// Creates a new empty laser stroke with default lifetime.
    pub fn new(color: Color32, width: f32) -> Self {
        Self::with_lifetime(color, width, TRAIL_LIFETIME)
    }

    /// Creates a new empty laser stroke with custom lifetime.
    pub fn with_lifetime(color: Color32, width: f32, lifetime: Duration) -> Self {
        Self {
            points: Vec::new(),
            color,
            width,
            lifetime,
            created_at: Instant::now(),
        }
    }

    /// Appends a new point tagged with the current instant.
    pub fn add_point(&mut self, pos: Pos2) {
        self.points.push(LaserPoint::new(pos));
    }

    /// Appends a new point with explicit timestamp (useful for testing and replay).
    pub fn add_point_with_timestamp(&mut self, pos: Pos2, timestamp: Instant) {
        self.points.push(LaserPoint::with_timestamp(pos, timestamp));
    }

    /// Returns true if this stroke has no points.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Returns the number of points in this stroke.
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Prunes expired points exceeding this stroke's lifetime.
    pub fn prune_expired(&mut self) {
        let lifetime = self.lifetime;
        self.points.retain(|point| point.timestamp.elapsed() <= lifetime);
    }

    /// Returns true if all points in this stroke have expired.
    pub fn is_expired(&self) -> bool {
        if self.points.is_empty() {
            self.created_at.elapsed() > self.lifetime
        } else {
            self.points.iter().all(|p| p.timestamp.elapsed() > self.lifetime)
        }
    }

    /// Renders this independent stroke with smooth tapering and glowing dual-pass core/halo.
    pub fn render(&self, painter: &Painter, fallback_color: Color32, fallback_width: f32) {
        if self.points.is_empty() {
            return;
        }

        let effective_color = if self.color != Color32::TRANSPARENT {
            self.color
        } else {
            fallback_color
        };
        let effective_width = if self.width > 0.0 {
            self.width
        } else {
            fallback_width
        };

        let lifetime_secs = self.lifetime.as_secs_f32().max(0.001);

        if self.points.len() == 1 {
            let point = self.points[0];
            let elapsed = point.timestamp.elapsed();
            let progress = (elapsed.as_secs_f32() / lifetime_secs).clamp(0.0, 1.0);
            let alpha = ((1.0 - progress) * 255.0) as u8;

            if alpha > 0 {
                let halo_alpha = (alpha as f32 * 0.35) as u8;
                let halo_color = Color32::from_rgba_unmultiplied(
                    effective_color.r(),
                    effective_color.g(),
                    effective_color.b(),
                    halo_alpha,
                );
                let core_color = Color32::from_rgba_unmultiplied(
                    effective_color.r(),
                    effective_color.g(),
                    effective_color.b(),
                    alpha,
                );

                let halo_width = effective_width * 2.4;
                let core_width = effective_width * 0.9;

                painter.circle_filled(point.pos, halo_width * 0.5, halo_color);
                painter.circle_filled(point.pos, core_width * 0.5, core_color);
            }
            return;
        }

        let halo_width = effective_width * 2.4;
        let core_width = effective_width * 0.9;

        // Pass 1: Soft glowing outer halo with smooth tapering
        for window in self.points.windows(2) {
            let p0 = window[0];
            let p1 = window[1];

            let elapsed0 = p0.timestamp.elapsed();
            let elapsed1 = p1.timestamp.elapsed();

            let progress0 = (elapsed0.as_secs_f32() / lifetime_secs).clamp(0.0, 1.0);
            let progress1 = (elapsed1.as_secs_f32() / lifetime_secs).clamp(0.0, 1.0);

            let alpha0 = ((1.0 - progress0) * 255.0) as u8;
            let alpha1 = ((1.0 - progress1) * 255.0) as u8;

            let max_alpha = alpha0.max(alpha1);
            if max_alpha == 0 {
                continue;
            }

            let avg_alpha = ((alpha0 as u16 + alpha1 as u16) / 2) as u8;
            let halo_alpha = (avg_alpha as f32 * 0.35) as u8;
            let halo_color = Color32::from_rgba_unmultiplied(
                effective_color.r(),
                effective_color.g(),
                effective_color.b(),
                halo_alpha,
            );

            // Smooth tapering factor (from 1.0 down to 0.4 based on decay progress)
            let taper0 = 0.4 + 0.6 * (1.0 - progress0);
            let taper1 = 0.4 + 0.6 * (1.0 - progress1);
            let seg_taper = (taper0 + taper1) * 0.5;

            let current_halo_w = halo_width * seg_taper;
            let stroke = Stroke::new(current_halo_w, halo_color);
            painter.line_segment([p0.pos, p1.pos], stroke);
            painter.circle_filled(p0.pos, current_halo_w * 0.5, halo_color);
            painter.circle_filled(p1.pos, current_halo_w * 0.5, halo_color);
        }

        // Pass 2: Intense bright core with smooth tapering
        for window in self.points.windows(2) {
            let p0 = window[0];
            let p1 = window[1];

            let elapsed0 = p0.timestamp.elapsed();
            let elapsed1 = p1.timestamp.elapsed();

            let progress0 = (elapsed0.as_secs_f32() / lifetime_secs).clamp(0.0, 1.0);
            let progress1 = (elapsed1.as_secs_f32() / lifetime_secs).clamp(0.0, 1.0);

            let alpha0 = ((1.0 - progress0) * 255.0) as u8;
            let alpha1 = ((1.0 - progress1) * 255.0) as u8;

            let max_alpha = alpha0.max(alpha1);
            if max_alpha == 0 {
                continue;
            }

            let avg_alpha = ((alpha0 as u16 + alpha1 as u16) / 2) as u8;
            let core_color = Color32::from_rgba_unmultiplied(
                effective_color.r(),
                effective_color.g(),
                effective_color.b(),
                avg_alpha,
            );

            let taper0 = 0.4 + 0.6 * (1.0 - progress0);
            let taper1 = 0.4 + 0.6 * (1.0 - progress1);
            let seg_taper = (taper0 + taper1) * 0.5;

            let current_core_w = core_width * seg_taper;
            let stroke = Stroke::new(current_core_w, core_color);
            painter.line_segment([p0.pos, p1.pos], stroke);
            painter.circle_filled(p0.pos, current_core_w * 0.5, core_color);
            painter.circle_filled(p1.pos, current_core_w * 0.5, core_color);
        }
    }
}

/// Ephemeral laser trail supporting multiple disjoint strokes for interactive presentations,
/// demos, and live webinars.
///
/// Stores independent [`LaserStroke`]s that each fade out smoothly over [`TRAIL_LIFETIME`].
#[derive(Debug, Clone)]
pub struct LaserTrail {
    pub strokes: Vec<LaserStroke>,
    pub max_lifetime: Duration,
    pub is_drawing: bool,
    pub default_color: Color32,
    pub default_width: f32,
}

impl Default for LaserTrail {
    fn default() -> Self {
        Self::new()
    }
}

impl LaserTrail {
    pub const TRAIL_LIFETIME: Duration = TRAIL_LIFETIME;

    /// Creates an empty laser trail.
    pub fn new() -> Self {
        Self::with_lifetime(TRAIL_LIFETIME)
    }

    /// Creates an empty laser trail with custom lifetime duration.
    pub fn with_lifetime(max_lifetime: Duration) -> Self {
        Self {
            strokes: Vec::new(),
            max_lifetime,
            is_drawing: false,
            default_color: Color32::TRANSPARENT,
            default_width: 0.0,
        }
    }

    /// Sets default styling applied to newly auto-created strokes.
    pub fn set_default_style(&mut self, color: Color32, width: f32) {
        self.default_color = color;
        self.default_width = width;
    }

    /// Starts a new disjoint laser stroke with specific styling.
    pub fn start_stroke(&mut self, color: Color32, width: f32) {
        // Clean up empty trailing stroke if any exists
        if let Some(last) = self.strokes.last() {
            if last.is_empty() {
                self.strokes.pop();
            }
        }
        self.strokes
            .push(LaserStroke::with_lifetime(color, width, self.max_lifetime));
        self.is_drawing = true;
    }

    /// Finalizes the current stroke so subsequent points begin a new disjoint stroke.
    pub fn finish_current_stroke(&mut self) {
        self.is_drawing = false;
        if let Some(last) = self.strokes.last() {
            if last.is_empty() {
                self.strokes.pop();
            }
        }
    }

    /// Alias for `finish_current_stroke`.
    pub fn finish_stroke(&mut self) {
        self.finish_current_stroke();
    }

    /// Returns true if a stroke is currently being actively drawn.
    pub fn is_drawing(&self) -> bool {
        self.is_drawing
    }

    /// Adds an already-constructed stroke to the trail.
    pub fn add_stroke(&mut self, stroke: LaserStroke) {
        if !stroke.is_empty() {
            self.strokes.push(stroke);
        }
    }

    /// Appends a coordinate to the active stroke. If no stroke is currently active,
    /// a new stroke is started automatically.
    pub fn add_point(&mut self, pos: Pos2) {
        if !self.is_drawing || self.strokes.is_empty() {
            self.start_stroke(self.default_color, self.default_width);
        }
        if let Some(stroke) = self.strokes.last_mut() {
            stroke.add_point(pos);
        }
    }

    /// Appends a coordinate to the active stroke with custom styling.
    pub fn add_point_styled(&mut self, pos: Pos2, color: Color32, width: f32) {
        if !self.is_drawing || self.strokes.is_empty() {
            self.start_stroke(color, width);
        }
        if let Some(stroke) = self.strokes.last_mut() {
            stroke.add_point(pos);
        }
    }

    /// Prunes expired points and strokes exceeding their lifetime. Active strokes being drawn
    /// are retained until finalized or expired.
    pub fn update(&mut self) {
        for stroke in &mut self.strokes {
            stroke.prune_expired();
        }

        let is_drawing = self.is_drawing;
        let mut idx = 0;
        let total = self.strokes.len();
        self.strokes.retain(|stroke| {
            idx += 1;
            let is_active = is_drawing && idx == total;
            !stroke.points.is_empty() || is_active
        });
    }

    /// Returns true if there are currently no active points in any stroke.
    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty() || self.len() == 0
    }

    /// Returns the total number of points across all active strokes.
    pub fn len(&self) -> usize {
        self.strokes.iter().map(|s| s.len()).sum()
    }

    /// Returns the number of distinct strokes.
    pub fn stroke_count(&self) -> usize {
        self.strokes.len()
    }

    /// Clears all laser trail strokes immediately.
    pub fn clear(&mut self) {
        self.strokes.clear();
        self.is_drawing = false;
    }

    /// Returns all active points across all strokes as `(Pos2, Instant)` pairs.
    pub fn points(&self) -> Vec<(Pos2, Instant)> {
        self.strokes
            .iter()
            .flat_map(|s| s.points.iter().map(|p| (p.pos, p.timestamp)))
            .collect()
    }

    /// Read-only slice of active laser strokes.
    pub fn strokes(&self) -> &[LaserStroke] {
        &self.strokes
    }

    /// Mutable slice of active laser strokes.
    pub fn strokes_mut(&mut self) -> &mut [LaserStroke] {
        &mut self.strokes
    }

    /// Renders all disjoint strokes independently using dual-pass glowing beam.
    pub fn render(&self, painter: &Painter, base_color: Color32, base_width: f32) {
        for stroke in &self.strokes {
            stroke.render(painter, base_color, base_width);
        }
    }
}

/// Presentation FX spotlight highlighting presenter cursor position.
#[derive(Debug, Clone, Copy, Default)]
pub struct CursorSpotlight;

impl CursorSpotlight {
    /// Renders a pulsing concentric ring around the presenter mouse cursor for presentation highlighting.
    pub fn render_spotlight(
        painter: &Painter,
        pos: Pos2,
        color: Color32,
        time_secs: f32,
    ) {
        // Base pulse oscillation: 0.0 .. 1.0 cycle
        let pulse1 = ((time_secs * 3.5).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let pulse2 = (((time_secs * 3.5) + std::f32::consts::FRAC_PI_2).sin() * 0.5 + 0.5).clamp(0.0, 1.0);

        // Subtle background glow disc
        let glow_radius = 24.0 + pulse1 * 6.0;
        let glow_alpha = (25.0 + pulse1 * 20.0) as u8;
        painter.circle_filled(
            pos,
            glow_radius,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), glow_alpha),
        );

        // Inner pulsing concentric ring
        let inner_radius = 14.0 + pulse1 * 4.0;
        let inner_alpha = (140.0 + pulse1 * 90.0) as u8;
        painter.circle_stroke(
            pos,
            inner_radius,
            Stroke::new(
                2.0_f32,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), inner_alpha),
            ),
        );

        // Outer concentric ring
        let outer_radius = 24.0 + pulse2 * 8.0;
        let outer_alpha = (80.0 + (1.0 - pulse2) * 80.0) as u8;
        painter.circle_stroke(
            pos,
            outer_radius,
            Stroke::new(
                1.5_f32,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), outer_alpha),
            ),
        );

        // Core central pointer dot with bright center
        painter.circle_filled(pos, 4.0, color);
        painter.circle_filled(pos, 2.0, Color32::WHITE);
    }
}

/// Standalone helper for rendering presenter spotlight.
pub fn render_spotlight(painter: &Painter, pos: Pos2, color: Color32, time_secs: f32) {
    CursorSpotlight::render_spotlight(painter, pos, color, time_secs);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiple_disjoint_strokes_simultaneous_without_connecting() {
        let mut trail = LaserTrail::new();

        // Stroke 1: Drawn in the top-left quadrant
        trail.start_stroke(Color32::RED, 4.0);
        trail.add_point(Pos2::new(10.0, 10.0));
        trail.add_point(Pos2::new(20.0, 20.0));
        trail.add_point(Pos2::new(30.0, 30.0));
        trail.finish_current_stroke();

        assert_eq!(trail.stroke_count(), 1);
        assert_eq!(trail.len(), 3);
        assert!(!trail.is_drawing());

        // Stroke 2: Drawn in the bottom-right quadrant
        trail.start_stroke(Color32::GREEN, 6.0);
        trail.add_point(Pos2::new(400.0, 400.0));
        trail.add_point(Pos2::new(450.0, 450.0));
        trail.finish_current_stroke();

        assert_eq!(trail.stroke_count(), 2);
        assert_eq!(trail.len(), 5);

        // Verify strokes are separate and disjoint
        let s0 = &trail.strokes()[0];
        let s1 = &trail.strokes()[1];

        assert_eq!(s0.color, Color32::RED);
        assert_eq!(s0.width, 4.0);
        assert_eq!(s0.points.len(), 3);
        assert_eq!(s0.points[0].pos, Pos2::new(10.0, 10.0));
        assert_eq!(s0.points[2].pos, Pos2::new(30.0, 30.0));

        assert_eq!(s1.color, Color32::GREEN);
        assert_eq!(s1.width, 6.0);
        assert_eq!(s1.points.len(), 2);
        assert_eq!(s1.points[0].pos, Pos2::new(400.0, 400.0));
        assert_eq!(s1.points[1].pos, Pos2::new(450.0, 450.0));

        // The end of stroke 0 (30, 30) and the start of stroke 1 (400, 400)
        // are in separate vectors and never form a line segment.
    }

    #[test]
    fn test_independent_stroke_expiration_over_time() {
        let mut trail = LaserTrail::with_lifetime(Duration::from_millis(1500));
        let now = Instant::now();

        // Stroke 1: Old points from 2000ms ago (> 1500ms => should expire)
        let mut s1 = LaserStroke::with_lifetime(Color32::RED, 4.0, Duration::from_millis(1500));
        s1.add_point_with_timestamp(Pos2::new(10.0, 10.0), now - Duration::from_millis(2000));
        s1.add_point_with_timestamp(Pos2::new(20.0, 20.0), now - Duration::from_millis(1800));
        trail.add_stroke(s1);

        // Stroke 2: Fresh points from now (0ms ago => should be retained)
        let mut s2 = LaserStroke::with_lifetime(Color32::BLUE, 5.0, Duration::from_millis(1500));
        s2.add_point_with_timestamp(Pos2::new(100.0, 100.0), now);
        s2.add_point_with_timestamp(Pos2::new(120.0, 120.0), now);
        trail.add_stroke(s2);

        assert_eq!(trail.stroke_count(), 2);
        assert_eq!(trail.len(), 4);

        // Run update: stroke 1 should expire and be pruned; stroke 2 should stay
        trail.update();

        assert_eq!(trail.stroke_count(), 1, "Expired stroke 1 must be pruned");
        assert_eq!(trail.len(), 2, "Fresh stroke 2 points must be retained");
        assert_eq!(trail.strokes()[0].points[0].pos, Pos2::new(100.0, 100.0));

        // Now artificially age stroke 2 points past expiration
        for stroke in trail.strokes_mut() {
            for pt in &mut stroke.points {
                pt.timestamp = Instant::now() - Duration::from_millis(2000);
            }
        }

        trail.update();
        assert_eq!(trail.stroke_count(), 0);
        assert_eq!(trail.len(), 0);
        assert!(trail.is_empty());
    }

    #[test]
    fn test_clear_empties_all_strokes() {
        let mut trail = LaserTrail::new();

        trail.add_point(Pos2::new(1.0, 1.0));
        trail.add_point(Pos2::new(2.0, 2.0));
        trail.finish_current_stroke();

        trail.add_point(Pos2::new(50.0, 50.0));
        trail.add_point(Pos2::new(60.0, 60.0));

        assert!(!trail.is_empty());
        assert_eq!(trail.stroke_count(), 2);
        assert_eq!(trail.len(), 4);
        assert!(trail.is_drawing());

        trail.clear();

        assert!(trail.is_empty());
        assert_eq!(trail.stroke_count(), 0);
        assert_eq!(trail.len(), 0);
        assert!(!trail.is_drawing());
        assert!(trail.points().is_empty());
    }

    #[test]
    fn test_drawing_lifecycle_sequential_mouse_presses() {
        let mut trail = LaserTrail::new();

        // Mouse press & drag 1
        trail.add_point(Pos2::new(10.0, 10.0));
        trail.add_point(Pos2::new(15.0, 15.0));
        assert!(trail.is_drawing());
        assert_eq!(trail.stroke_count(), 1);

        // Mouse release 1
        trail.finish_current_stroke();
        assert!(!trail.is_drawing());
        assert_eq!(trail.stroke_count(), 1);

        // Mouse press & drag 2 (should NOT clear or connect to stroke 1)
        trail.add_point(Pos2::new(80.0, 80.0));
        trail.add_point(Pos2::new(90.0, 90.0));
        assert!(trail.is_drawing());
        assert_eq!(trail.stroke_count(), 2);
        assert_eq!(trail.len(), 4);

        // Mouse release 2
        trail.finish_stroke();
        assert!(!trail.is_drawing());
        assert_eq!(trail.stroke_count(), 2);
    }

    #[test]
    fn test_alpha_decay_monotonic() {
        assert_eq!(TRAIL_LIFETIME, Duration::from_millis(1800));

        assert_eq!(calculate_alpha(Duration::ZERO), 255);
        assert_eq!(calculate_alpha(Duration::from_millis(900)), 127);
        assert_eq!(calculate_alpha(Duration::from_millis(1800)), 0);
        assert_eq!(calculate_alpha(Duration::from_millis(2500)), 0);

        let steps = [0, 200, 450, 900, 1200, 1500, 1800];
        let mut prev_alpha = 255;
        for &ms in &steps {
            let alpha = calculate_alpha(Duration::from_millis(ms));
            assert!(alpha <= prev_alpha);
            prev_alpha = alpha;
        }
    }
}
