//! Multi-monitor virtual geometry and coordinate normalization.

use serde::{Deserialize, Serialize};

/// Information regarding an individual physical display monitor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

impl MonitorInfo {
    pub fn new(
        name: impl Into<String>,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        scale_factor: f32,
    ) -> Self {
        Self {
            name: name.into(),
            x,
            y,
            width,
            height,
            scale_factor,
        }
    }
}

impl Default for MonitorInfo {
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        }
    }
}

/// Represents the virtual desktop geometry spanning all connected monitors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualScreenGeometry {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub width: f32,
    pub height: f32,
    pub monitors: Vec<MonitorInfo>,
}

impl VirtualScreenGeometry {
    /// Returns the bounding `egui::Rect` covering the entire virtual screen.
    pub fn rect(&self) -> egui::Rect {
        egui::Rect::from_min_max(
            egui::Pos2::new(self.min_x, self.min_y),
            egui::Pos2::new(self.max_x, self.max_y),
        )
    }

    /// Checks if a screen position is within the virtual desktop boundaries.
    pub fn contains_point(&self, p: egui::Pos2) -> bool {
        self.rect().contains(p)
    }

    /// Normalizes a world point into relative coordinates [0.0, 1.0] within the virtual desktop bounds.
    /// Handles division by zero safely if width or height is zero.
    pub fn normalize_point(&self, p: egui::Pos2) -> (f32, f32) {
        let norm_x = if self.width > 0.0 {
            (p.x - self.min_x) / self.width
        } else {
            0.0
        };

        let norm_y = if self.height > 0.0 {
            (p.y - self.min_y) / self.height
        } else {
            0.0
        };

        (norm_x.clamp(0.0, 1.0), norm_y.clamp(0.0, 1.0))
    }

    /// Denormalizes a relative point [0.0, 1.0] back to world coordinates within this virtual geometry.
    pub fn denormalize_point(&self, norm_x: f32, norm_y: f32) -> egui::Pos2 {
        egui::Pos2::new(
            self.min_x + norm_x * self.width,
            self.min_y + norm_y * self.height,
        )
    }

    /// Remaps a point from this geometry to another target geometry proportionally.
    pub fn remap_point(&self, p: egui::Pos2, target_geom: &VirtualScreenGeometry) -> egui::Pos2 {
        let (norm_x, norm_y) = self.normalize_point(p);
        target_geom.denormalize_point(norm_x, norm_y)
    }
}

impl Default for VirtualScreenGeometry {
    fn default() -> Self {
        Self {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 1920.0,
            max_y: 1080.0,
            width: 1920.0,
            height: 1080.0,
            monitors: vec![MonitorInfo::default()],
        }
    }
}

