//! System Monitor - Real-time CPU, RAM, Disk, and Network monitoring

use egui;
use sysinfo::System;
use std::time::Instant;

/// System statistics snapshot
#[derive(Debug, Clone)]
pub struct SystemStats {
    pub cpu_usage: f32,
    pub cpu_per_core: Vec<f32>,
    pub total_memory: u64,
    pub used_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
    pub disk_total: u64,
    pub disk_used: u64,
    pub disk_available: u64,
    pub uptime_seconds: u64,
    pub cpu_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub hostname: String,
}

/// System Monitor state
pub struct SystemMonitor {
    sys: System,
    stats: SystemStats,
    cpu_history: Vec<f32>,
    memory_history: Vec<f32>,
    last_update: Instant,
    refresh_rate_ms: u64,
    max_history_points: usize,
    show_per_core: bool,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let stats = Self::collect_stats(&sys);
        
        Self {
            sys,
            stats,
            cpu_history: vec![0.0; 60],
            memory_history: vec![0.0; 60],
            last_update: Instant::now(),
            refresh_rate_ms: 1000,
            max_history_points: 60,
            show_per_core: false,
        }
    }

    fn collect_stats(sys: &System) -> SystemStats {
        let cpu_usage = sys.global_cpu_info().cpu_usage();
        
        let cpu_per_core: Vec<f32> = sys.cpus().iter()
            .map(|c| c.cpu_usage())
            .collect();

        let total_memory = sys.total_memory();
        let used_memory = sys.used_memory();
        let total_swap = sys.total_swap();
        let used_swap = sys.used_swap();

        // Get disk info
        let (disk_total, disk_used, disk_available) = {
            let disks = sysinfo::Disks::new_with_refreshed_list();
            if let Some(disk) = disks.list().first() {
                (disk.total_space(), disk.total_space() - disk.available_space(), disk.available_space())
            } else {
                (0, 0, 0)
            }
        };

        SystemStats {
            cpu_usage,
            cpu_per_core,
            total_memory,
            used_memory,
            total_swap,
            used_swap,
            disk_total,
            disk_used,
            disk_available,
            uptime_seconds: System::uptime(),
            cpu_name: sys.cpus().first()
                .map(|c| c.brand().to_string())
                .unwrap_or_else(|| "Unknown".to_string()),
            os_version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
            kernel_version: System::kernel_version().unwrap_or_else(|| "Unknown".to_string()),
            hostname: System::host_name().unwrap_or_else(|| "Unknown".to_string()),
        }
    }

    pub fn update(&mut self) {
        let elapsed = self.last_update.elapsed().as_millis() as u64;
        if elapsed < self.refresh_rate_ms {
            return;
        }
        self.last_update = Instant::now();

        self.sys.refresh_all();
        self.stats = Self::collect_stats(&self.sys);

        // Update history
        self.cpu_history.push(self.stats.cpu_usage);
        if self.cpu_history.len() > self.max_history_points {
            self.cpu_history.remove(0);
        }

        let mem_percent = if self.stats.total_memory > 0 {
            (self.stats.used_memory as f32 / self.stats.total_memory as f32) * 100.0
        } else {
            0.0
        };
        self.memory_history.push(mem_percent);
        if self.memory_history.len() > self.max_history_points {
            self.memory_history.remove(0);
        }
    }

    pub fn get_cpu_usage(&self) -> f32 {
        self.stats.cpu_usage
    }

    fn format_bytes(bytes: u64) -> String {
        const GB: u64 = 1024 * 1024 * 1024;
        const MB: u64 = 1024 * 1024;
        
        if bytes >= GB {
            format!("{:.1} GB", bytes as f64 / GB as f64)
        } else if bytes >= MB {
            format!("{:.1} MB", bytes as f64 / MB as f64)
        } else {
            format!("{} KB", bytes / 1024)
        }
    }

    fn format_uptime(seconds: u64) -> String {
        let days = seconds / 86400;
        let hours = (seconds % 86400) / 3600;
        let minutes = (seconds % 3600) / 60;
        
        if days > 0 {
            format!("{}d {}h {}m", days, hours, minutes)
        } else if hours > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}m", minutes)
        }
    }

    fn draw_graph(ui: &mut egui::Ui, data: &[f32], max_val: f32, color: egui::Color32, label: &str) {
        let (rect, _response) = ui.allocate_at_least(
            egui::vec2(ui.available_width(), 80.0),
            egui::Sense::hover()
        );

        let painter = ui.painter_at(rect);
        
        // Background
        painter.rect_filled(rect, egui::Rounding::same(4.0), egui::Color32::from_rgb(20, 20, 30));
        
        if data.len() < 2 {
            return;
        }

        let step_x = rect.width() / (data.len() - 1) as f32;
        
        // Draw filled area
        let mut points = vec![egui::pos2(rect.left(), rect.bottom())];
        for (i, &val) in data.iter().enumerate() {
            let x = rect.left() + i as f32 * step_x;
            let y = rect.bottom() - (val / max_val) * rect.height();
            points.push(egui::pos2(x, y.clamp(rect.top(), rect.bottom())));
        }
        points.push(egui::pos2(rect.right(), rect.bottom()));
        
        painter.add(egui::Shape::convex_polygon(
            points,
            color.linear_multiply(0.3),
            egui::Stroke::NONE,
        ));

        // Draw line
        for i in 1..data.len() {
            let x1 = rect.left() + (i - 1) as f32 * step_x;
            let y1 = rect.bottom() - (data[i - 1] / max_val) * rect.height();
            let x2 = rect.left() + i as f32 * step_x;
            let y2 = rect.bottom() - (data[i] / max_val) * rect.height();
            
            painter.line_segment(
                [egui::pos2(x1, y1.clamp(rect.top(), rect.bottom())), 
                 egui::pos2(x2, y2.clamp(rect.top(), rect.bottom()))],
                egui::Stroke::new(2.0, color),
            );
        }

        // Label
        painter.text(
            rect.left_top() + egui::vec2(5.0, 5.0),
            egui::Align2::LEFT_TOP,
            label,
            egui::FontId::proportional(11.0),
            egui::Color32::WHITE,
        );
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📊 System Monitor");
        ui.add_space(5.0);
        ui.label("Real-time system resource monitoring");
        ui.add_space(10.0);

        // System info bar
        egui::Frame::NONE
            .fill(egui::Color32::from_rgb(30, 30, 45))
            .rounding(egui::Rounding::same(6.0))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("💻 {}", self.stats.hostname));
                    ui.separator();
                    ui.label(format!("🖥️ {}", self.stats.cpu_name));
                    ui.separator();
                    ui.label(format!("🐧 {} {}", "Windows", self.stats.os_version));
                    ui.separator();
                    ui.label(format!("⏱️ Uptime: {}", Self::format_uptime(self.stats.uptime_seconds)));
                });
            });

        ui.add_space(10.0);

        // CPU Section
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.heading(format!("🔥 CPU: {:.1}%", self.stats.cpu_usage));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(if self.show_per_core { "▼ Hide Cores" } else { "▶ Show Cores" }).clicked() {
                        self.show_per_core = !self.show_per_core;
                    }
                });
            });
            
            // CPU Graph
            Self::draw_graph(ui, &self.cpu_history, 100.0, egui::Color32::from_rgb(255, 100, 100), "CPU Usage %");
            
            // Per-core view
            if self.show_per_core {
                ui.add_space(5.0);
                egui::Grid::new("cpu_cores")
                    .spacing([10.0, 3.0])
                    .show(ui, |ui| {
                        for (i, &usage) in self.stats.cpu_per_core.iter().enumerate() {
                            ui.label(format!("Core {}:", i));
                            let bar_width = 150.0;
                            let fill_width = (usage / 100.0) * bar_width;
                            
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(bar_width, 12.0),
                                egui::Sense::hover()
                            );
                            
                            let painter = ui.painter_at(rect);
                            painter.rect_filled(rect, egui::Rounding::same(3.0), egui::Color32::from_rgb(40, 40, 50));
                            
                            let fill_rect = egui::Rect::from_min_size(
                                rect.min,
                                egui::vec2(fill_width, rect.height()),
                            );
                            let color = if usage > 80.0 {
                                egui::Color32::from_rgb(255, 80, 80)
                            } else if usage > 50.0 {
                                egui::Color32::from_rgb(255, 180, 50)
                            } else {
                                egui::Color32::from_rgb(80, 200, 120)
                            };
                            painter.rect_filled(fill_rect, egui::Rounding::same(3.0), color);
                            
                            ui.label(format!("{:.0}%", usage));
                            ui.end_row();
                        }
                    });
            }
        });

        ui.add_space(10.0);

        // Memory Section
        ui.group(|ui| {
            let mem_percent = if self.stats.total_memory > 0 {
                (self.stats.used_memory as f32 / self.stats.total_memory as f32) * 100.0
            } else {
                0.0
            };
            
            ui.heading(format!("🧠 Memory: {:.1}% ({}/{})", 
                mem_percent,
                Self::format_bytes(self.stats.used_memory),
                Self::format_bytes(self.stats.total_memory)
            ));
            
            Self::draw_graph(ui, &self.memory_history, 100.0, egui::Color32::from_rgb(100, 150, 255), "Memory Usage %");
            
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.label(format!("Swap: {}/{}", 
                    Self::format_bytes(self.stats.used_swap),
                    Self::format_bytes(self.stats.total_swap)
                ));
            });
        });

        ui.add_space(10.0);

        // Disk Section
        ui.group(|ui| {
            let disk_percent = if self.stats.disk_total > 0 {
                (self.stats.disk_used as f32 / self.stats.disk_total as f32) * 100.0
            } else {
                0.0
            };
            
            ui.heading(format!("💾 Disk: {:.1}% ({}/{})", 
                disk_percent,
                Self::format_bytes(self.stats.disk_used),
                Self::format_bytes(self.stats.disk_total)
            ));
            
            // Disk usage bar
            let bar_width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(bar_width, 20.0),
                egui::Sense::hover()
            );
            
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::Rounding::same(4.0), egui::Color32::from_rgb(40, 40, 50));
            
            let fill_width = (disk_percent / 100.0) * bar_width;
            let fill_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(fill_width, rect.height()),
            );
            let color = if disk_percent > 90.0 {
                egui::Color32::from_rgb(255, 80, 80)
            } else if disk_percent > 70.0 {
                egui::Color32::from_rgb(255, 180, 50)
            } else {
                egui::Color32::from_rgb(80, 200, 120)
            };
            painter.rect_filled(fill_rect, egui::Rounding::same(4.0), color);
            
            ui.label(format!("Available: {}", Self::format_bytes(self.stats.disk_available)));
        });
    }
}
