use crossbeam_channel::{Receiver, Sender};
use egui::Context;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg(target_os = "linux")]
use image::GenericImageView;

/// Commands issued from the system tray icon or context menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrayCommand {
    Show,
    Hide,
    Toggle,
    ClearCanvas,
    OpenSettings,
    Quit,
}

impl TrayCommand {
    /// Human-readable label for tray context menu items and notifications.
    pub fn label(&self) -> &'static str {
        match self {
            TrayCommand::Show => "Show ScreenInk",
            TrayCommand::Hide => "Hide ScreenInk",
            TrayCommand::Toggle => "Toggle ScreenInk",
            TrayCommand::ClearCanvas => "Clear Canvas",
            TrayCommand::OpenSettings => "Settings",
            TrayCommand::Quit => "Quit",
        }
    }
}

/// Handle allowing the application to update system tray state (such as window visibility).
pub struct TrayHandle {
    pub window_visible: Arc<AtomicBool>,
    #[cfg(target_os = "linux")]
    _ksni_handle: Option<ksni::blocking::Handle<ScreenInkLinuxTray>>,
    #[cfg(target_os = "windows")]
    _hwnd: windows_sys::Win32::Foundation::HWND,
}

impl TrayHandle {
    /// Updates the tracked window visibility state so the context menu displays
    /// the appropriate "Show ScreenInk" or "Hide ScreenInk" action.
    pub fn set_window_visible(&self, visible: bool) {
        self.window_visible.store(visible, Ordering::SeqCst);
        #[cfg(target_os = "linux")]
        if let Some(ref handle) = self._ksni_handle {
            handle.update(move |tray| {
                tray.window_visible.store(visible, Ordering::SeqCst);
            });
        }
    }

    /// Returns whether the window is currently marked as visible in the tray state.
    pub fn is_window_visible(&self) -> bool {
        self.window_visible.load(Ordering::SeqCst)
    }
}

// ============================================================================
// LINUX D-BUS STATUSNOTIFIERITEM (ksni) IMPLEMENTATION
// ============================================================================

#[cfg(target_os = "linux")]
struct ScreenInkLinuxTray {
    tx: Sender<TrayCommand>,
    egui_ctx: Option<Context>,
    window_visible: Arc<AtomicBool>,
}

#[cfg(target_os = "linux")]
fn load_ksni_icon_pixmap() -> Vec<ksni::Icon> {
    let png_bytes = include_bytes!("../../assets/icon_32.png");
    if let Ok(img) = image::load_from_memory(png_bytes) {
        let (width, height) = img.dimensions();
        let mut data = img.into_rgba8().into_vec();
        // Convert RGBA to ARGB network byte order as required by DBus StatusNotifierItem
        let (chunks, _) = data.as_chunks_mut::<4>();
        for pixel in chunks {
            pixel.rotate_right(1);
        }
        vec![ksni::Icon {
            width: width as i32,
            height: height as i32,
            data,
        }]
    } else {
        Vec::new()
    }
}

#[cfg(target_os = "linux")]
impl ksni::Tray for ScreenInkLinuxTray {
    fn id(&self) -> String {
        "screenink".to_string()
    }

    fn title(&self) -> String {
        "ScreenInk".to_string()
    }

    fn icon_name(&self) -> String {
        "screenink".to_string()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        load_ksni_icon_pixmap()
    }

