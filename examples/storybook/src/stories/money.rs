//! Sums of money, after sokkel-ui's `Patterns/Money`, `Patterns/Line items`,
//! `Primitives/Inputs/Money field` and `Primitives/Inputs/Money choice field` stories.

use eframe::egui::{self, Ui, vec2};
use sokkel_egui::{
    Card, ChangeDirection, DescriptionList, LineItem, LineItems, ListRow, ListRows, Money, MoneyChoiceField,
    MoneyDisplay, MoneyField, MoneyFormat, MoneySign, RowAside, Stat, StatTiles,
};

use super::{State, section};

/// What the money stories' fields hold between frames.
pub struct MoneyStory {
    pub budget: Option<i64>,
    pub cap: Option<i64>,
    pub locales: [Option<i64>; 4],
    pub daily: Option<i64>,
    pub bound: Option<i64>,
    pub credit: Option<i64>,
    pub chosen: Option<i64>,
    pub other: Option<i64>,
}

impl Default for MoneyStory {
    fn default() -> Self {
        Self {
            budget: Some(25_000),
            cap: None,
            locales: [Some(125_050); 4],
            daily: Some(5_000),
            bound: Some(72_000),
            credit: Some(-2_500),
            chosen: None,
            other: Some(72_500),
        }
    }
}

/// As wide as the web's `max-w-sm`, or the room there is on a phone.
fn narrow<R>(ui: &mut Ui, width: f32, show: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui(vec2(width.min(ui.available_width()), ui.available_height()), show)
        .inner
}

pub fn money(_state: &mut State, ui: &mut Ui) {
    section(ui, "Plain");
    ui.add(Money::new(124_950, "USD"));
    ui.add(Money::new(-2_500, "USD"));
    ui.add(Money::new(400, "USD").sign(MoneySign::Always));
    section(ui, "A former sum");
    narrow(ui, 384.0, |ui| {
        ListRows::new(vec![
            ListRow::new("Starter")
                .detail("One project, nightly runs")
                .aside(RowAside::Money(Box::new(Money::new(1_900, "USD")))),
            ListRow::new("Team")
                .detail("Five projects, hourly runs")
                .aside(RowAside::Money(Box::new(Money::new(7_200, "USD").was(9_000)))),
            ListRow::new("Workspace")
                .detail("Every project, runs on demand")
                .aside(RowAside::Money(Box::new(
                    Money::new(21_000, "USD").was(24_000).trim(true),
                ))),
        ])
        .show(ui);
    });
    section(ui, "Locales");
    DescriptionList::new()
        .item("en-US", |ui| {
            ui.add(Money::new(-124_950, "USD"));
        })
        .item("nb-NO", |ui| {
            ui.add(Money::new(-124_950, "NOK").locale("nb-NO"));
        })
        .item("de-DE", |ui| {
            ui.add(Money::new(-124_950, "EUR").locale("de-DE"));
        })
        .item("ja-JP", |ui| {
            ui.add(Money::new(124_950, "JPY").locale("ja-JP"));
        })
        .item("Code", |ui| {
            ui.add(Money::new(124_950, "NOK").display(MoneyDisplay::Code));
        })
        .item("Name", |ui| {
            ui.add(Money::new(124_950, "NOK").display(MoneyDisplay::Name));
        })
        .item("Whole", |ui| {
            ui.add(Money::new(5_000, "NOK").locale("nb-NO").trim(true));
        })
        .show(ui);
    section(ui, "As stats");
    let usd = MoneyFormat::new("USD");
    StatTiles::new("money-stats", 3, 160.0, 16.0).show(
        ui,
        vec![
            Stat::new("harbor", usd.write(482_075))
                .change("+12%", None)
                .note("vs last month"),
            Stat::new("juniper", usd.write(129_400))
                .change("\u{2212}4%", None)
                .note("vs last month"),
            Stat::new("larkspur", usd.write(8_800))
                .change("+0%", None)
                .direction(ChangeDirection::Flat)
                .note("vs last month"),
        ],
    );
}

