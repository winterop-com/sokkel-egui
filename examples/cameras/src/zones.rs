//! Every zone on every camera, as the web's `pages/Zones.tsx`: what it watches for, how loud it is
//! and what it raised, each opened on its camera's page chosen so its corners can be moved, with
//! Edit on its row and Remove in its menu.

use std::collections::BTreeSet;

use eframe::egui::Ui;
use sokkel_egui::{
    Cell, ChipTone, Column, DataTable, Gap, Icon, MenuItem, PageHeader, Stack, StackPlace, TableState, TableWords,
    ZoneKind, ZoneTone,
};

use crate::data::{Watch, ZoneRow};
use crate::sim::world::camera_of;

/// What the zones page asks of the app.
#[derive(Default)]
pub struct ZonesAsked {
    /// A zone to edit on its camera's page: the camera and the zone.
    pub edit: Option<(String, String)>,
    /// A zone to remove.
    pub remove: Option<String>,
}

/// The zones page.
pub fn zones(ui: &mut Ui, watch: &Watch, table: &mut TableState) -> ZonesAsked {
    let mut asked = ZonesAsked::default();
    let rows: Vec<&ZoneRow> = watch.zones.seen().iter().collect();
    let raised = |zone: &ZoneRow| watch.alerts.seen().iter().filter(|alert| alert.zone == zone.id).count();
    let cameras: BTreeSet<&str> = rows.iter().map(|zone| zone.camera.as_str()).collect();

    let columns = [
        // the web's widths less the 12 between columns, as the runs port has them
        Column::new("Zone", 132.0).fill(),
        Column::new("Camera", 132.0).fill(),
        Column::new("Kind", 84.0),
        Column::new("Does", 100.0),
        Column::new("Watches for", 148.0)
            .fill_share(1.2)
            .sortable(false)
            .stack(StackPlace::Secondary),
        Column::new("Alerts", 84.0).numeric(),
    ];
    let cells: Vec<Vec<Cell>> = rows
        .iter()
        .map(|zone| {
            let (does, tone) = match zone.tone {
                ZoneTone::Primary => ("Counts", ChipTone::Neutral),
                ZoneTone::Warning => ("Warns", ChipTone::Warning),
                ZoneTone::Critical => ("Alerts", ChipTone::Critical),
            };
            let watches = if zone.labels.is_empty() {
                "Nothing".to_owned()
            } else {
                zone.labels
                    .iter()
                    .map(|label| label.words())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let alerts = raised(zone);
            vec![
                Cell::Text(zone.name.clone()),
                Cell::Text(camera_of(&zone.camera).map_or(zone.camera.clone(), |spec| spec.name.to_owned())),
                Cell::Text(match zone.kind {
                    ZoneKind::Line => "Line".to_owned(),
                    ZoneKind::Region => "Region".to_owned(),
                }),
                Cell::Chip(does.to_owned(), tone),
                Cell::Text(watches),
                Cell::Number {
                    value: alerts as f64,
                    text: alerts.to_string(),
                },
            ]
        })
        .collect();
    let keys: Vec<&str> = rows.iter().map(|zone| zone.id.as_str()).collect();
    let actions = |_: usize| {
        vec![
            MenuItem::action("Edit on its camera").icon(Icon::Pencil).inline(true),
            MenuItem::action("Remove").icon(Icon::Trash2),
        ]
    };

    Stack::new(Gap::Section).show(ui, |ui| {
        let _ = PageHeader::new("Zones")
            .count(format!("{} on {} cameras", rows.len(), cameras.len()))
            .show(ui, |_| {});
        let out = DataTable::new("zones", &columns, &cells, &mut *table)
            .keys(keys.iter())
            .actions(actions)
            .bar(true)
            .stretch(true)
            .footer(false)
            .words(TableWords {
                empty: "No zones. Draw one on a camera's page.".into(),
                ..Default::default()
            })
            .show(ui);
        if let Some(zone) = table.opened.take().and_then(|row| rows.get(row)) {
            asked.edit = Some((zone.camera.clone(), zone.id.clone()));
        }
        if let Some((row, action)) = out.action
            && let Some(zone) = rows.get(row)
        {
            match action {
                0 => asked.edit = Some((zone.camera.clone(), zone.id.clone())),
                _ => asked.remove = Some(zone.id.clone()),
            }
        }
    });
    asked
}
