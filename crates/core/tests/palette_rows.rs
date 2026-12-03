//! The palette's rows as the web's: a disabled command passed over by the arrows and never run, its
//! reason said in the hint's place.

use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{CommandGroup, CommandPalette, MenuItem, PaletteOutcome, install};

struct Held {
    groups: Vec<CommandGroup>,
    query: String,
    highlight: usize,
    outcome: PaletteOutcome,
}

fn harness() -> Harness<'static, Held> {
    let held = Held {
        groups: vec![CommandGroup::new(
            "Runs",
            [
                MenuItem::action("Run 4812"),
                MenuItem::action("Run 4811").disabled_because("Still running"),
                MenuItem::action("Run 4810"),
            ],
        )],
        query: String::new(),
        highlight: 0,
        outcome: PaletteOutcome::default(),
    };
    let mut harness = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
        |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            let outcome =
                CommandPalette::new("palette", &held.groups, &mut held.query, &mut held.highlight).show(ui.ctx());
            if outcome.run.is_some() {
                held.outcome = outcome;
            }
        },
        held,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn the_arrows_pass_over_a_disabled_command() {
    let mut harness = harness();
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(2);
    assert_eq!(harness.state().highlight, 2);
    harness.key_press(egui::Key::ArrowUp);
    harness.run_steps(2);
    assert_eq!(harness.state().highlight, 0);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().outcome.run, Some((0, 0)));
}

#[test]
fn a_disabled_command_is_never_run() {
    let mut harness = harness();
    harness.get_by_label("Run 4811").click();
    harness.run_steps(2);
    assert_eq!(harness.state().outcome.run, None);
    let row = harness.get_by_label("Run 4811");
    assert!(row.accesskit_node().is_disabled());
}
