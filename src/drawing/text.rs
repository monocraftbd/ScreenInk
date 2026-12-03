use std::time::Instant;
use egui::{Color32, FontId, Key, Modifiers, Pos2, Rect, Stroke as EguiStroke, Vec2};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const CURSOR_BLINK_PERIOD_MS: u128 = 1000;
pub const CURSOR_BLINK_ON_MS: u128 = 530;
pub const MIN_FONT_SIZE: f32 = 16.0;
pub const MAX_FONT_SIZE: f32 = 36.0;
pub const DEFAULT_FONT_SIZE: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasTextEditOutcome {
    /// Text or cursor state modified; continue editing.
    Editing,
    /// Key or event was consumed, but buffer unchanged.
    Consumed,
    /// Input event was not relevant to text editing.
    Ignored,
    /// User requested commit (Escape pressed, or Enter when enter_submits is true).
    Commit,
    /// User requested discard (e.g. Escape when empty).
    Discard,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TextObject {
    pub id: Uuid,
    pub pos: Pos2,
    pub text: String,
    pub font_size: f32,
    pub color: Color32,
}

impl TextObject {
    pub fn new(pos: Pos2, text: impl Into<String>, font_size: f32, color: Color32) -> Self {
        Self {
            id: Uuid::new_v4(),
            pos,
            text: text.into(),
            font_size,
            color,
        }
    }

    pub fn bounding_box(&self) -> Rect {
        let lines: Vec<&str> = self.text.split('\n').collect();
        let max_line_len = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1);
        let num_lines = lines.len().max(1);

        let char_width = self.font_size * 0.55;
        let line_height = self.font_size * 1.35;

        let width = (max_line_len as f32 * char_width).max(20.0) + 12.0;
        let height = (num_lines as f32 * line_height).max(20.0) + 6.0;

        Rect::from_min_size(self.pos, Vec2::new(width, height))
    }

    pub fn translate(&mut self, delta: Vec2) {
        self.pos += delta;
    }

    pub fn hit_test(&self, pos: Pos2, tolerance: f32) -> bool {
        self.bounding_box().expand(tolerance.max(6.0)).contains(pos)
    }

    pub fn render(&self, painter: &egui::Painter) {
        if self.text.is_empty() {
            return;
        }
        let font_id = FontId::proportional(self.font_size);
        painter.text(
            self.pos + Vec2::new(4.0, 2.0),
            egui::Align2::LEFT_TOP,
            &self.text,
            font_id,
            self.color,
        );
    }

    pub fn render_selection(&self, painter: &egui::Painter) {
        let bbox = self.bounding_box();
        let border_stroke = EguiStroke::new(1.5_f32, Color32::from_rgb(0, 212, 255));
        painter.rect_stroke(bbox, 2.0, border_stroke);

        let handle_size = 7.0_f32;
        let corners = [
            bbox.left_top(),
            bbox.right_top(),
            bbox.right_bottom(),
            bbox.left_bottom(),
        ];

        for &c in &corners {
            let h_rect = Rect::from_center_size(c, Vec2::splat(handle_size));
            painter.rect_filled(h_rect, 1.0_f32, Color32::WHITE);
            painter.rect_stroke(h_rect, 1.0_f32, EguiStroke::new(1.0_f32, Color32::from_rgb(0, 180, 220)));
        }
    }
}

/// Dynamic inline text editor state on canvas.
///
/// Direct frameless, borderless typing directly at cursor position with active color tinting,
/// dynamic font sizing corresponding to stroke width, multiline support, and cursor blinking.
#[derive(Clone, Debug)]
pub struct CanvasTextEditor {
    pub pos: Pos2,
    pub text: String,
    pub cursor_idx: usize,
    pub font_size: f32,
    pub color: Color32,
    pub cursor_blink_start: Instant,
    /// If true, plain Enter commits the text. If false (default), Enter inserts newline and Escape/click-outside commits.
    pub enter_submits: bool,
}

