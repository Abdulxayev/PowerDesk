//! Color Picker - Pick any color from screen, with history and format conversion

use egui;
use serde::{Deserialize, Serialize};

/// A picked color entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorEntry {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
    pub name: Option<String>,
}

impl ColorEntry {
    pub fn hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
    
    pub fn rgb(&self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }
    
    pub fn rgba(&self) -> String {
        format!("rgba({}, {}, {}, {:.2})", self.r, self.g, self.b, self.a as f32 / 255.0)
    }
    
    pub fn hsl(&self) -> String {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        
        let l = (max + min) / 2.0;
        
        let h = if delta == 0.0 {
            0.0
        } else if max == r {
            60.0 * (((g - b) / delta) % 6.0)
        } else if max == g {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };
        
        let h = if h < 0.0 { h + 360.0 } else { h };
        
        let s = if delta == 0.0 {
            0.0
        } else {
            delta / (1.0 - (2.0 * l - 1.0).abs())
        };
        
        format!("hsl({:.0}, {:.0}%, {:.0}%)", h, s * 100.0, l * 100.0)
    }
    
    pub fn to_egui_color(&self) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(self.r, self.g, self.b, self.a)
    }
}

/// Color Picker state
pub struct ColorPicker {
    pub current_color: ColorEntry,
    pub history: Vec<ColorEntry>,
    pub is_picking: bool,
    color_r: f32,
    color_g: f32,
    color_b: f32,
    color_a: f32,
    copied_format: Option<String>,
    show_palette: bool,
}

impl ColorPicker {
    pub fn new() -> Self {
        Self {
            current_color: ColorEntry {
                r: 100, g: 150, b: 255, a: 255,
                name: None,
            },
            history: vec![
                ColorEntry { r: 255, g: 0, b: 0, a: 255, name: Some("Red".to_string()) },
                ColorEntry { r: 0, g: 255, b: 0, a: 255, name: Some("Green".to_string()) },
                ColorEntry { r: 0, g: 0, b: 255, a: 255, name: Some("Blue".to_string()) },
                ColorEntry { r: 255, g: 255, b: 0, a: 255, name: Some("Yellow".to_string()) },
                ColorEntry { r: 128, g: 0, b: 128, a: 255, name: Some("Purple".to_string()) },
                ColorEntry { r: 255, g: 165, b: 0, a: 255, name: Some("Orange".to_string()) },
            ],
            is_picking: false,
            color_r: 100.0,
            color_g: 150.0,
            color_b: 255.0,
            color_a: 255.0,
            copied_format: None,
            show_palette: true,
        }
    }

    pub fn start_picking(&mut self) {
        self.is_picking = true;
    }

    fn update_from_sliders(&mut self) {
        self.current_color = ColorEntry {
            r: self.color_r as u8,
            g: self.color_g as u8,
            b: self.color_b as u8,
            a: self.color_a as u8,
            name: None,
        };
    }

    fn add_to_history(&mut self) {
        let entry = self.current_color.clone();
        // Avoid duplicates
        if !self.history.iter().any(|c| c.r == entry.r && c.g == entry.g && c.b == entry.b) {
            self.history.insert(0, entry);
            if self.history.len() > 50 {
                self.history.truncate(50);
            }
        }
    }

