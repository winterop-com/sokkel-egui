//! Every alert the zones raised, the newest first, as the web's `pages/Alerts.tsx`: the open ones
//! to take, narrowed to the open, the critical or all and by what is typed, each opened to its
//! moment in the review, with Review on its row and Take in its menu, and Take all.

use eframe::egui::Ui;
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, Cell, ChipTone, Column, DataTable, Gap, Icon, MenuItem, PageHeader, Segmented,
    Stack, StackPlace, TableState, TableWords, toolbar,
};

use crate::data::{AlertRow, AlertTone, Watch};
use crate::format::{format_ago, format_stamp};
use crate::sim::world::camera_of;

/// What the alerts page holds between frames: which it shows (open, critical, all), what is
/// typed, and the table's own state.
#[derive(Default)]
pub struct Listed {
    pub shown: usize,
    pub search: String,
    pub table: TableState,
}

/// What the alerts page asks of the app.
#[derive(Default)]
pub struct AlertsAsked {
    /// Alerts to take: marked read and taken by whoever is on watch here.
    pub take: Vec<String>,
    /// An alert to mark read.
    pub read: Option<String>,
    /// A camera's review at a moment.
    pub review: Option<(String, f64)>,
}

/// The alerts page.
pub fn alerts(ui: &mut Ui, watch: &Watch, listed: &mut Listed) -> AlertsAsked {
    let mut asked = AlertsAsked::default();
    let mut all: Vec<&AlertRow> = watch.alerts.seen().iter().collect();
    all.sort_by(|a, b| b.at.total_cmp(&a.at));
    let open: Vec<&AlertRow> = all
        .iter()
        .copied()
        .filter(|alert| alert.acknowledged_by.is_none())
        .collect();
    let critical = all.iter().filter(|alert| alert.tone == AlertTone::Critical).count();
    let words: Vec<String> = listed
        .search
        .to_lowercase()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let rows: Vec<&AlertRow> = match listed.shown {
        0 => open.clone(),
        1 => all
            .iter()
            .copied()
            .filter(|alert| alert.tone == AlertTone::Critical)
            .collect(),
        _ => all.clone(),
    }
    .into_iter()
    .filter(|alert| {
        let camera = camera_of(&alert.camera).map_or("", |spec| spec.name);
        let said = format!(
            "{} {camera} {} {}",
            alert.zone_name,
            alert.label.words(),
            alert.detection
        )
        .to_lowercase();
        words.iter().all(|word| said.contains(word.as_str()))
    })
    .collect();

    let columns = [
        // the web's widths less the 12 between columns, as the runs port has them
        Column::new("When", 132.0),
        Column::new("Level", 100.0),
        Column::new("Zone", 116.0).fill(),
        Column::new("Camera", 116.0).fill(),
        Column::new("What", 100.0).stack(StackPlace::Secondary),
        Column::new("Taken", 132.0).sortable(false).stack(StackPlace::Secondary),
    ];
    let now = watch.now();
    let cells: Vec<Vec<Cell>> = rows
        .iter()
        .map(|alert| {
            let (level, tone) = match alert.tone {
                AlertTone::Critical => ("Critical", ChipTone::Critical),
                AlertTone::Warning => ("Warning", ChipTone::Warning),
            };
            vec![
                Cell::Number {
                    value: alert.at,
                    text: format_stamp(alert.at),
                },
                Cell::Chip(level.to_owned(), tone),
                Cell::Text(alert.zone_name.clone()),
                Cell::Text(camera_of(&alert.camera).map_or(alert.camera.clone(), |spec| spec.name.to_owned())),
                Cell::Text(alert.label.words().to_owned()),
                Cell::Text(match alert.acknowledged_by {
                    None => format_ago(alert.at, now),
                    Some(person) => format!("by {}", person.key()),
                }),
            ]
        })
        .collect();
    let keys: Vec<&str> = rows.iter().map(|alert| alert.id.as_str()).collect();
    let taken: Vec<bool> = rows.iter().map(|alert| alert.acknowledged_by.is_some()).collect();
    let actions = |row: usize| {
        let mut items = vec![MenuItem::action("Review").icon(Icon::History).inline(true)];
        if !taken[row] {
            items.push(MenuItem::action("Take").icon(Icon::Check));
        }
        items
    };

    Stack::new(Gap::Section).show(ui, |ui| {
        let _ = PageHeader::new("Alerts")
            .count(format!("{} open", open.len()))
            .show(ui, |ui| {
                if open.is_empty() {
                    return;
                }
                let all = Button::new("Take all")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .icon(Icon::CheckCheck);
                if ui.add(all).clicked() {
                    asked.take = open.iter().map(|alert| alert.id.clone()).collect();
                }
            });
        let shown = &mut listed.shown;
        toolbar(
            ui,
            |ui| {
                ui.add(Segmented::new(shown, ["Open", "Critical", "All"]).counts([
                    Some(open.len()),
                    Some(critical),
                    Some(all.len()),
                ]));
            },
            |_| {},
        );
        let empty = if listed.shown == 0 {
            "No open alerts."
        } else {
            "No alerts."
        };
        let out = DataTable::new("alerts", &columns, &cells, &mut listed.table)
            .search(&mut listed.search)
            .keys(keys.iter())
            .actions(actions)
            .stretch(true)
            .footer(false)
            .words(TableWords {
                empty: empty.into(),
                ..Default::default()
            })
            .show(ui);
        if let Some(alert) = listed.table.opened.take().and_then(|row| rows.get(row)) {
            asked.take.push(alert.id.clone());
            asked.review = Some((alert.camera.clone(), alert.at - 3.0));
        }
        if let Some((row, action)) = out.action
            && let Some(alert) = rows.get(row)
        {
            match action {
                0 => {
                    asked.read = Some(alert.id.clone());
                    asked.review = Some((alert.camera.clone(), alert.at - 3.0));
                }
                _ => asked.take.push(alert.id.clone()),
            }
        }
    });
    asked
}
