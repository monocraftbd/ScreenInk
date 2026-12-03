# ScreenInk: Production Development & Engineering Plan

**Target Platforms:** Windows 10/11 & Linux (Debian/Ubuntu-based X11 & Wayland)  
**Core Technologies:** Rust, `eframe`/`egui`, `winit`, Native Win32 (`windows-sys`/`windows`), Native Linux (`x11rb`/`x11-dl`, `wayland-client`)

---

## 1. Executive Summary & Production Objectives

ScreenInk is a high-performance, lightweight screen annotation application that marries the instant, unobtrusive overlay workflow of **Epic Pen** with the structured, editable vector-object manipulation model of **Excalidraw**.

### Key Deliverables for Production Readiness

1. **Zero-Friction Transparency & Pass-Through**:
   - Effortless toggling between **Draw Mode** (intercept pointer for annotation), **Select Mode** (inspect/transform vector objects), and **Pass-Through Mode** (click directly through annotations into underlying IDEs, browsers, and terminal windows).
2. **Deterministic Dual-Window Architecture**:
   - Separation of concerns: An always-clickable, floating **Toolbar Window** and an always-on-top, multi-monitor transparent **Overlay Canvas Window**.
3. **Editable Vector Data Model**:
   - Annotations are stored as mathematical vector primitives (Catmull-Rom smoothed strokes, lines, arrows, rectangles, ellipses, rich text) rather than rasterized framebuffer snapshots.
4. **Command-Pattern Undo/Redo**:
   - Comprehensive action history with gesture coalescing (an entire freehand stroke or drag-resize is a single undoable step).
5. **Native OS Packaging for Debian & Windows**:
   - Windows: Self-contained portable executable and signed NSIS/MSI installer.
   - Linux: `.deb` package (Ubuntu 22.04/24.04/26.04, Debian 12+) with desktop entry, AppImage, and automated dependency resolution.

---

## 2. Platform Architecture & OS Engineering

```
+-----------------------------------------------------------------------------------+
|                                  ScreenInk App                                    |
|  +---------------------------+   +---------------------------------------------+  |
|  |       Floating Toolbar    |   |             Vector Overlay Canvas           |  |
|  |  (Tools, Colors, History) |   |    (Smooth Strokes, Shapes, Selection)      |  |
|  +-------------+-------------+   +----------------------+----------------------+  |
+----------------|----------------------------------------|-------------------------+
                 |                                        |
                 v                                        v
+-----------------------------------------------------------------------------------+
|                              Platform Abstraction Layer                           |
|  - Window Stacking (_NET_WM_STATE_STAYS_ON_TOP / WS_EX_TOPMOST)                   |
|  - Click-Through Control (XFixes ShapeInput / WS_EX_TRANSPARENT)                  |
|  - Transparency (32-bit ARGB TrueColor Visual / WS_EX_LAYERED)                    |
|  - Global Shortcuts (XGrabKey / Portal / RegisterHotKey)                          |
|  - Multi-Monitor Virtual Geometry & Per-Monitor DPI (v2)                          |
+------------------------------------+----------------------------------------------+
                                     |
               +---------------------+---------------------+
               |                                           |
               v                                           v
    +----------------------+                   +----------------------+
    |     Windows 10/11    |                   |   Linux (Debian/X11) |
    |  - Win32 API         |                   |  - X11 / XFixes      |
    |  - Layered Windows   |                   |  - XComposite / ARGB |
    |  - RegisterHotKey    |                   |  - Wayland Layer/XW  |
    +----------------------+                   +----------------------+
```

### 2.1 The Dual-Window Design Pattern

A common failure in screen annotation apps is attempting to place toolbar UI controls onto the same window surface that requires complete OS click-through. When click-through is enabled, toolbar buttons become unclickable. ScreenInk adopts a **Decoupled Dual-Window Architecture**:

1. **Overlay Canvas Window**:
   - Spans the virtual desktop (all monitors).
   - Completely transparent background (alpha = 0).
   - Borderless, taskbar-hidden, always on top.
   - **In Draw / Select Mode**: Accepts pointer events (`WS_EX_TRANSPARENT` cleared on Windows; XFixes input region set to full window on Linux).
   - **In Pass-Through Mode**: Clicks pass through to applications underneath (`WS_EX_TRANSPARENT` set on Windows; XFixes input region set to empty `0x0` on Linux).
