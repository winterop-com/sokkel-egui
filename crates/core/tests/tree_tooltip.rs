//! A tree row whose label is cut short gives its whole text once the pointer rests anywhere on the
//! row, its empty end as much as its words; a row that fits gives none.

use std::collections::HashSet;

use egui::{Event, Pos2, pos2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Tree, TreeNode, install};

const LONG: &str = "nightly-export archive for harbor, juniper and larkspur, kept for ninety days";

struct Rows {
    nodes: Vec<TreeNode>,
    picked: Option<String>,
    open: HashSet<String>,
}

fn rows() -> Harness<'static, Rows> {
    let mut harness = Harness::builder().with_size([240.0, 120.0]).build_ui_state(
        |ui, rows: &mut Rows| {
            install(ui.ctx(), &Appearance::default());
            ui.set_max_width(200.0);
            Tree::new("tree", &rows.nodes, &mut rows.picked, &mut rows.open).show(ui);
        },
        Rows {
            nodes: vec![TreeNode::new("long", LONG), TreeNode::new("short", "send-digest")],
            picked: None,
            open: HashSet::new(),
        },
    );
    harness.run_steps(2);
    harness
}

fn rest_at(harness: &mut Harness<'static, Rows>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.run_steps(8);
}

#[test]
fn a_cut_label_s_whole_text_shows_anywhere_on_its_row() {
    let mut harness = rows();
    let row = harness.get_by_label(LONG).rect();
    let before = harness.query_all_by_label(LONG).count();
    // the row's far end, past where its words were cut
    rest_at(&mut harness, pos2(row.max.x - 6.0, (row.min.y + row.max.y) / 2.0));
    assert!(
        harness.query_all_by_label(LONG).count() > before,
        "the tooltip says the whole label"
    );
}

#[test]
fn a_label_that_fits_gives_none() {
    let mut harness = rows();
    let row = harness.get_by_label("send-digest").rect();
    let before = harness.query_all_by_label("send-digest").count();
    rest_at(&mut harness, pos2(row.max.x - 6.0, (row.min.y + row.max.y) / 2.0));
    assert_eq!(harness.query_all_by_label("send-digest").count(), before);
}
