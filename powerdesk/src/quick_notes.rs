//! Quick Notes - Floating sticky notes with rich text support

use egui;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Local};
use uuid::Uuid;

/// A quick note
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub color: NoteColor,
    pub pinned: bool,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NoteColor {
    Yellow,
    Blue,
    Green,
    Pink,
    Purple,
    Orange,
    White,
}

impl NoteColor {
    pub fn to_egui(&self) -> egui::Color32 {
        match self {
            NoteColor::Yellow => egui::Color32::from_rgb(255, 245, 150),
            NoteColor::Blue => egui::Color32::from_rgb(150, 200, 255),
            NoteColor::Green => egui::Color32::from_rgb(150, 255, 180),
            NoteColor::Pink => egui::Color32::from_rgb(255, 180, 200),
            NoteColor::Purple => egui::Color32::from_rgb(200, 170, 255),
            NoteColor::Orange => egui::Color32::from_rgb(255, 200, 130),
            NoteColor::White => egui::Color32::from_rgb(240, 240, 240),
        }
    }
}

/// Quick Notes state
pub struct QuickNotes {
    pub notes: Vec<Note>,
    editing_note: Option<usize>,
    new_title: String,
    new_content: String,
    search_query: String,
    filter_tag: Option<String>,
    show_archived: bool,
}

impl QuickNotes {
    pub fn new() -> Self {
        let mut notes = Vec::new();
        
        // Add sample notes
        notes.push(Note {
            id: Uuid::new_v4().to_string(),
            title: "Welcome to Quick Notes!".to_string(),
            content: "This is your first note. You can:\n\n• Create multiple notes\n• Color-code them\n• Add tags for organization\n• Pin important notes\n• Search through all notes\n\nPress Ctrl+N to create a new note quickly!".to_string(),
            color: NoteColor::Yellow,
            pinned: true,
            created_at: Local::now(),
            updated_at: Local::now(),
            tags: vec!["welcome".to_string(), "tips".to_string()],
        });
        
        notes.push(Note {
            id: Uuid::new_v4().to_string(),
            title: "Meeting Notes".to_string(),
            content: "Discuss project timeline\n- Review Q4 goals\n- Assign new tasks\n- Budget review\n\nAction items:\n1. Send follow-up email\n2. Update project board\n3. Schedule next meeting".to_string(),
            color: NoteColor::Blue,
            pinned: false,
            created_at: Local::now(),
            updated_at: Local::now(),
            tags: vec!["work".to_string(), "meetings".to_string()],
        });

        notes.push(Note {
            id: Uuid::new_v4().to_string(),
            title: "Shopping List".to_string(),
            content: "☐ Milk\n☐ Eggs\n☐ Bread\n☐ Coffee\n☐ Fruits\n☐ Vegetables".to_string(),
            color: NoteColor::Green,
            pinned: false,
            created_at: Local::now(),
            updated_at: Local::now(),
            tags: vec!["personal".to_string()],
        });

        Self {
            notes,
            editing_note: None,
            new_title: String::new(),
            new_content: String::new(),
            search_query: String::new(),
            filter_tag: None,
            show_archived: false,
        }
    }

    pub fn add_note(&mut self) {
        let note = Note {
            id: Uuid::new_v4().to_string(),
            title: "New Note".to_string(),
            content: String::new(),
            color: NoteColor::Yellow,
            pinned: false,
            created_at: Local::now(),
            updated_at: Local::now(),
            tags: Vec::new(),
        };
        self.notes.insert(0, note);
        self.editing_note = Some(0);
        self.new_title = "New Note".to_string();
        self.new_content = String::new();
    }

    fn delete_note(&mut self, index: usize) {
        if index < self.notes.len() {
            self.notes.remove(index);
            self.editing_note = None;
            let _ = self.save_notes();
        }
    }

    fn save_notes(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(dirs) = directories::ProjectDirs::from("com", "powerdesk", "PowerDesk") {
            let path = dirs.data_dir().join("quick_notes.json");
            std::fs::create_dir_all(path.parent().unwrap())?;
            let content = serde_json::to_string_pretty(&self.notes)?;
            std::fs::write(path, content)?;
        }
        Ok(())
    }