2. **Toolbar Window**:
   - Compact floating utility pill.
   - Always clickable, draggable, never pass-through.
   - Always-on-top (`WS_EX_TOPMOST` / `_NET_WM_STATE_ABOVE`).
   - Communicates with the Overlay Canvas via crossbeam/tokio channels or shared thread-safe state (`Arc<RwLock<AppState>>`).

---

### 2.2 Windows 10 & 11 Implementation Details

- **Window Flags (`CreateWindowExW`)**:
  - `WS_EX_LAYERED`: Essential for hardware-accelerated per-pixel alpha transparency.
  - `WS_EX_TOPMOST`: Ensures annotations remain visible above all normal windows.
  - `WS_EX_TOOLWINDOW`: Prevents the overlay from cluttering the Alt+Tab switcher or taskbar.
  - `WS_EX_NOACTIVATE`: Prevents taking keyboard focus away from active applications when switching to pass-through.
- **Dynamic Click-Through**:
  - Enabled: `SetWindowLongPtrW(hwnd, GWL_EXSTYLE, current_style | WS_EX_TRANSPARENT)`
  - Disabled: `SetWindowLongPtrW(hwnd, GWL_EXSTYLE, current_style & !WS_EX_TRANSPARENT)`
- **Global Hotkeys**:
  - `RegisterHotKey(hwnd, id, MOD_CONTROL | MOD_SHIFT, VK_A)` on dedicated message loop.
- **High-DPI Awareness**:
  - `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)`.

---

### 2.3 Linux (Debian / Ubuntu) Implementation Details

Debian-based systems run either **X11** or **Wayland** (with XWayland). Ubuntu 22.04/24.04/26.04 default to Wayland with XWayland compatibility.

- **System Libraries Needed for Debian/Ubuntu**:

  ```bash
  sudo apt install -y build-essential pkg-config libx11-dev libxfixes-dev \
      libxrandr-dev libxcomposite-dev libxcursor-dev libxinerama-dev \
      libxkbcommon-dev libfontconfig1-dev libasound2-dev libwayland-dev
  ```

- **X11 Native Implementation**:
  - **Transparency**: Requires an ARGB 32-bit visual with `XComposite` active (standard across all modern Linux compositors: Mutter/GNOME, KWin/KDE, Xfwm/XFCE, Picom/i3).
  - **Window Stacking**: Set `_NET_WM_STATE_STAYS_ON_TOP` and `_NET_WM_STATE_ABOVE`, with `_NET_WM_WINDOW_TYPE_DOCK` or `_NET_WM_WINDOW_TYPE_NORMAL` with override-redirect.
  - **Click-Through via XFixes**:
    ```c
    // Enable Pass-through (click drops through to desktop)
    XserverRegion region = XFixesCreateRegion(display, NULL, 0);
    XFixesSetWindowShapeRegion(display, overlay_window, ShapeInput, 0, 0, region);
    XFixesDestroyRegion(display, region);

    // Disable Pass-through (capture input for drawing)
    XFixesSetWindowShapeRegion(display, overlay_window, ShapeInput, 0, 0, None);
    ```
  - **Global Hotkeys**:
    - Under X11: `XGrabKey` on the root window.
    - Under Wayland / Freedesktop Portal: Connect to `org.freedesktop.portal.GlobalShortcuts` via `ashpd` / D-Bus.

- **Wayland Implementation Strategy**:
  - **Tier 1 (XWayland fallback)**: Full drawing and pass-through functionality works immediately via XWayland rootless overlays.
  - **Tier 2 (Native Wayland layer-shell)**: Use `wlr-layer-shell` protocol (supported on Sway, Hyprland, Wayfire). For GNOME Wayland, provide the global shortcut portal integration + transparent fullscreen surface.

---

## 3. Vector Object Engine & Architecture

