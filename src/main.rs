use chrono::{Local, NaiveDate};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::PathBuf};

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
    fn volume(&self) -> f64 { self.sets as f64 * self.reps as f64 * self.weight_kg }
}
fn data_path() -> PathBuf {
    let root = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let dir = root.join("GymTracker");
    let _ = fs::create_dir_all(&dir);
    dir.join("workouts.json")
}
// The Vec in GymTracker is the live in-memory cache. JSON is the durable local store.
fn load_workouts() -> (Vec<Workout>, Option<String>) {
    let path = data_path();
    let backup = path.with_extension("json.bak");

    match fs::read_to_string(&path) {
        Ok(contents) => match serde_json::from_str::<Vec<Workout>>(&contents) {
            Ok(workouts) => (workouts, None),
            Err(primary_error) => match fs::read_to_string(&backup)
                .ok().and_then(|s| serde_json::from_str::<Vec<Workout>>(&s).ok()) {
                Some(workouts) => (workouts, Some(format!(
                    "Data utama rusak; data dipulihkan dari cadangan. ({primary_error})"
                ))),
                None => (Vec::new(), Some(format!(
                    "Data lokal tidak dapat dibaca dan cadangan tidak tersedia: {primary_error}"
                ))),
            },
        },
        Err(primary_error) if primary_error.kind() == std::io::ErrorKind::NotFound => {
            match fs::read_to_string(&backup).ok()
                .and_then(|s| serde_json::from_str::<Vec<Workout>>(&s).ok()) {
                Some(workouts) => (workouts, Some("Data dipulihkan dari file cadangan.".into())),
                None => (Vec::new(), None),
            }
        }
        Err(primary_error) => match fs::read_to_string(&backup).ok()
            .and_then(|s| serde_json::from_str::<Vec<Workout>>(&s).ok()) {
            Some(workouts) => (workouts, Some(format!(
                "Penyimpanan utama tidak dapat diakses; memakai cadangan. ({primary_error})"
            ))),
            None => (Vec::new(), Some(format!("Gagal membaca penyimpanan lokal: {primary_error}"))),
        },
    }
}

fn save_workouts(workouts: &[Workout]) -> Result<(), String> {
    let path = data_path();
    let backup = path.with_extension("json.bak");
    let temp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(workouts).map_err(|e| e.to_string())?;

    // Keep the previous valid file as a recovery point before replacing it.
    if path.exists() {
        fs::copy(&path, &backup).map_err(|e| format!("Gagal membuat cadangan: {e}"))?;
    }

    let write_result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        if path.exists() {
            fs::remove_file(&path)?;
        }
        fs::rename(&temp, &path)?;
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    write_result.map_err(|e| format!("Gagal menyimpan data lokal: {e}"))
}
struct GymTracker {
    workouts: Vec<Workout>,
    sessions: usize,
    total_volume: f64,
    exercise: String,
    sets: String,
    reps: String,
    weight: String,
    notes: String,
    error: Option<String>,
    storage_notice: Option<String>,
}
impl Default for GymTracker {
    fn default() -> Self {
        let (workouts, storage_notice) = load_workouts();
        let (sessions, total_volume) = Self::calculate_stats(&workouts);
        Self {
            workouts, sessions, total_volume,
            exercise: String::new(), sets: "3".into(), reps: "10".into(),
            weight: "0".into(), notes: String::new(), error: None, storage_notice
        }
    }
}
impl GymTracker {
    fn calculate_stats(workouts: &[Workout]) -> (usize, f64) {
        let mut dates = std::collections::HashSet::with_capacity(workouts.len());
        let mut volume = 0.0;
        for workout in workouts {
            dates.insert(workout.date);
            volume += workout.volume();
        }
        (dates.len(), volume)
    }

    fn refresh_stats(&mut self) {
        (self.sessions, self.total_volume) = Self::calculate_stats(&self.workouts);
    }

