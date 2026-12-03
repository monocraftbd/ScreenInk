//! Global system shortcuts and keybindings subsystem.
//! Supports native global hotkeys on Linux (X11 XGrabKey) and Windows (RegisterHotKey),
//! with graceful fallback on non-supported platforms (e.g. headless or pure Wayland without portal).

use crossbeam_channel::Receiver;

/// High-level global hotkey events broadcasted to the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlobalHotkeyEvent {
    /// Toggles between Draw Mode and Pass-Through Mode (e.g. Ctrl+Shift+A).
    ToggleAnnotationMode,
    /// Switches to Draw Mode (e.g. Ctrl+Shift+D).
    SelectDrawMode,
    /// Switches to Select Mode (e.g. Ctrl+Shift+S).
    SelectSelectMode,
    /// Toggles visibility of all canvas annotations (e.g. Ctrl+Shift+H).
    ToggleVisibility,
    /// Clears all canvas annotations (e.g. Ctrl+Shift+Delete).
    ClearCanvas,
}

pub struct GlobalHotkeyDaemon;

impl GlobalHotkeyDaemon {
    /// Starts the background global hotkey daemon thread and returns a channel receiver.
    pub fn start() -> Option<Receiver<GlobalHotkeyEvent>> {
        start_hotkey_daemon()
    }
}

/// Spawns the platform-specific background thread for intercepting global hotkeys.
/// Returns a channel receiver emitting `GlobalHotkeyEvent`s.
pub fn start_hotkey_daemon() -> Option<Receiver<GlobalHotkeyEvent>> {
    let (tx, rx) = crossbeam_channel::unbounded();

    let spawn_result = std::thread::Builder::new()
        .name("screenink-hotkeys".to_string())
        .spawn(move || {
            #[cfg(target_os = "linux")]
            {
                linux::run_x11_hotkey_daemon(tx);
            }

            #[cfg(target_os = "windows")]
            {
                windows::run_windows_hotkey_daemon(tx);
            }

            #[cfg(not(any(target_os = "linux", target_os = "windows")))]
            {
                tracing::info!("Global hotkeys are not supported on this platform.");
                let _ = tx;
            }
        });

    match spawn_result {
        Ok(_) => Some(rx),
        Err(e) => {
            tracing::warn!("Failed to spawn global hotkey daemon thread: {}", e);
            None
        }
    }
}

// ============================================================================
// Linux (X11) Implementation
// ============================================================================
#[cfg(target_os = "linux")]
mod linux {
    use super::GlobalHotkeyEvent;
    use crossbeam_channel::Sender;
    use std::collections::HashMap;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{self, ConnectionExt, GrabMode, Keycode, Keysym, ModMask};
    use x11rb::protocol::Event;

    pub(crate) fn run_x11_hotkey_daemon(tx: Sender<GlobalHotkeyEvent>) {
        let (conn, screen_num) = match x11rb::connect(None) {
            Ok(c) => c,
            Err(e) => {
                tracing::info!(
                    "Global hotkey daemon: unable to connect to X11 display (Wayland-only or headless): {}",
                    e
                );
                return;
            }
        };

        let setup = conn.setup();
        if screen_num >= setup.roots.len() {
            tracing::warn!("Global hotkey daemon: invalid X11 screen index: {}", screen_num);
            return;
        }
        let root = setup.roots[screen_num].root;

        let min_keycode = setup.min_keycode;
        let max_keycode = setup.max_keycode;
        if min_keycode > max_keycode {
            tracing::warn!(
                "Global hotkey daemon: invalid keycode range ({}..{})",
                min_keycode,
                max_keycode
            );
            return;
        }

        let count = max_keycode - min_keycode + 1;
        let cookie = match conn.get_keyboard_mapping(min_keycode, count) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("Global hotkey daemon: failed to query keyboard mapping: {}", e);
                return;
            }
        };

        let mapping_reply = match cookie.reply() {
            Ok(reply) => reply,
            Err(e) => {
                tracing::warn!("Global hotkey daemon: failed to receive keyboard mapping reply: {}", e);
                return;
            }
        };

        let keysyms_per_kc = mapping_reply.keysyms_per_keycode as usize;
        if keysyms_per_kc == 0 {
            tracing::warn!("Global hotkey daemon: 0 keysyms per keycode");
            return;
        }

        // Keysym definitions:
        // XK_A (0x0041) / XK_a (0x0061) -> ToggleAnnotationMode
        // XK_D (0x0044) / XK_d (0x0064) -> SelectDrawMode
        // XK_S (0x0053) / XK_s (0x0073) -> SelectSelectMode
        // XK_H (0x0048) / XK_h (0x0068) -> ToggleVisibility
        // XK_Delete (0xffff)            -> ClearCanvas
        let target_keys: [(Keysym, Keysym, GlobalHotkeyEvent); 5] = [
            (0x0041, 0x0061, GlobalHotkeyEvent::ToggleAnnotationMode),
            (0x0044, 0x0064, GlobalHotkeyEvent::SelectDrawMode),
            (0x0053, 0x0073, GlobalHotkeyEvent::SelectSelectMode),
            (0x0048, 0x0068, GlobalHotkeyEvent::ToggleVisibility),
            (0xffff, 0xffff, GlobalHotkeyEvent::ClearCanvas),
        ];

        let mut keycode_to_event: HashMap<Keycode, GlobalHotkeyEvent> = HashMap::new();

        for kc in min_keycode..=max_keycode {
            let offset = ((kc - min_keycode) as usize) * keysyms_per_kc;
            if offset + keysyms_per_kc <= mapping_reply.keysyms.len() {
                let syms = &mapping_reply.keysyms[offset..offset + keysyms_per_kc];
                for &(upper, lower, event) in &target_keys {
                    if syms.iter().any(|&s| s == upper || s == lower) {
                        keycode_to_event.entry(kc).or_insert(event);
                    }
                }
            }
        }

        if keycode_to_event.is_empty() {
            tracing::warn!("Global hotkey daemon: could not map any target hotkey keycodes");
            return;
        }

        // ModMask modifier combinations:
        // mod_mask = Ctrl + Shift
        // Variations include CapsLock (LOCK) and NumLock (M2) so hotkeys fire reliably
        let mod_mask_base = u16::from(ModMask::CONTROL) | u16::from(ModMask::SHIFT);
        let lock_mask = u16::from(ModMask::LOCK);
        let m2_mask = u16::from(ModMask::M2);

        let modifier_variants = [
            ModMask::from(mod_mask_base),
            ModMask::from(mod_mask_base | lock_mask),
            ModMask::from(mod_mask_base | m2_mask),
            ModMask::from(mod_mask_base | lock_mask | m2_mask),
        ];

        for &keycode in keycode_to_event.keys() {
            for &modifiers in &modifier_variants {
                let _ = xproto::grab_key(
                    &conn,
                    true,
                    root,
                    modifiers,
                    keycode,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                );
            }
        }

        if let Err(e) = conn.flush() {
            tracing::warn!("Global hotkey daemon: failed to flush grab requests: {}", e);
            return;
        }

        tracing::info!(
            "Global hotkey daemon (X11) active with {} registered keycodes",
            keycode_to_event.len()
        );

        loop {
            match conn.wait_for_event() {
                Ok(Event::KeyPress(event)) => {
                    if let Some(&hotkey_event) = keycode_to_event.get(&event.detail) {
                        if tx.send(hotkey_event).is_err() {
                            tracing::info!("Global hotkey receiver dropped; exiting daemon thread");
                            break;
                        }
                    }
                }
                Ok(_) => {
                    // Ignore other X11 events
                }
                Err(e) => {
                    tracing::warn!("Global hotkey daemon X11 event loop error: {}", e);
                    break;
                }
            }
        }
    }
}

