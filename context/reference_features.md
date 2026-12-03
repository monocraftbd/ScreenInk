# Comprehensive Feature Specification & UI Reference: Markury Screen Annotation Suite

> **Source Analysis**: Extracted from reference assets in `/home/jaber/Downloads/gifs` (12 demonstration GIFs + `demo-final.webm`).  
> **Target Application**: ScreenInk (Rust + `egui 0.29` / `eframe 0.29` transparent desktop overlay).  
> **Date of Synthesis**: October 2026.

---

## 1. Executive Summary & Design Philosophy

The reference application demonstrated across the media assets is **Markury** ("Screen annotation made simple", `markury.app`), a professional, ultra-minimalist desktop screen annotation and presentation tool.

### Key Design Pillars Observed

1. **Zero-Clutter Floating Pill**: The toolbar exists as an elegant, rounded dark floating pill (`#1e1e24`) that floats freely above any OS window or full-screen application.
2. **Single-Click Minimization & Stealth**: The circular brand logo on the far left doubles as an instant minimize/expand toggle, reducing the entire toolbar to a tiny floating circular squircle badge when screen space is critical.
3. **Hierarchical Sub-Tool Slots**: Instead of bloating the toolbar with 20+ separate buttons, related tools are clustered under primary slots with subtle dot indicators (Pen/Highlighter/Text, Geometric Shapes, Screenshot types). Selecting a sub-tool updates the parent slot's icon dynamically.
4. **Dynamic Color & Theme Accent System**: The user's active drawing color or selected UI theme color dynamically tints the entire interface—including the logo ring, toolbar glowing outline, active button indicators, and stroke size dots.
5. **Live Ephemeral Guidance**: Beyond static annotations, an auto-decaying Laser Pointer (magic wand) allows presenters to draw glowing attention paths that dissolve over ~1.5 seconds without manual erasure.
6. **Instant Transparent-to-Board Toggling**: A single click or hotkey toggles between transparent desktop pass-through and an opaque whiteboard/blackboard canvas, preserving all vector strokes in place.

---

## 2. Exhaustive Feature Inventory by Source Asset

