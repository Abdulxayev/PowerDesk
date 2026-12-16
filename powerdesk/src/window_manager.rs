//! Window Manager - Quick window snapping, layouts, and organization

use egui;
use serde::{Deserialize, Serialize};

/// Window layout preset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowLayout {
    pub name: String,
    pub zones: Vec<WindowZone>,
}

/// A zone in a window layout
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowZone {
    pub x_percent: f32,
    pub y_percent: f32,
    pub width_percent: f32,
    pub height_percent: f32,
}

/// Tracked window info
#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub process_name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_visible: bool,
}

/// Window Manager state
pub struct WindowManager {
    pub layouts: Vec<WindowLayout>,
    pub windows: Vec<WindowInfo>,
    pub selected_layout: usize,
    pub gap_size: u32,
    pub show_all_windows: bool,
    snap_enabled: bool,
    show_grid_overlay: bool,
}

impl WindowManager {
    pub fn new() -> Self {
        let layouts = vec![
            WindowLayout {
                name: "Two Columns".to_string(),
                zones: vec![
                    WindowZone { x_percent: 0.0, y_percent: 0.0, width_percent: 0.5, height_percent: 1.0 },
                    WindowZone { x_percent: 0.5, y_percent: 0.0, width_percent: 0.5, height_percent: 1.0 },
                ],
            },
            WindowLayout {
                name: "Three Columns".to_string(),
                zones: vec![
                    WindowZone { x_percent: 0.0, y_percent: 0.0, width_percent: 0.33, height_percent: 1.0 },
                    WindowZone { x_percent: 0.33, y_percent: 0.0, width_percent: 0.34, height_percent: 1.0 },
                    WindowZone { x_percent: 0.67, y_percent: 0.0, width_percent: 0.33, height_percent: 1.0 },
                ],
            },
            WindowLayout {
                name: "Main + Stack".to_string(),
                zones: vec![
                    WindowZone { x_percent: 0.0, y_percent: 0.0, width_percent: 0.6, height_percent: 1.0 },
                    WindowZone { x_percent: 0.6, y_percent: 0.0, width_percent: 0.4, height_percent: 0.5 },
                    WindowZone { x_percent: 0.6, y_percent: 0.5, width_percent: 0.4, height_percent: 0.5 },
                ],
            },
            WindowLayout {
                name: "Grid 2x2".to_string(),
                zones: vec![
                    WindowZone { x_percent: 0.0, y_percent: 0.0, width_percent: 0.5, height_percent: 0.5 },
                    WindowZone { x_percent: 0.5, y_percent: 0.0, width_percent: 0.5, height_percent: 0.5 },
                    WindowZone { x_percent: 0.0, y_percent: 0.5, width_percent: 0.5, height_percent: 0.5 },
                    WindowZone { x_percent: 0.5, y_percent: 0.5, width_percent: 0.5, height_percent: 0.5 },
                ],
            },
            WindowLayout {
                name: "Focus + Sidebar".to_string(),
                zones: vec![
                    WindowZone { x_percent: 0.0, y_percent: 0.0, width_percent: 0.75, height_percent: 1.0 },
                    WindowZone { x_percent: 0.75, y_percent: 0.0, width_percent: 0.25, height_percent: 1.0 },
                ],
            },
            WindowLayout {
                name: "Top + Bottom".to_string(),
                zones: vec![
                    WindowZone { x_percent: 0.0, y_percent: 0.0, width_percent: 1.0, height_percent: 0.5 },
                    WindowZone { x_percent: 0.0, y_percent: 0.5, width_percent: 1.0, height_percent: 0.5 },
                ],
            },
        ];

        Self {
            layouts,
            windows: Vec::new(),
            selected_layout: 0,
            gap_size: 8,
            show_all_windows: false,
            snap_enabled: true,
            show_grid_overlay: false,
        }
    }

    /// Apply a layout to current windows
    pub fn apply_layout(&mut self, _layout_index: usize) {
        // In a real implementation, this would use Win32 API to move windows
        // For now, we show the layout preview
        #[cfg(target_os = "windows")]
        {
            // Use windows crate to enumerate and move windows
            // This is a placeholder for the actual Win32 implementation
        }
    }

