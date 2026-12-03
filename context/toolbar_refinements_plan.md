# Implementation Plan: Toolbar & Settings Refinements

## Goal Description
Enhance the ScreenInk floating toolbar and settings experience across 8 specific dimensions:
1. Promote **Rectangle** and **Circle** to visible standalone buttons in the toolbar, with remaining shapes (Line, Arrow, Ellipse) grouped in a space-saving dropdown popover.
2. Remove the redundant 6-dot drag grip handle, relying exclusively on the brand logo button which already supports click-and-drag repositioning.
3. Ensure the **Whiteboard** canvas has a crisp, visible background pattern matching the elegance of the blackboard.
4. Replace the hardcoded 7-color palette in Settings with a full **HSV Color Picker** (reusing our custom color wheel from the pen tool) to allow picking any toolbar accent color.
5. Provide a rich library of **11 background patterns** (Dots, Graph Paper, Dashed Grid, Crosses, Diamond Grid, Diagonal Lines, Horizontal Lines, Carbon Fiber, Crosshatch, Polka Halftone, Honeycomb, None) inspired by MagicPattern/CSS backgrounds, complete with interactive thumbnail previews in Settings.
6. Add a Settings toggle to show or hide the colored accent border on the floating toolbar.
7. Add a Settings slider to adjust toolbar corner roundness (from sharp 0px to pill 28px).
8. Add Settings sliders for toolbar background opacity (alpha 0–100%) and simulated frosted-glass blur with immediate live updates.

---

## User Review Required

> [!IMPORTANT]
> **Simulated Blur / Glassmorphism**: `egui` does not support native OS-level backdrop blur (compositor blur) on X11/Linux without platform-specific compositor integration. We simulate frosted-glass appearance via layered semi-transparent dark tint, soft dual-pass drop shadows, and subtle micro-grain texture. Opacity transparency is fully native and renders content beneath smoothly.

> [!NOTE]
> **Backward Compatibility**: All new fields in `AppSettings` will use `#[serde(default)]` with sensible fallbacks (`toolbar_border_visible = true`, `toolbar_rounding = 16.0`, `toolbar_opacity = 255`, `whiteboard_pattern = DotsGrid`, `blackboard_pattern = DotsGrid`). Existing `settings.json` configurations will load seamlessly without parse errors.

---

## Open Questions

None currently. The requirements, reference screenshot at `/home/jaber/Downloads/logos/screenshot_2026-10-20-15_58_45.png`, and MagicPattern patterns have been thoroughly analyzed.

---

## Proposed Changes

```mermaid
flowchart TD
    subgraph Data Layer
        A["src/state/background.rs\n(BgPatternType enum)"]
        B["src/state/settings.rs\n(AppSettings schema update)"]
        C["src/ui/toolbar_state.rs\n(ToolbarState sync fields)"]
    end

    subgraph Graphics & Rendering
        D["src/drawing/patterns.rs [NEW]\n(11 Algorithmic Canvas Patterns)"]
        E["src/drawing/mod.rs\n(Export patterns module)"]
        F["src/app.rs\n(Canvas pattern dispatch & state wiring)"]
    end

    subgraph UI & Controls
        G["src/ui/toolbar.rs\n(Promote Circle/Rect, Dropdown, Delete Drag Handle)"]
        H["src/ui/popovers.rs\n(Dropdown popover for other shapes)"]
        I["src/ui/color_picker.rs\n(Inline HSV ColorPicker support)"]
        J["src/ui/settings_modal.rs\n(Appearance tab: HSV Picker, Pattern Grid, Sliders)"]
    end

    A --> D --> F
    B --> C --> G
    D --> J
    I --> J
    H --> G
```

---

### Component 1: State & Configuration

