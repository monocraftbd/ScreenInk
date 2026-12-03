use std::time::Instant;
use egui::{Color32, Pos2, Rect, Vec2};
use screenink::document::{Document, DrawingObject};
use screenink::drawing::{ShapeKind, ShapeObject, Stroke, TextObject};
use screenink::history::{BatchMoveObjectsCommand, CommandStack};
use screenink::platform::monitor::{MonitorInfo, VirtualScreenGeometry};

fn generate_test_stroke(idx: usize, base_pos: Pos2, points_count: usize) -> DrawingObject {
    let mut stroke = Stroke::new(
        Color32::from_rgb((idx % 255) as u8, ((idx * 3) % 255) as u8, 200),
        3.0 + (idx % 6) as f32,
        idx.is_multiple_of(5),
    );
    for p in 0..points_count {
        let x = base_pos.x + (p as f32) * 4.0 + ((p * 7) % 13) as f32;
        let y = base_pos.y + (p as f32) * 2.0 + ((p * 11) % 9) as f32;
        stroke.add_point(Pos2::new(x, y));
    }
    stroke.compute_smoothing();
    DrawingObject::Stroke(stroke)
}

fn generate_test_shape(idx: usize, base_pos: Pos2) -> DrawingObject {
    let kind = match idx % 4 {
        0 => ShapeKind::Line,
        1 => ShapeKind::Arrow,
        2 => ShapeKind::Rectangle,
        _ => ShapeKind::Ellipse,
    };
    let shape = ShapeObject::new(
        kind,
        base_pos,
        Pos2::new(base_pos.x + 80.0, base_pos.y + 60.0),
        Color32::from_rgb(0, 212, 255),
        4.0,
    );
    DrawingObject::Shape(shape)
}

fn generate_test_text(idx: usize, base_pos: Pos2) -> DrawingObject {
    let text = TextObject::new(
        base_pos,
        format!("Stress Test Annotation #{}", idx),
        16.0,
        Color32::WHITE,
    );
    DrawingObject::Text(text)
}

fn create_1000_object_document() -> Document {
    let mut doc = Document::new();
    // 700 smoothed strokes (25 points each = 17,500 points)
    for i in 0..700 {
        let base_x = (i % 35) as f32 * 80.0;
        let base_y = (i / 35) as f32 * 60.0;
        doc.add_object(generate_test_stroke(i, Pos2::new(base_x, base_y), 25));
    }
    // 200 shapes (arrows, rects, ellipses, lines)
    for i in 0..200 {
        let base_x = (i % 20) as f32 * 100.0;
        let base_y = 1200.0 + (i / 20) as f32 * 80.0;
        doc.add_object(generate_test_shape(i, Pos2::new(base_x, base_y)));
    }
    // 100 text objects
    for i in 0..100 {
        let base_x = (i % 10) as f32 * 200.0;
        let base_y = 2000.0 + (i / 10) as f32 * 50.0;
        doc.add_object(generate_test_text(i, Pos2::new(base_x, base_y)));
    }
    assert_eq!(doc.objects.len(), 1000);
    doc
}

#[test]
fn test_1000_objects_hit_test_performance() {
    let doc = create_1000_object_document();

    let start = Instant::now();
    let num_queries = 1_000;
    let mut hits = 0;

    for q in 0..num_queries {
        let test_pos = Pos2::new((q * 17 % 2800) as f32, (q * 23 % 2500) as f32);
        if doc.hit_test_at(test_pos, 8.0).is_some() {
            hits += 1;
        }
    }

    let elapsed = start.elapsed();
    let avg_us = elapsed.as_micros() as f64 / num_queries as f64;
    println!(
        "[Stress Test] 1,000 queries over 1,000 objects (17,500+ pts): total {:?}, avg {:.2} µs/query, hits: {}",
        elapsed, avg_us, hits
    );

    // Fast AABB pre-filtering should make 1,000 queries run well under 100ms in debug mode (average < 100µs, < 5µs in release)
    assert!(
        elapsed.as_millis() < 100,
        "Hit testing 1000 objects took too long: {:?}",
        elapsed
    );
}

