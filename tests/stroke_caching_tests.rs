use egui::{Color32, Pos2, Rect, Vec2};
use screenink::document::{Document, DrawingObject};
use screenink::drawing::{ShapeKind, ShapeObject, Stroke};

#[test]
fn test_stroke_cached_bbox_lifecycle() {
    let mut stroke = Stroke::new(Color32::RED, 4.0, false);
    assert!(stroke.cached_bbox.is_none());

    stroke.add_point(Pos2::new(10.0, 10.0));
    stroke.add_point(Pos2::new(20.0, 30.0));

    // Before compute_smoothing, bounding_box() computes dynamically
    let dynamic_bbox = stroke.bounding_box();
    assert!(dynamic_bbox.is_positive());

    // After compute_smoothing, cached_bbox is populated
    stroke.compute_smoothing();
    assert!(stroke.cached_bbox.is_some());
    let cached_bbox = stroke.cached_bbox.unwrap();
    assert_eq!(stroke.bounding_box(), cached_bbox);

    // Incremental expansion via add_point
    let old_bbox = cached_bbox;
    stroke.add_point(Pos2::new(100.0, 150.0));
    assert!(stroke.cached_bbox.is_some());
    let expanded = stroke.cached_bbox.unwrap();
    assert!(expanded.contains(Pos2::new(100.0, 150.0)));
    assert!(expanded.min.x <= old_bbox.min.x);
    assert!(expanded.max.x >= 100.0);

    // O(1) translation
    let delta = Vec2::new(50.0, -20.0);
    let before_translate_box = stroke.bounding_box();
    stroke.translate(delta);
    let translated_box = stroke.bounding_box();
    assert_eq!(stroke.cached_bbox, Some(translated_box));
    assert_eq!(translated_box.min, before_translate_box.min + delta);
    assert_eq!(translated_box.max, before_translate_box.max + delta);
}

#[test]
fn test_stroke_hit_test_fast_aabb_rejection() {
    let mut stroke = Stroke::new(Color32::GREEN, 4.0, false);
    stroke.add_point(Pos2::new(10.0, 10.0));
    stroke.add_point(Pos2::new(50.0, 50.0));
    stroke.compute_smoothing();

    // Far outside bounding box
    assert!(!stroke.hit_test(Pos2::new(500.0, 500.0), 5.0));
    // On the stroke segment
    assert!(stroke.hit_test(Pos2::new(30.0, 30.0), 5.0));
}

#[test]
fn test_document_hit_test_at_and_objects_in_rect() {
    let mut doc = Document::new();

    let mut s1 = Stroke::new(Color32::BLUE, 4.0, false);
    s1.add_point(Pos2::new(10.0, 10.0));
    s1.add_point(Pos2::new(50.0, 50.0));
    s1.compute_smoothing();
    doc.add_object(DrawingObject::Stroke(s1));

    let shape = ShapeObject::new(
        ShapeKind::Rectangle,
        Pos2::new(200.0, 200.0),
        Pos2::new(300.0, 300.0),
        Color32::WHITE,
        2.0,
    );
    doc.add_object(DrawingObject::Shape(shape));

    // hit_test_at hits the stroke
    assert_eq!(doc.hit_test_at(Pos2::new(30.0, 30.0), 5.0), Some(0));
    // hit_test_at hits the rectangle
    assert_eq!(doc.hit_test_at(Pos2::new(200.0, 250.0), 5.0), Some(1));
    // hit_test_at misses in empty space
    assert_eq!(doc.hit_test_at(Pos2::new(500.0, 500.0), 5.0), None);

    // objects_in_rect
    let query_rect1 = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(100.0, 100.0));
    assert_eq!(doc.objects_in_rect(query_rect1), vec![0]);

    let query_rect_all = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(400.0, 400.0));
    assert_eq!(doc.objects_in_rect(query_rect_all), vec![0, 1]);

    let query_rect_none = Rect::from_min_max(Pos2::new(600.0, 600.0), Pos2::new(700.0, 700.0));
    assert!(doc.objects_in_rect(query_rect_none).is_empty());
}
