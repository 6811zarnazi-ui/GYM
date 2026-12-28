# Gym Tracker (Android + Rust)

Gym Tracker is an Android workout logging app written in Rust with a Slint mobile UI.

## Features

- Mobile dashboard with workout entry, session count, entry count, and total volume.
- Log exercise name, sets, reps, weight (kg), and optional notes.
- View recent workout history.
- Store data locally in the app's private Android storage as JSON.

## Build an Android APK

Requirements: Rust stable, Android SDK, Android NDK, and Java.

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk2
cargo apk2 build --target aarch64-linux-android --lib --release
```

The APK is generated under the target directory in `release/apk/`.

### GitHub Actions

Push to `main` or run **Actions → Build Android APK → Run workflow**. When the workflow succeeds, download the `gym-tracker-android-apk` artifact from the workflow run.

## Data

Workout history is saved locally in the app's private storage. It is not uploaded to a server.

## Tech

- Rust
- Slint UI
- Serde / JSON
- Chrono
- Android NativeActivity

## License

MIT