#### [MODIFY] [`src/state/background.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/state/background.rs)
- Introduce `BgPatternType` enum with 12 variants: `None`, `DotsGrid`, `GraphPaper`, `GraphPaperDashed`, `CrossPlus`, `DiamondGrid`, `DiagonalLines`, `HorizontalLines`, `CarbonFiber`, `Crosshatch`, `PolkaHalftone`, `Honeycomb`.
- Provide label, default, and serialization implementations.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BgPatternType {
    None,
    #[default]
    DotsGrid,
    GraphPaper,
    GraphPaperDashed,
    CrossPlus,
    DiamondGrid,
    DiagonalLines,
    HorizontalLines,
    CarbonFiber,
    Crosshatch,
    PolkaHalftone,
    Honeycomb,
}

impl BgPatternType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::None => "Plain",
            Self::DotsGrid => "Dots Grid",
            Self::GraphPaper => "Graph Paper",
            Self::GraphPaperDashed => "Dashed Graph",
            Self::CrossPlus => "Cross Grid",
            Self::DiamondGrid => "Diamond Grid",
            Self::DiagonalLines => "Diagonal",
            Self::HorizontalLines => "Lines",
            Self::CarbonFiber => "Carbon Fiber",
            Self::Crosshatch => "Crosshatch",
            Self::PolkaHalftone => "Polka Dots",
            Self::Honeycomb => "Honeycomb",
        }
    }
}
```

#### [MODIFY] [`src/state/settings.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/state/settings.rs)
- Add new appearance customization fields to `AppSettings`:
  - `toolbar_border_visible: bool` (default: `true`)
  - `toolbar_rounding: f32` (default: `16.0`)
  - `toolbar_opacity: u8` (default: `255`, representing 100% opacity)
  - `toolbar_blur_amount: f32` (default: `0.0`, range `0.0..=20.0`)
  - `whiteboard_pattern: BgPatternType` (default: `BgPatternType::DotsGrid`)
  - `blackboard_pattern: BgPatternType` (default: `BgPatternType::DotsGrid`)

#### [MODIFY] [`src/ui/toolbar_state.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/ui/toolbar_state.rs)
- Add fields to `ToolbarState` to hold live values synced from `AppSettings`:
  - `pub border_visible: bool`
  - `pub rounding: f32`
  - `pub opacity: u8`
  - `pub blur_amount: f32`

---

### Component 2: Pattern Rendering Engine

#### [NEW] [`src/drawing/patterns.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/drawing/patterns.rs)
- Implement high-performance, bounded algorithmic rendering for all 11 pattern variants:
  - `render_bg_pattern(painter: &Painter, rect: Rect, pattern: BgPatternType, stroke_color: Color32, spacing: f32)`
  - Utilizes coordinate modulo pinning (`rect.min.x + (rect.min.x % spacing)`) to avoid jitter during canvas scrolling or resizing.
  - Implement pattern drawing primitives:
    - **DotsGrid**: `painter.circle_filled(pos, 1.2, stroke_color)`
    - **GraphPaper**: Orthogonal vertical and horizontal `painter.line_segment`
    - **GraphPaperDashed**: Dashed line segments using step intervals
    - **CrossPlus**: Small perpendicular tick marks `+` at grid intersections
    - **DiamondGrid**: 45° intersecting diagonal lines
    - **DiagonalLines**: 45° parallel stripes
    - **HorizontalLines**: Spaced horizontal ruling lines
    - **CarbonFiber**: Offset alternating shaded blocks
    - **Crosshatch**: Dual-angle angled hatch segments
    - **PolkaHalftone**: Staggered alternating offset dot matrices
    - **Honeycomb**: Hexagonal grid tessellation
  - Provide a compact thumbnail renderer: `render_pattern_preview(painter: &Painter, rect: Rect, pattern: BgPatternType, is_dark: bool)` for settings cards.

#### [MODIFY] [`src/drawing/mod.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/drawing/mod.rs)
- Export `pub mod patterns;` and `pub use patterns::*;`.

---

### Component 3: Toolbar Ergonomics & Layout

