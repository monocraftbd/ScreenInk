# ScreenInk: Lightweight Cross-Platform Screen Annotation

## 1. Project Overview

**Project name:** ScreenInk (working title)

**Goal:** Build a lightweight, smooth, native desktop screen annotation application for Windows and Linux using Rust.

The application should combine the simplicity of Epic Pen with the editable vector-object experience of Excalidraw.

Users must be able to draw over any application, switch tools using hotkeys, create editable shapes and text, and return to normal desktop interaction without closing the application.

### Core Principles

- Lightweight with low idle CPU usage.
- Smooth, responsive drawing.
- Clean, minimal, professional interface.
- Editable vector annotations rather than flattened screenshots.
- Native desktop integration.
- Reliable mouse pass-through and cursor switching.
- Shared application logic across Windows and Linux.
- Platform-specific implementations where required.

## 2. Target Platforms

### Windows

- Windows 10 and Windows 11, subject to API and framework compatibility testing.
- Transparent, borderless, always-on-top overlay.
- Global keyboard shortcuts.
- Native cursor integration.
- Multi-monitor and DPI support.
- Reliable input capture and click-through behavior.

### Linux

- X11 support for the first complete Linux implementation.
- Wayland support as a separate engineering milestone.
- Compatibility testing across selected desktop environments.
- Native global shortcuts where supported.
- Multi-monitor and scaling support.
- Documented limitations where compositor restrictions prevent specific functionality.

**Important:** Do not assume that Wayland provides the same global input, cursor, or overlay capabilities as X11. Validate each capability independently.

## 3. Technology Stack

| Component | Technology | Responsibility |
|---|---|---|
| Programming language | Rust | Application and drawing logic |
| GUI | egui / eframe | Toolbar, settings, menus, selection controls |
| Window integration | winit and native platform APIs | Overlay windows and input routing |
| Rendering | egui painter initially; evaluate wgpu if needed | Drawing and visual updates |
| Serialization | serde | Preferences and document data |
| Settings format | TOML or JSON | Persistent user preferences |
| Error handling | anyhow / thiserror | Application and platform errors |
| Logging | tracing | Diagnostics and performance profiling |
| Packaging | Platform-specific build tools | Windows and Linux distribution |

Pin compatible dependency versions in `Cargo.toml` and verify the supported APIs before implementing platform-specific features.

## 4. Functional Requirements

### 4.1 Floating Toolbar

Implement a compact floating toolbar inspired by Epic Pen.

Required tools:

- Pen
- Highlighter
- Eraser
- Selection
- Text
- Arrow
- Line
- Rectangle
- Ellipse
- Color picker
- Stroke width
- Undo
- Redo
- Clear annotations
- Hide/show annotations
- Settings

Toolbar requirements:

- Always-on-top behavior where supported.
- Draggable positioning.
- Compact and expanded modes.
- Tooltips displaying names and shortcuts.
- Clear active-tool indication.
- Contextual options for the active tool.
- Configurable appearance and default position.
- Toolbar interaction must remain possible while the annotation overlay is active.

### 4.2 Drawing Over Any Application

Implement a transparent annotation surface that can appear above ordinary desktop applications.

Requirements:

- Transparent background.
- Borderless window.
- Always-on-top behavior.
- Smooth pointer tracking.
- Pen strokes with configurable colors and widths.
- Semi-transparent highlighter strokes.
- Eraser functionality.
- Annotation visibility toggle.
- Separate annotation and normal-interaction modes.
- Multiple-monitor support.
- Correct handling of display scaling.

The overlay must not unintentionally intercept input when users need to interact with applications underneath it.

### 4.3 Cursor and Interaction Modes

Implement three explicit interaction modes.

**Draw mode**

- Display a pen cursor.
- Capture pointer movement for annotation.
- Create strokes or shapes using the active tool.
- Prevent accidental interaction with underlying applications while drawing.

**Select mode**

- Display a normal pointer.
- Select existing annotation objects.
- Move and transform objects.
- Show selection handles and contextual controls.

**Pass-through mode**

- Allow normal pointer interaction with underlying applications.
- Preserve existing annotations.
- Keep the toolbar accessible through a separate interactive window or appropriate input-routing mechanism.

Provide a clear keyboard shortcut for switching modes.

### 4.4 Pen

