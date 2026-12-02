//! The search palette, as the web's `App.tsx` builds it: the watch's own commands, the rail's
//! places, a review for each camera that records, then the look and putting the demo's data back,
//! as every example's frame adds them.

use eframe::egui;
use sokkel_egui::{
    AppearanceCommandWords, CommandGroup, CommandPalette, ConfirmAnswer, ConfirmDialog, Icon, MenuItem, PaletteFilter,
    RailGroup, appearance_commands, place_commands, place_of, run_appearance_command,
};

use crate::app::CamerasApp;
use crate::preferences::CARRIED;
use crate::sim::world::CAMERAS;

impl CamerasApp {
    /// The palette while it is open, and what its command does.
    pub(crate) fn search_palette(&mut self, ctx: &egui::Context, rail: &[RailGroup]) {
        let Some((mut query, mut highlight)) = self.palette.take() else {
            return;
        };
        let open: Vec<String> = self
            .watch
            .alerts
            .seen()
            .iter()
            .filter(|alert| alert.acknowledged_by.is_none())
            .map(|alert| alert.id.clone())
            .collect();
        let mut watch = vec![MenuItem::action("Take the tour").icon(Icon::Compass).id("tour")];
        if !open.is_empty() {
            watch.push(
                MenuItem::action("Take every open alert")
                    .icon(Icon::BellRing)
                    .id("take-all"),
            );
        }
        let mut groups = vec![CommandGroup::new("Watch", watch)];
        groups.extend(place_commands(rail, "Go to"));
        let recording = CAMERAS.iter().filter(|spec| {
            self.watch
                .cameras
                .seen_get(spec.id)
                .is_some_and(|row| row.recording_since.is_some())
        });
        groups.push(CommandGroup::new(
            "Review",
            recording.map(|spec| {
                MenuItem::action(format!("Review {}", spec.name))
                    .icon(Icon::Video)
                    .id(format!("review-{}", spec.id))
            }),
        ));
        let themes: Vec<_> = sokkel_egui::themes()
            .filter(|theme| CARRIED.contains(&theme.name.as_str()))
            .collect();
        groups.extend(appearance_commands(
            &self.appearance,
            &themes,
            &AppearanceCommandWords::default(),
        ));
        groups.push(CommandGroup::new(
            "Demo",
            [MenuItem::action("Reset demo data")
                .icon(Icon::RotateCcw)
                .id("demo-reset")],
        ));
        let outcome = CommandPalette::new("palette", &groups, &mut query, &mut highlight)
            // as the web example's paletteFilter="terms"
            .filter(PaletteFilter::Terms)
            .show(ctx);
        let command = outcome
            .run
            .and_then(|(g, i)| groups[g].items[i].command_id().map(str::to_owned));
        match command.as_deref() {
            Some("tour") => {
                self.touring = true;
                self.tour_step = 0;
            }
            Some("take-all") => {
                for id in &open {
                    self.watch.acknowledge(id);
                }
            }
            Some("demo-reset") => self.resetting = true,
            Some(command) => {
                if let Some(id) = command.strip_prefix("review-") {
                    self.go(&format!("cameras/{id}/review"));
                } else if let Some(place) = place_of(command) {
                    match place.strip_prefix("camera-") {
                        Some(id) => self.go(&format!("cameras/{id}")),
                        None => self.go(place),
                    }
                } else {
                    run_appearance_command(&mut self.appearance, command);
                }
            }
            None => {}
        }
        if !outcome.close {
            self.palette = Some((query, highlight));
        }
    }

    /// The question before the demo's data go back, as the web frame's.
    pub(crate) fn reset_question(&mut self, ctx: &egui::Context) {
        if !self.resetting {
            return;
        }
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
