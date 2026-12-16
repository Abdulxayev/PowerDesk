//! Quick Launcher - Launch apps, search files, run calculations & web searches

use egui;
use std::collections::HashMap;
use std::process::Command;

/// Search result types
#[derive(Debug, Clone)]
pub enum SearchResult {
    Application { name: String, path: String, icon: String },
    File { name: String, path: String },
    Folder { name: String, path: String },
    Calculation { expression: String, result: String },
    WebSearch { query: String },
    Command { name: String, description: String, action: String },
    SystemAction { name: String, description: String, action: SystemAction },
    Url { url: String },
}

#[derive(Debug, Clone)]
pub enum SystemAction {
    Shutdown,
    Restart,
    Lock,
    Sleep,
    EmptyRecycleBin,
    OpenTaskManager,
    OpenSettings,
    OpenControlPanel,
}

/// Quick Launcher state
pub struct QuickLauncher {
    pub query: String,
    results: Vec<SearchResult>,
    selected_index: usize,
    recent_apps: Vec<String>,
    aliases: HashMap<String, String>,
    custom_commands: Vec<CustomCommand>,
}

#[derive(Debug, Clone)]
pub struct CustomCommand {
    pub name: String,
    pub trigger: String,
    pub action: String,
}

impl QuickLauncher {
    pub fn new() -> Self {
        let mut aliases = HashMap::new();
        // Common app aliases
        aliases.insert("chrome".to_string(), "Google Chrome".to_string());
        aliases.insert("ff".to_string(), "Firefox".to_string());
        aliases.insert("code".to_string(), "Visual Studio Code".to_string());
        aliases.insert("ps".to_string(), "PowerShell".to_string());
        aliases.insert("cmd".to_string(), "Command Prompt".to_string());
        aliases.insert("explorer".to_string(), "File Explorer".to_string());
        aliases.insert("calc".to_string(), "Calculator".to_string());
        aliases.insert("notepad".to_string(), "Notepad".to_string());
        aliases.insert("term".to_string(), "Windows Terminal".to_string());
        
        let custom_commands = vec![
            CustomCommand {
                name: "Empty Recycle Bin".to_string(),
                trigger: "empty trash".to_string(),
                action: "system:empty_recycle_bin".to_string(),
            },
            CustomCommand {
                name: "Lock Screen".to_string(),
                trigger: "lock".to_string(),
                action: "system:lock".to_string(),
            },
            CustomCommand {
                name: "Screenshot".to_string(),
                trigger: "screenshot".to_string(),
                action: "system:screenshot".to_string(),
            },
        ];

        Self {
            query: String::new(),
            results: Vec::new(),
            selected_index: 0,
            recent_apps: Vec::new(),
            aliases,
            custom_commands,
        }
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.search();
    }

    /// Perform search based on query
    fn search(&mut self) {
        self.results.clear();
        let query = self.query.trim().to_lowercase();
        
        if query.is_empty() {
            // Show recent/favorites when empty
            self.show_favorites();
            return;
        }

        // Check if it's a URL
        if query.starts_with("http://") || query.starts_with("https://") || query.contains('.') && !query.contains(' ') {
            self.results.push(SearchResult::Url {
                url: if query.starts_with("http") {
                    query.clone()
                } else {
                    format!("https://{}", query)
                },
            });
        }

        // Check if it's a math expression
        if self.is_math_expression(&query) {
            if let Some(result) = self.evaluate_math(&query) {
                self.results.push(SearchResult::Calculation {
                    expression: query.clone(),
                    result,
                });
            }
        }

        // System actions
        self.search_system_actions(&query);
        
        // Custom commands
        self.search_custom_commands(&query);
        
        // Applications
        self.search_applications(&query);
        
        // Web search (always available)
        self.results.push(SearchResult::WebSearch {
            query: self.query.clone(),
        });

        self.selected_index = 0;
    }

    fn show_favorites(&mut self) {
        // Add common system actions
        self.results.push(SearchResult::SystemAction {
            name: "🔒 Lock Screen".to_string(),
            description: "Lock your computer".to_string(),
            action: SystemAction::Lock,
        });
        self.results.push(SearchResult::SystemAction {
            name: "⏻ Shutdown".to_string(),
            description: "Shut down the computer".to_string(),
            action: SystemAction::Shutdown,
        });
        self.results.push(SearchResult::SystemAction {
            name: "🔄 Restart".to_string(),
            description: "Restart the computer".to_string(),
            action: SystemAction::Restart,
        });
        self.results.push(SearchResult::SystemAction {
            name: "📊 Task Manager".to_string(),
            description: "Open Task Manager".to_string(),
            action: SystemAction::OpenTaskManager,
        });
        self.results.push(SearchResult::SystemAction {
            name: "⚙️ Settings".to_string(),
            description: "Open Windows Settings".to_string(),
            action: SystemAction::OpenSettings,
        });
    }