- Smooth freehand drawing.
- Configurable color.
- Configurable stroke width.
- Undo and redo.
- Independent selection and editing.
- Efficient storage of stroke points.
- Optional pressure sensitivity in a future release.

### 4.5 Highlighter

- Configurable color and width.
- Semi-transparent strokes.
- Smooth continuous drawing.
- Adjustable opacity.
- Independent object selection.
- Correct blending over existing screen content.

### 4.6 Eraser

Implement object-aware erasing initially.

- Clicking an object selects it for deletion or removes it according to the active eraser behavior.
- Dragging over objects removes intersecting objects.
- Undo restores deleted objects.

Consider partial stroke erasing in a later milestone. Partial erasing requires splitting strokes or maintaining editable masks.

### 4.7 Shapes and Arrows

Support:

- Straight lines.
- Arrows.
- Rectangles.
- Ellipses.

Each shape should support:

- Configurable stroke color.
- Stroke width.
- Opacity.
- Optional fill color.
- Selection.
- Movement.
- Resizing.
- Deletion.
- Undo and redo.

Use geometric representations for shapes rather than rasterizing them.

### 4.8 Text

- Create text annotations by clicking the screen.
- Edit existing text.
- Change font size.
- Change text color.
- Move and resize the text box.
- Select and delete text objects.
- Support keyboard input without accidentally drawing strokes.

### 4.9 Selection and Object Editing

Implement an editing experience similar to Excalidraw.

Required functionality:

- Select individual objects.
- Show bounding boxes and handles.
- Move objects.
- Resize objects.
- Change object colors and styles.
- Delete objects.
- Duplicate objects.
- Select objects using a selection rectangle.
- Maintain object identity during editing.
- Undo and redo transformations.

Multi-selection, grouping, and rotation can follow the initial selection implementation.

### 4.10 Color Picker

- Preset color palette.
- Custom color selection.
- Hexadecimal color input.
- Recent colors.
- Separate defaults for pen and highlighter.
- Persistent preferred colors.

### 4.11 Keyboard Shortcuts

Proposed defaults:

| Action | Shortcut |
|---|---|
| Toggle annotation mode | Ctrl + Shift + A |
| Pen | P |
| Highlighter | H |
| Eraser | E |
| Selection | V |
| Text | T |
| Arrow | A |
| Rectangle | R |
| Ellipse | O |
| Undo | Ctrl + Z |
| Redo | Ctrl + Y |
| Hide/show annotations | Ctrl + Shift + H |
| Clear annotations | Ctrl + Shift + Delete |

These are proposed defaults, not reserved system shortcuts. Detect conflicts where possible, allow customization, and confirm destructive actions.

Separate global shortcuts from shortcuts handled only while the application is focused.

## 5. Architecture

Organize the codebase into independent modules.

```text
screenink/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── PROJECT_PLAN.md
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── state/
│   │   ├── mod.rs
│   │   ├── tools.rs
│   │   ├── interaction_mode.rs
│   │   └── preferences.rs
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── toolbar.rs
│   │   ├── tool_options.rs
│   │   ├── color_picker.rs
│   │   └── settings.rs
│   ├── drawing/
│   │   ├── mod.rs
│   │   ├── geometry.rs
│   │   ├── stroke.rs
│   │   ├── shapes.rs
│   │   ├── text.rs
│   │   ├── selection.rs
│   │   ├── hit_test.rs
│   │   └── renderer.rs
│   ├── document/
│   │   ├── mod.rs
│   │   ├── objects.rs
│   │   └── serialization.rs
│   ├── history/
│   │   ├── mod.rs
│   │   └── undo_redo.rs
│   └── platform/
│       ├── mod.rs
│       ├── windows.rs
│       ├── linux_x11.rs
│       └── linux_wayland.rs
└── tests/
    ├── drawing_tests.rs
    ├── selection_tests.rs
    └── history_tests.rs
```

Keep the drawing engine independent of operating-system APIs. Platform modules should expose a shared interface for supported overlay, cursor, shortcut, and input-routing operations.

Do not create empty modules for every feature immediately. Add modules incrementally as implementation begins.

## 6. Drawing Object Model

Store annotations as editable objects rather than a single bitmap.

Example starting point:

