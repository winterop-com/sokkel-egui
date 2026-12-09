//! The person's settings as a dialog over the editor, as the web's `Settings.tsx`: editing, play,
//! the look and the demo's data.

use eframe::egui;
use sokkel_egui::{
    Appearance, Button, ButtonSize, ButtonVariant, ConfirmAnswer, ConfirmDialog, Icon, NumberField, Segmented,
    SettingsDialog, SettingsSection, Switch, ThemeWords, setting_row, setting_row_found_by, theme_settings_of,
};

use crate::app::SceneApp;
use crate::model::Prefs;

/// The themes the app carries, as the web's `themes.ts`: the only ones it offers.
pub const CARRIED: [&str; 4] = ["tidevann", "paper", "contrast", "ocean"];

/// The speeds play can run at.
pub const TIME_SCALES: [f64; 4] = [0.25, 0.5, 1.0, 2.0];

/// One snap step: a number in a range, kept only when it is one.
/// `width` stands for the web's input's own size, as wide as its digits allow.
fn step(ui: &mut egui::Ui, id: &str, label: &str, value: &mut f64, range: (f64, f64, f64), suffix: Option<&str>) {
    let (min, max, by) = range;
    let mut next = *value;
    let width = match suffix {
        Some(_) => 120.0,
        None => 170.0,
    };
    let mut field = NumberField::new(id, label, &mut next).bare(true).step(by).width(width);
    if let Some(suffix) = suffix {
        field = field.suffix(suffix);
    }
    if ui.add(field).changed() && (min..=max).contains(&next) {
        *value = next;
    }
}

impl SceneApp {
    /// The settings over the editor while they are open, and the question before the demo's data
    /// goes back.
    pub fn settings_dialog(&mut self, ctx: &egui::Context) {
        if let Some(mut active) = self.settings.take() {
            let sections = [
                SettingsSection::new("editing", "Editing", Icon::Move3d).group("Preferences"),
                SettingsSection::new("play", "Play", Icon::Play).group("Preferences"),
                SettingsSection::new("appearance", "Appearance", Icon::Palette).group("Preferences"),
                SettingsSection::new("data", "Data", Icon::Database)
                    .group("This demo")
                    .reset(false),
            ];
            let mut prefs = self.backend.prefs.clone();
            let appearance = &mut self.appearance;
            let mut reset = false;
            let outcome =
                SettingsDialog::new("settings", &sections, &mut active).show(ctx, |section, ui| match section {
                    "editing" => {
                        setting_row_found_by(
                            ui,
                            "Ground grid",
                            "Draw the ground grid and the X and Z axes under the scene.",
                            &["floor", "axes"],
                            |ui| {
                                ui.add(Switch::new(&mut prefs.grid, "Ground grid"));
                            },
                        );
                        setting_row_found_by(
                            ui,
                            "Move snap",
                            "The step a moved object snaps to while snapping is on.",
                            &["grid", "step", "position"],
                            |ui| {
                                step(
                                    ui,
                                    "snap-move",
                                    "Move snap",
                                    &mut prefs.snap_move,
                                    (0.05, 10.0, 0.05),
                                    Some("m"),
                                )
                            },
                        );
                        setting_row_found_by(
                            ui,
                            "Rotate snap",
                            "The step a turned object snaps to while snapping is on.",
                            &["angle", "degrees", "step"],
                            |ui| {
                                step(
                                    ui,
                                    "snap-rotate",
                                    "Rotate snap",
                                    &mut prefs.snap_rotate,
                                    (1.0, 90.0, 1.0),
                                    Some("°"),
                                )
                            },
                        );
                        setting_row_found_by(
                            ui,
                            "Scale snap",
                            "The step a scaled object snaps to while snapping is on.",
                            &["size", "step"],
                            |ui| {
                                step(
                                    ui,
                                    "snap-scale",
                                    "Scale snap",
                                    &mut prefs.snap_scale,
                                    (0.01, 1.0, 0.01),
                                    None,
                                )
                            },
                        );
                    }
                    "play" => {
                        setting_row_found_by(
                            ui,
                            "Time scale",
                            "How fast time runs while the scene plays: a quarter, half, normal or double speed.",
                            &["speed", "slow motion", "fast"],
                            |ui| {
                                let mut at = TIME_SCALES
                                    .iter()
                                    .position(|scale| *scale == prefs.time_scale)
                                    .unwrap_or(2);
                                let labels =
                                    TIME_SCALES.map(|scale| format!("{}×", crate::js::number_to_string(scale)));
                                if ui.add(Segmented::new(&mut at, labels)).changed() {
                                    prefs.time_scale = TIME_SCALES[at];
                                }
                            },
                        );
                    }
                    "appearance" => theme_settings_of(ui, appearance, &CARRIED, true, &ThemeWords::default()),
                    _ => {
                        setting_row(
                            ui,
                            "Reset demo data",
                            "Puts the scene, its scripts and these preferences back as they first were.",
                            |ui| {
                                let button = Button::new("Reset")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm);
                                reset = ui.add(button).clicked();
                            },
                        );
                    }
                });
            if outcome.reset {
                let defaults = Prefs::default();
                match active.as_str() {
                    "editing" => {
                        prefs.grid = defaults.grid;
                        prefs.snap_move = defaults.snap_move;
                        prefs.snap_rotate = defaults.snap_rotate;
                        prefs.snap_scale = defaults.snap_scale;
                    }
                    "play" => prefs.time_scale = defaults.time_scale,
                    "appearance" => self.appearance = Appearance::default(),
                    _ => {}
                }
            }
            if prefs != self.backend.prefs {
                self.backend.prefs = prefs;
            }
            if reset {
                self.resetting = true;
            }
            if !outcome.close {
                self.settings = Some(active);
            }
        }
        if self.resetting {
            let question = ConfirmDialog::new("reset-demo", "Reset the demo data?", "Reset")
                .detail("Everything changed since the demo started is put back, and the page loads again.")
                .destructive(true);
            match question.show(ctx) {
                Some(ConfirmAnswer::Confirm) => self.reset_demo(),
                Some(_) => self.resetting = false,
                None => {}
            }
        }
    }
}
