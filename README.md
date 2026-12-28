# Gym Tracker

A lightweight command-line workout tracker written in Rust. Log exercises, review your training history, and track total training volume.

## Features

- Log workouts with date, exercise, sets, reps, weight, and optional notes.
- List recent workout entries.
- Summarize training sessions and total volume.
- Store data locally in `gym_data.json` (created automatically).

## Requirements

- Rust 1.70 or newer
- Cargo

## Run

```bash
cargo run -- --help
```

## Examples

Add a workout:

```bash
cargo run -- add --exercise Squat --sets 3 --reps 8 --weight 60
```

Add notes and specify a date:

```bash
cargo run -- add --exercise "Bench Press" --sets 4 --reps 10 --weight 40 --notes "Felt strong" --date 2026-12-28
```

List the latest entries:

```bash
cargo run -- list
cargo run -- list --limit 5
```

Show your training summary:

```bash
cargo run -- summary
```

## Volume calculation

Training volume is calculated as:

`sets × reps × weight (kg)`

For example, 3 sets × 8 reps × 60 kg = 1,440 kg.

## Data

The app stores workout entries in `gym_data.json` in the current working directory. Back up this file to preserve your workout history.

## License

MIT
