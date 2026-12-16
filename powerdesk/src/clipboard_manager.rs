//! Clipboard Manager - Full clipboard history with search, pin, and snippets

use egui;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use arboard::Clipboard;

/// A single clipboard entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: String,
    pub content: String,
    pub content_type: ContentType,
    pub timestamp: DateTime<Local>,
    pub pinned: bool,
    pub label: Option<String>,
    pub source_app: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContentType {
    Text,
    Image,
    Html,
    RichText,
    Files,
}

/// Clipboard Manager state
pub struct ClipboardManager {
    pub history: Vec<ClipboardEntry>,
    search_query: String,
    selected_entry: Option<usize>,
    clipboard: Option<Clipboard>,
    filter_type: Option<ContentType>,
    show_pinned_only: bool,
}

impl ClipboardManager {
    pub fn new() -> Self {
        let clipboard = Clipboard::new().ok();
        
        // Load history from disk
        let history = Self::load_history().unwrap_or_default();
        
        Self {
            history,
            search_query: String::new(),
            selected_entry: None,
            clipboard,
            filter_type: None,
            show_pinned_only: false,
        }
    }

    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    pub fn clear_history(&mut self) {
        self.history.retain(|e| e.pinned);
        let _ = Self::save_history(&self.history);
    }

    /// Add a new entry to clipboard history
    pub fn add_entry(&mut self, content: String, content_type: ContentType) {
        // Check for duplicates (move to top if exists)
        if let Some(pos) = self.history.iter().position(|e| e.content == content) {
            let mut entry = self.history.remove(pos);
            entry.timestamp = Local::now();
            self.history.insert(0, entry);
        } else {
            let entry = ClipboardEntry {
                id: Uuid::new_v4().to_string(),
                content,
                content_type,
                timestamp: Local::now(),
                pinned: false,
                label: None,
                source_app: None,
            };
            self.history.insert(0, entry);
        }

        // Trim to max size
        if self.history.len() > 500 {
            self.history.truncate(500);
        }

        let _ = Self::save_history(&self.history);
    }

    /// Copy entry content to system clipboard
    pub fn copy_entry(&mut self, index: usize) {
        if let Some(entry) = self.history.get(index) {
            if let Some(ref mut clipboard) = self.clipboard {
                let _ = clipboard.set_text(&entry.content);
            }
        }
    }

    /// Toggle pin status
    pub fn toggle_pin(&mut self, index: usize) {
        if let Some(entry) = self.history.get_mut(index) {
            entry.pinned = !entry.pinned;
            let _ = Self::save_history(&self.history);
        }
    }

    /// Delete an entry
    pub fn delete_entry(&mut self, index: usize) {
        if index < self.history.len() {
            self.history.remove(index);
            let _ = Self::save_history(&self.history);
        }
    }

    /// Get filtered entries
    fn filtered_entries(&self) -> Vec<(usize, &ClipboardEntry)> {
        self.history
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                // Filter by pinned
                if self.show_pinned_only && !entry.pinned {
                    return false;
                }
                // Filter by type
                if let Some(ref filter_type) = self.filter_type {
                    if entry.content_type != *filter_type {
                        return false;
                    }
                }
                // Filter by search
                if !self.search_query.is_empty() {
                    if !entry.content.to_lowercase().contains(&self.search_query.to_lowercase()) {
                        if let Some(ref label) = entry.label {
                            if !label.to_lowercase().contains(&self.search_query.to_lowercase()) {
                                return false;
                            }
                        } else {
                            return false;
                        }
                    }
                }
                true
            })
            .collect()
    }

    fn load_history() -> Option<Vec<ClipboardEntry>> {
        let path = directories::ProjectDirs::from("com", "powerdesk", "PowerDesk")?
            .data_dir()
            .join("clipboard_history.json");
        let content = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    fn save_history(history: &[ClipboardEntry]) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(dirs) = directories::ProjectDirs::from("com", "powerdesk", "PowerDesk") {
            let path = dirs.data_dir().join("clipboard_history.json");
            std::fs::create_dir_all(path.parent().unwrap())?;
            let content = serde_json::to_string(history)?;
            std::fs::write(path, content)?;
        }
        Ok(())
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📋 Clipboard Manager");
        ui.add_space(10.0);

        // Toolbar
        ui.horizontal(|ui| {
            ui.label("🔍");
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Search clipboard history...")
                    .desired_width(250.0),
            );
            
            ui.separator();
            
            // Filter buttons
            if ui.toggle_value(&mut self.show_pinned_only, "📌 Pinned").changed() {}
            
            ui.separator();
            
            // Type filter
            egui::ComboBox::from_id_salt("type_filter")
                .selected_text(match &self.filter_type {
                    Some(ContentType::Text) => "Text",
                    Some(ContentType::Image) => "Images",
                    Some(ContentType::Html) => "HTML",
                    Some(ContentType::RichText) => "Rich Text",
                    Some(ContentType::Files) => "Files",
                    None => "All Types",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filter_type, None, "All Types");
                    ui.selectable_value(&mut self.filter_type, Some(ContentType::Text), "Text");
                    ui.selectable_value(&mut self.filter_type, Some(ContentType::Image), "Images");
                    ui.selectable_value(&mut self.filter_type, Some(ContentType::Html), "HTML");
                });
            
            ui.separator();
            
            if ui.button("🗑️ Clear All").clicked() {
                self.clear_history();
            }
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{} items", self.history.len()));
            });
        });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(5.0);

        // Clipboard history list
        egui::ScrollArea::vertical()
            .max_height(ui.available_height())
            .show(ui, |ui| {
                let entries = self.filtered_entries();
                
                if entries.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label("No clipboard items found. Start copying to build your history!");
                    });
                    return;
                }

                for (idx, entry) in entries {
                    let is_selected = self.selected_entry == Some(idx);
                    
                    egui::Frame::NONE
                        .fill(if is_selected { 
                            egui::Color32::from_rgb(50, 50, 80) 
                        } else { 
                            egui::Color32::from_rgb(30, 30, 45) 
                        })
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                // Pin indicator
                                if entry.pinned {
                                    ui.label("📌");
                                }
                                
                                // Type icon
                                let type_icon = match entry.content_type {
                                    ContentType::Text => "📄",
                                    ContentType::Image => "🖼️",
                                    ContentType::Html => "🌐",
                                    ContentType::RichText => "📝",
                                    ContentType::Files => "📁",
                                };
                                ui.label(type_icon);
                                
                                // Content preview
                                let preview = if entry.content.len() > 80 {
                                    format!("{}...", &entry.content[..80])
                                } else {
                                    entry.content.clone()
                                };
                                
                                if let Some(ref label) = entry.label {
                                    ui.label(format!("{} - {}", label, preview));
                                } else {
                                    ui.label(preview);
                                }
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    // Timestamp
                                    ui.label(entry.timestamp.format("%H:%M:%S").to_string());
                                    
                                    // Action buttons
                                    if ui.small_button("📋 Copy").clicked() {
                                        self.copy_entry(idx);
                                    }
                                    if ui.small_button(if entry.pinned { "📌" } else { "📍" }).clicked() {
                                        self.toggle_pin(idx);
                                    }
                                    if ui.small_button("🗑️").clicked() {
                                        self.delete_entry(idx);
                                    }
                                });
                            });
                        });
                    
                    ui.add_space(4.0);
                }
            });
    }
}
