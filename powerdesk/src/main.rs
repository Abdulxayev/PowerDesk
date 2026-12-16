//! PowerDesk - The Ultimate All-in-One Productivity Suite for Windows
//!
//! Features:
//! - 📋 Clipboard Manager with history, search, pinned items & snippets
//! - 🚀 Quick Launcher for apps, files, calculations & web searches
//! - ✍️ Text Expander with custom shortcuts
//! - 📊 System Monitor (CPU, RAM, Disk, Network)
//! - 🎨 Color Picker (screen color grabber)
//! - 🪟 Window Manager (quick snap & organize)
//! - 📝 Quick Notes (floating sticky notes)

mod clipboard_manager;
mod quick_launcher;
mod text_expander;
mod system_monitor;
mod color_picker;
mod window_manager;
mod quick_notes;
mod hotkey;
mod config;
mod app;

use app::PowerDeskApp;
use config::Config;
use env_logger::Env;
use log::info;

fn main() -> eframe::Result<()> {
    // Initialize logging
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    info!("🚀 Starting PowerDesk v1.0.0");

    // Load configuration
    let config = Config::load().unwrap_or_default();
    info!("Configuration loaded successfully");

    // Native window options
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_min_inner_size([700.0, 500.0])
            .with_title("PowerDesk - Productivity Suite")
            .with_icon(egui::ImageData::default()),
        initial_window_pos: Some(egui::pos2(100.0, 100.0)),
        ..Default::default()
    };

    // Run the application
    eframe::run_native(
        "PowerDesk",
        native_options,
        Box::new(move |cc| {
            // Setup custom fonts
            setup_fonts(&cc.egui_ctx);
            
            // Setup dark theme
            setup_theme(&cc.egui_ctx);
            
            Ok(Box::new(PowerDeskApp::new(config, cc.egui_ctx.clone())))
        }),
    )
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    
    // Add emoji support
    fonts.font_data.insert(
        "emoji".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoColorEmoji.ttf"
        ))),
    );
    
    if let Some(fonts_list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        fonts_list.push("emoji".to_owned());
    }
    
    ctx.set_fonts(fonts);
}

fn setup_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_rounding = egui::Rounding::same(8.0);
    visuals.window_shadow = egui::Shadow::BIG;
    visuals.panel_fill = egui::Color32::from_rgb(25, 25, 35);
    visuals.extreme_bg_color = egui::Color32::from_rgb(15, 15, 25);
    ctx.set_visuals(visuals);
}
