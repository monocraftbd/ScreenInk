# ScreenInk

<p align="center">
  <img src="assets/logo_card_preview.png" width="132" alt="ScreenInk logo" />
</p>

<h3 align="center">Turn your entire desktop into an editable canvas.</h3>

<p align="center">
  ScreenInk is a lightweight, always-on-top screen annotation overlay for <b>Windows</b>, <b>Linux</b>, and <b>macOS</b>, built in Rust with <a href="https://github.com/emilk/egui">egui</a>/<a href="https://github.com/emilk/egui/tree/master/crates/eframe">eframe</a>.
</p>

<p align="center">
  <a href="https://github.com/monocraftbd/ScreenInk/actions/workflows/build.yml"><img src="https://github.com/monocraftbd/ScreenInk/actions/workflows/build.yml/badge.svg?branch=main" alt="Build status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4CD964.svg" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/rust-stable-orange.svg?logo=rust" alt="Rust stable" />
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-blue.svg" alt="Platforms" />
</p>

---

## Overview

Draw directly over slides, IDEs, browsers, documentation, or video calls without switching applications. ScreenInk combines the zero-friction overlay workflow of tools like Epic Pen with an editable vector canvas in the spirit of Excalidraw: every stroke, shape, and label stays a real object you can select, move, resize, undo, and save.

Press **Space** at any time to enter **pass-through mode** so clicks and keyboard input reach the application underneath the overlay. Press it again (or click the collapsed logo badge) to resume drawing.

> **Project status:** early development (`0.1.x`). Features and file formats may still change. Windows and Linux (X11) are the primary targets; macOS support is functional but experimental.

## Features

- **True desktop overlay** — transparent, borderless, always-on-top window covering the full virtual desktop.
- **Editable vector annotations** — Catmull-Rom smoothed freehand strokes, highlighter, lines, arrows, rectangles, ellipses, and text. Nothing is flattened into a bitmap.
- **Select, move, and resize** — marquee selection, drag-to-move, eight resize handles, multi-select, and delete.
- **Command-based undo/redo** — each stroke or drag is coalesced into a single history step.
- **Laser pointer** — an ephemeral trail that fades after 1.8 seconds, ideal for live presentations.
- **Three interaction modes** — Draw, Select, and Pass-Through, switchable with a single key.
- **Canvas modes** — transparent desktop overlay, opaque whiteboard, or blackboard, each with configurable colors and a dozen background patterns.
- **Floating toolbar** — horizontal or vertical layout, collapse-to-badge, adjustable opacity, glass blur, corner rounding, and a custom accent color.
- **Screenshot tools** — full-screen and drag-to-select region capture, copied to the clipboard or saved as PNG (Linux/X11).
- **System tray** — Show/Hide, Clear, Settings, and Quit from the tray on Windows and Linux.
- **Global hotkeys** — system-wide shortcuts on Windows and X11, even while another application is focused.
- **Multi-monitor aware** — queries the virtual desktop geometry and initializes per-monitor DPI awareness on Windows.
- **Persistent** — settings and annotations are stored as readable JSON.

### Tools

| Tool | Shortcut | Description |
| --- | :---: | --- |
| Pen | `P` | Smooth, pressure-free vector ink |
| Highlighter | `H` | Semi-transparent broad strokes |
| Eraser | `E` | Removes whole objects on contact |
| Line | `L` | Straight line segment |
| Arrow | `A` | Line with arrowhead |
| Rectangle | `R` | Rectangular shape |
| Ellipse | `C` | Circle/ellipse shape |
| Text | `T` | Editable text label |
| Laser | `K` | Fading presentation pointer |
| Select | `V` | Marquee select, move, resize |

Six quick colors are available on `1`–`6`, plus a full color picker in the toolbar. Stroke width ranges from 1 to 48 px and can be adjusted with `[` and `]`.

## Platform support