    fn get_all_tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = self.notes
            .iter()
            .flat_map(|n| n.tags.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        tags.sort();
        tags
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📝 Quick Notes");
        ui.add_space(5.0);
        ui.label("Create and manage floating sticky notes for quick information capture");
        ui.add_space(10.0);

        // Toolbar
        ui.horizontal(|ui| {
            if ui.button("➕ New Note").clicked() {
                self.add_note();
            }
            
            ui.separator();
            
            ui.label("🔍");
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Search notes...")
                    .desired_width(200.0),
            );
            
            ui.separator();
            
            // Tag filter
            egui::ComboBox::from_id_salt("tag_filter")
                .selected_text(self.filter_tag.as_deref().unwrap_or("All Tags"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filter_tag, None, "All Tags");
                    for tag in self.get_all_tags() {
                        ui.selectable_value(&mut self.filter_tag, Some(tag.clone()), &tag);
                    }
                });
        });

        ui.add_space(10.0);

        // If editing a note
        if let Some(edit_idx) = self.editing_note {
            if edit_idx < self.notes.len() {
                self.show_note_editor(ui, edit_idx);
                return;
            }
        }

        // Notes grid
        egui::ScrollArea::vertical()
            .max_height(ui.available_height())
            .show(ui, |ui| {
                // Sort: pinned first, then by updated_at
                let mut indices: Vec<usize> = (0..self.notes.len()).collect();
                indices.sort_by(|&a, &b| {
                    let note_a = &self.notes[a];
                    let note_b = &self.notes[b];
                    if note_a.pinned != note_b.pinned {
                        return note_b.pinned.cmp(&note_a.pinned);
                    }
                    note_b.updated_at.cmp(&note_a.updated_at)
                });

                // Wrap in a grid-like layout
                let columns = 3;
                let mut row_notes: Vec<usize> = Vec::new();

                for &idx in &indices {
                    let note = &self.notes[idx];
                    
                    // Apply filters
                    if !self.search_query.is_empty() {
                        let q = self.search_query.to_lowercase();
                        if !note.title.to_lowercase().contains(&q) 
                            && !note.content.to_lowercase().contains(&q) {
                            continue;
                        }
                    }
                    if let Some(ref tag) = self.filter_tag {
                        if !note.tags.contains(tag) {
                            continue;
                        }
                    }

                    row_notes.push(idx);

                    if row_notes.len() == columns {
                        ui.horizontal(|ui| {
                            for &note_idx in &row_notes {
                                self.show_note_card(ui, note_idx);
                            }
                        });
                        row_notes.clear();
                        ui.add_space(8.0);
                    }
                }

                // Remaining notes in last row
                if !row_notes.is_empty() {
                    ui.horizontal(|ui| {
                        for &note_idx in &row_notes {
                            self.show_note_card(ui, note_idx);
                        }
                    });
                }

                if self.notes.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label("No notes yet. Click 'New Note' to get started!");
                    });
                }
            });
    }

    fn show_note_card(&mut self, ui: &mut egui::Ui, idx: usize) {
        let note = &self.notes[idx];
        
        let frame = egui::Frame::NONE
            .fill(note.color.to_egui().linear_multiply(0.15))
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(10.0);
        
        let response = frame.show(ui, |ui| {
            ui.set_min_width(180.0);
            ui.set_min_height(120.0);
            
            // Header
            ui.horizontal(|ui| {
                if note.pinned {
                    ui.label("📌");
                }
                ui.label(egui::RichText::new(&note.title).strong());
            });
            
            ui.add_space(5.0);
            
            // Content preview
            let preview = if note.content.len() > 100 {
                format!("{}...", &note.content[..100])
            } else {
                note.content.clone()
            };
            ui.label(egui::RichText::new(preview).small());
            
            ui.add_space(5.0);
            
            // Tags
            if !note.tags.is_empty() {
                ui.horizontal(|ui| {
                    for tag in &note.tags {
                        ui.label(egui::RichText::new(format!("#{}", tag))
                            .small()
                            .color(egui::Color32::from_rgb(100, 150, 255)));
                    }
                });
            }
            
            // Footer
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(egui::RichText::new(note.updated_at.format("%b %d, %H:%M").to_string())
                    .small()
                    .color(egui::Color32::GRAY));
            });
        }).response;

        if response.clicked() {
            self.editing_note = Some(idx);
            self.new_title = self.notes[idx].title.clone();
            self.new_content = self.notes[idx].content.clone();
        }
    }

    fn show_note_editor(&mut self, ui: &mut egui::Ui, idx: usize) {
        let note = &self.notes[idx];
        
        egui::Frame::NONE
            .fill(note.color.to_egui().linear_multiply(0.1))
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(15.0)
            .show(ui, |ui| {
                // Title
                ui.horizontal(|ui| {
                    ui.label("Title:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_title)
                            .desired_width(f32::INFINITY)
                            .font(egui::FontId::proportional(18.0)),
                    );
                });
                
                ui.add_space(10.0);
                
                // Content
                ui.label("Content:");
                ui.add(
                    egui::TextEdit::multiline(&mut self.new_content)
                        .desired_width(f32::INFINITY)
                        .desired_rows(12)
                        .font(egui::FontId::proportional(14.0)),
                );
                
                ui.add_space(10.0);
                
                // Color selection
                ui.horizontal(|ui| {
                    ui.label("Color:");
                    let colors = [
                        (NoteColor::Yellow, "🟡"),
                        (NoteColor::Blue, "🔵"),
                        (NoteColor::Green, "🟢"),
                        (NoteColor::Pink, "🩷"),
                        (NoteColor::Purple, "🟣"),
                        (NoteColor::Orange, "🟠"),
                        (NoteColor::White, "⚪"),
                    ];
                    for (color, emoji) in colors {
                        if ui.button(emoji).clicked() {
                            self.notes[idx].color = color;
                        }
                    }
                });
                
                ui.add_space(10.0);
                
                // Actions
                ui.horizontal(|ui| {
                    if ui.button("💾 Save").clicked() {
                        self.notes[idx].title = self.new_title.clone();
                        self.notes[idx].content = self.new_content.clone();
                        self.notes[idx].updated_at = Local::now();
                        self.editing_note = None;
                        let _ = self.save_notes();
                    }
                    
                    if ui.button(if self.notes[idx].pinned { "📌 Unpin" } else { "📍 Pin" }).clicked() {
                        self.notes[idx].pinned = !self.notes[idx].pinned;
                        let _ = self.save_notes();
                    }
                    
                    if ui.button("🗑️ Delete").clicked() {
                        self.delete_note(idx);
                    }
                    
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("❌ Cancel").clicked() {
                            self.editing_note = None;
                        }
                    });
                });
            });
    }
}
