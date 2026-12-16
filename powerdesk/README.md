# ⚡ PowerDesk — Rust Application

> **📖 Full documentation:** See the [main README](../README.md) for complete information.

This directory contains the Rust source code for the PowerDesk desktop application.

## Quick Start

```bash
# From the project root:
build.bat

# Or manually:
cd powerdesk
cargo build --release
# .exe will be at: target/release/powerdesk.exe
```

## Source Files

| File | Purpose |
|------|---------|
| `src/main.rs` | Entry point, window setup, fonts/theme |
| `src/app.rs` | Main UI state, routing, dashboard |
| `src/config.rs` | Settings management, load/save |
| `src/clipboard_manager.rs` | 📋 Clipboard history, search, pin |
| `src/quick_launcher.rs` | 🚀 App launcher, calculator, commands |
| `src/text_expander.rs` | ✍️ Text shortcuts & expansion |
| `src/system_monitor.rs` | 📊 CPU/RAM/Disk monitoring |
| `src/color_picker.rs` | 🎨 Color picker, format conversion |
| `src/window_manager.rs` | 🪟 Window layouts & snapping |
| `src/quick_notes.rs` | 📝 Sticky notes, tags, colors |
| `src/hotkey.rs` | ⌨️ Global hotkey registration (Win32) |

## Dependencies

See `Cargo.toml` for the full list. Key dependencies:
- `eframe` / `egui` — Native GUI framework
- `sysinfo` — System information
- `arboard` — Clipboard access
- `windows` — Win32 API bindings
- `global-hotkey` — System-wide hotkeys
- `serde` / `serde_json` — Data serialization

## Build

```bash
cargo build --release
```

## Run

```bash
cargo run
```
