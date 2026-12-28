# Gym Tracker

A minimalist Windows desktop workout tracker. The application logic and local data storage are written in Rust; Tauri 2 hosts the interface in the Windows WebView2 runtime.

## Features

- Record exercise, sets, reps, weight (kg), and notes.
- Dashboard with session count, entry count, and total training volume.
- Recent workout history with delete support.
- Workout data stored locally as JSON in the app data directory.

## Requirements

- Rust stable
- Microsoft C++ Build Tools (MSVC)
- WebView2 Runtime (included with supported Windows 10/11 installations)

Java, Android SDK, and Android build tools are not used by this Windows target.

## Run locally

```bash
cargo run
```

## Build the Windows executable

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

The executable is created at:

`target/x86_64-pc-windows-msvc/release/gym-tracker.exe`

## GitHub Actions

Push to `main` or manually run **Actions → Build Windows EXE → Run workflow**. Download the `gym-tracker-windows-x64` artifact after the workflow succeeds.

## Technology

- Rust
- Tauri 2
- HTML, CSS, and JavaScript frontend
- Serde / JSON
- Chrono

## License

MIT