Below is the verified, frame-by-frame feature breakdown extracted from every individual GIF and the final master video.

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│                                   MARKURY TOOLBAR                                      │
├────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬───────┤
│ Ⓜ  │  ↖   │  ✎•  │  ➔•  │  ⌫   │  •   │  ☵•  │  🪄   │  ↶   │  ↷   │  🗑   │  📷• │  ⚙    │ [2x2] [ ]
├────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴───────┴───────┴───┤
│Logo│Cursor│ Pen  │Shape │Eraser│Width │Board │Laser │ Undo │ Redo │Clear │ Snap │Config│Swatches│Active│
└────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴───────┴───────┴───┘
```

### 2.1 `color.gif` (Color Swatches & Palette Popover)

- **4-Slot Swatch Grid**: A compact 2x2 grid displaying 4 quick-access preset colors.
- **Active Color Display Box**: A larger square/rounded swatch showing the currently active stroke color.
- **Dynamic UI Border Glow**: Selecting any color dynamically updates the subtle glowing accent outline around the entire toolbar and the logo ring.
- **"Pick a Color" Popover Modal**:
  - Triggered by clicking the active color box or double-clicking/long-pressing swatches.
  - Features an intuitive **continuous 360-degree Hue ring wheel**.
  - Central **Saturation / Value (Brightness) square gradient**.
  - Interactive circular drag handles with live preview.
  - Updates the active drawing tool color instantly in real-time.

### 2.2 `cursor.gif` (Pass-Through / Mouse Mode)

- **Mouse Cursor Arrow Icon**: Second tool slot from the left.
- **Pass-Through State Activation**: Highlights the cursor tool with an active accent background.
- **OS Native Event Pass-Through**: All mouse clicks, scrolls, drags, and text selections pass directly through the transparent overlay to the underlying application (e.g. browser, PDF reader, code editor, desktop).
- **Persistent Annotations**: All existing drawn vector shapes and text stay visible and stationary on screen while interacting with underlying windows.
- **Instant Mode Re-entry**: Clicking the toolbar or pressing a shortcut exits pass-through and restores active drawing.

### 2.3 `freehand.gif` (Freehand Pen Tool)

- **Sub-pixel Smooth Freehand**: High-fidelity vector stroke capture with continuous path smoothing and rounded stroke caps.
- **Low-Latency Rendering**: Zero lag during rapid scribbles, diagrams, underlines, and handwriting.
- **Active Tool Dot Indicator**: Active pen tool displays a colored dot badge and border tint.

### 2.4 `highlight.gif` (Highlighter Tool)

- **Sub-tool under Pen Slot**: Accessible via popover menu under the primary drawing tool slot.
- **Semi-Transparent Alpha Blending**: Highlighter strokes maintain 35%–45% opacity so underlying document text, diagrams, and code remain fully legible.
- **Wide Default Geometry**: Generates thicker rectangular/flat strokes optimized for highlighting text lines and paragraphs.
- **Dynamic History Stack**: Drawing a highlight immediately enables the Undo button (`↶`) on the toolbar.

### 2.5 `laser.gif` (Ephemeral Laser Pointer)

- **Magic Wand Tool Icon** (`MDI: auto_awesome`): Dedicated toolbar slot.
- **Auto-Decaying Ephemeral Trail**:
  - Draws glowing, vibrant trails that follow presenter cursor movement.
  - Trail automatically dissolves and fades from tail to tip over ~1.5–2.0 seconds without creating permanent canvas objects.
- **No Manual Cleanup**: Designed for live lectures, webinars, and screen shares to direct viewer gaze without leaving residual ink.

### 2.6 `screenshot.gif` (Screen Capture & Region Snapping)

- **Camera Slot Sub-menu**:
  - `Screenshot (Full)`: Instantly captures the entire screen with annotations.
  - `Screenshot (Region)`: Activates interactive marquee capture.
- **Region Capture Workflow**:
  - Screen freezes and dims with a translucent dark scrim overlay.
  - Cursor switches to a precision crosshair.
  - **Live Pixel Dimension Tooltip**: Displays real-time dimensions (`Width x Height`, e.g. `367 x 206`) right adjacent to the crosshair cursor while dragging.
  - Selected region is unmasked in full screen brightness.
  - **Zero-Friction Commit**: Releasing the mouse button immediately copies the cropped region to the clipboard (or writes to designated folder based on preferences) and restores drawing mode.

### 2.7 `shape.gif` (Geometric Shapes Engine)

- **Shape Slot Popover Menu**:
  - `/ Line`: Straight line between start and end drag points.
  - `▢ Rectangle`: Rounded or sharp rectangular bounding boxes.
  - `○ Circle`: Perfect constrained 1:1 circular shapes.
  - `⬭ Ellipse`: Arbitrary aspect-ratio oval shapes.
  - `➔ Arrow`: Directional indicator with sharp, mathematically scaled arrowhead triangles.
- **Dynamic Parent Slot Icon**: Selecting a shape from the popover replaces the icon in the toolbar slot with the selected shape icon (e.g. becomes an Arrow or Rectangle).
- **Interactive Drag Preview**: Live vector preview updates continuously during drag.

### 2.8 `shortcuts.gif` (Settings Modal & Hotkey Recorder)

- **Glassmorphic Settings Window (`⚙ Settings`)**:
  - Draggable, dark-themed floating dialog with close button (`✕`).
- **Tab Navigation**:
  - `General`: Screenshot storage destination (`Clipboard` vs `Folder`), startup, and behavioral toggles.
  - `License`: Pro license validation.
  - `Appearance`: Visual theme settings.
  - `Tools`: Tool defaults and behavior.
  - `Colors`: Palette configuration.
  - `Shortcuts`: Global hotkey assignment.
- **Interactive Shortcut Recorder**:
  - Each action row displays a "Record" button.
  - Clicking "Record" transitions to "Press keys..." active listening state.
  - Captures any modifier + key combo (e.g. `Cmd+W` / `Alt+W`, `Ctrl+Shift+D`).
  - Renders shortcut as a yellow/accent pill badge with an `✕` button to unbind.
  - Configurable actions: Whiteboard, Laser Pointer, Undo, Redo, Clear All, Pen, Shapes, etc.

### 2.9 `text.gif` (Vector Text Annotation)

- **Text Sub-tool (`T` icon)**: Grouped under the drawing tools.
- **On-Canvas Click-to-Type**: Clicking anywhere spawns an inline text edit box with blinking caret.
- **Vector Typography**: Renders text using crisp anti-aliased font rendering in the current active color.
- **Commit & Selection**: Clicking away or pressing Enter commits the text to the canvas as a vector object.

### 2.10 `toolbar.gif` (Floating Dock & Orientation Management)

- **Universal Floating Dock**: Draggable anywhere on screen by grabbing toolbar empty margins.
- **Expand/Collapse Brand Toggle**:
  - Far-left circular logo button.
  - Clicking collapses the entire multi-button toolbar into a single floating circular button (`~44px`).
  - Clicking the circle smoothly expands back to the full toolbar.
- **Appearance Tab Customization**:
  - Theme Mode: `Light` | `Dark` | `Auto`.
  - **7 Theme Accent Colors**: Lime Green, Purple, Cyan, Yellow, Pink/Red, Orange, Slate Gray.
  - **Toolbar Orientation Control**: Segmented switch between `Horizontal` (top/bottom pill) and `Vertical` (left/right side dock).
- **Sub-tool Dots**: Visual indicator dots on top-right of slot buttons signify expandable menus.

### 2.11 `undo_redo.gif` (History Stack & Stroke Width)

- **Linear Undo / Redo**:
  - `↶ Undo` and `↷ Redo` buttons.
  - Dynamic opacity/enable state (dimmed when stack is empty).
  - Rolls back strokes, shapes, text commits, and clears.
- **Stroke Width Selector Slot**:
  - Visual circle/dot showing current stroke thickness.
  - Clicking cycles or toggles stroke widths (thin, medium, thick).

### 2.12 `whiteboard.gif` (Whiteboard / Canvas Mode)

- **Easel / Presentation Screen Slot**: Icon representing a projector screen or whiteboard.
- **Opaque Backdrop Toggle**:
  - Toggles between transparent desktop overlay and solid opaque whiteboard canvas (white or blackboard dark).
  - Existing annotations remain perfectly intact and rendered on top.
  - Great for impromptu explanations, slide transitions, or blank diagramming.

### 2.13 `demo-final.webm` (Master End-to-End Workflow)

- **Vertical Toolbar In Action**: The toolbar docks gracefully along the left screen border in vertical orientation during presentations.
- **Mouse Wheel Tool Group Cycling**: Preference option allowing the mouse wheel to scroll/cycle through freehand, shapes, and stroke widths without opening sub-menus.
- **Cursor Highlight / Spotlight**: Settings preference to display a pulsing or glowing ring around the OS mouse cursor for high visibility during webinars.
- **Remember Content After Exit**: Preference to persist drawings across app restarts.
- **Start on System Login**: Autostart daemon capability.

---

## 3. ScreenInk Architecture Gap Analysis

A direct comparison of current ScreenInk capabilities against the Markury reference specification:

| Feature Area                 | Markury Reference Feature                                                      | ScreenInk Status | Implementation Gap / Action Needed                                                                         |
| :--------------------------- | :----------------------------------------------------------------------------- | :--------------: | :--------------------------------------------------------------------------------------------------------- |
| **Toolbar Style**            | Floating rounded pill (`#1e1e24`) with accent outline                          |    ✅ Partial    | Need to polish pill border radius, outer accent glow, and compact layout.                                  |
| **Toolbar Minimization**     | Far-left circular logo minimizes to single floating circle                     |    ❌ Missing    | Add `minimized: bool` state; render single circular button when collapsed.                                 |
| **Toolbar Orientation**      | Horizontal & Vertical segmented toggle                                         |    ❌ Missing    | Implement orientation enum (`Horizontal`, `Vertical`) in toolbar renderer.                                 |
| **Sub-Tool Slots**           | Dropdown/popover for Pen (Pen/Highlighter/Text), Shapes (5 shapes), Screenshot |    ❌ Missing    | Group tools into popovers with top-right indicator dots; update parent slot icon on selection.             |
| **Laser Pointer**            | Ephemeral magic wand trail with ~1.5s exponential dissolve                     |    ❌ Missing    | Add `LaserTrail` struct with timestamped points and alpha fade animation loop.                             |
| **Screenshot Subsystem**     | Full & Region snip, dimension tooltip, auto-copy to clipboard                  |    ❌ Missing    | Implement region crop marquee with crosshair, pixel dimension tooltip, and clipboard output.               |
| **Whiteboard / Blackboard**  | Instant background toggle (transparent -> solid white/black)                   |    ❌ Missing    | Add `CanvasMode` enum (`Desktop`, `Whiteboard`, `Blackboard`) rendering solid background under vector doc. |
| **Color Picker Popover**     | 2x2 grid + active box + 360° Hue ring & SV square picker                       |    ⚠️ Partial    | Upgrade palette from flat list to 2x2 grid + popover Hue/SV color wheel modal.                             |
| **Settings Window**          | Multi-tab modal (General, Appearance, Shortcuts recorder)                      |    ❌ Missing    | Implement glassmorphic Settings modal with tab bar and interactive shortcut recorder.                      |
| **Mouse Wheel Tool Cycling** | Scroll wheel cycles tools / widths                                             |    ❌ Missing    | Listen to mouse wheel events when hovering toolbar slots.                                                  |
| **Cursor Highlight**         | Pulsing glow ring around mouse cursor                                          |    ❌ Missing    | Add cursor highlight overlay effect for presentation mode.                                                 |
| **Global Hotkey Daemon**     | X11/Windows global key grabs with configurable bindings                        |  ✅ Implemented  | Phase 5 hotkey daemon is in place; need to connect to settings remapping UI.                               |
| **Material Icons**           | Iconography replacing text labels                                              |  🔄 In Progress  | Upgraded to `egui 0.29` + `egui_material_icons 0.1.0`. Ready for toolbar integration.                      |

