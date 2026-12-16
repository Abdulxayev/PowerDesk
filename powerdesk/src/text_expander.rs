//! Text Expander - Define shortcuts that expand to full text snippets

use egui;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Local};

/// A text expansion shortcut
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextShortcut {
    pub id: String,
    pub trigger: String,       // e.g., ";email"
    pub expansion: String,     // e.g., "john@example.com"
    pub label: String,         // e.g., "Work Email"
    pub category: String,      // e.g., "Email", "Code", "General"
    pub enabled: bool,
    pub case_sensitive: bool,
    pub auto_delete_trigger: bool,
    pub created_at: DateTime<Local>,
    pub usage_count: u32,
}

/// Text Expander state
pub struct TextExpander {
    pub shortcuts: Vec<TextShortcut>,
    search_query: String,
    editing_shortcut: Option<usize>,
    new_trigger: String,
    new_expansion: String,
    new_label: String,
    new_category: String,
    show_add_form: bool,
    filter_category: Option<String>,
    global_enabled: bool,
}

impl TextExpander {
    pub fn new() -> Self {
        let mut shortcuts = Vec::new();
        
        // Add some default shortcuts
        shortcuts.push(TextShortcut {
            id: Uuid::new_v4().to_string(),
            trigger: ";email".to_string(),
            expansion: "user@example.com".to_string(),
            label: "Email Address".to_string(),
            category: "Contact".to_string(),
            enabled: true,
            case_sensitive: false,
            auto_delete_trigger: true,
            created_at: Local::now(),
            usage_count: 0,
        });
        
        shortcuts.push(TextShortcut {
            id: Uuid::new_v4().to_string(),
            trigger: ";addr".to_string(),
            expansion: "123 Main Street, City, State 12345".to_string(),
            label: "Home Address".to_string(),
            category: "Contact".to_string(),
            enabled: true,
            case_sensitive: false,
            auto_delete_trigger: true,
            created_at: Local::now(),
            usage_count: 0,
        });
        
        shortcuts.push(TextShortcut {
            id: Uuid::new_v4().to_string(),
            trigger: ";sig".to_string(),
            expansion: "Best regards,\nJohn Doe\nSoftware Engineer\nCompany Inc.".to_string(),
            label: "Email Signature".to_string(),
            category: "Email".to_string(),
            enabled: true,
            case_sensitive: false,
            auto_delete_trigger: true,
            created_at: Local::now(),
            usage_count: 0,
        });

        shortcuts.push(TextShortcut {
            id: Uuid::new_v4().to_string(),
            trigger: ";date".to_string(),
            expansion: "{{DATE}}".to_string(),
            label: "Today's Date".to_string(),
            category: "Date/Time".to_string(),
            enabled: true,
            case_sensitive: false,
            auto_delete_trigger: true,
            created_at: Local::now(),
            usage_count: 0,
        });

        Self {
            shortcuts,
            search_query: String::new(),
            editing_shortcut: None,
            new_trigger: String::new(),
            new_expansion: String::new(),
            new_label: String::new(),
            new_category: "General".to_string(),
            show_add_form: false,
            filter_category: None,
            global_enabled: true,
        }
    }

    pub fn add_shortcut(&mut self) {
        self.show_add_form = true;
        self.new_trigger.clear();
        self.new_expansion.clear();
        self.new_label.clear();
        self.new_category = "General".to_string();
    }

    fn save_new_shortcut(&mut self) {
        if self.new_trigger.is_empty() || self.new_expansion.is_empty() {
            return;
        }

        let shortcut = TextShortcut {
            id: Uuid::new_v4().to_string(),
            trigger: self.new_trigger.clone(),
            expansion: self.new_expansion.clone(),
            label: if self.new_label.is_empty() { 
                self.new_trigger.clone() 
            } else { 
                self.new_label.clone() 
            },
            category: self.new_category.clone(),
            enabled: true,
            case_sensitive: false,
            auto_delete_trigger: true,
            created_at: Local::now(),
            usage_count: 0,
        };

        self.shortcuts.push(shortcut);
        self.show_add_form = false;
        self.new_trigger.clear();
        self.new_expansion.clear();
        self.new_label.clear();
        let _ = self.save_shortcuts();
    }

    fn delete_shortcut(&mut self, index: usize) {
        if index < self.shortcuts.len() {
            self.shortcuts.remove(index);
            let _ = self.save_shortcuts();
        }
    }

    fn save_shortcuts(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(dirs) = directories::ProjectDirs::from("com", "powerdesk", "PowerDesk") {
            let path = dirs.data_dir().join("text_shortcuts.json");
            std::fs::create_dir_all(path.parent().unwrap())?;
            let content = serde_json::to_string_pretty(&self.shortcuts)?;
            std::fs::write(path, content)?;
        }
        Ok(())
    }

