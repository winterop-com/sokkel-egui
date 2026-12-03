use eframe::egui::{Ui, vec2};
use sokkel_egui::{
    Alert, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, Chip, ChipHue, ChipTone, Icon, LineBadge,
    LineBadgeSize, Separator, Skeleton, TextRole, tokens,
};

use super::{State, section};

pub fn alert(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(560.0);
    section(ui, "Default");
    ui.add(
        Alert::new("send-digest runs at 07:00")
            .icon(Icon::Info)
            .description("The digest goes to the harbor team once nightly-export has run."),
    );
    section(ui, "Destructive");
    ui.add(
        Alert::new("rebuild-index failed at validate")
            .icon(Icon::CircleAlert)
            .description("3 of 1,284 rows had no site. Fix them and run it again.")
            .destructive(true),
    );
    section(ui, "Title only");
    ui.add(Alert::new("Changes are saved as you type.").icon(Icon::Check));
}

pub fn badge(_: &mut State, ui: &mut Ui) {
    section(ui, "Variants");
    ui.horizontal(|ui| {
        ui.add(Badge::new("v2.4.0"));
        ui.add(Badge::new("worker").variant(BadgeVariant::Secondary));
        ui.add(Badge::new("deprecated").variant(BadgeVariant::Destructive));
        ui.add(Badge::new("scheduler").variant(BadgeVariant::Outline));
        ui.add(Badge::new("draft").variant(BadgeVariant::Ghost));
        ui.add(Badge::new("docs").variant(BadgeVariant::Link));
    });
    section(ui, "With an icon");
    ui.horizontal(|ui| {
        ui.add(Badge::new("verified").icon(Icon::BadgeCheck));
        ui.add(Badge::new("12 runs").icon(Icon::Clock).variant(BadgeVariant::Secondary));
        ui.add(
            Badge::new("3 failed")
                .icon(Icon::CircleAlert)
                .variant(BadgeVariant::Destructive),
        );
        ui.add(Badge::new("larkspur").icon(Icon::Folder).variant(BadgeVariant::Outline));
    });
    section(ui, "Icon after the words");
    ui.horizontal(|ui| {
        ui.add(
            Badge::new("open")
                .icon_after(Icon::ArrowUpRight)
                .variant(BadgeVariant::Outline),
        );
        ui.add(
            Badge::new("next run")
                .icon_after(Icon::ChevronRight)
                .variant(BadgeVariant::Secondary),
        );
    });
    section(ui, "Kind");
    ui.horizontal(|ui| {
        for kind in ["blue", "green", "jade", "pink", "teal", "violet"] {
            ui.add(Badge::new(kind).kind(kind));
        }
    });
    section(ui, "Kind picked from a name");
    ui.horizontal(|ui| {
        for project in ["harbor", "juniper", "larkspur"] {
            ui.add(Badge::new(project).kind(sokkel_egui::kind_of(project)));
        }
    });
    section(ui, "Drawn as a link");
    ui.horizontal(|ui| {
        ui.add(Badge::new("v2.4.0").link(true));
        ui.add(Badge::new("worker").variant(BadgeVariant::Secondary).link(true));
        ui.add(Badge::new("scheduler").variant(BadgeVariant::Outline).link(true));
        ui.add(Badge::new("docs").variant(BadgeVariant::Link).link(true));
    });
}

pub fn card(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.allocate_ui(vec2(340.0, 300.0), |ui| {
            Card::new()
                .title("nightly-export")
                .description("Exports every order of the day to the harbor bucket.")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(Chip::new("succeeded").tone(ChipTone::Good));
                        ui.label(
                            TextRole::Help
                                .rich(&t, "4m 12s, at 02:00")
                                .color(t.color("muted-foreground")),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add(Button::new("Run now").size(ButtonSize::Sm));
                        ui.add(Button::new("Edit").variant(ButtonVariant::Outline).size(ButtonSize::Sm));
                    });
                });
        });
        ui.allocate_ui(vec2(340.0, 300.0), |ui| {
            Card::new()
                .title("Runs today")
                .bar(true)
                .footer("Updated a minute ago")
                .show(ui, |ui| {
                    for (job, tone, word) in [
                        ("nightly-export", ChipTone::Good, "succeeded"),
                        ("sync-inventory", ChipTone::Info, "running"),
                        ("rebuild-index", ChipTone::Critical, "failed"),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(TextRole::Body.rich(&t, job).color(t.color("foreground")));
                            ui.with_layout(eframe::egui::Layout::right_to_left(eframe::egui::Align::Center), |ui| {
                                ui.add(Chip::new(word).tone(tone));
                            });
                        });
                    }
                });
        });
        ui.allocate_ui(vec2(260.0, 300.0), |ui| {
            Card::new()
                .title("send-digest")
                .description("Small: 12 in from its edges.")
                .small(true)
                .show(ui, |ui| {
                    ui.add(Chip::new("queued").tone(ChipTone::Info));
                });
        });
    });
}

