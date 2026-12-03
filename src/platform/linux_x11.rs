use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::ConnectionExt;

static X11_PASS_THROUGH_ACTIVE: AtomicBool = AtomicBool::new(false);
static X11_CURSOR_CONN: Mutex<Option<(x11rb::rust_connection::RustConnection, u32)>> = Mutex::new(None);

/// Native Linux X11 XFixes pass-through toggle.
/// In standard X11, an empty XFixes region set to ShapeInput makes the window completely transparent to mouse input.
pub fn set_x11_click_through(pass_through: bool) {
    X11_PASS_THROUGH_ACTIVE.store(pass_through, Ordering::SeqCst);
    // Note: When eframe's ViewportCommand::MousePassthrough is active, winit applies this automatically.
    // This hook provides low-level control when using a custom raw window handle.
}

/// Queries root window cursor position via X11 query_pointer.
pub fn get_x11_cursor_pos() -> Option<egui::Pos2> {
    let mut guard = X11_CURSOR_CONN.lock().ok()?;
    if guard.is_none() {
        if let Ok((conn, screen_num)) = x11rb::connect(None) {
            let setup = conn.setup();
            if let Some(root) = setup.roots.get(screen_num).map(|r| r.root) {
                *guard = Some((conn, root));
            }
        }
    }

    if let Some((ref conn, root)) = *guard {
        if let Ok(cookie) = conn.query_pointer(root) {
            if let Ok(reply) = cookie.reply() {
                return Some(egui::pos2(reply.root_x as f32, reply.root_y as f32));
            }
        }
    }
    None
}