#### [MODIFY] [`src/ui/toolbar.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/ui/toolbar.rs)
1. **Remove Dedicated Drag Grip Handle**:
   - Delete `fn render_drag_handle(ui: &mut Ui, orientation: ToolbarOrientation) -> Response` (lines 1023–1056).
   - In `render_horizontal_toolbar()` and `render_vertical_toolbar()`, remove the drag handle calls and spacing (lines 344–358 and 679–694).
   - The brand logo button (`render_brand_logo_button`) continues handling all dragging seamlessly via `Sense::click_and_drag()`.
2. **Promote Rectangle and Circle**:
   - In Draw mode, add visible standalone buttons:
     - `icon_tool_button(ui, ICON_CHECK_BOX_OUTLINE_BLANK, current_tool == ActiveTool::Rectangle, "Rectangle (R)")`
     - `icon_tool_button(ui, ICON_CIRCLE, current_tool == ActiveTool::Ellipse && !is_more_shapes_active, "Circle (O)")`
3. **Dropdown for Remaining Shapes**:
   - Convert the Shape slot button into a compact "More Shapes ▼" dropdown slot (`ICON_CATEGORY` or dynamic icon with drop indicator).
   - Clicking opens the shape popover containing: Line (`ICON_HORIZONTAL_RULE`), Arrow (`ICON_ARROW_RIGHT_ALT`), Ellipse (`ICON_RADIO_BUTTON_UNCHECKED`).
4. **Live Visual Customizations**:
   - Frame background fill: `Color32::from_rgba_unmultiplied(30, 30, 36, state.opacity)`
   - Border stroke: `if state.border_visible { Stroke::new(1.5, state.theme_accent) } else { Stroke::NONE }`
   - Frame rounding: `Rounding::same(state.rounding)`
   - When `state.blur_amount > 0.0`: Render a subtle glassmorphic dual-layer tint and shadow.

#### [MODIFY] [`src/ui/popovers.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/ui/popovers.rs)
- Update `render_shape_popover()` items list to focus on remaining shapes: Line, Arrow, Ellipse.
- Adjust `SlotMorphEngine` defaults to match the new dropdown behavior.

---

### Component 4: Color Picker & Settings UI

#### [MODIFY] [`src/ui/color_picker.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/ui/color_picker.rs)
- Add `pub fn render_inline_hsv_picker(&mut self, ui: &mut Ui) -> Option<Color32>`:
  - Renders the 360° Hue Wheel, SV square, and hex input inline inside any container (such as the Settings modal Appearance tab) without requiring a popup area.

#### [MODIFY] [`src/ui/settings_modal.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/ui/settings_modal.rs)
- In `SettingsModal`, add `pub accent_picker: ColorPicker` field initialized to the current theme accent.
- In `SettingsTab::Appearance`:
  1. **Theme Color Section**:
     - Keep the 7 quick-swatch presets for rapid access.
     - Add the full inline HSV Color Picker below, allowing arbitrary RGB/Hex selection with live update:
       ```rust
       if let Some(picked) = self.accent_picker.render_inline_hsv_picker(ui) {
           settings.set_theme_accent(picked);
           settings_modified = true;
       }
       ```
  2. **Toolbar Customization Section**:
     - **Accent Border Toggle**: Toggle switch (`ICON_TOGGLE_ON` / `ICON_TOGGLE_OFF`) controlling `settings.toolbar_border_visible`.
     - **Toolbar Corner Rounding Slider**: Slider `0.0..=28.0` with live pixel label (sharp `0px` to pill `28px`).
     - **Toolbar Opacity Slider**: Slider `20%..=100%` (maps to alpha `50..=255`) with instant toolbar alpha update.
     - **Glassmorphism Blur Slider**: Slider `0..=20` controlling glass stipple and inner glow.
  3. **Canvas Background Patterns Section**:
     - Two tabs/sub-sections: "Whiteboard Pattern" and "Blackboard Pattern".
     - Interactive thumbnail grid rendering mini preview cards for all 12 patterns with appropriate high-contrast colors (whiteboard: crisp slate blue-gray on white; blackboard: luminous neon-indigo on charcoal).
     - Clicking a thumbnail selects that pattern and persists it immediately.