---

## 4. Phase-by-Phase Roadmap for ScreenInk Parity

```mermaid
flowchart TD
    A["Phase 5.1: Material Icons & Toolbar Redesign"] --> B["Phase 5.2: Sub-Tool Popovers & Parent Slot Morphing"]
    B --> C["Phase 5.3: Laser Pointer & Whiteboard Modes"]
    C --> D["Phase 5.4: Screenshot Snip & Marquee Dimension HUD"]
    D --> E["Phase 5.5: Color Popover (Hue Ring + SV Square)"]
    E --> F["Phase 5.6: Glassmorphic Settings Modal & Hotkey Recorder"]
```

### Phase 5.1: Material Icons & Pill Toolbar Redesign

1. Replace all text buttons in `src/ui/toolbar.rs` with `egui_material_icons` (`icons::ICON_DRAW`, `icons::ICON_SHAPE_LINE`, `icons::ICON_CONTENT_CUT`, `icons::ICON_SETTINGS`, etc.).
2. Add minimize/expand toggle on the brand logo button (collapses toolbar into a single floating circular button).
3. Support both `Horizontal` and `Vertical` toolbar layouts.

### Phase 5.2: Sub-Tool Popover System

1. Implement popover menus for primary slots:
   - Slot 1: Freehand Pen, Highlighter, Text.
   - Slot 2: Line, Rectangle, Circle, Ellipse, Arrow.
   - Slot 3: Stroke Widths (thin, medium, thick).
   - Slot 4: Screenshot (Full, Region).
