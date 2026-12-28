#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Workout {
    date: NaiveDate,
    exercise: String,
    sets: u32,
    reps: u32,
    weight_kg: f64,
    notes: String,
}

impl Workout {
    fn volume(&self) -> f64 {
        self.sets as f64 * self.reps as f64 * self.weight_kg
    }
}

fn data_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("gym_data.json"))
}

fn read_workouts(app: &AppHandle) -> Result<Vec<Workout>, String> {
    let path = data_file(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let contents = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&contents).map_err(|e| e.to_string())
}

fn write_workouts(app: &AppHandle, workouts: &[Workout]) -> Result<(), String> {
    let path = data_file(app)?;
    let temp = path.with_extension("json.tmp");
    let json = serde_json::to_vec_pretty(workouts).map_err(|e| e.to_string())?;
    fs::write(&temp, json).map_err(|e| e.to_string())?;
    fs::rename(&temp, &path).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct Dashboard {
    workouts: Vec<Workout>,
    total_entries: usize,
    total_sessions: usize,
    total_volume: f64,
}

#[tauri::command]
fn get_dashboard(app: AppHandle) -> Result<Dashboard, String> {
    let mut workouts = read_workouts(&app)?;
    workouts.sort_by(|a, b| b.date.cmp(&a.date));
    let total_entries = workouts.len();
    let total_sessions = workouts.iter().map(|w| w.date).collect::<std::collections::BTreeSet<_>>().len();
    let total_volume = workouts.iter().map(Workout::volume).sum();
    Ok(Dashboard { workouts, total_entries, total_sessions, total_volume })
}

#[tauri::command]
fn add_workout(
    app: AppHandle,
    exercise: String,
    sets: u32,
    reps: u32,
    weight_kg: f64,
    notes: String,
) -> Result<Dashboard, String> {
    let exercise = exercise.trim();
    if exercise.is_empty() || sets == 0 || reps == 0 || !weight_kg.is_finite() || weight_kg < 0.0 {
        return Err("Isi nama latihan dan angka yang valid.".into());
    }
    let mut workouts = read_workouts(&app)?;
    workouts.push(Workout {
        date: Local::now().date_naive(),
        exercise: exercise.to_string(),
        sets,
        reps,
        weight_kg,
        notes: notes.trim().to_string(),
    });
    write_workouts(&app, &workouts)?;
    get_dashboard(app)
}

#[tauri::command]
fn delete_workout(app: AppHandle, index: usize) -> Result<Dashboard, String> {
    let mut workouts = read_workouts(&app)?;
    workouts.sort_by(|a, b| b.date.cmp(&a.date));
    if index >= workouts.len() {
        return Err("Data latihan tidak ditemukan.".into());
    }
    workouts.remove(index);
    write_workouts(&app, &workouts)?;
    get_dashboard(app)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_dashboard, add_workout, delete_workout])
        .run(tauri::generate_context!())
        .expect("Gagal menjalankan Gym Tracker");
}
