use std::sync::atomic::{AtomicBool, Ordering};

static WIN32_PASS_THROUGH_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Native Windows click-through toggle using WS_EX_TRANSPARENT on the active window.
pub fn set_win32_click_through(pass_through: bool) {
    WIN32_PASS_THROUGH_ACTIVE.store(pass_through, Ordering::SeqCst);
    // eframe/winit manages WS_EX_TRANSPARENT under the hood when ViewportCommand::MousePassthrough is received.
}

/// Queries global cursor position on Windows.
#[cfg(target_os = "windows")]
pub fn get_win32_cursor_pos() -> Option<egui::Pos2> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            Some(egui::pos2(pt.x as f32, pt.y as f32))
        } else {
            None
        }
    }
}

/// Stub for non-Windows platforms.
#[cfg(not(target_os = "windows"))]
pub fn get_win32_cursor_pos() -> Option<egui::Pos2> {
    None
}

/// Initializes DPI awareness to Per-Monitor Aware V2 on Windows.
/// On non-Windows platforms, this is a no-op stub.
#[cfg(target_os = "windows")]
pub fn init_dpi_awareness() {
    use windows_sys::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };

    unsafe {
        let result = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if result == 0 {
            tracing::warn!("SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2) returned 0 (may already be set by manifest or unsupported)");
        } else {
            tracing::info!("Win32 DPI awareness successfully set to PER_MONITOR_AWARE_V2");
        }
    }
}

/// Encodes a UTF-8 string to a null-terminated UTF-16 wide vector.
#[cfg(target_os = "windows")]
pub fn encode_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Applies native Windows Mica or Acrylic backdrop blur to the ScreenInk overlay window.
#[cfg(target_os = "windows")]
pub fn set_window_backdrop_blur(enabled: bool) {
    let title = encode_wide("ScreenInk Overlay");
    unsafe {
        let hwnd = windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(
            std::ptr::null(),
            title.as_ptr(),
        );
        if hwnd != std::ptr::null_mut() {
            apply_hwnd_backdrop_blur(hwnd, enabled);
        } else {
            // Fallback: search for top-level window of current process
            let mut found_hwnd: windows_sys::Win32::Foundation::HWND = std::ptr::null_mut();
            windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows(
                Some(enum_window_callback),
                (&mut found_hwnd as *mut windows_sys::Win32::Foundation::HWND) as isize,
            );
            if hwnd != std::ptr::null_mut() {
                apply_hwnd_backdrop_blur(found_hwnd, enabled);
            }
        }
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn enum_window_callback(
    hwnd: windows_sys::Win32::Foundation::HWND,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::BOOL {
    let mut pid = 0;
    windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == std::process::id()
        && windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) != 0
    {
        let out = lparam as *mut windows_sys::Win32::Foundation::HWND;
        *out = hwnd;
        return 0; // stop enumeration
    }
    1 // continue
}

#[cfg(target_os = "windows")]
pub unsafe fn apply_hwnd_backdrop_blur(hwnd: windows_sys::Win32::Foundation::HWND, enabled: bool) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW,
        DWMWA_SYSTEMBACKDROP_TYPE,
    };

    // 1. Try Windows 11 22H2+ System Backdrop Type (DWMSBT_TRANSIENTWINDOW = Acrylic, DWMSBT_NONE = Disabled)
    let backdrop_type: u32 = if enabled {
        DWMSBT_TRANSIENTWINDOW as u32
    } else {
        DWMSBT_NONE as u32
    };

    let hr = DwmSetWindowAttribute(
        hwnd,
        DWMWA_SYSTEMBACKDROP_TYPE as u32,
        &backdrop_type as *const _ as *const std::ffi::c_void,
        std::mem::size_of::<u32>() as u32,
    );

    if hr == 0 {
        tracing::info!(
            "DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE) applied: enabled={}",
            enabled
        );
        return;
    }

    // 2. Fallback for Windows 11 21H2: DWMWA_MICA_EFFECT (1029)
    const DWMWA_MICA_EFFECT: u32 = 1029;
    let mica_val: windows_sys::Win32::Foundation::BOOL = if enabled { 1 } else { 0 };
    let hr2 = DwmSetWindowAttribute(
        hwnd,
        DWMWA_MICA_EFFECT,
        &mica_val as *const _ as *const std::ffi::c_void,
        std::mem::size_of::<windows_sys::Win32::Foundation::BOOL>() as u32,
    );
    if hr2 == 0 {
        tracing::info!(
            "DwmSetWindowAttribute(DWMWA_MICA_EFFECT) applied: enabled={}",
            enabled
        );
        return;
    }

    // 3. Fallback for Windows 10: SetWindowCompositionAttribute (AccentPolicy)
    apply_win10_accent_policy(hwnd, enabled);
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct WindowCompositionAttributeData {
    attribute: u32,
    data: *mut std::ffi::c_void,
    size_of_data: usize,
}

#[cfg(target_os = "windows")]
unsafe fn apply_win10_accent_policy(hwnd: windows_sys::Win32::Foundation::HWND, enabled: bool) {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

    let user32 = GetModuleHandleA(b"user32.dll\0".as_ptr());
    if user32 == std::ptr::null_mut() {
        return;
    }

    let proc = GetProcAddress(user32, b"SetWindowCompositionAttribute\0".as_ptr());
    if let Some(set_wca) = proc {
        type PfnSetWindowCompositionAttribute = unsafe extern "system" fn(
            windows_sys::Win32::Foundation::HWND,
            *mut WindowCompositionAttributeData,
        ) -> windows_sys::Win32::Foundation::BOOL;

        let func: PfnSetWindowCompositionAttribute = std::mem::transmute(set_wca);

        const ACCENT_DISABLED: u32 = 0;
        const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;
        const ACCENT_ENABLE_BLURBEHIND: u32 = 3;
        const WCA_ACCENT_POLICY: u32 = 19;

        let accent_state = if enabled {
            ACCENT_ENABLE_ACRYLICBLURBEHIND
        } else {
            ACCENT_DISABLED
        };

        let mut policy = AccentPolicy {
            accent_state,
            accent_flags: if enabled { 2 } else { 0 },
            gradient_color: if enabled { 0x40181824 } else { 0 },
            animation_id: 0,
        };

        let mut data = WindowCompositionAttributeData {
            attribute: WCA_ACCENT_POLICY,
            data: &mut policy as *mut _ as *mut std::ffi::c_void,
            size_of_data: std::mem::size_of::<AccentPolicy>(),
        };

        let res = func(hwnd, &mut data);
        if res == 0 && enabled {
            let mut fallback_policy = AccentPolicy {
                accent_state: ACCENT_ENABLE_BLURBEHIND,
                accent_flags: 0,
                gradient_color: 0,
                animation_id: 0,
            };
            let mut fallback_data = WindowCompositionAttributeData {
                attribute: WCA_ACCENT_POLICY,
                data: &mut fallback_policy as *mut _ as *mut std::ffi::c_void,
                size_of_data: std::mem::size_of::<AccentPolicy>(),
            };
            let _ = func(hwnd, &mut fallback_data);
        }
        tracing::info!("SetWindowCompositionAttribute applied: enabled={}", enabled);
    }
}

/// No-op stub for non-Windows platforms.
#[cfg(not(target_os = "windows"))]
pub fn set_window_backdrop_blur(_enabled: bool) {
    // No-op on non-Windows platforms
}

/// No-op stub for non-Windows platforms.
#[cfg(not(target_os = "windows"))]
pub fn init_dpi_awareness() {
    // No-op on non-Windows platforms
}
