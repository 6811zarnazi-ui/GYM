# Gym Tracker

A native Windows desktop workout tracker built in Rust with egui/eframe. The interface is rendered directly by the desktop application: no WebView2, browser engine, HTML, CSS, JavaScript, Tauri, Java, or Android SDK.

## Features

- Record exercise, sets, reps, weight (kg), and notes.
- Dashboard with session count, entry count, and total training volume.
- Workout history with delete support.
- Local JSON storage in the Windows APPDATA\GymTracker\workouts.json directory.

## Requirements

- Rust stable
- Windows MSVC C++ Build Tools (for local builds)

## Run locally

    cargo run

## Build the Windows executable

    cargo build --release --target x86_64-pc-windows-msvc

Output: target/x86_64-pc-windows-msvc/release/gym-tracker.exe.

Push to main or manually run Actions → Build Native Windows EXE. Download the gym-tracker-native-windows-x64 artifact after the workflow succeeds.

## Technology

- Rust
- egui / eframe (native desktop rendering)
- Serde / JSON
- Chrono

## License

MIT
