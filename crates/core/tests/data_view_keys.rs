//! A table's own row actions with their labels, on every row and shut with a reason; a JSON tree's
//! nodes and step reached by Tab, with its counts grouped; and a run timeline's handle shifted by
//! the arrows.

use egui::{Event, Key, Modifiers, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use sokkel_egui::{
    Appearance, Cell, Column, DataTable, Icon, JsonTree, MenuItem, RunTimeline, TableState, TimelineLane, TimelineRun,
    install,
};

struct Table {
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    state: TableState,
    acted: Option<(usize, usize)>,
}

fn table() -> Harness<'static, Table> {
    let table = Table {
        columns: vec![Column::new("Job", 160.0), Column::new("State", 120.0)],
        rows: [("sync-inventory", "running"), ("nightly-export", "succeeded")]
            .iter()
            .map(|(job, state)| vec![Cell::from(*job), Cell::from(*state)])
            .collect(),
        state: TableState::default(),
        acted: None,
    };
    let mut harness = Harness::builder().with_size([560.0, 240.0]).build_ui_state(
        |ui, table: &mut Table| {
            install(ui.ctx(), &Appearance::default());
            let ended = [false, true];
            let out = DataTable::new("jobs", &table.columns, &table.rows, &mut table.state)
                .actions(|row| {
                    let cancel = MenuItem::action("Cancel").icon(Icon::X).inline(true);
                    vec![
                        MenuItem::action("Retry").icon(Icon::RotateCcw).inline_label(true),
                        if ended[row] {
                            cancel.disabled_because("The run has ended")
                        } else {
                            cancel
                        },
                        MenuItem::action("Edit").icon(Icon::PencilLine),
                    ]
                })
                .inline_actions_always(true)
                .footer(false)
                .show(ui);
            if out.action.is_some() {
                table.acted = out.action;
            }
        },
        table,
    );
    harness.run_steps(4);
    harness
}

fn press(harness: &mut Harness<'_, impl Sized>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        });
    }
    harness.run_steps(2);
}

#[test]
fn labeled_actions_show_on_every_row_and_a_shut_one_takes_no_press() {
    let mut harness = table();
    harness.snapshot("table_row_actions_always");
    let retry: Vec<_> = harness.query_all_by_label("Retry").map(|node| node.rect()).collect();
    assert_eq!(retry.len(), 2, "Retry on each row, the pointer away");
    let at = retry[1].center();
    press(&mut harness, Pos2::new(at.x, at.y));
    assert_eq!(
        harness.state().acted,
        Some((1, 0)),
        "Retry answers as the menu's first item"
    );
    harness.state_mut().acted = None;
    // the ended run's Cancel is shut: pressed, it answers nothing
    let cancel: Vec<_> = harness.query_all_by_label("Cancel").map(|node| node.rect()).collect();
    let at = cancel[1].center();
    press(&mut harness, Pos2::new(at.x, at.y));
    assert_eq!(harness.state().acted, None, "a shut action is never taken");
    let at = cancel[0].center();
    press(&mut harness, Pos2::new(at.x, at.y));
    assert_eq!(harness.state().acted, Some((0, 1)));
}

fn key(harness: &mut Harness<'_, impl Sized>, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        harness.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    harness.run_steps(2);
}

#[test]
fn a_json_tree_is_reached_by_tab_and_counts_grouped() {
    let items: Vec<serde_json::Value> = (0..1200).map(serde_json::Value::from).collect();
    let value = serde_json::json!({ "job": "nightly-export", "rows": items });
    let mut harness = Harness::builder().with_size([360.0, 240.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        JsonTree::new("output", &value).open(1).limit(2).show(ui);
    });
    harness.run_steps(3);
    // the list is folded below the first level, its count grouped
    harness.get_by_label("rows");
    key(&mut harness, Key::Tab, Modifiers::NONE);
    key(&mut harness, Key::Tab, Modifiers::NONE);
    // Enter on the focused list opens it; its step names how many a press adds
    key(&mut harness, Key::Enter, Modifiers::NONE);
    harness.get_by_label("Show 2 more");
    harness.snapshot("json_tree_keys");
}

#[derive(Default)]
struct Shifts {
    by: Vec<i64>,
}

#[test]
fn the_handle_shifts_by_the_arrows() {
    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;
    let lanes = vec![TimelineLane {
        id: "nightly-export".into(),
        name: "nightly-export".into(),
        detail: None,
        runs: vec![
            TimelineRun {
                id: "run_4120".into(),
                at: 2 * HOUR,
                end: Some(2 * HOUR + 10 * MINUTE),
                state: Some(("succeeded".into(), egui::Color32::from_rgb(40, 160, 90))),
            },
            TimelineRun {
                id: "run_4121".into(),
                at: 7 * HOUR,
                end: None,
                state: None,
            },
        ],
    }];
    let states = vec![("succeeded".to_owned(), egui::Color32::from_rgb(40, 160, 90))];
    let mut harness = Harness::builder().with_size([720.0, 200.0]).build_ui_state(
        move |ui, shifts: &mut Shifts| {
            install(ui.ctx(), &Appearance::default());
            let out = RunTimeline::new("week", &lanes, (0, 12 * HOUR), 6 * HOUR + 40 * MINUTE, &states)
                .selected(Some("nightly-export"))
                .shift(15 * MINUTE)
                .show(ui);
            if let Some((_, by)) = out.shifted {
                shifts.by.push(by);
            }
        },
        Shifts::default(),
    );
    harness.run_steps(3);
    harness.get_by_label("Upcoming runs of nightly-export").focus();
    harness.run_steps(2);
    // Right and Left a snap; with Shift a tick's step, which would put the run at or before now
    // and so does nothing
    key(&mut harness, Key::ArrowRight, Modifiers::NONE);
    key(&mut harness, Key::ArrowLeft, Modifiers::NONE);
    key(&mut harness, Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(harness.state().by, vec![15 * MINUTE, -15 * MINUTE]);
}