    fn is_math_expression(&self, query: &str) -> bool {
        let chars: Vec<char> = query.chars().collect();
        chars.iter().any(|c| "+-*/^%().".contains(*c)) 
            && chars.iter().all(|c| c.is_digit(10) || "+-*/^%(). ".contains(*c))
    }

    fn evaluate_math(&self, expression: &str) -> Option<String> {
        // Simple math evaluator
        let expr = expression.replace(' ', "");
        
        // Handle basic operations
        if let Ok(result) = self.eval_simple(&expr) {
            Some(format!("{}", result))
        } else {
            None
        }
    }

    fn eval_simple(&self, expr: &str) -> Result<f64, ()> {
        // Very basic expression evaluator
        if let Ok(val) = expr.parse::<f64>() {
            return Ok(val);
        }
        
        // Try to find operator
        for (i, c) in expr.chars().enumerate() {
            if i > 0 && "+-".contains(c) {
                let left = self.eval_simple(&expr[..i])?;
                let right = self.eval_simple(&expr[i+1..])?;
                return match c {
                    '+' => Ok(left + right),
                    '-' => Ok(left - right),
                    _ => Err(()),
                };
            }
        }
        
        for (i, c) in expr.chars().enumerate() {
            if i > 0 && "*/".contains(c) {
                let left = self.eval_simple(&expr[..i])?;
                let right = self.eval_simple(&expr[i+1..])?;
                return match c {
                    '*' => Ok(left * right),
                    '/' => {
                        if right == 0.0 { Err(()) } else { Ok(left / right) }
                    },
                    _ => Err(()),
                };
            }
        }
        
        Err(())
    }

    fn search_system_actions(&mut self, query: &str) {
        let actions = [
            ("shutdown", "Shutdown", "Shut down the computer", SystemAction::Shutdown),
            ("restart", "Restart", "Restart the computer", SystemAction::Restart),
            ("lock", "Lock Screen", "Lock your computer", SystemAction::Lock),
            ("sleep", "Sleep", "Put computer to sleep", SystemAction::Sleep),
            ("task manager", "Task Manager", "Open Task Manager", SystemAction::OpenTaskManager),
            ("settings", "Settings", "Open Windows Settings", SystemAction::OpenSettings),
            ("control panel", "Control Panel", "Open Control Panel", SystemAction::OpenControlPanel),
            ("recycle bin", "Empty Recycle Bin", "Empty the recycle bin", SystemAction::EmptyRecycleBin),
        ];

        for (trigger, name, desc, action) in actions {
            if trigger.contains(query) || query.contains(trigger) {
                self.results.push(SearchResult::SystemAction {
                    name: name.to_string(),
                    description: desc.to_string(),
                    action: action.clone(),
                });
            }
        }
    }

    fn search_custom_commands(&mut self, query: &str) {
        for cmd in &self.custom_commands {
            if cmd.trigger.contains(query) || cmd.name.to_lowercase().contains(query) {
                self.results.push(SearchResult::Command {
                    name: cmd.name.clone(),
                    description: format!("Run: {}", cmd.trigger),
                    action: cmd.action.clone(),
                });
            }
        }
    }

    fn search_applications(&mut self, query: &str) {
        // Common Windows applications
        let apps = [
            ("notepad", "Notepad", "notepad.exe"),
            ("calculator", "Calculator", "calc.exe"),
            ("paint", "Paint", "mspaint.exe"),
            ("cmd", "Command Prompt", "cmd.exe"),
            ("powershell", "PowerShell", "powershell.exe"),
            ("explorer", "File Explorer", "explorer.exe"),
            ("taskmgr", "Task Manager", "taskmgr.exe"),
            ("chrome", "Google Chrome", "chrome.exe"),
            ("firefox", "Firefox", "firefox.exe"),
            ("edge", "Microsoft Edge", "msedge.exe"),
            ("code", "VS Code", "code"),
            ("terminal", "Windows Terminal", "wt.exe"),
            ("settings", "Settings", "ms-settings:"),
            ("store", "Microsoft Store", "ms-windows-store:"),
            ("snipping", "Snipping Tool", "snippingtool.exe"),
            ("word", "Microsoft Word", "winword.exe"),
            ("excel", "Microsoft Excel", "excel.exe"),
            ("powerpoint", "PowerPoint", "powerpnt.exe"),
            ("outlook", "Outlook", "outlook.exe"),
            ("teams", "Microsoft Teams", "ms-teams.exe"),
        ];

        for (trigger, name, path) in apps {
            if trigger.contains(query) || name.to_lowercase().contains(query) {
                self.results.push(SearchResult::Application {
                    name: name.to_string(),
                    path: path.to_string(),
                    icon: "🖥️".to_string(),
                });
            }
        }
    }

