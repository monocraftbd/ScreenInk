use egui::Pos2;

/// Shortest perpendicular distance from a point `p` to a line segment `(a, b)`.
pub fn dist_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    dist_to_segment_sq(p, a, b).sqrt()
}

/// Squared shortest perpendicular distance from a point `p` to a line segment `(a, b)`.
/// Avoids expensive square root calculation for high-performance hit-testing.
#[inline]
pub fn dist_to_segment_sq(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let ap = p - a;
    let len_sq = ab.length_sq();
    if len_sq < 1e-4 {
        return ap.length_sq();
    }
    let t = (ap.dot(ab) / len_sq).clamp(0.0_f32, 1.0_f32);
    let proj = a + ab * t;
    (p - proj).length_sq()
}

/// Simplifies a sequence of points by removing consecutive points closer than `min_dist`.
pub fn simplify_points(points: &[Pos2], min_dist: f32) -> Vec<Pos2> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let min_dist_sq = min_dist * min_dist;
    let mut result = Vec::with_capacity(points.len());
    result.push(points[0]);

    for &p in &points[1..points.len() - 1] {
        if let Some(&last) = result.last() {
            if last.distance_sq(p) >= min_dist_sq {
                result.push(p);
            }
        }
    }
    if let Some(&last) = points.last() {
        result.push(last);
    }
    result
}

/// Generates a smooth, continuous Catmull-Rom cubic spline passing through all control points.
/// `subdivisions` controls the number of interpolated points per segment (typically 4-6).
pub fn catmull_rom_spline(points: &[Pos2], subdivisions: usize) -> Vec<Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }

    let mut smoothed = Vec::with_capacity(points.len() * subdivisions);
    let n = points.len();

    for i in 0..n - 1 {
        // Natural boundary conditions for start and end via reflection (preserves initial/final tangents)
        let p0 = if i == 0 {
            Pos2::new(2.0 * points[0].x - points[1].x, 2.0 * points[0].y - points[1].y)
        } else {
            points[i - 1]
        };
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = if i + 2 < n {
            points[i + 2]
        } else {
            Pos2::new(
                2.0 * points[n - 1].x - points[n - 2].x,
                2.0 * points[n - 1].y - points[n - 2].y,
            )
        };

        // Sample along the cubic curve
        let steps = if i == n - 2 { subdivisions + 1 } else { subdivisions };
        for step in 0..steps {
            let t = step as f32 / subdivisions as f32;
            let pt = evaluate_catmull_rom(p0, p1, p2, p3, t);
            smoothed.push(pt);
        }
    }

    smoothed
}

/// Evaluates a single Catmull-Rom spline point at parameter `t` in [0, 1].
#[inline]
fn evaluate_catmull_rom(p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, t: f32) -> Pos2 {
    let t2 = t * t;
    let t3 = t2 * t;

    let v0 = p0.to_vec2();
    let v1 = p1.to_vec2();
    let v2 = p2.to_vec2();
    let v3 = p3.to_vec2();

    // Standard Catmull-Rom spline matrix:
    // q(t) = 0.5 * ( (2*P1) + (-P0 + P2)*t + (2*P0 - 5*P1 + 4*P2 - P3)*t^2 + (-P0 + 3*P1 - 3*P2 + P3)*t^3 )
    let res = 0.5_f32
        * ((v1 * 2.0_f32)
            + (-v0 + v2) * t
            + (v0 * 2.0_f32 - v1 * 5.0_f32 + v2 * 4.0_f32 - v3) * t2
            + (-v0 + v1 * 3.0_f32 - v2 * 3.0_f32 + v3) * t3);

    Pos2::new(res.x, res.y)
}
