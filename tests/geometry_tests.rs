use egui::Pos2;
use screenink::drawing::geometry::{catmull_rom_spline, dist_to_segment, simplify_points};

#[test]
fn test_dist_to_segment() {
    let a = Pos2::new(0.0, 0.0);
    let b = Pos2::new(10.0, 0.0);

    // Point exactly on the segment
    let on_seg = Pos2::new(5.0, 0.0);
    assert!((dist_to_segment(on_seg, a, b) - 0.0).abs() < 1e-4);

    // Point directly above segment middle
    let above = Pos2::new(5.0, 4.0);
    assert!((dist_to_segment(above, a, b) - 4.0).abs() < 1e-4);

    // Point before start
    let before = Pos2::new(-3.0, 0.0);
    assert!((dist_to_segment(before, a, b) - 3.0).abs() < 1e-4);

    // Point past end
    let past = Pos2::new(15.0, 0.0);
    assert!((dist_to_segment(past, a, b) - 5.0).abs() < 1e-4);
}

#[test]
fn test_simplify_points() {
    let pts = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(0.5, 0.5), // Too close (< 2px)
        Pos2::new(10.0, 10.0),
        Pos2::new(10.2, 10.2), // Too close (< 2px)
        Pos2::new(20.0, 20.0),
    ];
    let simplified = simplify_points(&pts, 2.0);
    assert_eq!(simplified.len(), 3);
    assert_eq!(simplified[0], Pos2::new(0.0, 0.0));
    assert_eq!(simplified[1], Pos2::new(10.0, 10.0));
    assert_eq!(simplified[2], Pos2::new(20.0, 20.0));
}

#[test]
fn test_catmull_rom_spline() {
    let pts = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(10.0, 20.0),
        Pos2::new(20.0, 5.0),
        Pos2::new(30.0, 25.0),
    ];
    let smoothed = catmull_rom_spline(&pts, 4);
    assert!(smoothed.len() > pts.len());

    // Check no NaN or infinite values were produced
    for pt in &smoothed {
        assert!(!pt.x.is_nan() && !pt.y.is_nan());
        assert!(!pt.x.is_infinite() && !pt.y.is_infinite());
    }

    // Check endpoints match
    assert!((smoothed.first().unwrap().x - pts.first().unwrap().x).abs() < 1e-3);
    assert!((smoothed.first().unwrap().y - pts.first().unwrap().y).abs() < 1e-3);
    assert!((smoothed.last().unwrap().x - pts.last().unwrap().x).abs() < 1e-3);
    assert!((smoothed.last().unwrap().y - pts.last().unwrap().y).abs() < 1e-3);
}
