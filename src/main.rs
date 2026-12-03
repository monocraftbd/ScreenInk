use eframe::egui::ViewportBuilder;
use screenink::app::ScreenInkApp;

fn load_app_icon() -> Option<egui::IconData> {
    let png_bytes = include_bytes!("../assets/icon.png");
    if let Ok(img) = image::load_from_memory(png_bytes) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        Some(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        })
    } else {
        None
    }
}

fn main() -> eframe::Result<()> {
    // On Linux, default to X11/XWayland backend so transparent overlays, always-on-top,
    // and input pass-through (XShape/XFixes) work reliably across GNOME and KDE.
    #[cfg(target_os = "linux")]
    {
        if std::env::var("WINIT_UNIX_BACKEND").is_err() {
            std::env::set_var("WINIT_UNIX_BACKEND", "x11");
        }
    }

    screenink::platform::windows::init_dpi_awareness();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "screenink=info,eframe=warn".into()),
        )
        .init();

    tracing::info!("Starting ScreenInk: Cross-Platform Overlay Annotator");

    let geom = screenink::platform::monitor::query_virtual_desktop_geometry();
    tracing::info!(
        "Virtual desktop geometry: pos=({}, {}), size={}x{}",
        geom.min_x,
        geom.min_y,
        geom.width,
        geom.height
    );

    let mut viewport = ViewportBuilder::default()
        .with_title("ScreenInk Overlay")
        .with_transparent(true)
        .with_decorations(false)
        .with_always_on_top()
        .with_maximized(true)
        .with_inner_size([geom.width, geom.height])
        .with_position([geom.min_x, geom.min_y])
        .with_mouse_passthrough(false);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "ScreenInk",
        native_options,
        Box::new(|cc| Ok(Box::new(ScreenInkApp::new(cc)))),
    )
}