```
screenink/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── PROJECT_PLAN.md
├── packaging/
│   ├── debian/
│   │   ├── control
│   │   ├── screenink.desktop
│   │   └── postinst
│   └── windows/
│       └── installer.nsi
├── src/
│   ├── main.rs                      # App bootstrapping, CLI args, logger init
│   ├── app.rs                       # App coordinator & dual-window controller
│   ├── state/
│   │   ├── mod.rs                   # AppState definitions
│   │   ├── tools.rs                 # ActiveTool enum (Pen, Highlighter, Arrow, etc.)
│   │   ├── interaction_mode.rs      # Draw, Select, PassThrough
│   │   └── preferences.rs           # TOML/JSON serialization for user settings
│   ├── ui/
│   │   ├── mod.rs                   # UI coordinator
│   │   ├── theme.rs                 # Modern dark glassmorphic design system
│   │   ├── toolbar.rs               # Draggable floating pill toolbar
│   │   ├── tool_options.rs          # Width sliders, opacity, fill toggles
│   │   ├── color_picker.rs          # Color swatch palette + custom RGB/HEX picker
│   │   └── settings_modal.rs        # Keybinding & preference configuration
│   ├── drawing/
│   │   ├── mod.rs
│   │   ├── point.rs                 # Screen point (f32, timestamp, pressure)
│   │   ├── geometry.rs              # Catmull-Rom smoothing, bounding boxes (AABB)
│   │   ├── stroke.rs                # Pen & Highlighter vector strokes
│   │   ├── shapes.rs                # Line, Arrow, Rectangle, Ellipse
│   │   ├── text.rs                  # Editable text blocks & layout
│   │   ├── selection.rs             # 8-point bounding handles, hit testing
│   │   ├── hit_test.rs              # Distance-to-polyline, inside-box tests
│   │   └── renderer.rs              # Egui painter / Tessellation backend
│   ├── document/
│   │   ├── mod.rs                   # Document container (objects, z-index)
│   │   ├── object.rs                # DrawingObject enum (stable UUIDs)
│   │   └── serialization.rs         # Save/Export (JSON vector format & PNG export)
│   ├── history/
│   │   ├── mod.rs
│   │   ├── command.rs               # Trait Command { execute, undo }
│   │   └── undo_redo.rs             # CommandStack with max capacity
│   └── platform/
│       ├── mod.rs                   # Shared PlatformWindow trait
│       ├── windows.rs               # Win32 layered window, pass-through, hotkeys
│       ├── linux_x11.rs             # X11, XFixes, XGrabKey
│       └── linux_wayland.rs         # Wayland layer-shell / portal shortcuts
└── tests/
    ├── geometry_tests.rs            # Spline interpolation, hit testing math
    ├── history_tests.rs             # Undo/redo state integrity
    ├── document_tests.rs            # Serialization/deserialization fidelity
    └── selection_tests.rs           # Bounding box calculation & transformation
```