impl CanvasTextEditor {
    pub fn new(pos: Pos2, font_size: f32, color: Color32) -> Self {
        Self {
            pos,
            text: String::new(),
            cursor_idx: 0,
            font_size: font_size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
            color,
            cursor_blink_start: Instant::now(),
            enter_submits: false,
        }
    }

    pub fn with_text(pos: Pos2, text: impl Into<String>, font_size: f32, color: Color32) -> Self {
        let t = text.into();
        let len = t.len();
        Self {
            pos,
            text: t,
            cursor_idx: len,
            font_size: font_size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
            color,
            cursor_blink_start: Instant::now(),
            enter_submits: false,
        }
    }

    pub fn from_stroke_width(pos: Pos2, stroke_width: f32, color: Color32) -> Self {
        let font_size = Self::font_size_from_stroke_width(stroke_width);
        Self::new(pos, font_size, color)
    }

    /// Dynamic font size mapping corresponding to stroke width (16px to 36px).
    pub fn font_size_from_stroke_width(stroke_width: f32) -> f32 {
        let normalized = ((stroke_width - 2.0) / (24.0 - 2.0)).clamp(0.0, 1.0);
        MIN_FONT_SIZE + normalized * (MAX_FONT_SIZE - MIN_FONT_SIZE)
    }

    pub fn set_stroke_width(&mut self, stroke_width: f32) {
        self.font_size = Self::font_size_from_stroke_width(stroke_width);
    }

    /// Ensures byte offset is valid and within character boundary bounds.
    pub fn clamp_index(&self, mut idx: usize) -> usize {
        if idx > self.text.len() {
            return self.text.len();
        }
        while idx > 0 && !self.text.is_char_boundary(idx) {
            idx -= 1;
        }
        idx
    }

    pub fn clamp_cursor(&mut self) {
        self.cursor_idx = self.clamp_index(self.cursor_idx);
    }

    // Cursor Blink Phase
    pub fn is_cursor_visible(&self) -> bool {
        let elapsed = self.cursor_blink_start.elapsed().as_millis();
        self.is_cursor_visible_at(elapsed)
    }

    pub fn is_cursor_visible_at(&self, elapsed_ms: u128) -> bool {
        (elapsed_ms % CURSOR_BLINK_PERIOD_MS) < CURSOR_BLINK_ON_MS
    }

    pub fn reset_blink(&mut self) {
        self.cursor_blink_start = Instant::now();
    }

    // Text Insertion & Deletion
    pub fn insert_char(&mut self, c: char) {
        self.clamp_cursor();
        self.text.insert(self.cursor_idx, c);
        self.cursor_idx += c.len_utf8();
        self.reset_blink();
    }

    pub fn insert_str(&mut self, s: &str) {
        self.clamp_cursor();
        self.text.insert_str(self.cursor_idx, s);
        self.cursor_idx += s.len();
        self.reset_blink();
    }

    pub fn insert_newline(&mut self) {
        self.insert_char('\n');
    }

    pub fn delete_backward(&mut self) -> bool {
        self.clamp_cursor();
        if self.cursor_idx == 0 {
            return false;
        }
        let prev_idx = self.text[..self.cursor_idx]
            .char_indices()
            .last()
            .map(|(idx, _)| idx)
            .unwrap_or(0);

        self.text.drain(prev_idx..self.cursor_idx);
        self.cursor_idx = prev_idx;
        self.reset_blink();
        true
    }