```rust
#[derive(Clone, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug)]
pub struct Stroke {
    pub points: Vec<Point>,
    pub color: Color,
    pub width: f32,
    pub opacity: f32,
    pub kind: StrokeKind,
}

#[derive(Clone, Debug)]
pub enum StrokeKind {
    Pen,
    Highlighter,
}

#[derive(Clone, Debug)]
pub enum ShapeKind {
    Line,
    Arrow,
    Rectangle,
    Ellipse,
}

#[derive(Clone, Debug)]
pub enum DrawingObject {
    Stroke(Stroke),
    Shape(Shape),
    Text(TextObject),
}
```

`Color`, `Shape`, and `TextObject` are application-defined types to implement.

Extend the model with:

- Stable object IDs.
- Z-order.
- Bounding boxes.
- Selection state.
- Shape geometry.
- Text content and formatting.
- Fill and stroke properties.
- Rotation where supported.
- Serialization support.

Avoid coupling persisted document objects to temporary UI state.

## 7. Rendering and Performance

Start with the simplest rendering implementation that meets responsiveness requirements.

Requirements:

- Event-driven rendering where possible.
- Efficient pointer event processing.
- Smooth interpolation between pointer samples.
- Avoid unnecessary full-scene reconstruction.
- Cache derived geometry where beneficial.
- Keep hit-testing independent of rendering.
- Separate input sampling from rendering where appropriate.
- Avoid busy loops while idle.
- Profile before introducing complex optimizations.

Evaluate a custom GPU rendering layer only when profiling demonstrates that the initial implementation cannot meet the performance targets.

### Initial Performance Targets

| Metric | Target |
|---|---|
| Drawing responsiveness | Aim for under 16 ms at 60 Hz |
| Frame rate | Stable 60 FPS on target hardware |
| Idle CPU | Near-zero sustained CPU usage |
| Startup | Aim for under 1 second |
| Memory | Aim for under 100 MB for a basic session |
| Input switching | Reliable and immediate |
| Object editing | Responsive with hundreds of annotations |

Measure these targets in optimized builds. Define test hardware, workloads, and measurement procedures before treating a target as achieved.

## 8. Undo and Redo

Implement a command-based history system.

Support commands for:

- Creating an object.
- Deleting an object.
- Moving an object.
- Resizing an object.
- Changing object styles.
- Editing text.
- Clearing annotations.

Each command must support undo and redo without losing object identity or ordering.

Group continuous pointer movements into one logical history entry. A single drag operation should not create hundreds of individual undo steps.

## 9. Platform Integration

### Windows

Investigate and implement native APIs for:

- Layered transparent windows.
- Topmost window behavior.
- Mouse input routing.
- Custom cursors.
- Global keyboard shortcuts.
- Monitor enumeration.
- DPI awareness.

Test behavior over applications running with different privilege levels.

### Linux X11

Implement and test:

- Transparent overlay windows.
- Window stacking.
- Input capture and pass-through.
- Global shortcut registration.
- Cursor changes.
- Multi-monitor coordinates.
- Desktop-environment compatibility.

### Linux Wayland

Treat Wayland as a distinct backend.

Investigate:

- Compositor-supported overlay mechanisms.
- Layer-shell protocols where supported.
- Desktop portal capabilities.
- Global shortcut portals.
- Input restrictions.
- Cursor and surface limitations.

Maintain a feature compatibility matrix. Do not claim full Wayland support until the required interactions work on the targeted compositors.

## 10. Development Roadmap

### Phase 1: Technical Proof of Concept

**Goal:** Prove overlay and input behavior before implementing the full application.

Tasks:

- Create a Rust desktop application.
- Open a transparent, borderless window.
- Keep the window above ordinary applications.
- Draw a simple pointer-following stroke.
- Test mouse capture and click-through.
- Change cursor styles.
- Register one global hotkey.
- Test Windows and Linux X11.
- Run a small Wayland feasibility test.

**Acceptance criteria:**

- Drawing works over another application.
- Pass-through restores normal mouse interaction.
- The toolbar or an equivalent control can switch modes.
- The implementation does not require restarting to change modes.

### Phase 2: Drawing MVP

**Goal:** Deliver a useful annotation utility.

Tasks:

- Build the floating toolbar.
- Implement pen and highlighter.
- Implement eraser.
- Add color and stroke-width controls.
- Add undo and redo.
- Implement hide/show annotations.
- Add configurable shortcuts.
- Save user preferences.

