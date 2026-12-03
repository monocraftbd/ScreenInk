# ScreenInk Phase 6 Specification & Architecture

## Context & User Alignment
This specification defines the requirements, visual layout, and implementation architecture for Phase 6 enhancements based on user requirements and demo software assets (`/home/jaber/Downloads/gifs/`).

### User Decisions & Clarifications
1. **Pass-Through Action**:
   - Clicking Pass-Through (or pressing Space / shortcut) smoothly minimizes the toolbar to a compact logo badge (44x44) at the screen edge and activates OS-level mouse pass-through so all clicks go to desktop applications.
   - Clicking the logo badge restores the full toolbar dock and resumes canvas drawing tools.
2. **Background Blur Option**:
   - In GNOME / Linux, desktop background blur is unsupported out of the box without fragile compositor extensions.
   - Therefore, the Background Blur option (Mica / Acrylic) is implemented for **Windows (and macOS)** only.
   - On Linux, this option is hidden from the Settings UI.
3. **Background Panel / System Tray (Discord Style)**:
   - System tray icon in the system panel / notification area.
   - Clicking the window close button (`✕`) hides the window and minimizes to the system tray rather than killing the process.
   - Tray icon click toggles Show/Hide.
   - Tray context menu: `Show ScreenInk`, `Clear Canvas`, `Settings`, `Quit`.
   - Only `Quit` in the tray menu or SIGTERM exits the process.
4. **Shapes Dropdown & Deduplication**:
   - Unify all shapes into a single dropdown slot:
     - Line (`/`)
     - Rectangle (`▢`)
     - Circle (`○`)
     - Ellipse (`⬭`)
     - Arrow (`→`)
   - Remove standalone Rectangle and Circle buttons from the main toolbar.
   - Remove redundant duplicate ellipse.
   - Toolbar button morphs to display the active shape icon with a badge dot.
5. **Magic Pen Disjoint Paths**:
   - Ephemeral laser trail supports multiple independent strokes drawn in succession.
   - Each stroke fades out smoothly over its own lifetime (~1.8 seconds) without clearing previous strokes or connecting endpoints.
6. **Smooth Highlighter**:
   - Catmull-Rom spline interpolation for smooth curves.
   - Uniform alpha blending across vertices to eliminate dark accumulation spots at joints.
   - Straight-line snap mode for crisp horizontal text highlighting.
7. **Remove Screenshot Tool**:
   - Completely remove the screenshot button (`📷`) from horizontal and vertical toolbars, HUD, and popovers.
8. **All Stroke Widths in Dropdown**:
   - Single toolbar stroke slot displaying a colored circle matching active thickness and color.
   - Dropdown menu showing:
     - `• X-Small (2px)`
     - `• Small (4px)`
     - `• Medium (8px)`
     - `• Large (14px)`
     - `• X-Large (24px)`
   - With colored preview dots and selection highlight container.
9. **Direct On-Canvas Writing Text Tool**:
   - Restored as a first-class tool in the Drawing Tools dropdown (`Freehand`, `Highlighter`, `Text`).
   - Toolbar button morphs to `T` icon when Text is selected.
   - Clicking anywhere on canvas initiates text entry.
   - Clean, frameless, borderless typing directly on canvas with active color.
   - Blinking vertical cursor (`|`).
   - Backspace, multiline Enter, Escape / outside-click to commit.
   - Live color palette changes immediately tint the active text.
10. **Smooth Minimize & Expand Animations**:
    - Animated interpolation (200-250ms) between the 44px badge and the expanded toolbar dock using egui's animation context.

---

## Technical Architecture

### 1. Toolbar State & Layout
- Reorganized toolbar slots:
  `[Logo Badge / Minimize]` | `[Select ▷]` `[Drawing Tools (Freehand ✎ / Highlighter 🖌 / Text T)]` `[Shapes Dropdown (Line, Rect, Circle, Ellipse, Arrow)]` `[Eraser ⌫]` | `[Stroke Width Dropdown •]` | `[Canvas Mode 🖥]` `[Magic Wand 🪄]` | `[Undo ↶]` `[Redo ↷]` `[Clear 🗑]` | `[Settings ⚙]` | `[2x2 Swatches]` `[Active Color Squircle]`
- Screenshot removed from toolbar.
- Stroke widths consolidated into popover.
- Shapes consolidated into popover.

### 2. Animation Engine
- State: `expanded_progress: f32` smoothly animated via `ui.ctx().animate_bool_with_time(id, expanded, 0.22)`.
- Non-linear ease-out curve applied to width, height, and content alpha.

### 3. Laser Pointer Disjoint Paths
```rust
pub struct LaserPoint {
    pub pos: Pos2,
    pub timestamp: Instant,
}

pub struct LaserStroke {
    pub points: Vec<LaserPoint>,
    pub color: Color32,
    pub width: f32,
}

pub struct LaserTrail {
    pub strokes: Vec<LaserStroke>,
    pub max_lifetime: Duration, // e.g. 1.8s
}
```

### 4. Direct Text Editing Component
```rust
pub struct ActiveTextEditor {
    pub pos: Pos2,
    pub text: String,
    pub cursor_idx: usize,
    pub font_size: f32,
    pub color: Color32,
    pub cursor_blink_timer: Instant,
}
```

### 5. Windows Mica / Acrylic Blur Integration
- Invoked via `DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, ...)` on Windows 11 and `SetWindowCompositionAttribute` on Windows 10.
- Conditional compilation: `#[cfg(target_os = "windows")]`.
- Settings UI: conditionally excluded on Linux (`#[cfg(not(target_os = "linux"))]`).
