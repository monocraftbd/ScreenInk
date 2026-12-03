use egui::{Color32, Pos2, Vec2};
use screenink::document::{Document, DrawingObject};
use screenink::drawing::{ShapeKind, ShapeObject, Stroke, TextObject};
use screenink::history::{
    AddObjectCommand, ClearCanvasCommand, CommandStack, DeleteObjectsCommand, MoveObjectCommand,
};

fn create_sample_stroke() -> DrawingObject {
    let mut stroke = Stroke::new(Color32::RED, 4.0, false);
    stroke.add_point(Pos2::new(10.0, 10.0));
    stroke.add_point(Pos2::new(20.0, 20.0));
    stroke.compute_smoothing();
    DrawingObject::Stroke(stroke)
}

fn create_sample_shape() -> DrawingObject {
    let shape = ShapeObject::new(
        ShapeKind::Arrow,
        Pos2::new(50.0, 50.0),
        Pos2::new(150.0, 100.0),
        Color32::YELLOW,
        5.0,
    );
    DrawingObject::Shape(shape)
}

fn create_sample_text() -> DrawingObject {
    let text = TextObject::new(Pos2::new(100.0, 200.0), "ScreenInk Vector Text", 18.0, Color32::WHITE);
    DrawingObject::Text(text)
}

#[test]
fn test_add_object_undo_redo() {
    let mut doc = Document::new();
    let mut stack = CommandStack::new(50);

    let obj = create_sample_stroke();
    let obj_id = obj.id();

    stack.push_executed(Box::new(AddObjectCommand::new(obj.clone())));
    doc.add_object(obj);
    assert_eq!(doc.objects.len(), 1);

    // Undo should remove the object
    assert!(stack.undo(&mut doc));
    assert_eq!(doc.objects.len(), 0);

    // Redo should restore the object with exact same ID
    assert!(stack.redo(&mut doc));
    assert_eq!(doc.objects.len(), 1);
    assert_eq!(doc.objects[0].id(), obj_id);
}

#[test]
fn test_move_object_undo_redo() {
    let mut doc = Document::new();
    let mut stack = CommandStack::new(50);

    let obj = create_sample_shape();
    let obj_id = obj.id();
    let initial_bbox = obj.bounding_box();
    doc.add_object(obj);

    let delta = Vec2::new(40.0, -15.0);
    doc.objects[0].translate(delta);
    stack.push_executed(Box::new(MoveObjectCommand::new(obj_id, delta)));

    let moved_bbox = doc.objects[0].bounding_box();
    assert!((moved_bbox.min.x - (initial_bbox.min.x + delta.x)).abs() < 1e-3);

    // Undo should translate back to original position
    assert!(stack.undo(&mut doc));
    let restored_bbox = doc.objects[0].bounding_box();
    assert!((restored_bbox.min.x - initial_bbox.min.x).abs() < 1e-3);
    assert!((restored_bbox.min.y - initial_bbox.min.y).abs() < 1e-3);

    // Redo should translate forward again
    assert!(stack.redo(&mut doc));
    let redone_bbox = doc.objects[0].bounding_box();
    assert!((redone_bbox.min.x - moved_bbox.min.x).abs() < 1e-3);
}

#[test]
fn test_delete_and_clear_shapes_and_text() {
    let mut doc = Document::new();
    let mut stack = CommandStack::new(50);

    doc.add_object(create_sample_stroke());
    doc.add_object(create_sample_shape());
    doc.add_object(create_sample_text());
    assert_eq!(doc.objects.len(), 3);

    // Clear canvas
    let cleared = doc.clear();
    stack.push_executed(Box::new(ClearCanvasCommand::new(cleared)));
    assert_eq!(doc.objects.len(), 0);

    // Undo clear restores all 3 objects
    assert!(stack.undo(&mut doc));
    assert_eq!(doc.objects.len(), 3);

    // Delete single object
    let removed = doc.objects.remove(1);
    stack.push_executed(Box::new(DeleteObjectsCommand::new(vec![(1, removed)])));
    assert_eq!(doc.objects.len(), 2);

    // Undo delete restores it back to index 1
    assert!(stack.undo(&mut doc));
    assert_eq!(doc.objects.len(), 3);
}