/// Queries the native platform for the virtual desktop geometry spanning all monitors.
///
/// On Linux (X11): Queries root window geometry via `x11rb`.
/// On Windows: Queries virtual screen dimensions via `GetSystemMetrics(SM_*VIRTUALSCREEN)`.
/// Fallback: 1920x1080 default desktop geometry if platform query fails or is unsupported.
pub fn query_virtual_desktop_geometry() -> VirtualScreenGeometry {
    #[cfg(target_os = "linux")]
    {
        use x11rb::connection::Connection;

        if let Ok((conn, _screen_num)) = x11rb::connect(None) {
            let setup = conn.setup();
            if let Some(root) = setup.roots.first() {
                let width = root.width_in_pixels as f32;
                let height = root.height_in_pixels as f32;
                if width > 0.0 && height > 0.0 {
                    tracing::info!(
                        "Detected X11 virtual desktop geometry: {}x{}",
                        width,
                        height
                    );
                    return VirtualScreenGeometry {
                        min_x: 0.0,
                        min_y: 0.0,
                        max_x: width,
                        max_y: height,
                        width,
                        height,
                        monitors: vec![MonitorInfo {
                            name: "X11-Root".to_string(),
                            x: 0,
                            y: 0,
                            width: root.width_in_pixels as u32,
                            height: root.height_in_pixels as u32,
                            scale_factor: 1.0,
                        }],
                    };
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
        };

        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let cx = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let cy = GetSystemMetrics(SM_CYVIRTUALSCREEN);

            if cx > 0 && cy > 0 {
                let min_x = x as f32;
                let min_y = y as f32;
                let width = cx as f32;
                let height = cy as f32;
                let max_x = min_x + width;
                let max_y = min_y + height;

                tracing::info!(
                    "Detected Win32 virtual desktop geometry: min=({}, {}), size={}x{}",
                    min_x,
                    min_y,
                    width,
                    height
                );

                return VirtualScreenGeometry {
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    width,
                    height,
                    monitors: vec![MonitorInfo {
                        name: "VirtualDesktop".to_string(),
                        x,
                        y,
                        width: cx as u32,
                        height: cy as u32,
                        scale_factor: 1.0,
                    }],
                };
            }
        }
    }

    tracing::info!("Using fallback virtual desktop geometry: 1920x1080");
    VirtualScreenGeometry::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_screen_geometry_rect() {
        let geom = VirtualScreenGeometry {
            min_x: -1920.0,
            min_y: 0.0,
            max_x: 1920.0,
            max_y: 1080.0,
            width: 3840.0,
            height: 1080.0,
            monitors: vec![],
        };

        let rect = geom.rect();
        assert_eq!(rect.min, egui::Pos2::new(-1920.0, 0.0));
        assert_eq!(rect.max, egui::Pos2::new(1920.0, 1080.0));
        assert_eq!(rect.width(), 3840.0);
        assert_eq!(rect.height(), 1080.0);
    }

    #[test]
    fn test_contains_point() {
        let geom = VirtualScreenGeometry::default();
        assert!(geom.contains_point(egui::Pos2::new(100.0, 200.0)));
        assert!(geom.contains_point(egui::Pos2::new(0.0, 0.0)));
        assert!(geom.contains_point(egui::Pos2::new(1920.0, 1080.0)));
        assert!(!geom.contains_point(egui::Pos2::new(-10.0, 50.0)));
        assert!(!geom.contains_point(egui::Pos2::new(2000.0, 50.0)));
    }

    #[test]
    fn test_normalize_denormalize() {
        let geom = VirtualScreenGeometry {
            min_x: 100.0,
            min_y: 200.0,
            max_x: 1100.0,
            max_y: 1200.0,
            width: 1000.0,
            height: 1000.0,
            monitors: vec![],
        };

        let pt = egui::Pos2::new(600.0, 700.0);
        let (nx, ny) = geom.normalize_point(pt);
        assert!((nx - 0.5).abs() < 1e-5);
        assert!((ny - 0.5).abs() < 1e-5);

        let round_trip = geom.denormalize_point(nx, ny);
        assert!((round_trip.x - pt.x).abs() < 1e-5);
        assert!((round_trip.y - pt.y).abs() < 1e-5);
    }

    #[test]
    fn test_normalize_division_by_zero() {
        let geom = VirtualScreenGeometry {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 0.0,
            max_y: 0.0,
            width: 0.0,
            height: 0.0,
            monitors: vec![],
        };

        let (nx, ny) = geom.normalize_point(egui::Pos2::new(100.0, 100.0));
        assert_eq!(nx, 0.0);
        assert_eq!(ny, 0.0);
    }

    #[test]
    fn test_remap_point() {
        let geom_a = VirtualScreenGeometry {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 1000.0,
            max_y: 1000.0,
            width: 1000.0,
            height: 1000.0,
            monitors: vec![],
        };

        let geom_b = VirtualScreenGeometry {
            min_x: 2000.0,
            min_y: 2000.0,
            max_x: 4000.0,
            max_y: 4000.0,
            width: 2000.0,
            height: 2000.0,
            monitors: vec![],
        };

        let pt = egui::Pos2::new(500.0, 250.0);
        let remapped = geom_a.remap_point(pt, &geom_b);
        assert_eq!(remapped, egui::Pos2::new(3000.0, 2500.0));
    }

    #[test]
    fn test_query_virtual_desktop_geometry() {
        let geom = query_virtual_desktop_geometry();
        assert!(geom.width > 0.0);
        assert!(geom.height > 0.0);
        assert_eq!(geom.width, geom.max_x - geom.min_x);
        assert_eq!(geom.height, geom.max_y - geom.min_y);
    }
}
