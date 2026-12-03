use screenink::platform::hotkeys::{start_hotkey_daemon, GlobalHotkeyDaemon, GlobalHotkeyEvent};

#[test]
fn test_hotkey_event_variants() {
    let events = [
        GlobalHotkeyEvent::ToggleAnnotationMode,
        GlobalHotkeyEvent::SelectDrawMode,
        GlobalHotkeyEvent::SelectSelectMode,
        GlobalHotkeyEvent::ToggleVisibility,
        GlobalHotkeyEvent::ClearCanvas,
    ];

    assert_eq!(events.len(), 5);
    assert_ne!(GlobalHotkeyEvent::ToggleAnnotationMode, GlobalHotkeyEvent::ClearCanvas);
    assert_ne!(GlobalHotkeyEvent::SelectDrawMode, GlobalHotkeyEvent::SelectSelectMode);
}

#[test]
fn test_hotkey_daemon_spawns_without_panic() {
    // Daemon should spawn a background thread safely
    let rx = start_hotkey_daemon();
    // In headless or containerized environments without X11 DISPLAY or Win32,
    // it returns Some(rx) and the thread gracefully handles connection absence.
    assert!(rx.is_some());

    let rx2 = GlobalHotkeyDaemon::start();
    assert!(rx2.is_some());
}

#[test]
fn test_hotkey_channel_communication() {
    let (tx, rx) = crossbeam_channel::unbounded::<GlobalHotkeyEvent>();

    tx.send(GlobalHotkeyEvent::ToggleAnnotationMode).unwrap();
    tx.send(GlobalHotkeyEvent::SelectDrawMode).unwrap();
    tx.send(GlobalHotkeyEvent::SelectSelectMode).unwrap();
    tx.send(GlobalHotkeyEvent::ToggleVisibility).unwrap();
    tx.send(GlobalHotkeyEvent::ClearCanvas).unwrap();

    let collected: Vec<_> = rx.try_iter().collect();
    assert_eq!(collected.len(), 5);
    assert_eq!(collected[0], GlobalHotkeyEvent::ToggleAnnotationMode);
    assert_eq!(collected[1], GlobalHotkeyEvent::SelectDrawMode);
    assert_eq!(collected[2], GlobalHotkeyEvent::SelectSelectMode);
    assert_eq!(collected[3], GlobalHotkeyEvent::ToggleVisibility);
    assert_eq!(collected[4], GlobalHotkeyEvent::ClearCanvas);
}
