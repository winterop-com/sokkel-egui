//! A stat tile with an address or a press is one control named by its title and value, its menu a
//! button of its own after it, and its words come from the catalog.

use egui::accesskit::Role;
use egui::{Key, OutputCommand};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Catalog, MenuItem, StatPanel, StatWords, install};

#[test]
fn a_linked_tile_is_one_link_that_enter_follows() {
    let mut harness = Harness::builder().with_size([320.0, 160.0]).build_ui_state(
        |ui, opened: &mut Vec<String>| {
            install(ui.ctx(), &Default::default());
            StatPanel::new("Failed now", Some(2.0)).href("#failed-runs").show(ui);
            ui.ctx().output(|o| {
                for command in &o.commands {
                    if let OutputCommand::OpenUrl(url) = command {
                        opened.push(url.url.clone());
                    }
                }
            });
        },
        Vec::new(),
    );
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Link, "Failed now: 2")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state(), &vec!["#failed-runs".to_owned()]);
}

#[derive(Default)]
struct Pressed {
    selected: bool,
    chosen: Option<usize>,
}

#[test]
fn a_pressed_tile_answers_and_its_menu_opens_with_arrow_down() {
    let items = [MenuItem::action("View"), MenuItem::action("Inspect")];
    let mut harness = Harness::builder().with_size([320.0, 240.0]).build_ui_state(
        move |ui, pressed: &mut Pressed| {
            install(ui.ctx(), &Default::default());
            StatPanel::new("Runs today", Some(3526.0))
                .selected(&mut pressed.selected)
                .menu(&items, &mut pressed.chosen)
                .show(ui);
        },
        Pressed::default(),
    );
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "Runs today: 3,526").click();
    harness.run_steps(2);
    assert!(harness.state().selected, "a press on the tile answers it");
    // Tab reaches the cover, then the menu's button
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Panel actions")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.get_by_label("Inspect").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, Some(1));
}

#[test]
fn the_words_come_from_the_catalog() {
    let ctx = egui::Context::default();
    Catalog::new([("statPanel.target", "Mål"), ("statPanel.menu", "Panelhandlinger")]).install(&ctx);
    let words = StatWords::from_catalog(&ctx);
    assert_eq!(words.target, "Mål");
    assert_eq!(words.menu, "Panelhandlinger");
    assert_eq!(words.no_data, "No data");
}
