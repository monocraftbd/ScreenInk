use crate::document::{Document, DrawingObject};
use egui::Vec2;
use uuid::Uuid;

pub trait Command: Send + Sync {
    fn execute(&mut self, doc: &mut Document);
    fn undo(&mut self, doc: &mut Document);
    #[allow(dead_code)]
    fn description(&self) -> &'static str;
}

pub struct AddObjectCommand {
    object: Option<DrawingObject>,
    object_id: Uuid,
}

impl AddObjectCommand {
    pub fn new(object: DrawingObject) -> Self {
        Self {
            object_id: object.id(),
            object: Some(object),
        }
    }
}

impl Command for AddObjectCommand {
    fn execute(&mut self, doc: &mut Document) {
        if let Some(obj) = self.object.take() {
            doc.add_object(obj);
        }
    }

    fn undo(&mut self, doc: &mut Document) {
        if let Some((_, obj)) = doc.remove_object_by_id(self.object_id) {
            self.object = Some(obj);
        }
    }

    fn description(&self) -> &'static str {
        "Add Object"
    }
}

pub struct DeleteObjectsCommand {
    deleted: Vec<(usize, DrawingObject)>,
}

impl DeleteObjectsCommand {
    pub fn new(deleted: Vec<(usize, DrawingObject)>) -> Self {
        Self { deleted }
    }
}

impl Command for DeleteObjectsCommand {
    fn execute(&mut self, doc: &mut Document) {
        for (_, obj) in &self.deleted {
            doc.remove_object_by_id(obj.id());
        }
    }

    fn undo(&mut self, doc: &mut Document) {
        for (idx, obj) in &self.deleted {
            doc.insert_object(*idx, obj.clone());
        }
    }

    fn description(&self) -> &'static str {
        "Delete Annotations"
    }
}

pub struct MoveObjectCommand {
    id: Uuid,
    delta: Vec2,
}

impl MoveObjectCommand {
    pub fn new(id: Uuid, delta: Vec2) -> Self {
        Self { id, delta }
    }
}

impl Command for MoveObjectCommand {
    fn execute(&mut self, doc: &mut Document) {
        if let Some(obj) = doc.objects.iter_mut().find(|o| o.id() == self.id) {
            obj.translate(self.delta);
        }
    }

    fn undo(&mut self, doc: &mut Document) {
        if let Some(obj) = doc.objects.iter_mut().find(|o| o.id() == self.id) {
            obj.translate(-self.delta);
        }
    }

    fn description(&self) -> &'static str {
        "Move Annotation"
    }
}

pub struct BatchMoveObjectsCommand {
    ids: Vec<Uuid>,
    delta: Vec2,
}

impl BatchMoveObjectsCommand {
    pub fn new(ids: Vec<Uuid>, delta: Vec2) -> Self {
        Self { ids, delta }
    }
}

impl Command for BatchMoveObjectsCommand {
    fn execute(&mut self, doc: &mut Document) {
        for obj in &mut doc.objects {
            if self.ids.contains(&obj.id()) {
                obj.translate(self.delta);
            }
        }
    }

    fn undo(&mut self, doc: &mut Document) {
        for obj in &mut doc.objects {
            if self.ids.contains(&obj.id()) {
                obj.translate(-self.delta);
            }
        }
    }

    fn description(&self) -> &'static str {
        "Batch Move Annotations"
    }
}

pub struct TransformObjectsCommand {
    before: Vec<(Uuid, DrawingObject)>,
    after: Vec<(Uuid, DrawingObject)>,
}

impl TransformObjectsCommand {
    pub fn new(before: Vec<(Uuid, DrawingObject)>, after: Vec<(Uuid, DrawingObject)>) -> Self {
        Self { before, after }
    }
}

impl Command for TransformObjectsCommand {
    fn execute(&mut self, doc: &mut Document) {
        for (id, new_state) in &self.after {
            if let Some(pos) = doc.objects.iter().position(|o| o.id() == *id) {
                doc.objects[pos] = new_state.clone();
            }
        }
    }

    fn undo(&mut self, doc: &mut Document) {
        for (id, old_state) in &self.before {
            if let Some(pos) = doc.objects.iter().position(|o| o.id() == *id) {
                doc.objects[pos] = old_state.clone();
            }
        }
    }

    fn description(&self) -> &'static str {
        "Transform Objects"
    }
}

pub struct ClearCanvasCommand {
    cleared: Vec<DrawingObject>,
}

impl ClearCanvasCommand {
    pub fn new(cleared: Vec<DrawingObject>) -> Self {
        Self { cleared }
    }
}

impl Command for ClearCanvasCommand {
    fn execute(&mut self, doc: &mut Document) {
        self.cleared = doc.clear();
    }

    fn undo(&mut self, doc: &mut Document) {
        doc.objects = std::mem::take(&mut self.cleared);
    }

    fn description(&self) -> &'static str {
        "Clear Canvas"
    }
}