    fn get_categories(&self) -> Vec<String> {
        let mut cats: Vec<String> = self.shortcuts
            .iter()
            .map(|s| s.category.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        cats.sort();
        cats
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("✍️ Text Expander");
        ui.add_space(5.0);
        ui.label("Define shortcuts that automatically expand into full text. Replaces TextExpander ($48/yr)!");
        ui.add_space(10.0);

        // Global toggle
        ui.horizontal(|ui| {
            ui.label("Text Expansion:");
            if ui.toggle_value(&mut self.global_enabled, if self.global_enabled { "✅ Enabled" } else { "❌ Disabled" }).changed() {
                // Toggle all shortcuts
            }
        });

        ui.add_space(10.0);

        // Toolbar
        ui.horizontal(|ui| {
            if ui.button("➕ Add New Shortcut").clicked() {
                self.add_shortcut();
            }
            
            ui.separator();
            
            ui.label("🔍");
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Search shortcuts...")
                    .desired_width(200.0),
            );
            
            ui.separator();
            
            // Category filter
            egui::ComboBox::from_id_salt("category_filter")
                .selected_text(self.filter_category.as_deref().unwrap_or("All Categories"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filter_category, None, "All Categories");
                    for cat in self.get_categories() {
                        ui.selectable_value(&mut self.filter_category, Some(cat.clone()), &cat);
                    }
                });
        });

        ui.add_space(10.0);

        // Add form
        if self.show_add_form {
            egui::Frame::NONE
                .fill(egui::Color32::from_rgb(35, 40, 55))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(15.0)
                .show(ui, |ui| {
                    ui.heading("New Shortcut");
                    ui.add_space(10.0);
                    
                    ui.horizontal(|ui| {
                        ui.label("Trigger:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_trigger)
                                .hint_text(";shortcut")
                                .desired_width(200.0),
                        );
                    });
                    ui.add_space(5.0);
                    
                    ui.horizontal(|ui| {
                        ui.label("Label:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_label)
                                .hint_text("Description")
                                .desired_width(200.0),
                        );
                    });
                    ui.add_space(5.0);
                    
                    ui.horizontal(|ui| {
                        ui.label("Category:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_category)
                                .hint_text("General")
                                .desired_width(150.0),
                        );
                    });
                    ui.add_space(5.0);
                    
                    ui.label("Expansion text:");
                    ui.add(
                        egui::TextEdit::multiline(&mut self.new_expansion)
                            .hint_text("Text that will be inserted...")
                            .desired_rows(4)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(10.0);
                    
                    ui.horizontal(|ui| {
                        if ui.button("💾 Save").clicked() {
                            self.save_new_shortcut();
                        }
                        if ui.button("❌ Cancel").clicked() {
                            self.show_add_form = false;
                        }
                    });
                });
            
            ui.add_space(15.0);
        }

        // Shortcuts list
        ui.separator();
        ui.add_space(5.0);
        ui.label(format!("{} shortcuts defined", self.shortcuts.len()));
        ui.add_space(5.0);

        egui::ScrollArea::vertical()
            .max_height(ui.available_height())
            .show(ui, |ui| {
                for (idx, shortcut) in self.shortcuts.iter().enumerate() {
                    // Apply filters
                    if let Some(ref cat) = self.filter_category {
                        if &shortcut.category != cat {
                            continue;
                        }
                    }
                    if !self.search_query.is_empty() {
                        let q = self.search_query.to_lowercase();
                        if !shortcut.trigger.to_lowercase().contains(&q) 
                            && !shortcut.label.to_lowercase().contains(&q)
                            && !shortcut.expansion.to_lowercase().contains(&q) {
                            continue;
                        }
                    }

                    egui::Frame::NONE
                        .fill(egui::Color32::from_rgb(30, 30, 45))
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                // Enabled toggle
                                ui.label(if shortcut.enabled { "✅" } else { "⬜" });
                                
                                // Trigger
                                ui.label(
                                    egui::RichText::new(&shortcut.trigger)
                                        .monospace()
                                        .color(egui::Color32::from_rgb(100, 200, 255))
                                );
                                
                                ui.label("→");
                                
                                // Label
                                ui.label(&shortcut.label);
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    // Category badge
                                    ui.label(
                                        egui::RichText::new(format!("[{}]", shortcut.category))
                                            .small()
                                            .color(egui::Color32::from_rgb(150, 150, 180))
                                    );
                                    
                                    // Usage count
                                    ui.label(format!("Used: {}x", shortcut.usage_count));
                                    
                                    // Actions
                                    if ui.small_button("🗑️").clicked() {
                                        self.delete_shortcut(idx);
                                    }
                                    if ui.small_button("✏️").clicked() {
                                        self.editing_shortcut = Some(idx);
                                    }
                                });
                            });
                            
                            // Expansion preview
                            let preview = if shortcut.expansion.len() > 60 {
                                format!("{}...", &shortcut.expansion[..60])
                            } else {
                                shortcut.expansion.clone()
                            };
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(format!("  Expands to: {}", preview))
                                    .small()
                                    .color(egui::Color32::from_rgb(160, 160, 180))
                            );
                        });
                    
                    ui.add_space(4.0);
                }
            });
    }
}
