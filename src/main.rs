use anyhow::{bail, Context, Result};
use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    path::Path,
};

const DATA_FILE: &str = "gym_data.json";

#[derive(Debug, Serialize, Deserialize)]
struct Workout {
    date: NaiveDate,
    exercise: String,
    sets: u32,
    reps: u32,
    weight_kg: f64,
    #[serde(default)]
    notes: Option<String>,
}

impl Workout {
    fn volume(&self) -> f64 {
        self.sets as f64 * self.reps as f64 * self.weight_kg
    }
}

#[derive(Parser)]
#[command(name = "gym-tracker", version, about = "Track your workouts from the terminal")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Record a workout entry
    Add {
        /// Exercise name, e.g. Squat
        #[arg(short, long)]
        exercise: String,
        /// Number of sets
        #[arg(short, long)]
        sets: u32,
        /// Repetitions per set
        #[arg(short, long)]
        reps: u32,
        /// Weight in kilograms
        #[arg(short, long)]
        weight: f64,
        /// Optional notes
        #[arg(short, long)]
        notes: Option<String>,
        /// Workout date in YYYY-MM-DD format (defaults to today)
        #[arg(long)]
        date: Option<String>,
    },
    /// Show workout history (newest first)
    List {
        /// Maximum number of entries to display
        #[arg(short, long, default_value_t = 20)]
        limit: usize,
    },
    /// Show training statistics
    Summary,
}

fn load_workouts() -> Result<Vec<Workout>> {
    if !Path::new(DATA_FILE).exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(DATA_FILE)
        .with_context(|| format!("Could not read {DATA_FILE}"))?;
    serde_json::from_str(&content)
        .with_context(|| format!("{DATA_FILE} contains invalid workout data"))
}

fn save_workouts(workouts: &[Workout]) -> Result<()> {
    let content = serde_json::to_string_pretty(workouts)?;
    fs::write(DATA_FILE, content)
        .with_context(|| format!("Could not write {DATA_FILE}"))
}

fn add_workout(
    exercise: String,
    sets: u32,
    reps: u32,
    weight_kg: f64,
    notes: Option<String>,
    date: Option<String>,
) -> Result<()> {
    let exercise = exercise.trim().to_string();
    if exercise.is_empty() {
        bail!("Exercise name cannot be empty");
    }
    if sets == 0 || reps == 0 {
        bail!("Sets and reps must be greater than zero");
    }
    if !weight_kg.is_finite() || weight_kg < 0.0 {
        bail!("Weight must be a valid non-negative number");
    }

    let date = match date {
        Some(value) => NaiveDate::parse_from_str(&value, "%Y-%m-%d")
            .context("Invalid date. Use YYYY-MM-DD, for example 2026-12-28")?,
        None => Local::now().date_naive(),
    };

    let workout = Workout {
        date,
        exercise,
        sets,
        reps,
        weight_kg,
        notes,
    };

    let mut workouts = load_workouts()?;
    workouts.push(workout);
    save_workouts(&workouts)?;

    let saved = workouts.last().expect("just pushed a workout");
    println!("Workout saved!");
    println!(
        "{} | {} | {} sets × {} reps × {:.1} kg | volume: {:.1} kg",
        saved.date,
        saved.exercise,
        saved.sets,
        saved.reps,
        saved.weight_kg,
        saved.volume()
    );
    Ok(())
}

fn list_workouts(limit: usize) -> Result<()> {
    let mut workouts = load_workouts()?;
    workouts.sort_by(|a, b| b.date.cmp(&a.date));

    if workouts.is_empty() {
        println!("No workouts yet. Add one with: gym-tracker add --help");
        return Ok(());
    }

    println!("{:<12} {:<22} {:>5} {:>5} {:>10} {:>12}", "DATE", "EXERCISE", "SETS", "REPS", "KG", "VOLUME");
    println!("{}", "-".repeat(72));

    for workout in workouts.iter().take(limit) {
        println!(
            "{:<12} {:<22} {:>5} {:>5} {:>10.1} {:>10.1} kg",
            workout.date,
            truncate(&workout.exercise, 22),
            workout.sets,
            workout.reps,
            workout.weight_kg,
            workout.volume()
        );
        if let Some(notes) = &workout.notes {
            if !notes.trim().is_empty() {
                println!("  Notes: {notes}");
            }
        }
    }
    println!("\nShowing {} of {} entries.", workouts.len().min(limit), workouts.len());
    Ok(())
}

fn show_summary() -> Result<()> {
    let workouts = load_workouts()?;
    if workouts.is_empty() {
        println!("No workout data yet. Start by recording your first workout!");
        return Ok(());
    }

    let sessions: BTreeSet<NaiveDate> = workouts.iter().map(|w| w.date).collect();
    let total_volume: f64 = workouts.iter().map(Workout::volume).sum();
    let total_sets: u64 = workouts.iter().map(|w| w.sets as u64).sum();
    let total_reps: u64 = workouts
        .iter()
        .map(|w| w.sets as u64 * w.reps as u64)
        .sum();

    println!("GYM TRACKER SUMMARY");
    println!("{}", "=".repeat(32));
    println!("Workout entries : {}", workouts.len());
    println!("Training days   : {}", sessions.len());
    println!("Total sets      : {total_sets}");
    println!("Total reps      : {total_reps}");
    println!("Total volume    : {:.1} kg", total_volume);

    if let (Some(first), Some(last)) = (sessions.first(), sessions.last()) {
        println!("Date range      : {first} to {last}");
    }

    println!("\nExercise breakdown:");
    let mut exercises: Vec<(String, u64, f64)> = Vec::new();
    for workout in &workouts {
        if let Some((_, sets, volume)) = exercises
            .iter_mut()
            .find(|(name, _, _)| name.eq_ignore_ascii_case(&workout.exercise))
        {
            *sets += workout.sets as u64;
            *volume += workout.volume();
        } else {
            exercises.push((
                workout.exercise.clone(),
                workout.sets as u64,
                workout.volume(),
            ));
        }
    }
    exercises.sort_by(|a, b| b.2.total_cmp(&a.2));

    for (name, sets, volume) in exercises {
        println!("  {name}: {sets} sets, {volume:.1} kg volume");
    }
    Ok(())
}

fn truncate(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let shortened: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}…", shortened.chars().take(max_chars.saturating_sub(1)).collect::<String>())
    } else {
        shortened
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Add {
            exercise,
            sets,
            reps,
            weight,
            notes,
            date,
        } => add_workout(exercise, sets, reps, weight, notes, date),
        Command::List { limit } => list_workouts(limit),
        Command::Summary => show_summary(),
    }
}
