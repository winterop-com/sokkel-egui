//! The palette's fuzzy order, as sokkel-ui #936 settled it: the rows best first in each group, and
//! the groups best first by their best row, ties in the order given.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{CommandGroup, CommandPalette, MenuItem, install};

struct Held {
    groups: Vec<CommandGroup>,
    query: String,
    highlight: usize,
}

fn harness(query: &str) -> Harness<'static, Held> {
    let held = Held {
        groups: vec![
            CommandGroup::new("Go to", [MenuItem::action("Nothing ignored"), MenuItem::action("Runs")]),
            CommandGroup::new(
                "Jobs",
                [MenuItem::action("Nightly export"), MenuItem::action("Sync inventory")],
            ),
        ],
        query: query.into(),
        highlight: 0,
    };
    let mut harness = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
        |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            CommandPalette::new("palette", &held.groups, &mut held.query, &mut held.highlight).show(ui.ctx());
        },
        held,
    );
    harness.run_steps(3);
    harness
}

fn top(harness: &Harness<'static, Held>, label: &str) -> f32 {
    harness.get_by_label(label).rect().top()
}

#[test]
fn a_group_with_the_better_row_comes_first() {
    let harness = harness("nig");
    assert!(top(&harness, "Nightly export") < top(&harness, "Nothing ignored"));
    assert!(harness.query_by_label("Runs").is_none());
}

#[test]
fn with_nothing_typed_the_groups_keep_their_order() {
    let harness = harness("");
    assert!(top(&harness, "Nothing ignored") < top(&harness, "Nightly export"));
}

#[test]
fn a_command_is_found_by_its_code() {
    let groups = vec![CommandGroup::new(
        "Jobs",
        [
            MenuItem::action("Nightly export").hint("harbor").code("nightly-export"),
            MenuItem::action("Morning digest").hint("larkspur").code("send-digest"),
        ],
    )];
    let mut query = "send-digest".to_owned();
    let mut highlight = 0;
    let mut harness = Harness::builder().with_size([800.0, 600.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        CommandPalette::new("palette", &groups, &mut query, &mut highlight)
            .filter(sokkel_egui::PaletteFilter::Terms)
            .show(ui.ctx());
    });
    harness.run_steps(3);
    assert!(harness.query_by_label("Morning digest").is_some());
    assert!(harness.query_by_label("Nightly export").is_none());
}
