//! An empty table (no rows, neither loading nor failed) whose bar would hold only the Columns
//! button draws no bar, unless the bar is kept; a table with rows, or one on its way, keeps it.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Cell, Column, DataTable, TableState, install};

#[derive(Clone, Copy)]
struct Case {
    rows: bool,
    loading: bool,
    keep: bool,
}

fn bar_shown(case: Case) -> bool {
    let mut harness = Harness::builder().with_size([640.0, 320.0]).build_ui_state(
        move |ui, state: &mut TableState| {
            install(ui.ctx(), &Appearance::default());
            let columns = [Column::new("Run", 160.0), Column::new("Job", 200.0)];
            let rows: Vec<Vec<Cell>> = if case.rows {
                vec![vec![Cell::Text("run-1".into()), Cell::Text("nightly-export".into())]]
            } else {
                Vec::new()
            };
            let table = DataTable::new("runs", &columns, &rows, state).loading(case.loading);
            let table = if case.keep { table.keep_bar() } else { table.bar(true) };
            table.show(ui);
        },
        TableState::default(),
    );
    harness.run_steps(2);
    harness.query_by_label("Columns").is_some()
}

#[test]
fn an_empty_table_draws_no_bar() {
    assert!(!bar_shown(Case {
        rows: false,
        loading: false,
        keep: false
    }));
}

#[test]
fn a_kept_bar_stays_over_an_empty_table() {
    assert!(bar_shown(Case {
        rows: false,
        loading: false,
        keep: true
    }));
}

#[test]
fn rows_or_rows_on_their_way_keep_the_bar() {
    assert!(bar_shown(Case {
        rows: true,
        loading: false,
        keep: false
    }));
    assert!(bar_shown(Case {
        rows: false,
        loading: true,
        keep: false
    }));
}
