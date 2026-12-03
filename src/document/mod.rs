pub mod serialization;

use crate::drawing::{ShapeObject, Stroke, TextObject};
use egui::{Painter, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use serialization::{load_document_from_file, save_document_to_file};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DrawingObject {
    Stroke(Stroke),
    Shape(ShapeObject),
    Text(TextObject),
}

impl DrawingObject {
    pub fn id(&self) -> Uuid {
        match self {
            Self::Stroke(s) => s.id,
            Self::Shape(s) => s.id,
            Self::Text(t) => t.id,
        }
    }

    pub fn bounding_box(&self) -> Rect {
        match self {
            Self::Stroke(s) => s.bounding_box(),
            Self::Shape(s) => s.bounding_box(),
            Self::Text(t) => t.bounding_box(),
        }
    }

    pub fn hit_test(&self, pos: Pos2, tolerance: f32) -> bool {
        match self {
            Self::Stroke(s) => s.hit_test(pos, tolerance),
            Self::Shape(s) => s.hit_test(pos, tolerance),
            Self::Text(t) => t.hit_test(pos, tolerance),
        }
    }

    pub fn translate(&mut self, delta: Vec2) {
        match self {
            Self::Stroke(s) => s.translate(delta),
            Self::Shape(s) => s.translate(delta),
            Self::Text(t) => t.translate(delta),
        }
    }

    pub fn scale_from_box(&mut self, from: Rect, to: Rect) {
        match self {
            Self::Stroke(s) => {
                for p in &mut s.points {
                    *p = map_pos(*p, from, to);
                }
                s.compute_smoothing();
            }
            Self::Shape(s) => {
                s.start = map_pos(s.start, from, to);
                s.end = map_pos(s.end, from, to);
            }
            Self::Text(t) => {
                t.pos = map_pos(t.pos, from, to);
                let scale_y = to.height() / from.height().max(1.0);
                t.font_size = (t.font_size * scale_y).clamp(10.0, 96.0);
            }
        }
    }

    pub fn render(&self, painter: &Painter) {
        match self {
            Self::Stroke(s) => s.render(painter),
            Self::Shape(s) => s.render(painter),
            Self::Text(t) => t.render(painter),
        }
    }

    pub fn render_selection(&self, painter: &Painter) {
        match self {
            Self::Stroke(s) => s.render_selection(painter),
            Self::Shape(s) => s.render_selection(painter),
            Self::Text(t) => t.render_selection(painter),
        }
    }
}

fn map_pos(p: Pos2, from: Rect, to: Rect) -> Pos2 {
    let w_from = from.width().max(1.0);
    let h_from = from.height().max(1.0);
    let u = (p.x - from.min.x) / w_from;
    let v = (p.y - from.min.y) / h_from;
    Pos2::new(to.min.x + u * to.width(), to.min.y + v * to.height())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Document {
    pub version: u32,
    #[serde(default)]
    pub objects: Vec<DrawingObject>,
    #[serde(default, skip_serializing)]
    pub strokes: Vec<Stroke>,
}

impl Document {
    pub fn new() -> Self {
        Self {
            version: 2,
            objects: Vec::new(),
            strokes: Vec::new(),
        }
    }

    pub fn add_object(&mut self, obj: DrawingObject) {
        self.objects.push(obj);
    }

    pub fn remove_object_by_id(&mut self, id: Uuid) -> Option<(usize, DrawingObject)> {
        if let Some(pos) = self.objects.iter().position(|o| o.id() == id) {
            let obj = self.objects.remove(pos);
            Some((pos, obj))
        } else {
            None
        }
    }

    pub fn insert_object(&mut self, index: usize, obj: DrawingObject) {
        if index <= self.objects.len() {
            self.objects.insert(index, obj);
        } else {
            self.objects.push(obj);
        }
    }

    pub fn clear(&mut self) -> Vec<DrawingObject> {
        std::mem::take(&mut self.objects)
    }

    pub fn migrate_legacy(&mut self) {
        if !self.strokes.is_empty() && self.objects.is_empty() {
            for stroke in std::mem::take(&mut self.strokes) {
                self.objects.push(DrawingObject::Stroke(stroke));
            }
        }
    }

    /// Finds the topmost object hitting the given position (with tolerance).
    /// Performs fast AABB bounding box rejection before detailed geometric hit testing.
    pub fn hit_test_at(&self, pos: Pos2, tolerance: f32) -> Option<usize> {
        self.objects.iter().rposition(|obj| {
            if obj.bounding_box().expand(tolerance).contains(pos) {
                obj.hit_test(pos, tolerance)
            } else {
                false
            }
        })
    }

    /// Returns indices of all objects whose bounding box intersects `rect`.
    pub fn objects_in_rect(&self, rect: Rect) -> Vec<usize> {
        self.objects
            .iter()
            .enumerate()
            .filter_map(|(idx, obj)| {
                if obj.bounding_box().intersects(rect) {
                    Some(idx)
                } else {
                    None
                }
            })
            .collect()
    }
}