    fn copy_to_clipboard(&mut self, text: &str) {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            let _ = clipboard.set_text(text);
            self.copied_format = Some(text.to_string());
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎨 Color Picker");
        ui.add_space(5.0);
        ui.label("Pick colors, convert formats, and build your palette. Replaces expensive color tools!");
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            // Color picker area
            ui.vertical(|ui| {
                // Color preview
                let preview_size = egui::vec2(120.0, 120.0);
                let (rect, _) = ui.allocate_exact_size(preview_size, egui::Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    egui::Rounding::same(8.0),
                    self.current_color.to_egui_color(),
                );
                ui.painter().rect_stroke(
                    rect,
                    egui::Rounding::same(8.0),
                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                );
                
                ui.add_space(10.0);
                
                // Sliders
                ui.label("Color Channels:");
                ui.add_space(5.0);
                
                let r_changed = ui.add(egui::Slider::new(&mut self.color_r, 0.0..=255.0)
                    .text("R")
                    .color(egui::Color32::from_rgb(255, 0, 0))
                ).changed();
                
                let g_changed = ui.add(egui::Slider::new(&mut self.color_g, 0.0..=255.0)
                    .text("G")
                    .color(egui::Color32::from_rgb(0, 255, 0))
                ).changed();
                
                let b_changed = ui.add(egui::Slider::new(&mut self.color_b, 0.0..=255.0)
                    .text("B")
                    .color(egui::Color32::from_rgb(0, 0, 255))
                ).changed();
                
                ui.add(egui::Slider::new(&mut self.color_a, 0.0..=255.0)
                    .text("A")
                    .color(egui::Color32::from_rgb(128, 128, 128))
                );
                
                if r_changed || g_changed || b_changed {
                    self.update_from_sliders();
                }
                
                ui.add_space(10.0);
                
                // Actions
                ui.horizontal(|ui| {
                    if ui.button("📋 Add to History").clicked() {
                        self.add_to_history();
                    }
                    if ui.button("🎯 Pick from Screen").clicked() {
                        self.start_picking();
                    }
                });
            });

            ui.add_space(20.0);

            // Color values
            ui.vertical(|ui| {
                ui.heading("Color Values");
                ui.add_space(10.0);
                
                let formats = [
                    ("HEX", self.current_color.hex()),
                    ("RGB", self.current_color.rgb()),
                    ("RGBA", self.current_color.rgba()),
                    ("HSL", self.current_color.hsl()),
                ];
                
                for (name, value) in formats {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(name).strong().monospace());
                        ui.label(egui::RichText::new(&value).monospace());
                        
                        if ui.small_button("📋").clicked() {
                            self.copy_to_clipboard(&value);
                        }
                    });
                    ui.add_space(3.0);
                }
                
                // Show copied notification
                if let Some(ref format) = self.copied_format {
                    ui.add_space(5.0);
                    ui.label(egui::RichText::new(format!("✅ Copied: {}", format))
                        .color(egui::Color32::from_rgb(100, 255, 100)));
                }
                
                ui.add_space(15.0);
                
                // Color harmonies
                ui.heading("Harmonies");
                ui.add_space(5.0);
                
                let r = self.current_color.r as f32;
                let g = self.current_color.g as f32;
                let b = self.current_color.b as f32;
                
                // Complementary
                ui.horizontal(|ui| {
                    ui.label("Complementary:");
                    let comp = egui::Color32::from_rgb(
                        (255.0 - r) as u8,
                        (255.0 - g) as u8,
                        (255.0 - b) as u8,
                    );
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 20.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, egui::Rounding::same(3.0), comp);
                });
                
                // Grayscale
                ui.horizontal(|ui| {
                    ui.label("Grayscale:");
                    let gray = ((r * 0.299 + g * 0.587 + b * 0.114) as u8);
                    let gray_color = egui::Color32::from_rgb(gray, gray, gray);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 20.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, egui::Rounding::same(3.0), gray_color);
                    ui.label(format!("#{:02X}{:02X}{:02X}", gray, gray, gray));
                });
            });
        });

        ui.add_space(15.0);
        ui.separator();
        ui.add_space(10.0);

        // Color history / palette
        ui.horizontal(|ui| {
            ui.heading("🎨 Color History");
            if ui.small_button(if self.show_palette { "▼" } else { "▶" }).clicked() {
                self.show_palette = !self.show_palette;
            }
        });
        
        if self.show_palette {
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                for (idx, color) in self.history.iter().enumerate() {
                    let size = egui::vec2(35.0, 35.0);
                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                    
                    ui.painter().rect_filled(
                        rect,
                        egui::Rounding::same(4.0),
                        color.to_egui_color(),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        egui::Rounding::same(4.0),
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 100)),
                    );
                    
                    if response.clicked() {
                        // Load this color
                        self.color_r = color.r as f32;
                        self.color_g = color.g as f32;
                        self.color_b = color.b as f32;
                        self.color_a = color.a as f32;
                        self.current_color = color.clone();
                    }
                    
                    if response.hovered() {
                        egui::show_tooltip(ui.ctx(), ui.layer_id(), egui::Id::new(format!("color_tip_{}", idx)), |ui| {
                            ui.label(color.hex());
                        });
                    }
                }
            });
        }
    }
}
