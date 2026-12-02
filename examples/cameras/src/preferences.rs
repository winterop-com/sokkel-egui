//! The watch's settings as a dialog over the page it was opened from, as the web's
//! `pages/Settings.tsx`: how the finder's boxes are drawn, how alerts are told and the tour again,
//! and the look, each section put back to its defaults by Reset to defaults.

use eframe::egui;
use sokkel_egui::{
    Appearance, Button, ButtonSize, ButtonVariant, DetectionLook, Icon, Segmented, SettingRow, SettingsDialog,
    SettingsSection, Switch, ThemeWords, setting_row, setting_row_found_by, theme_settings_of,
};

use crate::app::CamerasApp;
use crate::settings::{DEFAULT_SETTINGS, Trail};

/// The themes the watch offers, as the web's `CARRIED`: darkroom for a dim watch room.
pub const CARRIED: [&str; 4] = ["tidevann", "darkroom", "contrast", "steel"];

const LOOKS: [DetectionLook; 3] = [DetectionLook::Box, DetectionLook::Brackets, DetectionLook::Marker];

impl CamerasApp {
    /// The settings over the page while they are open.
    pub fn settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let sections = [
            SettingsSection::new("finder", "Finder", Icon::ScanSearch).group("Watch"),
            SettingsSection::new("alerts", "Alerts", Icon::Bell).group("Watch"),
            SettingsSection::new("appearance", "Appearance", Icon::Palette).group("You"),
        ];
        let mut active = std::mem::take(&mut self.settings_section);
        if active.is_empty() {
            active = "finder".into();
        }
        let (options, appearance) = (&mut self.watch.settings, &mut self.appearance);
        let mut tour = false;
        let outcome = SettingsDialog::new("settings", &sections, &mut active).show(ctx, |section, ui| match section {
            "finder" => {
                SettingRow::new(
                    "Boxes",
                    "How each thing the finder sees is drawn over the picture: its whole outline, its corners, or a dot for a crowd.",
                )
                .keywords(&["detection", "outline", "brackets", "marker"])
                .below()
                .show(ui, |ui| {
                    let mut at = LOOKS.iter().position(|look| *look == options.look).unwrap_or(1);
                    if ui.add(Segmented::new(&mut at, ["Outline", "Corners", "Dot"])).changed() {
                        options.look = LOOKS[at];
                    }
                });
                setting_row(ui, "Trails", "The seconds of each thing\u{2019}s path drawn behind it.", |ui| {
                    let mut at = Trail::ALL.iter().position(|trail| *trail == options.trail).unwrap_or(1);
                    if ui.add(Segmented::new(&mut at, ["None", "2 s", "5 s"])).changed() {
                        options.trail = Trail::ALL[at];
                    }
                });
                setting_row(
                    ui,
                    "Ids on the boxes",
                    "Each box\u{2019}s tag also says the finder\u{2019}s id for it, as the alerts name it.",
                    |ui| {
                        ui.add(Switch::new(&mut options.ids, "Ids on the boxes"));
                    },
                );
                setting_row(
                    ui,
                    "Zones on the picture",
                    "Draws each camera\u{2019}s zones over its live picture. They are always drawn while one is edited.",
                    |ui| {
                        ui.add(Switch::new(&mut options.zones, "Zones on the picture"));
                    },
                );
            }
            "alerts" => {
                setting_row_found_by(
                    ui,
                    "Tell critical alerts",
                    "A notice in the corner as a critical zone is entered, beside the count on the bell.",
                    &["notification", "toast"],
                    |ui| {
                        ui.add(Switch::new(&mut options.toasts, "Tell critical alerts"));
                    },
                );
                setting_row(
                    ui,
                    "The tour",
                    "The few steps shown on a first visit, over the page again.",
                    |ui| {
                        let take = Button::new("Take the tour")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm);
                        if ui.add(take).clicked() {
                            tour = true;
                        }
                    },
                );
            }
            _ => theme_settings_of(ui, appearance, &CARRIED, true, &ThemeWords::default()),
        });
        if outcome.reset {
            match active.as_str() {
                "finder" => {
                    let options = &mut self.watch.settings;
                    options.look = DEFAULT_SETTINGS.look;
                    options.trail = DEFAULT_SETTINGS.trail;
                    options.ids = DEFAULT_SETTINGS.ids;
                    options.zones = DEFAULT_SETTINGS.zones;
                }
                "alerts" => self.watch.settings.toasts = DEFAULT_SETTINGS.toasts,
                _ => self.appearance = Appearance::default(),
            }
        }
        self.settings_section = active;
        if outcome.close || tour {
            self.settings_open = false;
            self.settings_section.clear();
        }
        // the tour starts again over the wall, as the web goes there first
        if tour {
            self.go("wall");
            self.touring = true;
            self.tour_step = 0;
        }
    }
}
