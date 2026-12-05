//! The parts a wall of readings and alerts is made of: how fresh each reading is, and the latest
//! alerts one at a time in a strip, with Tidevann's jobs.

use eframe::egui::{Id, Ui};
use sokkel_egui::{
    AlertTicker, AlertTickerItem, AlertTone, DescriptionList, Freshness, FreshnessThresholds, Icon, TextRole, tokens,
};

use super::{State, section};

/// The moment the wall's stories count from, so they draw the same every time:
/// 2026-11-20T14:30:00Z.
const WALL_NOW: i64 = 1_795_185_000_000;
const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;

/// A value the story holds between frames, in egui's memory.
fn held<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, from: impl FnOnce() -> T) -> T {
    ui.data(|d| d.get_temp(Id::unique(("wall-story", key))))
        .unwrap_or_else(from)
}

fn hold<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, value: T) {
    ui.data_mut(|d| d.insert_temp(Id::unique(("wall-story", key)), value));
}

/// The wall's latest alerts, the latest first, one in each tone.
fn alerts() -> Vec<AlertTickerItem> {
    vec![
        AlertTickerItem::new(
            "inventory-down",
            "sync-inventory failed three runs in a row on the harbor worker",
        )
        .tone(AlertTone::Critical)
        .when("14:21"),
        AlertTickerItem::new("export-slow", "nightly-export takes 18 min, six times its usual")
            .tone(AlertTone::Warning)
            .when("14:12"),
        AlertTickerItem::new("schedule", "ada moved the juniper schedule to 02:00 UTC")
            .tone(AlertTone::Info)
            .when("14:05"),
        AlertTickerItem::new("larkspur-back", "larkspur's worker is back after 4 minutes")
            .tone(AlertTone::Good)
            .when("13:48"),
        AlertTickerItem::new("export-done", "nightly-export finished in 3 min 12 s")
            .tone(AlertTone::Quiet)
            .when("13:30"),
    ]
}

/// Each state against the wall's fixed now, and the thresholds an app sets for a slower feed.
pub fn freshness(_: &mut State, ui: &mut Ui) {
    let width = 360.0_f32.min(ui.available_width());
    section(ui, "States");
    ui.scope(|ui| {
        ui.set_max_width(width);
        let mark = |ago: Option<i64>| {
            move |ui: &mut Ui| {
                ui.add(Freshness::new(ago.map(|ago| WALL_NOW - ago)).now(WALL_NOW));
            }
        };
        DescriptionList::new()
            .side(96.0)
            .item("Just in", mark(Some(SECOND)))
            .item("Seconds", mark(Some(12 * SECOND)))
            .item("Stale", mark(Some(2 * MINUTE)))
            .item("Lost", mark(Some(9 * MINUTE)))
            .item("Hours", mark(Some(3 * 60 * MINUTE)))
            .item("Days", mark(Some(2 * 24 * 60 * MINUTE)))
            .item("Never", mark(None))
            .item("No dot", move |ui: &mut Ui| {
                ui.add(Freshness::new(Some(WALL_NOW - 9 * MINUTE)).now(WALL_NOW).dot(false));
            })
            .show(ui);
    });
    section(
        ui,
        "Thresholds: live for a minute, stale after ten, lost after half an hour",
    );
    ui.scope(|ui| {
        ui.set_max_width(width);
        let slow = FreshnessThresholds {
            live: 60_000.0,
            stale: 600_000.0,
            lost: 1_800_000.0,
        };
        let mark = move |ago: i64| {
            move |ui: &mut Ui| {
                ui.add(Freshness::new(Some(WALL_NOW - ago)).now(WALL_NOW).thresholds(slow));
            }
        };
        DescriptionList::new()
            .side(96.0)
            .item("40 s", mark(40 * SECOND))
            .item("12 min", mark(12 * MINUTE))
            .item("45 min", mark(45 * MINUTE))
            .show(ui);
    });
}

/// One alert, each tone held still, the ticker running, alerts that are buttons, a narrow strip and
/// none at all.
pub fn alert_ticker(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let alerts = alerts();
    let width = 640.0_f32.min(ui.available_width());
    ui.scope(|ui| {
        ui.set_max_width(width);
        section(ui, "One alert: no place, never moves");
        AlertTicker::new("ticker-one", "Alerts", &alerts[1..2]).show(ui);
        section(ui, "Each tone, held");
        ui.spacing_mut().item_spacing.y = 8.0;
        for index in 0..alerts.len() {
            let mut shown = index;
            AlertTicker::new(("ticker-tone", index), "Alerts", &alerts)
                .index(&mut shown)
                .paused(true)
                .show(ui);
        }
        section(ui, "Running: the next every five seconds, held under the pointer");
        AlertTicker::new("ticker-running", "Alerts", &alerts).show(ui);
        section(ui, "Buttons, with an icon before a critical alert's words");
        let pressable: Vec<AlertTickerItem> = alerts
            .iter()
            .cloned()
            .map(|alert| {
                if alert.tone == AlertTone::Critical {
                    alert.icon(Icon::TriangleAlert)
                } else {
                    alert
                }
            })
            .collect();
        let opened = held(ui, "opened", || None::<String>);
        let pressed = AlertTicker::new("ticker-press", "Alerts", &pressable)
            .paused(true)
            .selectable(true)
            .show(ui);
        let opened = pressed.selected.or(opened);
        hold(ui, "opened", opened.clone());
        let said = opened.map_or_else(|| "Nothing opened yet".to_owned(), |id| format!("Opened {id}"));
        ui.label(TextRole::Help.rich(&t, said).color(t.color("muted-foreground")));
    });
    section(ui, "Narrow: the words cut, the time and place whole; and no alerts");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.vertical(|ui| {
            ui.set_width(320.0);
            AlertTicker::new("ticker-narrow", "Alerts", &alerts)
                .paused(true)
                .show(ui);
        });
        ui.vertical(|ui| {
            ui.set_width(304.0);
            AlertTicker::new("ticker-empty", "Alerts", &[]).show(ui);
        });
    });
}
