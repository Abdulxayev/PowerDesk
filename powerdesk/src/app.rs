//! Main Application State and UI

use crate::clipboard_manager::ClipboardManager;
use crate::quick_launcher::QuickLauncher;
use crate::text_expander::TextExpander;
use crate::system_monitor::SystemMonitor;
use crate::color_picker::ColorPicker;
use crate::window_manager::WindowManager;
use crate::quick_notes::QuickNotes;
use crate::config::Config;
use egui::{self, Context};

/// Active panel/module in the app
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActivePanel {
    Dashboard,
    Clipboard,
    Launcher,
    TextExpander,
    SystemMonitor,
    ColorPicker,
    WindowManager,
    QuickNotes,
    Settings,
}

impl Default for ActivePanel {
    fn default() -> Self {
        ActivePanel::Dashboard
    }
}

/// Main application state
pub struct PowerDeskApp {
    pub active_panel: ActivePanel,
    pub clipboard_manager: ClipboardManager,
    pub quick_launcher: QuickLauncher,
    pub text_expander: TextExpander,
    pub system_monitor: SystemMonitor,
    pub color_picker: ColorPicker,
    pub window_manager: WindowManager,
    pub quick_notes: QuickNotes,
    pub config: Config,
    pub ctx: Context,
    search_query: String,
    sidebar_collapsed: bool,
}

impl PowerDeskApp {
    pub fn new(config: Config, ctx: Context) -> Self {
        Self {
            active_panel: ActivePanel::Dashboard,
            clipboard_manager: ClipboardManager::new(),
            quick_launcher: QuickLauncher::new(),
            text_expander: TextExpander::new(),
            system_monitor: SystemMonitor::new(),
            color_picker: ColorPicker::new(),
            window_manager: WindowManager::new(),
            quick_notes: QuickNotes::new(),
            config,
            ctx,
            search_query: String::new(),
            sidebar_collapsed: false,
        }
    }

    fn sidebar_width(&self) -> f32 {
        if self.sidebar_collapsed { 50.0 } else { 200.0 }
    }
}

impl eframe::App for PowerDeskApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Request continuous repaint for system monitor
        if self.active_panel == ActivePanel::SystemMonitor {
            self.system_monitor.update();
            ctx.request_repaint();
        }

        // Top panel
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("⚡ PowerDesk");
                ui.label("v1.0.0");
                ui.separator();
                
                // Global search
                ui.label("🔍");
                let search_response = ui.add(
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("Search everything...")
                        .desired_width(300.0)
                );
                
                if search_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.active_panel = ActivePanel::Launcher;
                    self.quick_launcher.set_query(&self.search_query);
                }
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Toggle sidebar
                    if ui.button(if self.sidebar_collapsed { "▶" } else { "◀" }).clicked() {
                        self.sidebar_collapsed = !self.sidebar_collapsed;
                    }
                    
                    // Status indicators
                    let clip_count = self.clipboard_manager.history_len();
                    ui.label(format!("📋 {} items", clip_count));
                    
                    let note_count = self.quick_notes.notes.len();
                    ui.label(format!("📝 {} notes", note_count));
                });
            });
        });

        // Left sidebar
        egui::SidePanel::left("sidebar")
            .default_width(self.sidebar_width())
            .resizable(false)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0);
                    
                    let items = [
                        (ActivePanel::Dashboard, "🏠", "Dashboard"),
                        (ActivePanel::Clipboard, "📋", "Clipboard"),
                        (ActivePanel::Launcher, "🚀", "Launcher"),
                        (ActivePanel::TextExpander, "✍️", "Text Expand"),
                        (ActivePanel::SystemMonitor, "📊", "Sys Monitor"),
                        (ActivePanel::ColorPicker, "🎨", "Color Pick"),
                        (ActivePanel::WindowManager, "🪟", "Windows"),
                        (ActivePanel::QuickNotes, "📝", "Notes"),
                        (ActivePanel::Settings, "⚙️", "Settings"),
                    ];

                    for (panel, icon, label) in items {
                        let is_active = self.active_panel == panel;
                        let btn_text = if self.sidebar_collapsed {
                            icon.to_string()
                        } else {
                            format!("{}  {}", icon, label)
                        };
                        
                        let btn = egui::Button::new(btn_text)
                            .fill(if is_active { 
                                egui::Color32::from_rgb(60, 60, 120) 
                            } else { 
                                egui::Color32::TRANSPARENT 
                            })
                            .rounding(egui::Rounding::same(6.0));
                        
                        if ui.add(btn).clicked() {
                            self.active_panel = panel;
                        }
                    }
                });
            });

        // Central panel
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.active_panel {
                ActivePanel::Dashboard => self.show_dashboard(ui),
                ActivePanel::Clipboard => self.clipboard_manager.ui(ui),
                ActivePanel::Launcher => self.quick_launcher.ui(ui),
                ActivePanel::TextExpander => self.text_expander.ui(ui),
                ActivePanel::SystemMonitor => self.system_monitor.ui(ui),
                ActivePanel::ColorPicker => self.color_picker.ui(ui),
                ActivePanel::WindowManager => self.window_manager.ui(ui),
                ActivePanel::QuickNotes => self.quick_notes.ui(ui),
                ActivePanel::Settings => self.show_settings(ui),
            }
        });
    }
}