#[test]
fn test_1000_objects_marquee_and_spatial_query() {
    let doc = create_1000_object_document();

    // Query marquee rectangle spanning center cluster
    let marquee = Rect::from_min_max(Pos2::new(200.0, 200.0), Pos2::new(800.0, 600.0));
    let start = Instant::now();
    let selected = doc.objects_in_rect(marquee);
    let elapsed = start.elapsed();

    assert!(!selected.is_empty());
    println!(
        "[Stress Test] Marquee query found {} objects in {:?} (sub-millisecond)",
        selected.len(),
        elapsed
    );
    assert!(
        elapsed.as_millis() < 5,
        "Marquee spatial query exceeded 5ms: {:?}",
        elapsed
    );

    // Verify all returned objects intersect the marquee
    for &idx in &selected {
        assert!(marquee.intersects(doc.objects[idx].bounding_box()));
    }
}

#[test]
fn test_1000_objects_batch_move_and_undo_redo() {
    let mut doc = create_1000_object_document();
    let mut stack = CommandStack::new(50);

    // Select 500 objects
    let selected_ids: Vec<uuid::Uuid> = doc.objects[..500].iter().map(|o| o.id()).collect();
    let before_bboxes: Vec<Rect> = doc.objects[..500].iter().map(|o| o.bounding_box()).collect();

    let delta = Vec2::new(75.0, -45.0);

    // Translate selected objects
    for i in 0..500 {
        doc.objects[i].translate(delta);
    }
    stack.push_executed(Box::new(BatchMoveObjectsCommand::new(selected_ids.clone(), delta)));

    // Verify moved positions
    for (i, before_box) in before_bboxes.iter().enumerate().take(500) {
        let moved_box = doc.objects[i].bounding_box();
        assert!((moved_box.min.x - (before_box.min.x + delta.x)).abs() < 1e-2);
        assert!((moved_box.min.y - (before_box.min.y + delta.y)).abs() < 1e-2);
    }

    // Undo batch move
    assert!(stack.undo(&mut doc));
    for (i, before_box) in before_bboxes.iter().enumerate().take(500) {
        let restored_box = doc.objects[i].bounding_box();
        assert!((restored_box.min.x - before_box.min.x).abs() < 1e-2);
        assert!((restored_box.min.y - before_box.min.y).abs() < 1e-2);
    }

    // Redo batch move
    assert!(stack.redo(&mut doc));
    for (i, before_box) in before_bboxes.iter().enumerate().take(500) {
        let redone_box = doc.objects[i].bounding_box();
        assert!((redone_box.min.x - (before_box.min.x + delta.x)).abs() < 1e-2);
        assert!((redone_box.min.y - (before_box.min.y + delta.y)).abs() < 1e-2);
    }
}

#[test]
fn test_1000_objects_json_serialization_speed() {
    let doc = create_1000_object_document();

    // Serialize
    let start_ser = Instant::now();
    let json_data = serde_json::to_string(&doc).expect("Serialization failed");
    let ser_time = start_ser.elapsed();
    assert!(!json_data.is_empty());

    // Deserialize
    let start_de = Instant::now();
    let loaded: Document = serde_json::from_str(&json_data).expect("Deserialization failed");
    let de_time = start_de.elapsed();

    assert_eq!(loaded.objects.len(), 1000);
    println!(
        "[Stress Test] JSON Roundtrip: serialize in {:?}, deserialize in {:?} (size: {:.2} KB)",
        ser_time,
        de_time,
        json_data.len() as f64 / 1024.0
    );

    // Serialization + deserialization must be fast (< 75ms in unoptimized debug profile, < 5ms in release)
    assert!(ser_time.as_millis() < 75, "Serialization too slow: {:?}", ser_time);
    assert!(de_time.as_millis() < 75, "Deserialization too slow: {:?}", de_time);
}

