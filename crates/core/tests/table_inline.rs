//! A row's inline actions: buttons before its menu's, shown while the row is pointed at, each
//! answering as its place in the row's menu; the end column wider for them.

use egui::{Event, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use sokkel_egui::{Appearance, Cell, Column, DataTable, Icon, MenuItem, TableState, install};

struct Table {
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    state: TableState,
    acted: Option<(usize, usize)>,
}

fn table() -> Harness<'static, Table> {
    let table = Table {
        columns: vec![Column::new("Job", 160.0), Column::new("Owner", 120.0)],
        rows: [("sync-inventory", "grace"), ("nightly-export", "ada")]
            .iter()
            .map(|(job, owner)| vec![Cell::from(*job), Cell::from(*owner)])
            .collect(),
        state: TableState::default(),
        acted: None,
    };
    let mut harness = Harness::builder().with_size([480.0, 300.0]).build_ui_state(
        |ui, table: &mut Table| {
            install(ui.ctx(), &Appearance::default());
            let out = DataTable::new("jobs", &table.columns, &table.rows, &mut table.state)
                .actions(|_| {
                    vec![
                        MenuItem::action("Edit").icon(Icon::PencilLine),
                        MenuItem::action("Retry").icon(Icon::RotateCcw).inline(true),
                    ]
                })
                .show(ui);
            if out.action.is_some() {
                table.acted = out.action;
            }
        },
        table,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn an_inline_action_is_pressed_on_its_row() {
    let mut harness = table();
    // each row names its Retry; pointed at, the second row shows it, and pressed it answers as
    // the menu's second item
    let retry: Vec<_> = harness.query_all_by_label("Retry").map(|node| node.rect()).collect();
    assert_eq!(retry.len(), 2, "one Retry a row");
    let at = retry[1].center();
    let at = Pos2::new(at.x, at.y);
    harness.event(Event::PointerMoved(at));
    harness.run_steps(2);
    harness.snapshot("table_inline_pointed");
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    harness.run_steps(2);
    assert_eq!(harness.state().acted, Some((1, 1)));
}
