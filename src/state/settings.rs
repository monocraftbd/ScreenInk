use crate::state::background::BgPatternType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Storage destination preference for captured screenshots.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScreenshotStorage {
    #[default]
    Clipboard,
    Folder(String),
}

pub use crate::ui::toolbar_state::ToolbarOrientation;

fn default_toolbar_border_visible() -> bool {
    true
}

fn default_toolbar_rounding() -> f32 {
    16.0
}

fn default_toolbar_opacity() -> u8 {
    255
}

fn default_whiteboard_color() -> [u8; 3] {
    [252, 252, 254]
}

fn default_blackboard_color() -> [u8; 3] {
    [20, 21, 28]
}

/// Persistent user settings for the ScreenInk application.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub screenshot_storage: ScreenshotStorage,
    pub remember_content_after_exit: bool,
    pub show_cursor_highlight: bool,
    pub mouse_wheel_cycling: bool,
    pub start_on_login: bool,
    /// RGB color values for theme accent (default [76, 217, 100], vibrant lime green).
    pub theme_accent: [u8; 3],
    /// Configured global & local hotkey shortcuts mapping action name to key combination.
    pub shortcuts: HashMap<String, String>,
    #[serde(default)]
    pub toolbar_orientation: ToolbarOrientation,
    /// Whether the toolbar outer border / outline is drawn.
    #[serde(default = "default_toolbar_border_visible")]
    pub toolbar_border_visible: bool,
    /// Corner rounding radius for the toolbar frame in pixels.
    #[serde(default = "default_toolbar_rounding")]
    pub toolbar_rounding: f32,
    /// Toolbar background opacity from 0 (fully transparent) to 255 (fully opaque).
    #[serde(default = "default_toolbar_opacity")]
    pub toolbar_opacity: u8,
    /// Background blur / frosted glass intensity for the toolbar.
    #[serde(default)]
    pub toolbar_blur_amount: f32,
    /// Whether native platform backdrop blur (Windows Mica / Acrylic) is enabled.
    #[serde(default)]
    pub background_blur: bool,
    /// Grid/texture pattern style applied to Whiteboard canvas background.
    #[serde(default)]
    pub whiteboard_pattern: BgPatternType,
    /// Grid/texture pattern style applied to Blackboard canvas background.
    #[serde(default)]
    pub blackboard_pattern: BgPatternType,
    /// Background color of the Whiteboard surface in RGB.
    #[serde(default = "default_whiteboard_color")]
    pub whiteboard_color: [u8; 3],
    /// Background color of the Blackboard surface in RGB.
    #[serde(default = "default_blackboard_color")]
    pub blackboard_color: [u8; 3],
    /// Whether clicking close minimizes to system tray instead of exiting.
    #[serde(default)]
    pub close_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut shortcuts = HashMap::new();
        shortcuts.insert("Whiteboard".to_string(), "Ctrl+Shift+W".to_string());
        shortcuts.insert("Laser Pointer".to_string(), "L".to_string());
        shortcuts.insert("Undo".to_string(), "Ctrl+Z".to_string());
        shortcuts.insert("Redo".to_string(), "Ctrl+Y".to_string());
        shortcuts.insert("Clear All".to_string(), "Ctrl+Shift+Delete".to_string());
        shortcuts.insert("Pen".to_string(), "P".to_string());
        shortcuts.insert("Shapes".to_string(), "U".to_string());

        Self {
            screenshot_storage: ScreenshotStorage::Clipboard,
            remember_content_after_exit: false,
            show_cursor_highlight: false,
            mouse_wheel_cycling: true,
            start_on_login: false,
            theme_accent: [76, 217, 100],
            shortcuts,
            toolbar_orientation: ToolbarOrientation::Horizontal,
            toolbar_border_visible: true,
            toolbar_rounding: 16.0,
            toolbar_opacity: 255,
            toolbar_blur_amount: 0.0,
            background_blur: false,
            whiteboard_pattern: BgPatternType::DotsGrid,
            blackboard_pattern: BgPatternType::DotsGrid,
            whiteboard_color: [252, 252, 254],
            blackboard_color: [20, 21, 28],
            close_to_tray: false,
        }
    }
}

