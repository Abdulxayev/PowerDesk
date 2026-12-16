# PowerDesk - Rust Project

## Build Requirements
- Rust 1.75+ (install via https://rustup.rs)
- Windows 10/11 SDK
- Visual Studio Build Tools (C++ workload)

## Quick Build
```bash
cargo build --release
```

## Quick Run
```bash
cargo run
```

## Dependencies
All dependencies are listed in Cargo.toml. Key ones:
- `eframe` / `egui` - Native GUI framework
- `sysinfo` - System monitoring
- `arboard` - Clipboard access
- `windows` - Windows API bindings
- `global-hotkey` - System-wide hotkeys
- `serde` / `serde_json` - Data serialization
- `chrono` - Date/time handling
- `uuid` - Unique identifiers

## Architecture
The app follows a modular architecture:
- Each feature is a separate module
- The main `app.rs` handles routing between panels
- `config.rs` manages persistent settings
- `hotkey.rs` registers system-wide keyboard shortcuts

## Windows-Specific Features
- Global hotkey registration via Win32 API
- Window enumeration and manipulation
- System tray integration
- Startup with Windows (registry)
- High DPI awareness