pub fn line_items(_state: &mut State, ui: &mut Ui) {
    section(ui, "Short, and in kroner with a total of its own");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 48.0;
        narrow(ui, 384.0, |ui| {
            ui.add(
                LineItems::new(
                    [
                        LineItem::new("Worker hours", 5_040),
                        LineItem::new("Storage", 1_200),
                        LineItem::new("Data transfer", 385),
                    ],
                    "USD",
                )
                .label("This month"),
            );
        });
        narrow(ui, 384.0, |ui| {
            ui.add(
                LineItems::new(
                    [
                        LineItem::new("Worker hours", 54_400),
                        LineItem::new("Storage", 12_950),
                        LineItem::new("Credit", -10_800),
                    ],
                    "NOK",
                )
                .locale("nb-NO")
                .label("November 2026")
                .total(56_550)
                .total_label("Due")
                .note("Includes 25% VAT."),
            );
        });
    });
    section(
        ui,
        "A bill, and on primary in the ink of what holds it (primary-foreground)",
    );
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 48.0;
        narrow(ui, 448.0, |ui| {
            Card::new().title("harbor").description("November 2026").show(ui, |ui| {
                ui.add(
                    LineItems::new(
                        [
                            LineItem::new("Worker hours", 5_040)
                                .id("hours")
                                .detail("42 hours at $1.20"),
                            LineItem::new("Scheduler", 1_500)
                                .id("scheduler")
                                .detail("Hourly runs for nightly-export and sync-inventory"),
                            LineItem::new("Storage", 1_200).id("storage").detail("120 GB at $0.10"),
                            LineItem::new("Data transfer", 385).id("transfer"),
                            LineItem::new("Credit", -1_000)
                                .id("credit")
                                .detail("For the api outage on November 4"),
                        ],
                        "USD",
                    )
                    .label("November 2026")
                    .note("Includes $14.25 in tax."),
                );
            });
        });
        narrow(ui, 384.0, |ui| {
            let t = sokkel_egui::tokens(ui.ctx());
            egui::Frame::new()
                .fill(t.color("primary"))
                .corner_radius(t.radius("surface"))
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.visuals_mut().override_text_color = Some(t.color("primary-foreground"));
                    ui.add(
                        LineItems::new(
                            [LineItem::new("Worker hours", 5_040), LineItem::new("Storage", 1_200)],
                            "USD",
                        )
                        .label("This month"),
                    );
                });
        });
    });
}

pub fn money_field(state: &mut State, ui: &mut Ui) {
    let s = &mut state.money;
    narrow(ui, 384.0, |ui| {
        section(ui, "Plain");
        ui.add(
            MoneyField::new("plain-budget", "Monthly budget", &mut s.budget, "USD")
                .min(0)
                .help(Some("Runs on harbor stop once the month has spent it.")),
        );
        ui.add_space(12.0);
        ui.add(
            MoneyField::new("plain-cap", "Spend cap", &mut s.cap, "USD")
                .min(0)
                .placeholder("0.00"),
        );
        section(ui, "Stepper");
        ui.add(
            MoneyField::new("stepper-cap", "Daily cap", &mut s.daily, "USD")
                .min(1_000)
                .max(50_000)
                .step(1_000)
                .stepper(true),
        );
        section(ui, "Bounds");
        ui.add(
            MoneyField::new("bounds-cap", "Daily cap", &mut s.bound, "USD")
                .min(1_000)
                .max(50_000),
        );
        ui.add_space(12.0);
        ui.add(
            MoneyField::new("bounds-credit", "Credit", &mut s.credit, "NOK")
                .locale("nb-NO")
                .min(-100_000),
        );
    });
}

pub fn money_field_locales(state: &mut State, ui: &mut Ui) {
    let [nb, de, ja, code] = &mut state.money.locales;
    narrow(ui, 384.0, |ui| {
        section(ui, "The same sum in three locales, and by its code");
        ui.add(MoneyField::new("locales-nb", "Budget (nb-NO)", nb, "NOK").locale("nb-NO"));
        ui.add_space(12.0);
        ui.add(MoneyField::new("locales-de", "Budget (de-DE)", de, "EUR").locale("de-DE"));
        ui.add_space(12.0);
        ui.add(MoneyField::new("locales-ja", "Budget (ja-JP)", ja, "JPY").locale("ja-JP"));
        ui.add_space(12.0);
        ui.add(MoneyField::new("locales-code", "Budget (code)", code, "NOK").display(MoneyDisplay::Code));
    });
}

pub fn money_choice_field(state: &mut State, ui: &mut Ui) {
    let s = &mut state.money;
    narrow(ui, 448.0, |ui| {
        section(ui, "Plain");
        ui.add(
            MoneyChoiceField::new(
                "plain-budget-choice",
                "Monthly budget",
                &mut s.chosen,
                [5_000, 10_000, 25_000],
                "USD",
            )
            .help(Some("Runs on harbor stop once the month has spent it."))
            .min(1_000)
            .max(100_000),
        );
        section(ui, "A sum none of those offered");
        ui.add(
            MoneyChoiceField::new(
                "other-budget-choice",
                "Monthly budget",
                &mut s.other,
                [50_000, 100_000, 250_000],
                "NOK",
            )
            .locale("nb-NO")
            .min(10_000),
        );
    });
}