pub fn separator(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    ui.set_max_width(420.0);
    section(ui, "Across");
    ui.label(
        TextRole::SectionTitle
            .rich(&t, "sync-inventory")
            .color(t.color("foreground")),
    );
    ui.label(
        TextRole::Body
            .rich(&t, "Every hour, on the worker service.")
            .color(t.color("muted-foreground")),
    );
    ui.add(Separator::horizontal());
    section(ui, "Down");
    ui.horizontal(|ui| {
        for (i, word) in ["Runs", "Schedules", "Settings"].into_iter().enumerate() {
            if i > 0 {
                ui.add(Separator::vertical());
            }
            ui.label(TextRole::Body.rich(&t, word).color(t.color("foreground")));
        }
    });
}

pub fn skeleton(_: &mut State, ui: &mut Ui) {
    section(ui, "A row loading");
    for _ in 0..3 {
        ui.horizontal(|ui| {
            ui.add(Skeleton::new(32.0, 32.0).round());
            ui.vertical(|ui| {
                ui.add(Skeleton::new(220.0, 14.0));
                ui.add(Skeleton::new(140.0, 12.0));
            });
        });
        ui.add_space(8.0);
    }
}

pub fn meter(_: &mut State, ui: &mut Ui) {
    // as wide as the web's `max-w-md`
    ui.allocate_ui(vec2(448.0, ui.available_height()), meters);
}

fn meters(ui: &mut Ui) {
    section(ui, "Tones");
    ui.add(sokkel_egui::Meter::new(42.0).label("Rows kept"));
    for value in [46.0, 82.0, 96.0] {
        ui.add_space(24.0);
        ui.add(
            sokkel_egui::Meter::new(value)
                .low(70.0)
                .high(90.0)
                .label("Disk on worker"),
        );
    }
    section(ui, "High is good");
    for (index, value) in [88.0_f32, 34.0, 12.0].into_iter().enumerate() {
        if index > 0 {
            ui.add_space(24.0);
        }
        ui.add(
            sokkel_egui::Meter::new(value)
                .low(20.0)
                .high(50.0)
                .optimum(sokkel_egui::MeterOptimum::High)
                .label("Battery")
                .value_text(format!("{value}%")),
        );
    }
    section(ui, "Quota");
    Card::new().show(ui, |ui| {
        ui.add(
            sokkel_egui::Meter::new(812_000.0)
                .range(0.0, 1_000_000.0)
                .low(750_000.0)
                .high(950_000.0)
                .label("Requests this month")
                .value_text("812,000 of 1,000,000"),
        );
    });
}

/// The lines of the departures fixture, each in its hue.
fn lines() -> [(&'static str, ChipHue, &'static str); 5] {
    [
        ("H1", ChipHue::Blue, "Harbor – Larkspur"),
        ("H2", ChipHue::Teal, "Harbor – Airport"),
        ("J4", ChipHue::Green, "Juniper – Old town"),
        ("R10", ChipHue::Chart1, "Larkspur – Riverside"),
        ("X1", ChipHue::Violet, "Airport express"),
    ]
}

/// A transit line's code in its color, as the web's `Lines`, `Own` and `Sizes`: every line in its
/// hue and one in the foreground; lines in their own colors; and the three sizes.
pub fn line_badge(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "Every line in its hue, then one with none, in the foreground");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (code, hue, name) in lines() {
            ui.add(LineBadge::new(code).hue(hue).name(name));
        }
        ui.add(LineBadge::new("N9").name("Night bus"));
    });
    ui.add_space(16.0);
    section(
        ui,
        "Lines in their own colors, each code in the light ink drawn on a fill",
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add(LineBadge::new("L1").color(t.color("good")).name("Harbor – Hillcrest"));
        ui.add(
            LineBadge::new("R13")
                .color(t.color("critical"))
                .name("Juniper – Riverside"),
        );
        ui.add(LineBadge::new("F2").color(t.color("info")).name("Airport shuttle"));
    });
    ui.add_space(16.0);
    section(ui, "Small in a dense list, medium in a page, large on a board");
    for size in [LineBadgeSize::Sm, LineBadgeSize::Md, LineBadgeSize::Lg] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (code, hue, name) in lines() {
                ui.add(LineBadge::new(code).hue(hue).name(name).size(size));
            }
        });
        ui.add_space(12.0);
    }
}
