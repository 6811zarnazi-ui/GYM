use anyhow::{Context, Result};
use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use slint::{ModelRc, VecModel};
use std::{fs, path::PathBuf, rc::Rc};

slint::include_modules!();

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

fn data_file(app_dir: &PathBuf) -> PathBuf {
    app_dir.join("gym_data.json")
}

fn load_workouts(path: &PathBuf) -> Vec<Workout> {
    fs::read_to_string(path)
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

fn save_workouts(path: &PathBuf, workouts: &[Workout]) -> Result<()> {
    let json = serde_json::to_string_pretty(workouts)?;
    fs::write(path, json).with_context(|| format!("Saving {}", path.display()))
}

fn refresh_dashboard(ui: &MainWindow, workouts: &[Workout]) {
    let total_volume: f64 = workouts.iter().map(Workout::volume).sum();
    let total_sessions = workouts.iter().map(|w| w.date).collect::<std::collections::BTreeSet<_>>().len();
    ui.set_total_entries(workouts.len().to_string().into());
    ui.set_total_volume(format!("{total_volume:.0} kg").into());
    ui.set_total_sessions(total_sessions.to_string().into());

    let mut sorted = workouts.to_vec();
    sorted.sort_by(|a, b| b.date.cmp(&a.date));
    let history = if sorted.is_empty() {
        "Belum ada latihan. Tambahkan latihan pertamamu!".to_string()
    } else {
        sorted.iter().take(12).map(|w| {
            format!("{}  •  {}\n{} set × {} rep × {:.1} kg  |  {:.0} kg volume{}",
                w.date, w.exercise, w.sets, w.reps, w.weight_kg, w.volume(),
                if w.notes.is_empty() { String::new() } else { format!("\nCatatan: {}", w.notes) })
        }).collect::<Vec<_>>().join("\n\n")
    };
    ui.set_history_text(history.into());
}

fn start_app(app_dir: PathBuf) -> Result<()> {
    let ui = MainWindow::new()?;
    let file = data_file(&app_dir);
    let workouts = Rc::new(std::cell::RefCell::new(load_workouts(&file)));
    refresh_dashboard(&ui, &workouts.borrow());

    let weak = ui.as_weak();
    let workouts_for_callback = workouts.clone();
    let file_for_callback = file.clone();
    ui.on_add_workout(move |exercise, sets, reps, weight, notes| {
        let exercise = exercise.trim().to_string();
        let parsed = (sets.trim().parse::<u32>(), reps.trim().parse::<u32>(), weight.trim().parse::<f64>());
        let (Ok(sets), Ok(reps), Ok(weight)) = parsed else {
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text("Set, repetisi, dan beban harus berupa angka.".into());
            }
            return;
        };
        if exercise.is_empty() || sets == 0 || reps == 0 || !weight.is_finite() || weight < 0.0 {
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text("Isi nama latihan dan angka yang valid (set/repetisi > 0, beban ≥ 0).".into());
            }
            return;
        }

        let workout = Workout {
            date: Local::now().date_naive(),
            exercise,
            sets,
            reps,
            weight_kg: weight,
            notes: notes.trim().to_string(),
        };
        workouts_for_callback.borrow_mut().push(workout);
        let save_result = save_workouts(&file_for_callback, &workouts_for_callback.borrow());
        if let Some(ui) = weak.upgrade() {
            match save_result {
                Ok(()) => {
                    refresh_dashboard(&ui, &workouts_for_callback.borrow());
                    ui.set_status_text("Latihan berhasil disimpan!".into());
                    ui.set_exercise_input("".into());
                    ui.set_sets_input("".into());
                    ui.set_reps_input("".into());
                    ui.set_weight_input("".into());
                    ui.set_notes_input("".into());
                }
                Err(error) => ui.set_status_text(format!("Gagal menyimpan: {error}").into()),
            }
        }
    });

    ui.run()?;
    Ok(())
}

#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let app_dir = app.internal_data_path().unwrap_or_else(|| PathBuf::from("."));
    slint::android::init(app).expect("Failed to initialize Slint Android backend");
    if let Err(error) = start_app(app_dir) {
        eprintln!("Gym Tracker failed: {error:#}");
    }
}