| Capability | Windows | Linux (X11) | macOS |
| --- | :---: | :---: | :---: |
| Build & run | ✅ | ✅ | ✅ |
| Transparent always-on-top overlay | ✅ | ✅ | ✅ |
| Draw / select / pass-through | ✅ | ✅ | ✅ |
| Global hotkeys | ✅ | ✅ | ❌ |
| System tray | ✅ | ✅ | ❌ |
| Native screen capture | 🚧 | ✅ | 🚧 |
| Native backdrop blur | ✅ | ❌ | ❌ |
| Per-monitor DPI awareness | ✅ | — | — |

- Linux runs through X11 or XWayland today; native Wayland support is on the roadmap.
- On macOS, global hotkeys, the tray icon, and native screen capture are not implemented yet.
- Native screen capture currently exists for X11 only. On other platforms the capture flow returns a placeholder image, so use your OS screenshot tool if you need a real capture.

## Installation

### Prebuilt binaries

Download the archive for your platform from the [Releases](https://github.com/monocraftbd/ScreenInk/releases) page:

| Platform | Asset |
| --- | --- |
| Linux x86_64 | `screenink-linux-x86_64.tar.gz` |
| Windows x86_64 | `screenink-windows-x86_64.zip` |
| macOS (Apple Silicon + Intel) | `screenink-macos-universal.tar.gz` |

```bash
# Linux / macOS
tar -xzf screenink-*.tar.gz
chmod +x screenink
./screenink
```

```powershell
# Windows
Expand-Archive screenink-windows-x86_64.zip -DestinationPath .
.\screenink.exe
```

The binaries are not code-signed yet. On macOS, clear the download quarantine flag if Gatekeeper blocks the app:

```bash
xattr -dr com.apple.quarantine screenink
```

### Build from source

Requirements: [Rust](https://rustup.rs) stable and a platform toolchain.

```bash
git clone https://github.com/monocraftbd/ScreenInk.git
cd ScreenInk
cargo run --release
```

The binary is written to `target/release/screenink` (`screenink.exe` on Windows).

#### Linux

Install the development headers used by the windowing and rendering stack (Debian/Ubuntu):

```bash
sudo apt update
sudo apt install -y build-essential pkg-config \
  libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libgl1-mesa-dev
```

Equivalent X11, Wayland, xkbcommon, and OpenGL development packages are required on other distributions.

#### Windows

Install Rust with the `x86_64-pc-windows-msvc` toolchain and the **Desktop development with C++** workload from Visual Studio Build Tools.

#### macOS

Install the Xcode command-line tools, then Rust stable:

```bash
xcode-select --install
```

## Usage

1. Launch ScreenInk. The transparent overlay and floating toolbar appear above your desktop.
2. Pick a tool from the toolbar or press its shortcut, then draw anywhere on screen.
3. Press **Space** to toggle pass-through mode; the toolbar collapses so you can interact with the desktop normally. Click the logo badge to resume.
4. Use the toolbar buttons to switch between Desktop, Whiteboard, and Blackboard canvases.
5. Press **Ctrl+S** to save annotations to `screenink_annotations.json`, or use the folder button to load them again.
6. Press **Esc** to exit, or enable *Close to tray* in Settings to keep ScreenInk running in the background.

### In-app shortcuts

| Action | Shortcut |
| --- | --- |
| Toggle pass-through | `Space` |
| Draw mode (pen) | `Alt+D` |
| Select mode | `Alt+S` / `V` |
| Pen / Highlighter / Eraser | `P` / `H` / `E` |
| Line / Arrow / Rectangle / Ellipse | `L` / `A` / `R` / `C` |
| Text / Laser | `T` / `K` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` |
| Select all (Select mode) | `Ctrl+A` |
| Delete selection | `Delete` / `Backspace` |
| Stroke width down / up | `[` / `]` |
| Quick colors | `1` – `6` |
| Desktop / Whiteboard / Blackboard | `Ctrl+Shift+D` / `Ctrl+Shift+W` / `Ctrl+Shift+B` |
| Save annotations | `Ctrl+S` |
| Full-screen screenshot | `F10` |
| Region screenshot | `Ctrl+Shift+4` or `Ctrl+Shift+S` |
| Quit | `Esc` |

### Global hotkeys

Registered system-wide on Windows and X11:

| Action | Shortcut |
| --- | --- |
| Toggle draw / pass-through | `Ctrl+Shift+A` |
| Switch to Draw mode | `Ctrl+Shift+D` |
| Switch to Select mode | `Ctrl+Shift+S` |
| Show / hide annotations | `Ctrl+Shift+H` |
| Clear all annotations | `Ctrl+Shift+Delete` |

## Configuration and data

| Data | Location |
| --- | --- |
| Settings | `~/.config/screenink/settings.json` (Windows: `%USERPROFILE%\.config\screenink\settings.json`) |
| Settings fallback | `./screenink_settings.json` if the home directory is unavailable |
| Annotations | `./screenink_annotations.json` (working directory) |
| Screenshots | Clipboard by default, or a folder configured in Settings |

Settings include the accent color, toolbar layout/opacity/blur, canvas colors and patterns, screenshot destination, close-to-tray behavior, and the shortcut map. Delete the settings file to restore defaults.

## Architecture

```
src/
├── main.rs          # Entry point, viewport and icon setup
├── app.rs           # Application state, input routing, rendering
├── document/        # Vector document model and JSON serialization
├── drawing/         # Strokes, shapes, text, selection, laser, patterns
├── history/         # Command pattern and undo/redo stack
├── platform/        # X11, Win32, tray, global hotkeys, monitors, capture
├── state/           # Tools, settings, interaction modes, backgrounds
└── ui/              # Toolbar, popovers, settings, color picker, HUD
assets/              # Icons and branding
tests/               # Integration, parity, and stress tests
```

Built with `eframe`/`egui` for rendering, `serde` for persistence, `x11rb` and `windows-sys` for native integration, `arboard` for clipboard access, and `ksni` for Linux tray support.

## Development

```bash
cargo build --release       # production build
cargo test --all-targets    # unit, integration, and stress tests
cargo clippy --all-targets  # lints
cargo fmt                   # formatting
```

The [Build workflow](.github/workflows/build.yml) runs the test suite and builds release binaries for Linux, Windows, and macOS on every push and pull request. Pushing a `v*` tag publishes the built archives to a GitHub Release.

## Roadmap

- Native screen capture on Windows and macOS
- Global hotkeys and menu bar integration on macOS
- Native Wayland support
- Installers and packages: `.deb`, AppImage, MSI/NSIS, and a macOS `.app` bundle
- Code signing and notarization for distributed binaries

## Contributing

Contributions are welcome. For substantial changes, please open an issue first so the approach can be discussed.

1. Fork the repository and create a feature branch.
2. Keep changes focused and add tests for new behavior.
3. Run `cargo test --all-targets` before opening a pull request.
4. Describe the motivation and the user-visible effect in the pull request.

Bug reports and feature requests are best filed through [GitHub Issues](https://github.com/monocraftbd/ScreenInk/issues). Please include your OS, desktop environment (on Linux), and steps to reproduce.

## License

ScreenInk is free and open-source software released under the [MIT License](LICENSE).

## Acknowledgements

- [egui](https://github.com/emilk/egui) and [eframe](https://github.com/emilk/egui/tree/master/crates/eframe) for the immediate-mode GUI and windowing
- [egui_material_icons](https://github.com/mkalinski/egui_material_icons) for the toolbar icon set
- [serde](https://serde.rs), [image](https://github.com/image-rs/image), [arboard](https://github.com/1Password/arboard), [x11rb](https://github.com/psychon/x11rb), [windows-sys](https://github.com/microsoft/windows-rs), and [ksni](https://github.com/iovxw/ksni)
- Inspired by the workflows of Epic Pen and Excalidraw