    /// Get screen dimensions
    fn get_screen_size() -> (u32, u32) {
        #[cfg(target_os = "windows")]
        {
            // Would use GetSystemMetrics in real implementation
            (1920, 1080)
        }
        #[cfg(not(target_os = "windows"))]
        {
            (1920, 1080)
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🪟 Window Manager");
        ui.add_space(5.0);
        ui.label("Organize windows with layouts and quick snap. Replaces FancyZones!");
        ui.add_space(10.0);

        // Controls
        ui.horizontal(|ui| {
            ui.label("Gap size:");
            ui.add(egui::Slider::new(&mut self.gap_size, 0..=32).text("px"));
            
            ui.separator();
            
            ui.checkbox(&mut self.snap_enabled, "Snap enabled");
            ui.checkbox(&mut self.show_grid_overlay, "Show grid");
        });

        ui.add_space(15.0);

        // Layout selection
        ui.heading("📐 Layouts");
        ui.add_space(5.0);
        
        ui.horizontal_wrapped(|ui| {
            for (idx, layout) in self.layouts.iter().enumerate() {
                let is_selected = idx == self.selected_layout;
                let btn = egui::Button::new(&layout.name)
                    .fill(if is_selected { 
                        egui::Color32::from_rgb(60, 60, 130) 
                    } else { 
                        egui::Color32::from_rgb(40, 40, 55) 
                    })
                    .rounding(egui::Rounding::same(6.0));
                
                if ui.add(btn).clicked() {
                    self.selected_layout = idx;
                }
            }
        });

        ui.add_space(15.0);

        // Layout preview
        if let Some(layout) = self.layouts.get(self.selected_layout) {
            ui.heading(format!("Preview: {}", layout.name));
            ui.add_space(5.0);
            
            let preview_size = egui::vec2(ui.available_width().min(500.0), 250.0);
            let (rect, response) = ui.allocate_exact_size(preview_size, egui::Sense::hover());
            
            let painter = ui.painter_at(rect);
            
            // Background (screen)
            painter.rect_filled(rect, egui::Rounding::same(4.0), egui::Color32::from_rgb(20, 20, 30));
            painter.rect_stroke(rect, egui::Rounding::same(4.0), 
                egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 100)));
            
            // Draw zones
            let gap = self.gap_size as f32 * 0.5;
            let colors = [
                egui::Color32::from_rgb(60, 100, 180),
                egui::Color32::from_rgb(100, 60, 180),
                egui::Color32::from_rgb(60, 180, 100),
                egui::Color32::from_rgb(180, 100, 60),
            ];
            
            for (i, zone) in layout.zones.iter().enumerate() {
                let x = rect.left() + zone.x_percent * rect.width() + gap;
                let y = rect.top() + zone.y_percent * rect.height() + gap;
                let w = zone.width_percent * rect.width() - gap * 2.0;
                let h = zone.height_percent * rect.height() - gap * 2.0;
                
                let zone_rect = egui::Rect::from_min_size(
                    egui::pos2(x, y),
                    egui::vec2(w, h),
                );
                
                let color = colors[i % colors.len()];
                painter.rect_filled(zone_rect, egui::Rounding::same(3.0), color.linear_multiply(0.5));
                painter.rect_stroke(zone_rect, egui::Rounding::same(3.0), 
                    egui::Stroke::new(1.5, color));
                
                // Zone number
                painter.text(
                    zone_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{}", i + 1),
                    egui::FontId::proportional(20.0),
                    egui::Color32::WHITE,
                );
            }
        }

        ui.add_space(15.0);

        // Apply button
        ui.horizontal(|ui| {
            if ui.button("🚀 Apply Layout").clicked() {
                self.apply_layout(self.selected_layout);
            }
            if ui.button("💾 Save as New Layout").clicked() {
                // Would open a dialog to name and save
            }
        });

        ui.add_space(15.0);
        ui.separator();
        ui.add_space(10.0);

        // Quick snap zones
        ui.heading("⚡ Quick Snap (Keyboard Shortcuts)");
        ui.add_space(5.0);
        
        egui::Grid::new("snap_shortcuts")
            .spacing([15.0, 8.0])
            .show(ui, |ui| {
                ui.label("Win + ←"); ui.label("Snap to left half"); ui.end_row();
                ui.label("Win + →"); ui.label("Snap to right half"); ui.end_row();
                ui.label("Win + ↑"); ui.label("Maximize / Snap top"); ui.end_row();
                ui.label("Win + ↓"); ui.label("Minimize / Snap bottom"); ui.end_row();
                ui.label("Alt + 1-6"); ui.label("Apply layout 1-6"); ui.end_row();
                ui.label("Alt + Shift + ←→"); ui.label("Move between zones"); ui.end_row();
            });
    }
}
