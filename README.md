# Gym Tracker

A compact native Windows desktop workout tracker built in Rust with egui/eframe. No WebView2, browser engine, HTML, CSS, JavaScript, Tauri, Java, or Android SDK.

## Features

- Record exercise, sets, reps, weight (kg), and notes.
- Dashboard with session count, entry count, and total training volume.
- Workout history with delete support.
- In-memory workout cache for fast dashboard and history access.
- Local JSON persistence in `%APPDATA%\GymTracker\workouts.json`.

## Lean build configuration

The release profile prioritizes binary size: size optimization (`opt-level = "z"`), full link-time optimization, one codegen unit, stripped symbols, no debug info, no incremental compilation, and abort-on-panic. eframe is built without its default feature bundle; only its built-in fonts and Glow renderer are enabled.

These settings reduce avoidable code and packaging overhead. Actual EXE size and runtime RAM/CPU use must be measured from a successful Windows build; they are not guaranteed by compiler flags alone.

## Requirements

- Rust stable
- Windows MSVC C++ Build Tools (for local builds)

## Run locally

    cargo run

## Build the Windows executable

    cargo build --release --target x86_64-pc-windows-msvc

Output: `target/x86_64-pc-windows-msvc/release/gym-tracker.exe`.

Push to `main` or manually run **Actions → Build Native Windows EXE**. Download the `gym-tracker-native-windows-x64` artifact after the workflow succeeds.

## Technology

- Rust
- egui / eframe with Glow
- Serde / JSON
- Chrono

## License

MIT
