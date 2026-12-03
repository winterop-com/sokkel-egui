//! The palette's rows as the web's: a disabled command passed over by the arrows and never run, its
//! reason said in the hint's place.

use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{CommandGroup, CommandPalette, MenuItem, PaletteFoot, PaletteOutcome, install};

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

struct Chrome {
    groups: Vec<CommandGroup>,
    query: String,
    highlight: usize,
    refusal: Option<String>,
}

fn chrome(groups: Vec<CommandGroup>, refusal: Option<String>) -> Harness<'static, Chrome> {
    let held = Chrome {
        groups,
        query: String::new(),
        highlight: 0,
        refusal,
    };
    let mut harness = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
        |ui, held: &mut Chrome| {
            install(ui.ctx(), &Default::default());
            CommandPalette::new("palette", &held.groups, &mut held.query, &mut held.highlight)
                .refusal(&mut held.refusal)
                .foot(PaletteFoot::new().name("Tidevann"))
                .show(ui.ctx());
        },
        held,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn groups_go_by_rank_and_one_title_is_one_group() {
    let harness = chrome(
        vec![
            CommandGroup::new("Theme", [MenuItem::action("Paper")]).rank(1),
            CommandGroup::new("Go to", [MenuItem::action("Runs").id("runs")]),
            CommandGroup::new("Run", [MenuItem::action("Rerun")]).rank(-1),
            CommandGroup::new(
                "Go to",
                [MenuItem::action("Runs again").id("runs"), MenuItem::action("Jobs")],
            ),
        ],
        None,
    );
    let top = |label: &str| harness.get_by_label(label).rect().top();
    assert!(top("Rerun") < top("Runs"));
    assert!(top("Runs") < top("Jobs"));
    assert!(top("Jobs") < top("Paper"));
    // a command's id is listed once, the first one kept
    assert!(harness.query_by_label("Runs again").is_none());
}

#[test]
fn typing_clears_a_refusal() {
    let mut harness = chrome(
        vec![
            CommandGroup::new("Actions", [MenuItem::action("Rerun nightly-export")]).verb("Run"),
            CommandGroup::new("Pages", [MenuItem::action("Jobs")]),
        ],
        Some("Only an owner can rerun it.".into()),
    );
    assert!(harness.query_by_label("Only an owner can rerun it.").is_some());
    harness.get_by_label("Search or run a command").type_text("jo");
    harness.run_steps(3);
    assert_eq!(harness.state().refusal, None);
}

#[test]
fn on_a_phone_the_search_and_rows_are_a_finger_tall_and_a_summary_folds() {
    let held = Held {
        groups: vec![CommandGroup::new(
            "Jobs",
            [
                MenuItem::action("nightly-export")
                    .mono(true)
                    .icon(sokkel_egui::Icon::Workflow)
                    .meta("4m 12s · 02:00"),
                MenuItem::action("import-orders")
                    .mono(true)
                    .icon(sokkel_egui::Icon::Workflow)
                    .meta("no upload step")
                    .meta_tone(sokkel_egui::PaletteTone::Critical),
            ],
        )],
        query: String::new(),
        highlight: 0,
        outcome: PaletteOutcome::default(),
    };
    let mut harness = Harness::builder().with_size([390.0, 600.0]).build_ui_state(
        |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            CommandPalette::new("palette", &held.groups, &mut held.query, &mut held.highlight).show(ui.ctx());
        },
        held,
    );
    harness.run_steps(3);
    harness.snapshot("palette_phone");
}