    pub fn delete_forward(&mut self) -> bool {
        self.clamp_cursor();
        if self.cursor_idx >= self.text.len() {
            return false;
        }
        if let Some(c) = self.text[self.cursor_idx..].chars().next() {
            let next_idx = self.cursor_idx + c.len_utf8();
            self.text.drain(self.cursor_idx..next_idx);
            self.reset_blink();
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor_idx = 0;
        self.reset_blink();
    }

    // Navigation
    pub fn move_cursor_left(&mut self) {
        self.clamp_cursor();
        if self.cursor_idx == 0 {
            return;
        }
        if let Some((prev_idx, _)) = self.text[..self.cursor_idx].char_indices().last() {
            self.cursor_idx = prev_idx;
            self.reset_blink();
        }
    }

    pub fn move_cursor_right(&mut self) {
        self.clamp_cursor();
        if self.cursor_idx >= self.text.len() {
            return;
        }
        if let Some(c) = self.text[self.cursor_idx..].chars().next() {
            self.cursor_idx += c.len_utf8();
            self.reset_blink();
        }
    }

    pub fn move_cursor_to_start(&mut self) {
        self.cursor_idx = 0;
        self.reset_blink();
    }

    pub fn move_cursor_to_end(&mut self) {
        self.cursor_idx = self.text.len();
        self.reset_blink();
    }

    pub fn move_cursor_to_line_start(&mut self) {
        self.clamp_cursor();
        let slice_before = &self.text[..self.cursor_idx];
        self.cursor_idx = slice_before.rfind('\n').map(|p| p + 1).unwrap_or(0);
        self.reset_blink();
    }

    pub fn move_cursor_to_line_end(&mut self) {
        self.clamp_cursor();
        let slice_after = &self.text[self.cursor_idx..];
        let offset = slice_after.find('\n').unwrap_or(slice_after.len());
        self.cursor_idx += offset;
        self.reset_blink();
    }

    pub fn cursor_line_col(&self) -> (usize, usize) {
        let idx = self.clamp_index(self.cursor_idx);
        let slice_before = &self.text[..idx];
        let line = slice_before.chars().filter(|&c| c == '\n').count();
        let col = match slice_before.rfind('\n') {
            Some(nl) => slice_before[nl + 1..].chars().count(),
            None => slice_before.chars().count(),
        };
        (line, col)
    }

    pub fn line_count(&self) -> usize {
        self.text.split('\n').count().max(1)
    }

    pub fn text_before_cursor_on_current_line(&self) -> &str {
        let idx = self.clamp_index(self.cursor_idx);
        let slice_before = &self.text[..idx];
        match slice_before.rfind('\n') {
            Some(nl) => &slice_before[nl + 1..],
            None => slice_before,
        }
    }

    pub fn set_cursor_by_line_col(&mut self, line_idx: usize, col_char_idx: usize) {
        let mut byte_offset = 0;
        for (i, line) in self.text.split('\n').enumerate() {
            if i == line_idx {
                let char_byte_offset = line
                    .char_indices()
                    .nth(col_char_idx)
                    .map(|(b, _)| b)
                    .unwrap_or(line.len());
                self.cursor_idx = byte_offset + char_byte_offset;
                return;
            }
            byte_offset += line.len() + 1;
        }
        self.cursor_idx = self.text.len();
    }

    pub fn move_cursor_up(&mut self) {
        let (current_line, current_col) = self.cursor_line_col();
        if current_line == 0 {
            self.move_cursor_to_line_start();
            return;
        }
        self.set_cursor_by_line_col(current_line - 1, current_col);
        self.reset_blink();
    }

    pub fn move_cursor_down(&mut self) {
        let (current_line, current_col) = self.cursor_line_col();
        let total_lines = self.line_count();
        if current_line + 1 >= total_lines {
            self.move_cursor_to_line_end();
            return;
        }
        self.set_cursor_by_line_col(current_line + 1, current_col);
        self.reset_blink();
    }

    // Input Event Handling
    pub fn handle_char(&mut self, c: char) -> CanvasTextEditOutcome {
        match c {
            '\r' | '\n' => self.handle_enter(false),
            '\x08' => self.handle_backspace(),
            '\x1b' => self.handle_escape(),
            c if !c.is_control() => {
                self.insert_char(c);
                CanvasTextEditOutcome::Editing
            }
            _ => CanvasTextEditOutcome::Ignored,
        }
    }

    pub fn handle_text_input(&mut self, s: &str) -> CanvasTextEditOutcome {
        if s.is_empty() {
            return CanvasTextEditOutcome::Ignored;
        }
        for c in s.chars() {
            self.handle_char(c);
        }
        CanvasTextEditOutcome::Editing
    }

    pub fn handle_backspace(&mut self) -> CanvasTextEditOutcome {
        if self.delete_backward() {
            CanvasTextEditOutcome::Editing
        } else {
            CanvasTextEditOutcome::Consumed
        }
    }

    pub fn handle_delete(&mut self) -> CanvasTextEditOutcome {
        if self.delete_forward() {
            CanvasTextEditOutcome::Editing
        } else {
            CanvasTextEditOutcome::Consumed
        }
    }

    pub fn handle_enter(&mut self, shift: bool) -> CanvasTextEditOutcome {
        if self.enter_submits && !shift {
            CanvasTextEditOutcome::Commit
        } else {
            self.insert_newline();
            CanvasTextEditOutcome::Editing
        }
    }

    pub fn handle_escape(&mut self) -> CanvasTextEditOutcome {
        if self.text.trim().is_empty() {
            CanvasTextEditOutcome::Discard
        } else {
            CanvasTextEditOutcome::Commit
        }
    }

    pub fn handle_key(&mut self, key: Key, modifiers: &Modifiers) -> CanvasTextEditOutcome {
        match key {
            Key::Backspace => self.handle_backspace(),
            Key::Delete => self.handle_delete(),
            Key::Enter => self.handle_enter(modifiers.shift),
            Key::Escape => self.handle_escape(),
            Key::ArrowLeft => {
                self.move_cursor_left();
                CanvasTextEditOutcome::Editing
            }
            Key::ArrowRight => {
                self.move_cursor_right();
                CanvasTextEditOutcome::Editing
            }
            Key::ArrowUp => {
                self.move_cursor_up();
                CanvasTextEditOutcome::Editing
            }
            Key::ArrowDown => {
                self.move_cursor_down();
                CanvasTextEditOutcome::Editing
            }
            Key::Home => {
                self.move_cursor_to_line_start();
                CanvasTextEditOutcome::Editing
            }
            Key::End => {
                self.move_cursor_to_line_end();
                CanvasTextEditOutcome::Editing
            }
            _ => CanvasTextEditOutcome::Ignored,
        }
    }

    pub fn handle_event(&mut self, event: &egui::Event) -> CanvasTextEditOutcome {
        match event {
            egui::Event::Text(s) => self.handle_text_input(s),
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => self.handle_key(*key, modifiers),
            _ => CanvasTextEditOutcome::Ignored,
        }
    }

    // Geometry & Layout
    pub fn bounding_box(&self) -> Rect {
        let lines: Vec<&str> = self.text.split('\n').collect();
        let max_line_len = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1);
        let num_lines = lines.len().max(1);

        let char_width = self.font_size * 0.55;
        let line_height = self.font_size * 1.35;

        let width = (max_line_len as f32 * char_width).max(20.0) + 12.0;
        let height = (num_lines as f32 * line_height).max(20.0) + 6.0;

        Rect::from_min_size(self.pos, Vec2::new(width, height))
    }

