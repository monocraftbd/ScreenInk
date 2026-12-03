use egui::{Color32, Pos2, Rect};
use screenink::document::DrawingObject;
use screenink::drawing::selection::{compute_resized_box, ResizeHandle, SelectionBox};
use screenink::drawing::{ShapeKind, ShapeObject};

#[test]
fn test_selection_handle_hit_testing() {
    let bbox = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(300.0, 300.0));
    let selection = SelectionBox::from_rect(bbox);

    // Hit top-left handle
    let hit_tl = selection.hit_test_handle(Pos2::new(101.0, 99.0), 8.0);
    assert_eq!(hit_tl, Some(ResizeHandle::TopLeft));

    // Hit bottom-right handle
    let hit_br = selection.hit_test_handle(Pos2::new(298.0, 302.0), 8.0);
    assert_eq!(hit_br, Some(ResizeHandle::BottomRight));

    // Miss handles (in the middle)
    let hit_mid = selection.hit_test_handle(Pos2::new(200.0, 200.0), 8.0);
    assert_eq!(hit_mid, None);
}

#[test]
fn test_compute_resized_box() {
    let orig = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(200.0, 200.0));

    // Drag BottomRight handle to (250, 300)
    let resized = compute_resized_box(orig, ResizeHandle::BottomRight, Pos2::new(250.0, 300.0));
    assert_eq!(resized.min, Pos2::new(100.0, 100.0));
    assert_eq!(resized.max, Pos2::new(250.0, 300.0));

    // Drag TopLeft handle to (80, 50)
    let resized_tl = compute_resized_box(orig, ResizeHandle::TopLeft, Pos2::new(80.0, 50.0));
    assert_eq!(resized_tl.min, Pos2::new(80.0, 50.0));
    assert_eq!(resized_tl.max, Pos2::new(200.0, 200.0));
}

#[test]
fn test_shape_scaling() {
    let orig_box = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(200.0, 200.0));
    let new_box = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(300.0, 300.0)); // 2x scale

    let shape = ShapeObject::new(
        ShapeKind::Rectangle,
        Pos2::new(100.0, 100.0),
        Pos2::new(200.0, 200.0),
        Color32::WHITE,
        4.0,
    );
    let mut obj = DrawingObject::Shape(shape);

    obj.scale_from_box(orig_box, new_box);

    if let DrawingObject::Shape(s) = obj {
        assert_eq!(s.start, Pos2::new(100.0, 100.0));
        assert_eq!(s.end, Pos2::new(300.0, 300.0));
    } else {
        panic!("Expected Shape");
    }
}