2. Render top-right dot indicator on slots with sub-tools.
3. Automatically update slot icon to match active sub-tool.

### Phase 5.3: Laser Pointer & Whiteboard Modes

1. Implement `LaserTrail` with timestamped points and exponential decay (~1.5s lifespan).
2. Continuous frame repaints while laser trail points exist (`ctx.request_repaint()`).
3. Implement `CanvasMode::Desktop`, `CanvasMode::Whiteboard` (`#ffffff`), and `CanvasMode::Blackboard` (`#18181c`) rendering behind all vector objects.

### Phase 5.4: Screenshot & Marquee Region Snip

1. On screenshot region selection: screen freezes and darkens.
2. Crosshair cursor with live pixel dimensions tooltip (`{w} x {h}`).
3. Capture selected region via `arboard` / image crate and write directly to system clipboard.

### Phase 5.5: Color System & HSV Color Wheel

1. Reorganize color UI into 2x2 swatch grid + active swatch box.
2. Implement "Pick a Color" modal popover with Hue circle ring and Saturation/Value gradient square.
3. Tint toolbar borders and logo ring with current active/theme color.

### Phase 5.6: Settings Modal & In-App Shortcut Recorder

1. Glassmorphic Settings window with tabs: `General`, `Appearance`, `Shortcuts`.
2. Interactive key listener ("Press keys...") to rebind hotkeys in runtime.
3. Persistent settings saved to disk via `serde_json`.
