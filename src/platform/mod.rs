#[cfg(target_os = "linux")]
pub mod linux_x11;

pub mod windows;

pub mod hotkeys;
pub mod monitor;
pub mod screenshot;
pub mod tray;

pub use screenshot::*;
pub use tray::{start_tray_service, TrayCommand, TrayHandle};

use egui::{Context, ViewportCommand};

/// Toggles mouse pass-through for the application window.
/// When pass-through is true, mouse clicks pass through the canvas to underlying desktop windows.
pub fn set_mouse_passthrough(ctx: &Context, pass_through: bool) {
    ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(pass_through));

    #[cfg(target_os = "windows")]
    {
        // Native Win32 WS_EX_TRANSPARENT fallback if needed
        windows::set_win32_click_through(pass_through);
    }

    #[cfg(target_os = "linux")]
    {
        // Native Linux X11 XFixes fallback if needed
        linux_x11::set_x11_click_through(pass_through);
    }
}

/// Sets native window backdrop blur (Windows Acrylic / Mica).
/// No-op on platforms without native backdrop blur support.
pub fn set_window_backdrop_blur(enabled: bool) {
    #[cfg(target_os = "windows")]
    windows::set_window_backdrop_blur(enabled);
    #[cfg(not(target_os = "windows"))]
    let _ = enabled;
}

/// Queries current global mouse cursor position from the platform window server.
pub fn get_global_cursor_pos() -> Option<egui::Pos2> {
    #[cfg(target_os = "linux")]
    {
        if let Some(pos) = linux_x11::get_x11_cursor_pos() {
            return Some(pos);
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(pos) = windows::get_win32_cursor_pos() {
            return Some(pos);
        }
    }

    None
}
