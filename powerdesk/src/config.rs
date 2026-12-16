//! Application Configuration

use serde::{Deserialize, Serialize};
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Theme {
    Dark,
    Light,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    // General
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub theme: Theme,
    
    // Hotkeys
    pub hotkey_toggle: String,
    pub hotkey_clipboard: String,
    pub hotkey_launcher: String,
    pub hotkey_color_picker: String,
    pub hotkey_text_expander: String,
    pub hotkey_system_monitor: String,
    pub hotkey_window_manager: String,
    pub hotkey_quick_notes: String,
    
    // Clipboard
    pub clipboard_max_items: usize,
    pub clipboard_save_images: bool,
    pub clipboard_sync_enabled: bool,
    
    // Text Expander
    pub text_expander_enabled: bool,
    pub text_expander_trigger: String,
    
    // System Monitor
    pub monitor_refresh_rate_ms: u64,
    pub monitor_show_in_tray: bool,
    
    // Window Manager
    pub window_snap_enabled: bool,
    pub window_gap_size: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            minimize_to_tray: true,
            theme: Theme::Dark,
            
            hotkey_toggle: "Alt+Space".to_string(),
            hotkey_clipboard: "Alt+C".to_string(),
            hotkey_launcher: "Alt+Space".to_string(),
            hotkey_color_picker: "Alt+P".to_string(),
            hotkey_text_expander: "Alt+T".to_string(),
            hotkey_system_monitor: "Alt+S".to_string(),
            hotkey_window_manager: "Alt+W".to_string(),
            hotkey_quick_notes: "Alt+N".to_string(),
            
            clipboard_max_items: 500,
            clipboard_save_images: true,
            clipboard_sync_enabled: false,
            
            text_expander_enabled: true,
            text_expander_trigger: "\\".to_string(),
            
            monitor_refresh_rate_ms: 1000,
            monitor_show_in_tray: true,
            
            window_snap_enabled: true,
            window_gap_size: 8,
        }
    }
}

impl Config {
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "powerdesk", "PowerDesk")
            .map(|dirs| dirs.config_dir().join("config.json"))
    }

    pub fn load() -> Option<Self> {
        let path = Self::config_path()?;
        let content = fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let content = serde_json::to_string_pretty(self)?;
            fs::write(path, content)?;
        }
        Ok(())
    }
}