impl AppSettings {
    /// Returns the standard config file path `~/.config/screenink/settings.json`,
    /// or `./screenink_settings.json` if user directories are inaccessible.
    pub fn config_path() -> PathBuf {
        if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home)
                .join(".config")
                .join("screenink")
                .join("settings.json")
        } else if let Ok(profile) = std::env::var("USERPROFILE") {
            PathBuf::from(profile)
                .join(".config")
                .join("screenink")
                .join("settings.json")
        } else {
            PathBuf::from("screenink_settings.json")
        }
    }

    /// Loads application settings from disk, falling back to defaults if not found or corrupted.
    pub fn load() -> Self {
        let primary_path = Self::config_path();
        if primary_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&primary_path) {
                if let Ok(settings) = serde_json::from_str::<AppSettings>(&content) {
                    return settings;
                }
            }
        }

        let fallback_path = PathBuf::from("screenink_settings.json");
        if fallback_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&fallback_path) {
                if let Ok(settings) = serde_json::from_str::<AppSettings>(&content) {
                    return settings;
                }
            }
        }

        Self::default()
    }

    /// Serializes and saves application settings to disk using JSON format.
    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let primary_path = Self::config_path();

        if let Some(parent) = primary_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        match std::fs::write(&primary_path, &json) {
            Ok(()) => Ok(()),
            Err(primary_err) => {
                let fallback_path = PathBuf::from("screenink_settings.json");
                std::fs::write(&fallback_path, &json).map_err(|fallback_err| {
                    format!(
                        "Failed to save settings to primary path {:?} ({}) and fallback path {:?} ({})",
                        primary_path, primary_err, fallback_path, fallback_err
                    )
                })
            }
        }
    }

    /// Helper to get the theme accent as an egui Color32.
    pub fn theme_accent_color(&self) -> egui::Color32 {
        egui::Color32::from_rgb(
            self.theme_accent[0],
            self.theme_accent[1],
            self.theme_accent[2],
        )
    }

    /// Helper to set the theme accent from an egui Color32.
    pub fn set_theme_accent(&mut self, color: egui::Color32) {
        self.theme_accent = [color.r(), color.g(), color.b()];
    }

    /// Helper to get the whiteboard background color as an egui Color32.
    pub fn whiteboard_color(&self) -> egui::Color32 {
        egui::Color32::from_rgb(
            self.whiteboard_color[0],
            self.whiteboard_color[1],
            self.whiteboard_color[2],
        )
    }

    /// Helper to set the whiteboard background color from an egui Color32.
    pub fn set_whiteboard_color(&mut self, color: egui::Color32) {
        self.whiteboard_color = [color.r(), color.g(), color.b()];
    }

    /// Helper to get the blackboard background color as an egui Color32.
    pub fn blackboard_color(&self) -> egui::Color32 {
        egui::Color32::from_rgb(
            self.blackboard_color[0],
            self.blackboard_color[1],
            self.blackboard_color[2],
        )
    }

    /// Helper to set the blackboard background color from an egui Color32.
    pub fn set_blackboard_color(&mut self, color: egui::Color32) {
        self.blackboard_color = [color.r(), color.g(), color.b()];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_settings_default_values() {
        let settings = AppSettings::default();
        assert_eq!(settings.theme_accent, [76, 217, 100]);
        assert_eq!(settings.screenshot_storage, ScreenshotStorage::Clipboard);
        assert!(!settings.remember_content_after_exit);
        assert!(!settings.show_cursor_highlight);
        assert!(settings.mouse_wheel_cycling);
        assert!(!settings.start_on_login);
        assert!(settings.shortcuts.contains_key("Whiteboard"));
        assert!(settings.shortcuts.contains_key("Pen"));
        assert_eq!(settings.toolbar_orientation, ToolbarOrientation::Horizontal);
        assert!(settings.toolbar_border_visible);
        assert_eq!(settings.toolbar_rounding, 16.0);
        assert_eq!(settings.toolbar_opacity, 255);
        assert_eq!(settings.toolbar_blur_amount, 0.0);
        assert!(!settings.background_blur);
        assert_eq!(settings.whiteboard_pattern, BgPatternType::DotsGrid);
        assert_eq!(settings.blackboard_pattern, BgPatternType::DotsGrid);
    }

    #[test]
    fn test_app_settings_json_serialization() {
        let settings = AppSettings::default();
        let json = serde_json::to_string_pretty(&settings).unwrap();
        let loaded: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings, loaded);
    }

    #[test]
    fn test_app_settings_backward_compatibility() {
        // Legacy JSON without toolbar_border_visible, toolbar_rounding, toolbar_opacity,
        // toolbar_blur_amount, whiteboard_pattern, blackboard_pattern, toolbar_orientation
        let legacy_json = r#"{
            "screenshot_storage": "Clipboard",
            "remember_content_after_exit": false,
            "show_cursor_highlight": true,
            "mouse_wheel_cycling": false,
            "start_on_login": false,
            "theme_accent": [255, 60, 60],
            "shortcuts": {
                "Pen": "P"
            }
        }"#;

        let loaded: AppSettings = serde_json::from_str(legacy_json).expect("Should deserialize legacy JSON");
        assert_eq!(loaded.toolbar_orientation, ToolbarOrientation::Horizontal);
        assert!(loaded.toolbar_border_visible);
        assert_eq!(loaded.toolbar_rounding, 16.0);
        assert_eq!(loaded.toolbar_opacity, 255);
        assert_eq!(loaded.toolbar_blur_amount, 0.0);
        assert!(!loaded.background_blur);
        assert_eq!(loaded.whiteboard_pattern, BgPatternType::DotsGrid);
        assert_eq!(loaded.blackboard_pattern, BgPatternType::DotsGrid);
        assert!(loaded.show_cursor_highlight);
        assert_eq!(loaded.theme_accent, [255, 60, 60]);
    }

    #[test]
    fn test_app_settings_custom_values_serialization() {
        let settings = AppSettings {
            toolbar_border_visible: false,
            toolbar_rounding: 24.0,
            toolbar_opacity: 200,
            toolbar_blur_amount: 15.5,
            background_blur: true,
            whiteboard_pattern: BgPatternType::GraphPaperDashed,
            blackboard_pattern: BgPatternType::CarbonFiber,
            ..AppSettings::default()
        };

        let json = serde_json::to_string(&settings).unwrap();
        let loaded: AppSettings = serde_json::from_str(&json).unwrap();

        assert!(!loaded.toolbar_border_visible);
        assert_eq!(loaded.toolbar_rounding, 24.0);
        assert_eq!(loaded.toolbar_opacity, 200);
        assert_eq!(loaded.toolbar_blur_amount, 15.5);
        assert!(loaded.background_blur);
        assert_eq!(loaded.whiteboard_pattern, BgPatternType::GraphPaperDashed);
        assert_eq!(loaded.blackboard_pattern, BgPatternType::CarbonFiber);
        assert_eq!(settings, loaded);
    }

    #[test]
    fn test_background_blur_setting_serde() {
        let mut settings = AppSettings::default();
        assert!(!settings.background_blur);

        // Verify setting can be toggled to true and serialized/deserialized
        settings.background_blur = true;
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("\"background_blur\":true"));

        let deserialized: AppSettings = serde_json::from_str(&json).unwrap();
        assert!(deserialized.background_blur);

        // Verify toggled back to false
        settings.background_blur = false;
        let json_false = serde_json::to_string(&settings).unwrap();
        assert!(json_false.contains("\"background_blur\":false"));

        let deserialized_false: AppSettings = serde_json::from_str(&json_false).unwrap();
        assert!(!deserialized_false.background_blur);
    }
}