#### [MODIFY] [`src/app.rs`](file:///home/jaber/Documents/code/Erosnyxius-ScreenInk/src/app.rs)
- In `update()` canvas background rendering (lines 557–576):
  - Replace the hardcoded dot loop with a call to `render_bg_pattern()`:
  ```rust
  if let Some(bg_color) = self.canvas_bg.color() {
      painter.rect_filled(screen_rect, 0.0, bg_color);
      let (pattern, stroke_color) = match self.canvas_bg {
          CanvasBackground::Whiteboard => (
              self.settings.whiteboard_pattern,
              Color32::from_rgba_unmultiplied(160, 168, 192, 140), // Crisp, high-visibility slate
          ),
          CanvasBackground::Blackboard => (
              self.settings.blackboard_pattern,
              Color32::from_rgba_unmultiplied(85, 95, 125, 120),  // Elegant chalk-blue
          ),
          CanvasBackground::Transparent => (BgPatternType::None, Color32::TRANSPARENT),
      };
      render_bg_pattern(&painter, screen_rect, pattern, stroke_color, 32.0);
  }
  ```
- Sync live settings (`border_visible`, `rounding`, `opacity`, `blur_amount`, `theme_accent`) into `self.toolbar_state` every frame so changes in Settings update the floating toolbar in real time.

---

## Verification Plan

### Automated Tests
1. **Settings Persistence & Serialization**:
   - `test_app_settings_appearance_fields()`: Test serialization/deserialization of new fields (`toolbar_border_visible`, `toolbar_rounding`, `toolbar_opacity`, `toolbar_blur_amount`, `whiteboard_pattern`, `blackboard_pattern`).
   - `test_backward_compatible_settings_json()`: Test that loading a JSON string without the new fields succeeds with correct defaults.
2. **Background Pattern Unit Tests**:
   - `test_bg_pattern_types()`: Verify all 12 variants return non-empty labels.
   - `test_pattern_renderer_bounds()`: Ensure `render_bg_pattern()` executes with zero panics across extreme viewport sizes (zero-size, 8K rects).
3. **Full Regression Suite**:
   ```bash
   cargo test
   cargo clippy --all-targets --all-features -- -D warnings
   ```

### Manual Verification
1. **Shapes in Toolbar**:
   - Click Rectangle button -> verify rectangle tool activates.
   - Click Circle button -> verify circle/ellipse tool activates.
   - Click "More Shapes ▼" dropdown -> verify Line, Arrow, and Ellipse are listed and selectable.
2. **Logo Dragging**:
   - Drag the ScreenInk logo button -> verify toolbar moves smoothly.
   - Verify 6-dot drag handle is completely gone and spacing is clean.
3. **Whiteboard Pattern**:
   - Press Whiteboard shortcut or button -> verify pattern is clearly visible and aesthetic against the matte white background.
4. **HSV Color Picker in Settings**:
   - Open Settings -> Appearance tab -> drag the hue wheel and SV box.
   - Verify toolbar accent border, buttons, and badges change color in real time.
5. **Pattern Selection with Previews**:
   - In Settings -> Appearance -> Background Patterns, click through different thumbnails (Graph Paper, Honeycomb, Crosses, etc.).
   - Verify Whiteboard and Blackboard immediately render the selected pattern.
6. **Toolbar Border, Rounding, Opacity & Blur**:
   - Toggle "Toolbar Accent Border" -> verify border disappears and reappears instantly.
   - Drag "Toolbar Roundness" slider from 0 to 28 -> verify toolbar morphs from rectangular box to rounded capsule.
   - Drag "Toolbar Opacity" slider -> verify toolbar becomes semi-transparent with desktop/canvas visible beneath.
   - Close Settings and restart app -> verify all custom choices persist in `settings.json`.
