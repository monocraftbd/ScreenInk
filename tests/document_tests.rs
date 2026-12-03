use egui::{Color32, Pos2};
use screenink::document::{Document, DrawingObject};
use screenink::drawing::{ShapeKind, ShapeObject, Stroke, TextObject};

#[test]
fn test_document_json_serialization_roundtrip() {
    let mut doc = Document::new();

    // 1. Stroke
    let mut s1 = Stroke::new(Color32::from_rgb(255, 60, 60), 4.0, false);
    s1.add_point(Pos2::new(10.0, 15.0));
    s1.add_point(Pos2::new(50.0, 80.0));
    s1.compute_smoothing();
    let s1_id = s1.id;
    doc.add_object(DrawingObject::Stroke(s1));

    // 2. Shape (Arrow)
    let shape = ShapeObject::new(
        ShapeKind::Arrow,
        Pos2::new(100.0, 100.0),
        Pos2::new(300.0, 300.0),
        Color32::from_rgb(0, 212, 255),
        6.0,
    );
    let shape_id = shape.id;
    doc.add_object(DrawingObject::Shape(shape));

    // 3. Text
    let text = TextObject::new(
        Pos2::new(400.0, 200.0),
        "ScreenInk Production Note",
        18.0,
        Color32::WHITE,
    );
    let text_id = text.id;
    doc.add_object(DrawingObject::Text(text));

    // Serialize to JSON string
    let json_str = serde_json::to_string_pretty(&doc).expect("Serialization failed");
    assert!(!json_str.is_empty());

    // Deserialize back to Document
    let loaded: Document = serde_json::from_str(&json_str).expect("Deserialization failed");

    assert_eq!(loaded.objects.len(), 3);
    assert_eq!(loaded.objects[0].id(), s1_id);
    assert_eq!(loaded.objects[1].id(), shape_id);
    assert_eq!(loaded.objects[2].id(), text_id);

    // Verify Shape properties
    if let DrawingObject::Shape(ref s) = loaded.objects[1] {
        assert_eq!(s.kind, ShapeKind::Arrow);
        assert_eq!(s.start, Pos2::new(100.0, 100.0));
        assert_eq!(s.end, Pos2::new(300.0, 300.0));
        assert_eq!(s.stroke_color, Color32::from_rgb(0, 212, 255));
    } else {
        panic!("Expected ShapeObject at index 1");
    }

    // Verify Text properties
    if let DrawingObject::Text(ref t) = loaded.objects[2] {
        assert_eq!(t.text, "ScreenInk Production Note");
        assert_eq!(t.font_size, 18.0);
        assert_eq!(t.pos, Pos2::new(400.0, 200.0));
    } else {
        panic!("Expected TextObject at index 2");
    }
}