**Acceptance criteria:**

- All primary drawing tools work reliably.
- Drawing remains smooth under ordinary use.
- The user can switch to normal desktop interaction without losing annotations.

### Phase 3: Vector Objects

**Goal:** Introduce editable annotations.

Tasks:

- Implement object IDs and document storage.
- Add lines, arrows, rectangles, and ellipses.
- Add editable text.
- Implement hit-testing.
- Implement selection handles.
- Add movement, resizing, recoloring, and deletion.
- Integrate editing with undo and redo.

**Acceptance criteria:**

- Every annotation can be selected independently.
- Edits do not flatten or destroy unrelated objects.
- Undo and redo restore the correct object state.

### Phase 4: Polish and Reliability

**Goal:** Make the app suitable for daily use.

Tasks:

- Improve stroke interpolation.
- Optimize rendering and hit-testing.
- Test multi-monitor setups.
- Handle display changes and suspend/resume.
- Refine toolbar design.
- Improve keyboard focus behavior.
- Add robust error reporting.
- Test long sessions and large annotation counts.

**Acceptance criteria:**

- No major input-routing or cursor-state failures.
- Performance targets are measured on reference hardware.
- Annotations remain consistent through mode changes and monitor transitions.

### Phase 5: Distribution

**Goal:** Prepare a public release.

Tasks:

- Create Windows installers and portable builds.
- Package Linux builds.
- Test clean installations.
- Document supported desktop environments.
- Provide a shortcut reference.
- Add crash diagnostics and a bug-reporting workflow.
- Test upgrades and uninstall behavior.

**Acceptance criteria:**

- Users can install and launch the application without a development environment.
- Platform limitations are documented.
- Basic workflows pass the release test suite.

## 11. Testing Strategy

### Functional Tests

- Pen and highlighter rendering.
- Shape creation.
- Text editing.
- Object selection.
- Object transformations.
- Eraser behavior.
- Undo and redo.
- Shortcut registration.
- Color persistence.
- Annotation visibility.

### Integration Tests

- Overlay above browsers and office applications.
- Input pass-through.
- Cursor changes.
- Multiple monitors.
- Mixed display scaling.
- Application focus changes.
- Window movement and resizing.
- Display reconnects.

### Platform Tests

Test Windows, Linux X11, and each supported Wayland desktop environment separately.

### Performance Tests

Measure:

- Startup time.
- Idle CPU and memory.
- Drawing latency.
- Frame pacing.
- Memory growth during long sessions.
- Hit-testing with large numbers of objects.

## 12. Scope Exclusions for the First Release

Do not implement these until the core application is reliable:

- Cloud synchronization.
- Collaboration.
- Accounts and authentication.
- Infinite canvas.
- Full diagram editor.
- Screenshot-based document editing.
- Plugin system.
- Advanced stylus pressure features.
- Extensive animation.
- Complex grouping and transformation workflows.

Focus on the screen annotation experience first.

## 13. Immediate Development Checklist

Start with these tasks in order:

- [ ] Install Rust and verify the toolchain.
- [ ] Create the Cargo project.
- [ ] Build and launch a minimal egui desktop application.
- [ ] Create a transparent overlay prototype.
- [ ] Verify always-on-top behavior.
- [ ] Draw a smooth stroke.
- [ ] Implement draw and pass-through modes.
- [ ] Add a global hotkey.
- [ ] Verify cursor switching.
- [ ] Test Windows and Linux X11.
- [ ] Evaluate Wayland constraints.
- [ ] Only then begin implementing the complete toolbar and object model.

## 14. Definition of Done

The first public release is ready when users can:

1. Launch the application quickly.
2. Activate annotation mode with a shortcut.
3. Draw and highlight over other applications.
4. Create arrows, shapes, and text.
5. Select and edit individual annotations.
6. Undo and redo their changes.
7. Switch tools without unpredictable input behavior.
8. Return to normal desktop interaction without losing annotations.
9. Use the application reliably on supported Windows and Linux environments.
10. Install and uninstall the application without manual development setup.

**Development priority:** Validate the overlay, input routing, and global shortcuts first. Build the editable drawing engine second. Polish the interface and packaging only after those foundations work reliably.
