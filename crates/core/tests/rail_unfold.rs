//! A rail's parents unfold as the active entry reaches them: one that holds it, or is it, starts
//! unfolded; one it moves to or into later unfolds, even after the reader folded it; the others
//! stay as the reader left them.

use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Icon, Rail, RailEntry, RailGroup, install};

fn groups() -> Vec<RailGroup> {
    vec![RailGroup::new(
        None,
        [
            RailEntry::new("runs", "Runs", Icon::Play),
            RailEntry::new("projects", "Projects", Icon::Folder).entries([
                RailEntry::new("harbor", "harbor", Icon::Folder),
                RailEntry::new("juniper", "juniper", Icon::Folder),
            ]),
            RailEntry::new("people", "People", Icon::Users).entries([RailEntry::new("ada", "ada", Icon::User)]),
        ],
    )]
}

fn rail(active: &str) -> Harness<'static, String> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(240.0, 320.0)).build_ui_state(
        move |ui, active: &mut String| {
            install(ui.ctx(), &appearance);
            let groups = groups();
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(Rail::width(false), 320.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, active));
            });
        },
        active.to_owned(),
    );
    harness.run_steps(3);
    harness
}

fn shows(harness: &Harness<'static, String>, label: &str) -> bool {
    harness.query_by_label(label).is_some()
}

/// Folds or unfolds a parent by its chevron, the second of the parent's name.
fn fold(harness: &mut Harness<'static, String>, parent: &str) {
    let chevron = harness.query_all_by_label(parent).nth(1).expect("the parent's chevron");
    chevron.click();
    harness.run_steps(3);
}

#[test]
fn a_parent_the_active_entry_reaches_unfolds() {
    let mut harness = rail("runs");
    assert!(!shows(&harness, "harbor"), "folded while the active entry is elsewhere");

    // the route moves into the projects: they unfold
    *harness.state_mut() = "juniper".to_owned();
    harness.run_steps(3);
    assert!(shows(&harness, "harbor"));

    // folded by the reader, then the route moves to another of its entries: unfolded again
    fold(&mut harness, "Projects");
    assert!(!shows(&harness, "harbor"));
    *harness.state_mut() = "harbor".to_owned();
    harness.run_steps(3);
    assert!(shows(&harness, "harbor"));

    // the route leaving does not fold it, and People, never reached, stays folded
    *harness.state_mut() = "runs".to_owned();
    harness.run_steps(3);
    assert!(shows(&harness, "harbor"));
    assert!(!shows(&harness, "ada"));
}

#[test]
fn a_parent_that_is_the_active_entry_starts_unfolded() {
    let harness = rail("people");
    assert!(shows(&harness, "ada"));
    assert!(!shows(&harness, "harbor"));
}