    pub fn estimated_cursor_pos(&self) -> Pos2 {
        let (line_idx, _) = self.cursor_line_col();
        let text_before = self.text_before_cursor_on_current_line();
        let char_width = self.font_size * 0.55;
        let line_height = self.font_size * 1.35;

        let x = self.pos.x + 4.0 + (text_before.chars().count() as f32 * char_width);
        let y = self.pos.y + 2.0 + (line_idx as f32 * line_height);
        Pos2::new(x, y)
    }

    pub fn cursor_pos_with_painter(&self, painter: &egui::Painter) -> Pos2 {
        let (line_idx, _) = self.cursor_line_col();
        let text_before = self.text_before_cursor_on_current_line();
        let font_id = FontId::proportional(self.font_size);
        let line_height = self.font_size * 1.35;

        let x_offset = if text_before.is_empty() {
            0.0
        } else {
            let galley = painter.layout_no_wrap(text_before.to_string(), font_id, Color32::WHITE);
            galley.size().x
        };

        let x = self.pos.x + 4.0 + x_offset;
        let y = self.pos.y + 2.0 + (line_idx as f32 * line_height);
        Pos2::new(x, y)
    }

    // Direct Canvas Rendering
    pub fn render(&self, painter: &egui::Painter) {
        let font_id = FontId::proportional(self.font_size);

        if !self.text.is_empty() {
            painter.text(
                self.pos + Vec2::new(4.0, 2.0),
                egui::Align2::LEFT_TOP,
                &self.text,
                font_id,
                self.color,
            );
        }

        if self.is_cursor_visible() {
            let cursor_pos = self.cursor_pos_with_painter(painter);
            let cursor_top = cursor_pos;
            let cursor_bottom = cursor_pos + Vec2::new(0.0, self.font_size * 1.20);
            painter.line_segment([cursor_top, cursor_bottom], EguiStroke::new(2.0_f32, self.color));
        }
    }