impl PowerDeskApp {
    fn show_dashboard(&mut self, ui: &mut egui::Ui) {
        ui.heading("🏠 Dashboard");
        ui.add_space(10.0);
        ui.label("Welcome to PowerDesk - Your all-in-one productivity suite!");
        ui.add_space(20.0);

        // Stats grid
        egui::Grid::new("dashboard_grid")
            .spacing([20.0, 20.0])
            .show(ui, |ui| {
                // Clipboard stats
                if self.dashboard_card(ui, "📋", "Clipboard Manager", 
                    &format!("{} items saved", self.clipboard_manager.history_len()),
                    "Alt+C") {
                    self.active_panel = ActivePanel::Clipboard;
                }
                
                // Launcher stats
                if self.dashboard_card(ui, "🚀", "Quick Launcher", 
                    "Launch apps & search",
                    "Alt+Space") {
                    self.active_panel = ActivePanel::Launcher;
                }
                
                // Text expander stats
                if self.dashboard_card(ui, "✍️", "Text Expander", 
                    &format!("{} shortcuts active", self.text_expander.shortcuts.len()),
                    "Alt+T") {
                    self.active_panel = ActivePanel::TextExpander;
                }

                // System monitor
                let cpu_usage = self.system_monitor.get_cpu_usage();
                if self.dashboard_card(ui, "📊", "System Monitor", 
                    &format!("CPU: {:.1}%", cpu_usage),
                    "Alt+S") {
                    self.active_panel = ActivePanel::SystemMonitor;
                }

                // Color picker
                if self.dashboard_card(ui, "🎨", "Color Picker", 
                    "Pick any screen color",
                    "Alt+P") {
                    self.active_panel = ActivePanel::ColorPicker;
                }

                // Window manager
                if self.dashboard_card(ui, "🪟", "Window Manager", 
                    "Organize windows",
                    "Alt+W") {
                    self.active_panel = ActivePanel::WindowManager;
                }

                // Quick notes
                if self.dashboard_card(ui, "📝", "Quick Notes", 
                    &format!("{} active notes", self.quick_notes.notes.len()),
                    "Alt+N") {
                    self.active_panel = ActivePanel::QuickNotes;
                }

                // Settings
                if self.dashboard_card(ui, "⚙️", "Settings", 
                    "Customize PowerDesk",
                    "") {
                    self.active_panel = ActivePanel::Settings;
                }
            });

        ui.add_space(30.0);
        ui.separator();
        ui.add_space(10.0);

        // Quick actions
        ui.heading("⚡ Quick Actions");
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("📋 Clear Clipboard History").clicked() {
                self.clipboard_manager.clear_history();
            }
            if ui.button("📝 New Quick Note").clicked() {
                self.quick_notes.add_note();
                self.active_panel = ActivePanel::QuickNotes;
            }
            if ui.button("🎨 Pick Color").clicked() {
                self.color_picker.start_picking();
                self.active_panel = ActivePanel::ColorPicker;
            }
            if ui.button("✍️ New Shortcut").clicked() {
                self.text_expander.add_shortcut();
                self.active_panel = ActivePanel::TextExpander;
            }
        });
    }

    fn dashboard_card(&mut self, ui: &mut egui::Ui, icon: &str, title: &str, desc: &str, hotkey: &str) -> bool {
        let mut clicked = false;
        let frame = egui::Frame::NONE
            .inner_margin(12.0)
            .fill(egui::Color32::from_rgb(35, 35, 50))
            .rounding(egui::Rounding::same(10.0));
        
        frame.show(ui, |ui| {
            ui.set_min_width(180.0);
            ui.set_min_height(80.0);
            
            let response = ui.allocate_response(
                egui::vec2(180.0, 80.0),
                egui::Sense::click()
            );
            
            if response.hovered() {
                // Draw hover effect
                let rect = response.rect;
                ui.painter().rect_filled(
                    rect,
                    egui::Rounding::same(10.0),
                    egui::Color32::from_rgb(45, 45, 65)
                );
            }
            
            if response.clicked() {
                clicked = true;
            }
            
            // Position text within the card
            let text_pos = response.rect.min + egui::vec2(10.0, 10.0);
            ui.painter().text(
                text_pos,
                egui::Align2::LEFT_TOP,
                format!("{} {}", icon, title),
                egui::FontId::proportional(16.0),
                egui::Color32::WHITE,
            );
            
            ui.painter().text(
                text_pos + egui::vec2(0.0, 25.0),
                egui::Align2::LEFT_TOP,
                desc,
                egui::FontId::proportional(12.0),
                egui::Color32::from_rgb(180, 180, 200),
            );
            
            if !hotkey.is_empty() {
                ui.painter().text(
                    text_pos + egui::vec2(0.0, 48.0),
                    egui::Align2::LEFT_TOP,
                    format!("⌨️ {}", hotkey),
                    egui::FontId::proportional(10.0),
                    egui::Color32::from_rgb(100, 150, 255),
                );
            }
        });
        
        clicked
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("⚙️ Settings");
        ui.add_space(15.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            // General settings
            ui.group(|ui| {
                ui.heading("General");
                ui.add_space(10.0);
                
                ui.horizontal(|ui| {
                    ui.label("Start with Windows:");
                    ui.checkbox(&mut self.config.start_with_windows, "");
                });
                
                ui.horizontal(|ui| {
                    ui.label("Minimize to tray:");
                    ui.checkbox(&mut self.config.minimize_to_tray, "");
                });
                
                ui.horizontal(|ui| {
                    ui.label("Theme:");
                    egui::ComboBox::from_id_salt("theme_combo")
                        .selected_text(format!("{:?}", self.config.theme))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.config.theme, crate::config::Theme::Dark, "Dark");
                            ui.selectable_value(&mut self.config.theme, crate::config::Theme::Light, "Light");
                        });
                });
            });

            ui.add_space(15.0);

            // Hotkey settings
            ui.group(|ui| {
                ui.heading("Hotkeys");
                ui.add_space(10.0);
                
                ui.horizontal(|ui| {
                    ui.label("Toggle PowerDesk:");
                    ui.text_edit_singleline(&mut self.config.hotkey_toggle);
                });
                ui.horizontal(|ui| {
                    ui.label("Clipboard Manager:");
                    ui.text_edit_singleline(&mut self.config.hotkey_clipboard);
                });
                ui.horizontal(|ui| {
                    ui.label("Quick Launcher:");
                    ui.text_edit_singleline(&mut self.config.hotkey_launcher);
                });
                ui.horizontal(|ui| {
                    ui.label("Color Picker:");
                    ui.text_edit_singleline(&mut self.config.hotkey_color_picker);
                });
            });

            ui.add_space(15.0);

            // Clipboard settings
            ui.group(|ui| {
                ui.heading("Clipboard");
                ui.add_space(10.0);
                
                ui.horizontal(|ui| {
                    ui.label("Max history items:");
                    ui.add(egui::Slider::new(&mut self.config.clipboard_max_items, 10..=1000));
                });
                
                ui.horizontal(|ui| {
                    ui.label("Save images:");
                    ui.checkbox(&mut self.config.clipboard_save_images, "");
                });
            });

            ui.add_space(15.0);

            // About
            ui.group(|ui| {
                ui.heading("About");
                ui.add_space(10.0);
                ui.label("PowerDesk v1.0.0");
                ui.label("The ultimate all-in-one productivity suite for Windows");
                ui.label("Built with Rust 🦀");
                ui.label("License: MIT (Free & Open Source)");
                ui.add_space(10.0);
                ui.label("Replaces: TextExpander ($48/yr), Snagit ($63), Ditto, PowerToys FancyZones");
            });

            ui.add_space(15.0);

            // Save button
            if ui.button("💾 Save Settings").clicked() {
                let _ = self.config.save();
            }
        });
    }
}
