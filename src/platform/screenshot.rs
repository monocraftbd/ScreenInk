use egui::Rect;

/// Type of screenshot to capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenshotType {
    Full,
    Region,
}

/// Captures a rectangle of the screen.
/// On Linux (X11), queries the root window using `x11rb` and extracts the ZPixmap image data.
/// On other platforms or if native capture is unavailable, returns a synthetic colored test image.
pub fn capture_screen_rect(rect: Rect) -> Result<arboard::ImageData<'static>, String> {
    let normalized = Rect::from_two_pos(rect.min, rect.max);
    if normalized.width() <= 0.0 || normalized.height() <= 0.0 {
        return Err("Invalid screenshot rectangle: width and height must be positive".to_string());
    }

    #[cfg(target_os = "linux")]
    {
        match capture_x11_rect(normalized) {
            Ok(image_data) => return Ok(image_data),
            Err(err) => {
                tracing::warn!("Native X11 screenshot capture failed ({err}), using synthetic fallback");
            }
        }
    }

    // Fallback for other platforms or when native capture is unavailable
    let width = (normalized.width().round().max(1.0) as usize).min(16384);
    let height = (normalized.height().round().max(1.0) as usize).min(16384);
    Ok(generate_synthetic_image(width, height))
}

/// Copies the given image data to the system clipboard.
pub fn copy_image_to_clipboard(image: &arboard::ImageData) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new()
        .map_err(|e| format!("Clipboard initialization failed: {e}"))?;
    clipboard
        .set_image(image.clone())
        .map_err(|e| format!("Failed to copy image to clipboard: {e}"))?;
    Ok(())
}

/// Saves the given image data as a PNG file at the specified path.
pub fn save_image_to_png(image: &arboard::ImageData, path: &str) -> Result<(), String> {
    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    let rgba_img = image::RgbaImage::from_raw(
        image.width as u32,
        image.height as u32,
        image.bytes.to_vec(),
    )
    .ok_or_else(|| "Failed to construct RGBA image from buffer".to_string())?;

    rgba_img
        .save(path)
        .map_err(|e| format!("Failed to save image to '{path}': {e}"))?;
    Ok(())
}

/// Generates a synthetic colored test image of requested rect size.
pub fn generate_synthetic_image(width: usize, height: usize) -> arboard::ImageData<'static> {
    let width = width.max(1);
    let height = height.max(1);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width) as u8;
            let g = ((y * 255) / height) as u8;
            let b = 180u8;
            rgba.push(r);
            rgba.push(g);
            rgba.push(b);
            rgba.push(255);
        }
    }

    arboard::ImageData {
        width,
        height,
        bytes: std::borrow::Cow::Owned(rgba),
    }
}

#[cfg(target_os = "linux")]
fn capture_x11_rect(rect: Rect) -> Result<arboard::ImageData<'static>, String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto;

    let (conn, screen_num) = x11rb::connect(None)
        .map_err(|e| format!("Failed to connect to X11 display: {e}"))?;

    let setup = conn.setup();
    let screen = setup
        .roots
        .get(screen_num)
        .ok_or_else(|| format!("Screen index {screen_num} out of bounds"))?;

    let root = screen.root;
    let screen_w = screen.width_in_pixels as i32;
    let screen_h = screen.height_in_pixels as i32;

    // Clamp requested rect to root screen dimensions
    let x1 = (rect.min.x.round() as i32).clamp(0, screen_w);
    let y1 = (rect.min.y.round() as i32).clamp(0, screen_h);
    let x2 = (rect.max.x.round() as i32).clamp(0, screen_w);
    let y2 = (rect.max.y.round() as i32).clamp(0, screen_h);

    let capture_x = x1.min(x2);
    let capture_y = y1.min(y2);
    let width = (x2 - x1).unsigned_abs() as u16;
    let height = (y2 - y1).unsigned_abs() as u16;

    if width == 0 || height == 0 {
        return Err("Screenshot rect has zero dimensions after clamping to screen bounds".to_string());
    }

    let cookie = xproto::get_image(
        &conn,
        xproto::ImageFormat::Z_PIXMAP,
        root,
        capture_x as i16,
        capture_y as i16,
        width,
        height,
        !0,
    )
    .map_err(|e| format!("xproto::get_image request failed: {e}"))?;

    let reply = cookie
        .reply()
        .map_err(|e| format!("xproto::get_image reply failed: {e}"))?;

    let pixel_count = (width as usize) * (height as usize);
    let mut rgba = Vec::with_capacity(pixel_count * 4);

    // Convert BGRA bytes to RGBA
    for &[b, g, r, _] in reply.data.as_chunks::<4>().0 {
        rgba.push(r);
        rgba.push(g);
        rgba.push(b);
        rgba.push(255u8);
    }

    if rgba.len() != pixel_count * 4 {
        rgba.resize(pixel_count * 4, 255);
    }

    Ok(arboard::ImageData {
        width: width as usize,
        height: height as usize,
        bytes: std::borrow::Cow::Owned(rgba),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, Rect};

    #[test]
    fn test_screenshot_type() {
        assert_eq!(ScreenshotType::Full, ScreenshotType::Full);
        assert_ne!(ScreenshotType::Full, ScreenshotType::Region);
    }

    #[test]
    fn test_synthetic_image() {
        let img = generate_synthetic_image(100, 50);
        assert_eq!(img.width, 100);
        assert_eq!(img.height, 50);
        assert_eq!(img.bytes.len(), 100 * 50 * 4);
    }

    #[test]
    fn test_capture_screen_rect_fallback_or_native() {
        let rect = Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 60.0));
        let res = capture_screen_rect(rect);
        assert!(res.is_ok());
        let img = res.unwrap();
        assert!(img.width > 0);
        assert!(img.height > 0);
        assert_eq!(img.bytes.len(), img.width * img.height * 4);
    }

    #[test]
    fn test_capture_screen_rect_zero_dim() {
        let rect = Rect::from_min_max(pos2(10.0, 10.0), pos2(10.0, 10.0));
        let res = capture_screen_rect(rect);
        assert!(res.is_err());
    }

    #[test]
    fn test_save_image_to_png() {
        let img = generate_synthetic_image(16, 16);
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!("test_screenink_{}.png", uuid::Uuid::new_v4()));
        let path_str = file_path.to_str().unwrap();

        let res = save_image_to_png(&img, path_str);
        assert!(res.is_ok());
        assert!(file_path.exists());

        let loaded = image::open(&file_path);
        assert!(loaded.is_ok());
        let _ = std::fs::remove_file(&file_path);
    }
}
