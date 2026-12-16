//! Global Hotkey Manager - Register and handle system-wide hotkeys

use std::collections::HashMap;

/// Represents a keyboard shortcut
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct Hotkey {
    pub key: String,
    pub modifiers: Vec<Modifier>,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum Modifier {
    Alt,
    Ctrl,
    Shift,
    Win,
}

/// Action triggered by a hotkey
#[derive(Debug, Clone)]
pub enum HotkeyAction {
    ToggleApp,
    OpenClipboard,
    OpenLauncher,
    OpenTextExpander,
    OpenSystemMonitor,
    OpenColorPicker,
    OpenWindowManager,
    OpenQuickNotes,
    Custom(String),
}

/// Hotkey Manager
pub struct HotkeyManager {
    bindings: HashMap<Hotkey, HotkeyAction>,
    #[cfg(target_os = "windows")]
    registered_ids: Vec<i32>,
}

impl HotkeyManager {
    pub fn new() -> Self {
        let mut bindings = HashMap::new();
        
        // Default bindings
        bindings.insert(
            Hotkey { key: "Space".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::ToggleApp,
        );
        bindings.insert(
            Hotkey { key: "C".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::OpenClipboard,
        );
        bindings.insert(
            Hotkey { key: "T".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::OpenTextExpander,
        );
        bindings.insert(
            Hotkey { key: "S".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::OpenSystemMonitor,
        );
        bindings.insert(
            Hotkey { key: "P".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::OpenColorPicker,
        );
        bindings.insert(
            Hotkey { key: "W".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::OpenWindowManager,
        );
        bindings.insert(
            Hotkey { key: "N".to_string(), modifiers: vec![Modifier::Alt] },
            HotkeyAction::OpenQuickNotes,
        );

        Self {
            bindings,
            #[cfg(target_os = "windows")]
            registered_ids: Vec::new(),
        }
    }

    /// Register all hotkeys with the OS
    pub fn register_all(&mut self) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
            };
            
            for (id, (hotkey, _action)) in self.bindings.iter().enumerate() {
                let mut modifiers = 0u32;
                
                for modifier in &hotkey.modifiers {
                    match modifier {
                        Modifier::Alt => modifiers |= MOD_ALT.0 as u32,
                        Modifier::Ctrl => modifiers |= MOD_CONTROL.0 as u32,
                        Modifier::Shift => modifiers |= MOD_SHIFT.0 as u32,
                        Modifier::Win => modifiers |= MOD_WIN.0 as u32,
                    }
                }
                
                let vk = self.key_to_vk(&hotkey.key);
                
                unsafe {
                    let result = RegisterHotKey(None, id as i32, modifiers, vk);
                    if result.is_err() {
                        return Err(format!("Failed to register hotkey: {:?}", hotkey));
                    }
                    self.registered_ids.push(id as i32);
                }
            }
        }
        
        Ok(())
    }

    /// Unregister all hotkeys
    pub fn unregister_all(&mut self) {
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
            
            for id in &self.registered_ids {
                unsafe {
                    let _ = UnregisterHotKey(None, *id);
                }
            }
            self.registered_ids.clear();
        }
    }

    /// Parse a hotkey string like "Alt+Space" into a Hotkey struct
    pub fn parse_hotkey(input: &str) -> Option<Hotkey> {
        let parts: Vec<&str> = input.split('+').collect();
        if parts.is_empty() {
            return None;
        }

        let mut modifiers = Vec::new();
        let mut key = String::new();

        for part in parts {
            match part.trim().to_lowercase().as_str() {
                "alt" => modifiers.push(Modifier::Alt),
                "ctrl" | "control" => modifiers.push(Modifier::Ctrl),
                "shift" => modifiers.push(Modifier::Shift),
                "win" | "super" | "meta" => modifiers.push(Modifier::Win),
                _ => key = part.trim().to_string(),
            }
        }

        if key.is_empty() {
            return None;
        }

        Some(Hotkey { key, modifiers })
    }

    #[cfg(target_os = "windows")]
    fn key_to_vk(&self, key: &str) -> u32 {
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        
        match key.to_uppercase().as_str() {
            "A" => 0x41,
            "B" => 0x42,
            "C" => 0x43,
            "D" => 0x44,
            "E" => 0x45,
            "F" => 0x46,
            "G" => 0x47,
            "H" => 0x48,
            "I" => 0x49,
            "J" => 0x4A,
            "K" => 0x4B,
            "L" => 0x4C,
            "M" => 0x4D,
            "N" => 0x4E,
            "O" => 0x4F,
            "P" => 0x50,
            "Q" => 0x51,
            "R" => 0x52,
            "S" => 0x53,
            "T" => 0x54,
            "U" => 0x55,
            "V" => 0x56,
            "W" => 0x57,
            "X" => 0x58,
            "Y" => 0x59,
            "Z" => 0x5A,
            "SPACE" => VK_SPACE.0 as u32,
            "ENTER" => VK_RETURN.0 as u32,
            "ESC" | "ESCAPE" => VK_ESCAPE.0 as u32,
            "TAB" => VK_TAB.0 as u32,
            "BACKSPACE" => VK_BACK.0 as u32,
            "DELETE" => VK_DELETE.0 as u32,
            "UP" => VK_UP.0 as u32,
            "DOWN" => VK_DOWN.0 as u32,
            "LEFT" => VK_LEFT.0 as u32,
            "RIGHT" => VK_RIGHT.0 as u32,
            "F1" => VK_F1.0 as u32,
            "F2" => VK_F2.0 as u32,
            "F3" => VK_F3.0 as u32,
            "F4" => VK_F4.0 as u32,
            "F5" => VK_F5.0 as u32,
            "F6" => VK_F6.0 as u32,
            "F7" => VK_F7.0 as u32,
            "F8" => VK_F8.0 as u32,
            "F9" => VK_F9.0 as u32,
            "F10" => VK_F10.0 as u32,
            "F11" => VK_F11.0 as u32,
            "F12" => VK_F12.0 as u32,
            "1" => 0x31,
            "2" => 0x32,
            "3" => 0x33,
            "4" => 0x34,
            "5" => 0x35,
            "6" => 0x36,
            "7" => 0x37,
            "8" => 0x38,
            "9" => 0x39,
            "0" => 0x30,
            _ => 0,
        }
    }

    /// Get all registered bindings
    pub fn get_bindings(&self) -> &HashMap<Hotkey, HotkeyAction> {
        &self.bindings
    }

    /// Add or update a binding
    pub fn set_binding(&mut self, hotkey: Hotkey, action: HotkeyAction) {
        self.bindings.insert(hotkey, action);
    }
}