    // Frameless Egui Widget Integration
    pub fn show_flat_text_edit(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.visuals_mut().override_text_color = Some(self.color);
        ui.visuals_mut().text_cursor.stroke = egui::Stroke::new(2.0_f32, self.color);
        ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().widgets.active.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;

        let font_id = FontId::proportional(self.font_size);
        let text_edit = egui::TextEdit::multiline(&mut self.text)
            .font(font_id)
            .frame(false)
            .margin(egui::Margin::symmetric(4.0, 2.0))
            .desired_width(f32::INFINITY);

        let output = text_edit.show(ui);
        if let Some(cursor_range) = output.cursor_range {
            self.cursor_idx = cursor_range.primary.ccursor.index;
        }
        output.response
    }

    // Conversion
    pub fn to_text_object(&self) -> Option<TextObject> {
        let trimmed = self.text.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(TextObject::new(self.pos, self.text.trim_end(), self.font_size, self.color))
        }
    }

    pub fn into_text_object(self) -> Option<TextObject> {
        let trimmed = self.text.trim();
        if trimmed.is_empty() {
            None
        } else {
            let text = self.text.trim_end().to_string();
            Some(TextObject::new(self.pos, text, self.font_size, self.color))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_editor_new_and_defaults() {
        let editor = CanvasTextEditor::new(Pos2::new(100.0, 200.0), 18.0, Color32::RED);
        assert_eq!(editor.pos, Pos2::new(100.0, 200.0));
        assert_eq!(editor.text, "");
        assert_eq!(editor.cursor_idx, 0);
        assert_eq!(editor.font_size, 18.0);
        assert_eq!(editor.color, Color32::RED);
        assert!(!editor.enter_submits);
        assert!(editor.is_cursor_visible());
    }

    #[test]
    fn test_dynamic_font_size_mapping() {
        // Fine stroke (2px) -> 16px font
        assert_eq!(CanvasTextEditor::font_size_from_stroke_width(2.0), 16.0);
        // Thick stroke (24px) -> 36px font
        assert_eq!(CanvasTextEditor::font_size_from_stroke_width(24.0), 36.0);
        // Mid-range (13px) -> 26px font
        assert_eq!(CanvasTextEditor::font_size_from_stroke_width(13.0), 26.0);
        // Clamping bounds
        assert_eq!(CanvasTextEditor::font_size_from_stroke_width(0.5), 16.0);
        assert_eq!(CanvasTextEditor::font_size_from_stroke_width(100.0), 36.0);

        let mut editor = CanvasTextEditor::from_stroke_width(Pos2::ZERO, 2.0, Color32::WHITE);
        assert_eq!(editor.font_size, 16.0);
        editor.set_stroke_width(24.0);
        assert_eq!(editor.font_size, 36.0);
    }

    #[test]
    fn test_text_insertion_and_cursor() {
        let mut editor = CanvasTextEditor::new(Pos2::ZERO, 18.0, Color32::WHITE);
        editor.insert_char('H');
        editor.insert_char('e');
        editor.insert_char('l');
        editor.insert_char('l');
        editor.insert_char('o');

        assert_eq!(editor.text, "Hello");
        assert_eq!(editor.cursor_idx, 5);

        editor.insert_str(", World!");
        assert_eq!(editor.text, "Hello, World!");
        assert_eq!(editor.cursor_idx, 13);
    }

    #[test]
    fn test_text_deletion_backspace_and_delete() {
        let mut editor = CanvasTextEditor::with_text(Pos2::ZERO, "Hello", 18.0, Color32::WHITE);
        assert_eq!(editor.cursor_idx, 5);

        // Backspace deletes 'o'
        assert!(editor.delete_backward());
        assert_eq!(editor.text, "Hell");
        assert_eq!(editor.cursor_idx, 4);

        // Move cursor to start
        editor.move_cursor_to_start();
        assert_eq!(editor.cursor_idx, 0);

        // Backspace at index 0 returns false
        assert!(!editor.delete_backward());
        assert_eq!(editor.text, "Hell");

        // Delete forward deletes 'H'
        assert!(editor.delete_forward());
        assert_eq!(editor.text, "ell");
        assert_eq!(editor.cursor_idx, 0);

        // UTF-8 safety with multi-byte emoji '🦀' (4 bytes)
        editor.insert_char('🦀');
        assert_eq!(editor.text, "🦀ell");
        assert_eq!(editor.cursor_idx, 4);

        assert!(editor.delete_backward());
        assert_eq!(editor.text, "ell");
        assert_eq!(editor.cursor_idx, 0);
    }

    #[test]
    fn test_multiline_handling_and_cursor_navigation() {
        let mut editor = CanvasTextEditor::new(Pos2::ZERO, 18.0, Color32::WHITE);
        editor.insert_str("First\nSecond\nThird");
        assert_eq!(editor.line_count(), 3);
        assert_eq!(editor.cursor_idx, 18);

        // Cursor at end of "Third" (line 2, col 5)
        let (line, col) = editor.cursor_line_col();
        assert_eq!(line, 2);
        assert_eq!(col, 5);

        // Move to line start -> start of "Third"
        editor.move_cursor_to_line_start();
        let (line, col) = editor.cursor_line_col();
        assert_eq!(line, 2);
        assert_eq!(col, 0);

        // Move up to "Second"
        editor.move_cursor_up();
        let (line, col) = editor.cursor_line_col();
        assert_eq!(line, 1);
        assert_eq!(col, 0);

        // Move to line end -> end of "Second"
        editor.move_cursor_to_line_end();
        let (line, col) = editor.cursor_line_col();
        assert_eq!(line, 1);
        assert_eq!(col, 6);

        // Move down to "Third" preserving column (Third is 5 chars, so clamped to 5)
        editor.move_cursor_down();
        let (line, col) = editor.cursor_line_col();
        assert_eq!(line, 2);
        assert_eq!(col, 5);
    }

    #[test]
    fn test_cursor_blink_phase() {
        let editor = CanvasTextEditor::new(Pos2::ZERO, 18.0, Color32::WHITE);
        // First 530ms is ON phase
        assert!(editor.is_cursor_visible_at(0));
        assert!(editor.is_cursor_visible_at(250));
        assert!(editor.is_cursor_visible_at(529));

        // 530ms to 999ms is OFF phase
        assert!(!editor.is_cursor_visible_at(530));
        assert!(!editor.is_cursor_visible_at(750));
        assert!(!editor.is_cursor_visible_at(999));

        // 1000ms wraps back to ON
        assert!(editor.is_cursor_visible_at(1000));
        assert!(editor.is_cursor_visible_at(1250));
    }

    #[test]
    fn test_input_event_handling() {
        let mut editor = CanvasTextEditor::new(Pos2::ZERO, 18.0, Color32::WHITE);

        // Typing characters
        assert_eq!(editor.handle_char('A'), CanvasTextEditOutcome::Editing);
        assert_eq!(editor.handle_char('B'), CanvasTextEditOutcome::Editing);
        assert_eq!(editor.text, "AB");

        // Backspace
        assert_eq!(editor.handle_backspace(), CanvasTextEditOutcome::Editing);
        assert_eq!(editor.text, "A");

        // Multiline Enter (default enter_submits = false)
        assert_eq!(editor.handle_enter(false), CanvasTextEditOutcome::Editing);
        assert_eq!(editor.text, "A\n");

        // Escape on non-empty commits
        assert_eq!(editor.handle_escape(), CanvasTextEditOutcome::Commit);

        // Escape on empty discards
        editor.clear();
        assert_eq!(editor.handle_escape(), CanvasTextEditOutcome::Discard);

        // When enter_submits = true, Enter commits unless Shift is pressed
        editor.enter_submits = true;
        editor.insert_str("Done");
        assert_eq!(editor.handle_enter(false), CanvasTextEditOutcome::Commit);
        assert_eq!(editor.handle_enter(true), CanvasTextEditOutcome::Editing);
    }

    #[test]
    fn test_convert_to_text_object_and_bounding_box() {
        let empty_editor = CanvasTextEditor::new(Pos2::new(10.0, 20.0), 18.0, Color32::RED);
        assert!(empty_editor.to_text_object().is_none());
        assert!(empty_editor.into_text_object().is_none());

        let whitespace_editor = CanvasTextEditor::with_text(Pos2::ZERO, "   \n\t  ", 18.0, Color32::RED);
        assert!(whitespace_editor.to_text_object().is_none());

        let editor = CanvasTextEditor::with_text(
            Pos2::new(50.0, 75.0),
            "ScreenInk\nAnnotation",
            20.0,
            Color32::from_rgb(0, 212, 255),
        );

        let bbox = editor.bounding_box();
        assert!(bbox.width() > 50.0);
        assert!(bbox.height() > 40.0);
        assert_eq!(bbox.min, Pos2::new(50.0, 75.0));

        let text_obj = editor.to_text_object().expect("Expected valid TextObject");
        assert_eq!(text_obj.pos, Pos2::new(50.0, 75.0));
        assert_eq!(text_obj.text, "ScreenInk\nAnnotation");
        assert_eq!(text_obj.font_size, 20.0);
        assert_eq!(text_obj.color, Color32::from_rgb(0, 212, 255));
        assert_eq!(text_obj.bounding_box(), bbox);
    }

    #[test]
    fn test_estimated_cursor_pos() {
        let mut editor = CanvasTextEditor::new(Pos2::new(100.0, 100.0), 20.0, Color32::WHITE);
        let initial_pos = editor.estimated_cursor_pos();
        assert_eq!(initial_pos, Pos2::new(104.0, 102.0));

        editor.insert_str("Test");
        let advanced_pos = editor.estimated_cursor_pos();
        assert!(advanced_pos.x > initial_pos.x);
        assert_eq!(advanced_pos.y, initial_pos.y);

        editor.insert_newline();
        let newline_pos = editor.estimated_cursor_pos();
        assert_eq!(newline_pos.x, initial_pos.x);
        assert!(newline_pos.y > initial_pos.y);
    }

    #[test]
    fn test_real_time_color_and_font_size_updates() {
        let mut editor = CanvasTextEditor::new(Pos2::ZERO, 18.0, Color32::RED);
        editor.color = Color32::GREEN;
        assert_eq!(editor.color, Color32::GREEN);

        editor.set_stroke_width(8.0);
        let expected = CanvasTextEditor::font_size_from_stroke_width(8.0);
        assert_eq!(editor.font_size, expected);
    }
}