### 3.1 Vector Primitives & Data Structures

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ObjectId(pub uuid::Uuid);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DrawingObject {
    Stroke(StrokeObject),
    Shape(ShapeObject),
    Text(TextObject),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StrokeObject {
    pub id: ObjectId,
    pub points: Vec<egui::Pos2>,
    pub smoothed_points: Vec<egui::Pos2>, // Cached Catmull-Rom spline points
    pub color: egui::Color32,
    pub width: f32,
    pub is_highlighter: bool,
    pub bounding_box: egui::Rect,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShapeObject {
    pub id: ObjectId,
    pub kind: ShapeKind, // Line, Arrow, Rectangle, Ellipse
    pub start: egui::Pos2,
    pub end: egui::Pos2,
    pub stroke_color: egui::Color32,
    pub stroke_width: f32,
    pub fill_color: Option<egui::Color32>,
    pub bounding_box: egui::Rect,
}
```

### 3.2 High-Fidelity Stroke Smoothing

Raw pointer events from OS windowing systems are discrete and can produce jagged angular lines during fast mouse or stylus movements.

- **ScreenInk Smoothing Pipeline**:
  1. **Sampling & Coalescing**: Gather pointer positions with sub-pixel precision.
  2. **Douglas-Peucker Pre-filtering**: Remove redundant collinear points within a 0.5px epsilon.
  3. **Catmull-Rom Spline Interpolation**: Calculate smooth tangents for every 4 consecutive control points and evaluate cubic Bézier curves for flawless rendering.

### 3.3 Command-Pattern Undo/Redo Engine

```rust
pub trait Command: Send + Sync {
    fn execute(&mut self, doc: &mut Document);
    fn undo(&mut self, doc: &mut Document);
    fn description(&self) -> &'static str;
}

// Commands:
// - AddObjectCommand(DrawingObject)
// - DeleteObjectsCommand(Vec<DrawingObject>)
// - TransformObjectCommand { id, before_state, after_state }
// - ClearCanvasCommand(Vec<DrawingObject>)
```

_Continuous operations (like dragging an object or drawing a stroke) coalesce into a single history entry upon pointer release._

---

## 4. UI/UX Design System: Modern Glassmorphic Floating Toolbar

ScreenInk features a sleek, dark-themed floating toolbar:

- **Palette**: Deep slate background (`#1A1B26` with 92% opacity, blurred background effect where OS supports).
- **Active State Highlights**: Vibrant Electric Cyan (`#00D4FF`) or Violet (`#7C3AED`) indicators with smooth micro-transitions.
- **Hotkeys Displayed on Tooltips**: Tooltips include both command title and physical shortcut badge (e.g. `Pen [P]`, `Select [V]`, `Pass-Through [Ctrl+Shift+A]`).
- **Collapsible / Draggable**: Compact mode collapses into an icon pill or docks to the screen edge.

---

## 5. Phased Roadmap to Production Readiness

| Phase       | Duration   | Focus Area                               | Key Deliverables & Validation Criteria                                                                                                        |
| ----------- | ---------- | ---------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| **Phase 0** | Day 1      | Environment & Toolchain                  | Install Rust 1.80+, install Debian system build dependencies, verify `cargo check` & `winit` build.                                           |
| **Phase 1** | Days 2–3   | Platform Overlay & Input POC             | Implement dual-window architecture; validate borderless transparency + instantaneous click-through toggle on Linux X11 and Windows.           |
| **Phase 2** | Days 4–5   | Vector Engine & Smooth Strokes           | Implement `Point`, `Stroke`, Catmull-Rom interpolation, egui painter renderer, high-performance stroke tessellation.                          |
| **Phase 3** | Days 6–7   | Floating Toolbar UI & Tool State         | Implement draggable floating toolbar, color picker, tool switches, history undo/redo buttons, mode toggling.                                  |
| **Phase 4** | Days 8–9   | Vector Shapes, Text & Excalidraw Editing | Add Lines, Arrows, Rectangles, Ellipses, Text objects; implement AABB hit testing, selection handles, drag/resize.                            |
| **Phase 5** | Days 10–11 | Global Shortcuts & Hardening             | ✅ **Completed**: Global system hotkeys daemon (`Ctrl+Shift+A`, `Ctrl+Shift+H`, `Ctrl+Shift+Delete`), expanded shortcuts (`Alt+D`, `Alt+S`, `[` / `]`, `1`–`6`, `Ctrl+A`), multi-monitor virtual desktop normalization, per-monitor DPI scaling, $O(1)$ stroke AABB caching, and 1,000+ / 5,000+ objects stress test suite. |
| **Phase 6** | Days 12–13 | Packaging & Distribution                 | Debian `.deb` package builder script with `.desktop` file; Windows NSIS/MSI packaging; GitHub Actions CI/CD matrix.                           |

---

## 6. Testing, Quality Assurance & Acceptance Matrix

### Automated Test Matrix

1. **Geometry & Interpolation Tests** (`tests/geometry_tests.rs`):
   - Spline generation generates continuous derivatives without NaN/Inf values.
   - Point-to-segment distance algorithm accurately passes bounding checks within 0.001px error.
2. **History Integrity Tests** (`tests/history_tests.rs`):
   - 100 consecutive actions (draw, move, delete, clear) can be undone and redone with 100% vector state parity.
3. **Serialization Tests** (`tests/document_tests.rs`):
   - Roundtrip JSON vector format preserves all stroke points, UUIDs, colors, and bounding boxes.

### Manual Acceptance Checklist

- [ ] Application starts up in under 500ms.
- [ ] Idle CPU usage is < 0.5% when no mouse movement occurs on canvas.
- [ ] Memory footprint remains under 80MB after 30 minutes of continuous drawing.
- [ ] Enabling Pass-Through Mode allows full mouse interaction with underlying desktop windows (scrolling browser, typing in terminal).
- [ ] Switching between Draw and Pass-Through does not flicker or tear.
- [ ] Text editing correctly captures keypresses without firing drawing hotkeys.
- [ ] Debian `.deb` installs cleanly via `dpkg -i` and adds an icon to GNOME/KDE application menus.
- [ ] Windows binary runs cleanly on Windows 10 and 11 without requiring external runtime dependencies.