    /// Execute the selected result
    pub fn execute_selected(&mut self) {
        if let Some(result) = self.results.get(self.selected_index) {
            match result {
                SearchResult::Application { path, .. } => {
                    let _ = Command::new("cmd")
                        .args(["/C", "start", "", path])
                        .spawn();
                }
                SearchResult::WebSearch { query } => {
                    let url = format!("https://www.google.com/search?q={}", 
                        urlencoding::encode(query));
                    let _ = Command::new("cmd")
                        .args(["/C", "start", "", &url])
                        .spawn();
                }
                SearchResult::Url { url } => {
                    let _ = Command::new("cmd")
                        .args(["/C", "start", "", url])
                        .spawn();
                }
                SearchResult::SystemAction { action, .. } => {
                    self.execute_system_action(action);
                }
                SearchResult::Calculation { result, .. } => {
                    // Copy result to clipboard
                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                        let _ = clipboard.set_text(result);
                    }
                }
                _ => {}
            }
        }
    }

    fn execute_system_action(&self, action: &SystemAction) {
        match action {
            SystemAction::Shutdown => {
                let _ = Command::new("shutdown").args(["/s", "/t", "0"]).spawn();
            }
            SystemAction::Restart => {
                let _ = Command::new("shutdown").args(["/r", "/t", "0"]).spawn();
            }
            SystemAction::Lock => {
                let _ = Command::new("rundll32")
                    .args(["user32.dll,LockWorkStation"])
                    .spawn();
            }
            SystemAction::Sleep => {
                let _ = Command::new("rundll32")
                    .args(["powrprof.dll,SetSuspendState", "0", "1", "0"])
                    .spawn();
            }
            SystemAction::OpenTaskManager => {
                let _ = Command::new("taskmgr").spawn();
            }
            SystemAction::OpenSettings => {
                let _ = Command::new("cmd")
                    .args(["/C", "start", "ms-settings:"])
                    .spawn();
            }
            SystemAction::OpenControlPanel => {
                let _ = Command::new("control").spawn();
            }
            SystemAction::EmptyRecycleBin => {
                let _ = Command::new("cmd")
                    .args(["/C", "rd /s /q C:\\$Recycle.Bin"])
                    .spawn();
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🚀 Quick Launcher");
        ui.add_space(10.0);
        ui.label("Type to search apps, files, run calculations, or execute commands");
        ui.add_space(10.0);

        // Search input
        let search_response = ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Type to search... (apps, files, math, web)")
                .desired_width(f32::INFINITY)
                .font(egui::FontId::proportional(18.0)),
        );

        // Search on text change
        if search_response.changed() {
            self.search();
        }

        // Handle enter key
        if search_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.execute_selected();
        }

        ui.add_space(15.0);
        ui.separator();
        ui.add_space(10.0);

        // Results
        egui::ScrollArea::vertical()
            .max_height(ui.available_height())
            .show(ui, |ui| {
                for (idx, result) in self.results.iter().enumerate() {
                    let is_selected = idx == self.selected_index;
                    
                    let frame = egui::Frame::NONE
                        .fill(if is_selected { 
                            egui::Color32::from_rgb(50, 50, 90) 
                        } else { 
                            egui::Color32::from_rgb(30, 30, 45) 
                        })
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(10.0);
                    
                    let response = frame.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            match result {
                                SearchResult::Application { name, path, icon } => {
                                    ui.label(format!("{} {}", icon, name));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new(path).color(egui::Color32::GRAY));
                                        ui.label("App");
                                    });
                                }
                                SearchResult::WebSearch { query } => {
                                    ui.label(format!("🌐 Search: {}", query));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label("Web");
                                    });
                                }
                                SearchResult::Calculation { expression, result } => {
                                    ui.label(format!("🧮 {} = {}", expression, result));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label("Calculator");
                                    });
                                }
                                SearchResult::SystemAction { name, description, .. } => {
                                    ui.label(name);
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new(description).color(egui::Color32::GRAY));
                                    });
                                }
                                SearchResult::Url { url } => {
                                    ui.label(format!("🔗 {}", url));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label("URL");
                                    });
                                }
                                SearchResult::Command { name, description, .. } => {
                                    ui.label(format!("⚡ {}", name));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new(description).color(egui::Color32::GRAY));
                                    });
                                }
                                _ => {
                                    ui.label("Result");
                                }
                            }
                        });
                    }).response;

                    if response.clicked() {
                        self.selected_index = idx;
                        self.execute_selected();
                    }
                    
                    ui.add_space(4.0);
                }

                if self.results.is_empty() && !self.query.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label("No results found. Try a different search term.");
                    });
                }
            });
    }
}

// Simple URL encoding helper
mod urlencoding {
    pub fn encode(input: &str) -> String {
        input.chars()
            .map(|c| match c {
                ' ' => "%20".to_string(),
                '&' => "%26".to_string(),
                '=' => "%3D".to_string(),
                '?' => "%3F".to_string(),
                '#' => "%23".to_string(),
                _ => c.to_string(),
            })
            .collect()
    }
}