    fn add_workout(&mut self) {
        let exercise = self.exercise.trim();
        let parsed = (self.sets.parse::<u32>(), self.reps.parse::<u32>(), self.weight.parse::<f64>());
        let (Ok(sets), Ok(reps), Ok(weight_kg)) = parsed else {
            self.error = Some("Set, repetisi, dan beban harus berupa angka valid.".into()); return;
        };
        if exercise.is_empty() || sets == 0 || reps == 0 || !weight_kg.is_finite() || weight_kg < 0.0 {
            self.error = Some("Isi nama latihan dan angka yang valid.".into()); return;
        }
        self.workouts.push(Workout { date: Local::now().date_naive(), exercise: exercise.into(),
            sets, reps, weight_kg, notes: self.notes.trim().into() });
        self.refresh_stats();
        match save_workouts(&self.workouts) {
            Ok(()) => { self.exercise.clear(); self.notes.clear(); self.error = None; }
            Err(e) => self.error = Some(format!("Gagal menyimpan data: {e}")),
        }
    }
}
impl eframe::App for GymTracker {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("GYM TRACKER");
            ui.label("Catat latihan. Pantau progres.");
            ui.weak(format!("Penyimpanan lokal: {}", data_path().display()));
            if let Some(notice) = &self.storage_notice {
                ui.colored_label(egui::Color32::YELLOW, notice);
            }
            ui.add_space(12.0);
            ui.columns(3, |cols| {
                cols[0].group(|ui| { ui.label("SESI"); ui.heading(self.sessions.to_string()); });
                cols[1].group(|ui| { ui.label("LATIHAN"); ui.heading(self.workouts.len().to_string()); });
                cols[2].group(|ui| { ui.label("TOTAL VOLUME"); ui.heading(format!("{:.0} kg", self.total_volume)); });
            });
            ui.add_space(16.0);
            ui.heading("Tambah latihan");
            egui::Grid::new("workout_form").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                ui.label("Nama latihan"); ui.add(egui::TextEdit::singleline(&mut self.exercise).hint_text("Contoh: Bench Press").desired_width(220.0)); ui.end_row();
                ui.label("Set"); ui.add(egui::TextEdit::singleline(&mut self.sets).desired_width(80.0)); ui.end_row();
                ui.label("Repetisi"); ui.add(egui::TextEdit::singleline(&mut self.reps).desired_width(80.0)); ui.end_row();
                ui.label("Beban (kg)"); ui.add(egui::TextEdit::singleline(&mut self.weight).desired_width(80.0)); ui.end_row();
                ui.label("Catatan"); ui.add(egui::TextEdit::singleline(&mut self.notes).hint_text("Opsional").desired_width(220.0)); ui.end_row();
            });
            if ui.button("Simpan latihan").clicked() { self.add_workout(); }
            if let Some(error) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, error); }
            else if self.storage_notice.is_none() {
                ui.colored_label(egui::Color32::LIGHT_GREEN, "Data tersimpan di perangkat ini.");
            }
            ui.add_space(18.0); ui.separator(); ui.heading("Riwayat latihan");
            if self.workouts.is_empty() { ui.label("Belum ada latihan. Tambahkan sesi pertamamu di atas."); }
            else {
                let mut remove_index = None;
                // Virtualize the history list: only visible rows are laid out and painted.
                // This keeps scrolling responsive even when the workout log grows large.
                let row_count = self.workouts.len();
                egui::ScrollArea::vertical().max_height(360.0).show_rows(ui, 48.0, row_count, |ui, rows| {
                    for row in rows {
                        let index = row_count - 1 - row;
                        let workout = &self.workouts[index];
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.strong(&workout.exercise);
                                    ui.weak(workout.date.to_string());
                                });
                                ui.small(format!(
                                    "{} × {} × {:.1} kg  |  volume {:.1} kg",
                                    workout.sets, workout.reps, workout.weight_kg, workout.volume()
                                ));
                            });
                            if !workout.notes.is_empty() {
                                ui.label("ⓘ").on_hover_text(&workout.notes);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Hapus").clicked() {
                                    remove_index = Some(index);
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
                if let Some(index) = remove_index {
                    self.workouts.remove(index);
                    self.refresh_stats();
                    self.error = save_workouts(&self.workouts).err();
                }
            }
        });
    }
}
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default()
        .with_title("Gym Tracker").with_inner_size([560.0, 760.0]).with_min_inner_size([420.0, 560.0]),
        ..Default::default() };
    eframe::run_native("Gym Tracker", options, Box::new(|_cc| Ok(Box::<GymTracker>::default())))
}