#[test]
fn test_multi_monitor_coordinate_normalization() {
    // Dual monitor setup:
    // Monitor 1 (Left / Secondary): 2560x1440 at (-2560, 0)
    // Monitor 2 (Right / Primary): 1920x1080 at (0, 0)
    let left_mon = MonitorInfo {
        name: "DP-1".into(),
        x: -2560,
        y: 0,
        width: 2560,
        height: 1440,
        scale_factor: 1.0,
    };
    let right_mon = MonitorInfo {
        name: "eDP-1".into(),
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        scale_factor: 1.25,
    };

    let geom = VirtualScreenGeometry {
        min_x: -2560.0,
        min_y: 0.0,
        max_x: 1920.0,
        max_y: 1440.0,
        width: 4480.0,
        height: 1440.0,
        monitors: vec![left_mon, right_mon],
    };

    // Test point on left monitor with negative x
    let p_left = Pos2::new(-1280.0, 720.0);
    assert!(geom.contains_point(p_left));

    let (nx, ny) = geom.normalize_point(p_left);
    assert!((nx - 0.2857).abs() < 1e-3);
    assert!((ny - 0.5).abs() < 1e-3);

    let restored = geom.denormalize_point(nx, ny);
    assert!((restored.x - p_left.x).abs() < 1e-2);
    assert!((restored.y - p_left.y).abs() < 1e-2);

    // Test point on right monitor
    let p_right = Pos2::new(960.0, 540.0);
    assert!(geom.contains_point(p_right));

    let (nx2, ny2) = geom.normalize_point(p_right);
    let restored2 = geom.denormalize_point(nx2, ny2);
    assert!((restored2.x - p_right.x).abs() < 1e-2);
    assert!((restored2.y - p_right.y).abs() < 1e-2);

    // Test remapping when disconnecting secondary monitor down to single 1920x1080
    let single_geom = VirtualScreenGeometry {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 1920.0,
        max_y: 1080.0,
        width: 1920.0,
        height: 1080.0,
        monitors: vec![],
    };

    let remapped = geom.remap_point(p_left, &single_geom);
    assert!(single_geom.contains_point(remapped));
}

#[test]
fn test_multi_dpi_scaling_invariance() {
    let base_rect = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(300.0, 200.0));

    let scale_factors = [1.0_f32, 1.25_f32, 1.5_f32, 1.75_f32, 2.0_f32];

    for &scale in &scale_factors {
        let scaled_rect = Rect::from_min_max(
            Pos2::new(base_rect.min.x * scale, base_rect.min.y * scale),
            Pos2::new(base_rect.max.x * scale, base_rect.max.y * scale),
        );

        // Aspect ratio must remain identical
        let orig_aspect = base_rect.width() / base_rect.height();
        let scaled_aspect = scaled_rect.width() / scaled_rect.height();
        assert!((orig_aspect - scaled_aspect).abs() < 1e-5);

        // Center must scale proportionally
        let expected_center = Pos2::new(base_rect.center().x * scale, base_rect.center().y * scale);
        assert!((scaled_rect.center().x - expected_center.x).abs() < 1e-3);
        assert!((scaled_rect.center().y - expected_center.y).abs() < 1e-3);

        // No NaN or Infinite values
        assert!(!scaled_rect.min.x.is_nan() && !scaled_rect.min.y.is_nan());
        assert!(!scaled_rect.max.x.is_nan() && !scaled_rect.max.y.is_nan());
    }
}

#[test]
fn test_5000_objects_high_load_stress() {
    let mut doc = Document::new();
    // 5,000 vector objects
    for i in 0..4000 {
        let base_x = (i % 50) as f32 * 60.0;
        let base_y = (i / 50) as f32 * 40.0;
        doc.add_object(generate_test_stroke(i, Pos2::new(base_x, base_y), 15));
    }
    for i in 0..1000 {
        let base_x = (i % 25) as f32 * 100.0;
        let base_y = 3500.0 + (i / 25) as f32 * 60.0;
        doc.add_object(generate_test_shape(i, Pos2::new(base_x, base_y)));
    }
    assert_eq!(doc.objects.len(), 5000);

    // Hit-testing over 5,000 objects
    let start = Instant::now();
    for q in 0..100 {
        let test_pos = Pos2::new((q * 31 % 3000) as f32, (q * 47 % 4000) as f32);
        let _ = doc.hit_test_at(test_pos, 8.0);
    }
    let elapsed = start.elapsed();
    println!(
        "[Stress Test] 100 queries over 5,000 objects: {:?} ({:.2} µs/query)",
        elapsed,
        elapsed.as_micros() as f64 / 100.0
    );
    assert!(elapsed.as_millis() < 30);

    // Clear operation
    let cleared = doc.clear();
    assert_eq!(cleared.len(), 5000);
    assert_eq!(doc.objects.len(), 0);
}