// ============================================================================
// Windows (Win32) Implementation
// ============================================================================
#[cfg(target_os = "windows")]
mod windows {
    use super::GlobalHotkeyEvent;
    use crossbeam_channel::Sender;
    use std::collections::HashMap;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
    };

    const HOTKEY_TOGGLE_MODE: i32 = 1;
    const HOTKEY_SELECT_DRAW: i32 = 2;
    const HOTKEY_SELECT_SELECT: i32 = 3;
    const HOTKEY_TOGGLE_VISIBILITY: i32 = 4;
    const HOTKEY_CLEAR_CANVAS: i32 = 5;

    const VK_A: u32 = 0x41;
    const VK_D: u32 = 0x44;
    const VK_S: u32 = 0x53;
    const VK_H: u32 = 0x48;
    const VK_DELETE: u32 = 0x2E;

    pub(crate) fn run_windows_hotkey_daemon(tx: Sender<GlobalHotkeyEvent>) {
        let hotkeys: [(i32, u32, GlobalHotkeyEvent); 5] = [
            (HOTKEY_TOGGLE_MODE, VK_A, GlobalHotkeyEvent::ToggleAnnotationMode),
            (HOTKEY_SELECT_DRAW, VK_D, GlobalHotkeyEvent::SelectDrawMode),
            (HOTKEY_SELECT_SELECT, VK_S, GlobalHotkeyEvent::SelectSelectMode),
            (HOTKEY_TOGGLE_VISIBILITY, VK_H, GlobalHotkeyEvent::ToggleVisibility),
            (HOTKEY_CLEAR_CANVAS, VK_DELETE, GlobalHotkeyEvent::ClearCanvas),
        ];

        let mut event_map = HashMap::new();
        let mod_mask = MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT;

        unsafe {
            for &(id, vk, event) in &hotkeys {
                let success = RegisterHotKey(0 as _, id, mod_mask, vk);
                if success != 0 {
                    event_map.insert(id, event);
                } else {
                    tracing::warn!(
                        "Global hotkey daemon: failed to register Win32 hotkey id {} (vk 0x{:X})",
                        id,
                        vk
                    );
                }
            }
        }

        if event_map.is_empty() {
            tracing::warn!("Global hotkey daemon: no Win32 hotkeys could be registered");
            return;
        }

        tracing::info!(
            "Global hotkey daemon (Win32) active with {} registered shortcuts",
            event_map.len()
        );

        let mut msg: MSG = unsafe { std::mem::zeroed() };
        loop {
            let ret = unsafe { GetMessageW(&mut msg, 0 as _, 0, 0) };
            if ret <= 0 {
                break;
            }

            if msg.message == WM_HOTKEY {
                let id = msg.wParam as i32;
                if let Some(&hotkey_event) = event_map.get(&id) {
                    if tx.send(hotkey_event).is_err() {
                        tracing::info!("Global hotkey receiver dropped; exiting Win32 message loop");
                        break;
                    }
                }
            }
        }
    }
}
