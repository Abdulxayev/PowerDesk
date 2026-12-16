# ⚡ PowerDesk - The Ultimate All-in-One Productivity Suite for Windows

<div align="center">

**Built with Rust 🦀 | Free & Open Source | Replaces $200+ worth of paid tools**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010/11-blue.svg)](https://www.microsoft.com/windows)

</div>

## 🎯 What is PowerDesk?

PowerDesk is the **all-in-one productivity suite** that Windows users have been asking for. It combines the most-requested utilities into a single, lightweight, blazing-fast application built with Rust.

Based on extensive user feedback analysis from Reddit, ProductHunt, and developer forums, PowerDesk addresses the **top 7 most-wanted Windows utilities** that either cost money or don't exist in a unified form.

## ✨ Features

### 📋 Clipboard Manager
- Unlimited clipboard history with search
- Pin important items
- Filter by type (text, images, HTML)
- Persistent storage across reboots
- **Replaces**: Ditto (free but outdated), 1Clipboard ($5/yr)

### 🚀 Quick Launcher
- Launch applications instantly
- Run calculations (type `2+2*5`)
- Execute system commands (shutdown, lock, etc.)
- Web search integration
- Custom commands & aliases
- **Replaces**: Wox (limited), PowerToys Run (basic), Launchy Pro ($30)

### ✍️ Text Expander
- Define shortcuts that auto-expand (e.g., `;email` → full email)
- Categories and organization
- Dynamic placeholders (dates, etc.)
- **Replaces**: TextExpander ($48/yr), PhraseExpress ($50/yr)

### 📊 System Monitor
- Real-time CPU, RAM, Disk usage
- Beautiful graphs and per-core CPU view
- System information at a glance
- **Replaces**: HWMonitor (paid features), Rainmeter (complex)

### 🎨 Color Picker
- Pick any color from screen
- Auto-convert to HEX, RGB, HSL, RGBA
- Color history and palette
- Color harmonies (complementary, grayscale)
- **Replaces**: ColorSchemer ($50), Just Color Picker (limited)

### 🪟 Window Manager
- Predefined layouts (2-col, 3-col, grid, focus+sidebar)
- Visual layout preview
- Quick snap with keyboard shortcuts
- Customizable gap sizes
- **Replaces**: PowerToys FancyZones (limited), Divvy ($19)

### 📝 Quick Notes
- Floating sticky notes with colors
- Tags and search
- Pin important notes
- Persistent storage
- **Replaces**: Sticky Notes (basic), Notezilla ($25)

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Alt+Space` | Toggle PowerDesk |
| `Alt+C` | Open Clipboard Manager |
| `Alt+T` | Open Text Expander |
| `Alt+S` | Open System Monitor |
| `Alt+P` | Open Color Picker |
| `Alt+W` | Open Window Manager |
| `Alt+N` | Open Quick Notes |

## 🛠️ Building from Source

### Prerequisites
- Rust 1.75+ ([rustup](https://rustup.rs))
- Windows 10/11 SDK
- Visual Studio Build Tools

### Build
```bash
cd powerdesk
cargo build --release
```

The binary will be at `target/release/powerdesk.exe`

### Run
```bash
cargo run
```

## 📦 Project Structure

```
powerdesk/
├── Cargo.toml              # Dependencies and project config
├── src/
│   ├── main.rs             # Entry point and window setup
│   ├── app.rs              # Main app state and UI routing
│   ├── config.rs           # Configuration management
│   ├── clipboard_manager.rs # Clipboard history & management
│   ├── quick_launcher.rs   # App launcher & search
│   ├── text_expander.rs    # Text shortcuts & expansion
│   ├── system_monitor.rs   # CPU/RAM/Disk monitoring
│   ├── color_picker.rs     # Screen color picker
│   ├── window_manager.rs   # Window layouts & snapping
│   ├── quick_notes.rs      # Sticky notes system
│   └── hotkey.rs           # Global hotkey registration
└── assets/                 # Fonts and icons
```

## 🏗️ Technology Stack

- **Rust** - Memory-safe, blazing fast
- **egui/eframe** - Immediate mode GUI (native, no webview)
- **sysinfo** - Cross-platform system information
- **arboard** - Clipboard access
- **windows** crate - Windows API integration
- **serde** - Serialization for config/data persistence

## 💰 Value Proposition

| Tool | Cost | PowerDesk |
|------|------|-----------|
| TextExpander | $48/year | ✅ Free |
| Snagit | $63 one-time | ✅ Free (Color Picker) |
| Ditto Pro | $20 | ✅ Free |
| Divvy | $19 | ✅ Free |
| Notezilla | $25 | ✅ Free |
| Launchy Pro | $30 | ✅ Free |
| **Total** | **$205+** | **$0** |

## 📄 License

MIT License - Free for personal and commercial use.

## 🙏 Acknowledgments

Built based on user feedback from:
- r/Windows10, r/windowsapps, r/software
- r/productivity, r/SideProject
- ProductHunt community
- Developer forums and surveys