    // Left-click on tray icon toggles Show / Hide ScreenInk
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(TrayCommand::Toggle);
        if let Some(ref ctx) = self.egui_ctx {
            ctx.request_repaint();
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        let is_visible = self.window_visible.load(Ordering::SeqCst);
        let toggle_label = if is_visible {
            "Hide ScreenInk"
        } else {
            "Show ScreenInk"
        };

        vec![
            StandardItem {
                label: toggle_label.to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::Toggle);
                    if let Some(ref ctx) = this.egui_ctx {
                        ctx.request_repaint();
                    }
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Clear Canvas".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::ClearCanvas);
                    if let Some(ref ctx) = this.egui_ctx {
                        ctx.request_repaint();
                    }
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Settings".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::OpenSettings);
                    if let Some(ref ctx) = this.egui_ctx {
                        ctx.request_repaint();
                    }
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::Quit);
                    if let Some(ref ctx) = this.egui_ctx {
                        ctx.request_repaint();
                    }
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

// ============================================================================
// WINDOWS WIN32 NOTIFICATION ICON IMPLEMENTATION
// ============================================================================

#[cfg(target_os = "windows")]
struct Win32TrayState {
    tx: Sender<TrayCommand>,
    egui_ctx: Option<Context>,
    window_visible: Arc<AtomicBool>,
}

#[cfg(target_os = "windows")]
const WM_TRAY_CALLBACK: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 100;
#[cfg(target_os = "windows")]
const ID_TRAY_TOGGLE: usize = 1001;
#[cfg(target_os = "windows")]
const ID_TRAY_CLEAR: usize = 1002;
#[cfg(target_os = "windows")]
const ID_TRAY_SETTINGS: usize = 1003;
#[cfg(target_os = "windows")]
const ID_TRAY_QUIT: usize = 1004;

#[cfg(target_os = "windows")]
unsafe extern "system" fn tray_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    match msg {
        WM_TRAY_CALLBACK => {
            let event = lparam as u32;
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win32TrayState;
            if state_ptr.is_null() {
                return 0;
            }
            let state = &*state_ptr;

            if event == WM_LBUTTONUP {
                // Left-click on tray icon toggles Show / Hide ScreenInk
                let _ = state.tx.send(TrayCommand::Toggle);
                if let Some(ref ctx) = state.egui_ctx {
                    ctx.request_repaint();
                }
            } else if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                // Right-click opens tray context menu
                let hmenu = CreatePopupMenu();
                let is_visible = state.window_visible.load(Ordering::SeqCst);
                let toggle_label = if is_visible {
                    crate::platform::windows::encode_wide("Hide ScreenInk")
                } else {
                    crate::platform::windows::encode_wide("Show ScreenInk")
                };
                let clear_label = crate::platform::windows::encode_wide("Clear Canvas");
                let settings_label = crate::platform::windows::encode_wide("Settings");
                let quit_label = crate::platform::windows::encode_wide("Quit");

                AppendMenuW(hmenu, MF_STRING, ID_TRAY_TOGGLE, toggle_label.as_ptr());
                AppendMenuW(hmenu, MF_STRING, ID_TRAY_CLEAR, clear_label.as_ptr());
                AppendMenuW(hmenu, MF_STRING, ID_TRAY_SETTINGS, settings_label.as_ptr());
                AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
                AppendMenuW(hmenu, MF_STRING, ID_TRAY_QUIT, quit_label.as_ptr());

                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                SetForegroundWindow(hwnd);
                TrackPopupMenu(
                    hmenu,
                    TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    0,
                    hwnd,
                    std::ptr::null(),
                );
                PostMessageW(hwnd, WM_NULL, 0, 0);
                DestroyMenu(hmenu);
            }
            0
        }
        WM_COMMAND => {
            let cmd_id = wparam as usize;
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win32TrayState;
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                let cmd = match cmd_id {
                    ID_TRAY_TOGGLE => Some(TrayCommand::Toggle),
                    ID_TRAY_CLEAR => Some(TrayCommand::ClearCanvas),
                    ID_TRAY_SETTINGS => Some(TrayCommand::OpenSettings),
                    ID_TRAY_QUIT => Some(TrayCommand::Quit),
                    _ => None,
                };
                if let Some(c) = cmd {
                    let _ = state.tx.send(c);
                    if let Some(ref ctx) = state.egui_ctx {
                        ctx.request_repaint();
                    }
                }
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ============================================================================
// SERVICE STARTUP ENTRYPOINT
// ============================================================================

/// Starts the platform-native system tray daemon.
/// Returns an optional `TrayHandle` and a receiver channel for `TrayCommand` events.
pub fn start_tray_service(
    egui_ctx: Option<Context>,
) -> (Option<TrayHandle>, Receiver<TrayCommand>) {
    let (tx, rx) = crossbeam_channel::unbounded();
    let window_visible = Arc::new(AtomicBool::new(true));

    #[cfg(target_os = "linux")]
    {
        use ksni::blocking::TrayMethods;
        let tray = ScreenInkLinuxTray {
            tx,
            egui_ctx,
            window_visible: window_visible.clone(),
        };

        match tray.spawn() {
            Ok(handle) => {
                tracing::info!("Linux StatusNotifierItem system tray successfully spawned");
                let tray_handle = TrayHandle {
                    window_visible,
                    _ksni_handle: Some(handle),
                };
                (Some(tray_handle), rx)
            }
            Err(e) => {
                tracing::warn!("Failed to spawn Linux StatusNotifierItem system tray: {}", e);
                let tray_handle = TrayHandle {
                    window_visible,
                    _ksni_handle: None,
                };
                (Some(tray_handle), rx)
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::sync::mpsc;
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows_sys::Win32::UI::Shell::{
            Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
            NOTIFYICONDATAW,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::*;

        let win_visible_clone = window_visible.clone();
        let (hwnd_tx, hwnd_rx) = mpsc::channel::<isize>();

        std::thread::Builder::new()
            .name("screenink_win32_tray".into())
            .spawn(move || unsafe {
                let hinstance = GetModuleHandleW(std::ptr::null());
                let class_name = crate::platform::windows::encode_wide("ScreenInk_TrayWndClass");

                let wnd_class = WNDCLASSEXW {
                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                    style: 0,
                    lpfnWndProc: Some(tray_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                    hIconSm: std::ptr::null_mut(),
                };
                RegisterClassExW(&wnd_class);

                let wnd_title = crate::platform::windows::encode_wide("ScreenInk_TrayWnd");
                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    wnd_title.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    std::ptr::null_mut(),
                    hinstance,
                    std::ptr::null(),
                );

                if hwnd == std::ptr::null_mut() {
                    tracing::warn!("Failed to create Win32 tray message-only window");
                    let _ = hwnd_tx.send(0);
                    return;
                }

                let state = Box::new(Win32TrayState {
                    tx,
                    egui_ctx,
                    window_visible: win_visible_clone,
                });
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);

                // Add notification icon
                let mut nid = std::mem::zeroed::<NOTIFYICONDATAW>();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.uCallbackMessage = WM_TRAY_CALLBACK;
                nid.hIcon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);

                let tip = crate::platform::windows::encode_wide("ScreenInk - Screen Annotator");
                let copy_len = tip.len().min(nid.szTip.len());
                nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);

                Shell_NotifyIconW(NIM_ADD, &nid);
                let _ = hwnd_tx.send(hwnd as isize);

                // Standard Win32 message pump
                let mut msg = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                // Cleanup on thread exit
                Shell_NotifyIconW(NIM_DELETE, &nid);
                let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win32TrayState;
                if !state_ptr.is_null() {
                    drop(Box::from_raw(state_ptr));
                }
            })
            .expect("Failed to spawn Win32 tray thread");

        let hwnd_val = hwnd_rx.recv().unwrap_or(0);
        let tray_handle = TrayHandle {
            window_visible,
            _hwnd: hwnd_val as windows_sys::Win32::Foundation::HWND,
        };
        (Some(tray_handle), rx)
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = tx;
        let _ = egui_ctx;
        let tray_handle = TrayHandle { window_visible };
        (Some(tray_handle), rx)
    }
}

// ============================================================================
// UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tray_command_labels() {
        assert_eq!(TrayCommand::Show.label(), "Show ScreenInk");
        assert_eq!(TrayCommand::Hide.label(), "Hide ScreenInk");
        assert_eq!(TrayCommand::Toggle.label(), "Toggle ScreenInk");
        assert_eq!(TrayCommand::ClearCanvas.label(), "Clear Canvas");
        assert_eq!(TrayCommand::OpenSettings.label(), "Settings");
        assert_eq!(TrayCommand::Quit.label(), "Quit");
    }

    #[test]
    fn test_tray_command_serialization() {
        let commands = [
            TrayCommand::Show,
            TrayCommand::Hide,
            TrayCommand::Toggle,
            TrayCommand::ClearCanvas,
            TrayCommand::OpenSettings,
            TrayCommand::Quit,
        ];

        for cmd in &commands {
            let json = serde_json::to_string(cmd).expect("Should serialize TrayCommand");
            let deserialized: TrayCommand =
                serde_json::from_str(&json).expect("Should deserialize TrayCommand");
            assert_eq!(*cmd, deserialized);
        }
    }

    #[test]
    fn test_tray_command_channel() {
        let (tx, rx) = crossbeam_channel::unbounded();

        tx.send(TrayCommand::Show).unwrap();
        tx.send(TrayCommand::Hide).unwrap();
        tx.send(TrayCommand::Toggle).unwrap();
        tx.send(TrayCommand::ClearCanvas).unwrap();
        tx.send(TrayCommand::OpenSettings).unwrap();
        tx.send(TrayCommand::Quit).unwrap();

        assert_eq!(rx.recv().unwrap(), TrayCommand::Show);
        assert_eq!(rx.recv().unwrap(), TrayCommand::Hide);
        assert_eq!(rx.recv().unwrap(), TrayCommand::Toggle);
        assert_eq!(rx.recv().unwrap(), TrayCommand::ClearCanvas);
        assert_eq!(rx.recv().unwrap(), TrayCommand::OpenSettings);
        assert_eq!(rx.recv().unwrap(), TrayCommand::Quit);
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn test_tray_handle_visibility_state() {
        let window_visible = Arc::new(AtomicBool::new(true));
        let handle = TrayHandle {
            window_visible: window_visible.clone(),
            #[cfg(target_os = "linux")]
            _ksni_handle: None,
            #[cfg(target_os = "windows")]
            _hwnd: std::ptr::null_mut(),
        };

        assert!(handle.is_window_visible());
        handle.set_window_visible(false);
        assert!(!handle.is_window_visible());
        assert!(!window_visible.load(Ordering::SeqCst));

        handle.set_window_visible(true);
        assert!(handle.is_window_visible());
        assert!(window_visible.load(Ordering::SeqCst));
    }
}
