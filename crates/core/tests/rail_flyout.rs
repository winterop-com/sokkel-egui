//! A collapsed rail's parent opens its entries in a flyout beside it: chosen there, an entry
//! becomes the place and the flyout closes; Escape closes it too. An entry with something new and
//! no count wears an unread dot, named for a screen reader.

use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Icon, Rail, RailEntry, RailGroup, install};

fn groups() -> Vec<RailGroup> {
    vec![RailGroup::new(
        None,
        [
            RailEntry::new("runs", "Runs", Icon::Play).unread(true),
            RailEntry::new("projects", "Projects", Icon::Folder).entries([
                RailEntry::new("harbor", "harbor", Icon::Folder),
                RailEntry::new("juniper", "juniper", Icon::Folder).unread(true),
            ]),
        ],
    )]
}

fn rail(collapsed: bool) -> Harness<'static, String> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(400.0, 320.0)).build_ui_state(
        move |ui, active: &mut String| {
            install(ui.ctx(), &appearance);
            let groups = groups();
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(Rail::width(collapsed), 320.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, active).collapsed(collapsed));
            });
        },
        "runs".to_owned(),
    );
    harness.run_steps(3);
    harness
}

#[test]
fn a_collapsed_parent_opens_a_flyout_and_an_entry_chosen_there_closes_it() {
    let mut harness = rail(true);
    assert!(harness.query_by_label("harbor").is_none());
    harness.get_by_label("Projects").click();
    harness.run_steps(3);
    harness.get_by_label("juniper").click();
    harness.run_steps(3);
    assert_eq!(harness.state(), "juniper");
    assert!(
        harness.query_by_label("harbor").is_none(),
        "closed once an entry is chosen"
    );
}

#[test]
fn escape_closes_the_flyout() {
    let mut harness = rail(true);
    harness.get_by_label("Projects").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("harbor").is_some());
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("harbor").is_none());
    assert_eq!(harness.state(), "runs");
}

#[test]
fn an_entry_with_something_new_wears_an_unread_dot() {
    for collapsed in [false, true] {
        let harness = rail(collapsed);
        assert!(harness.query_by_label("Unread").is_some(), "collapsed: {collapsed}");
    }
}

#[test]
fn a_strip_is_laid_out_72_wide_and_its_parent_opens_a_flyout() {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(400.0, 480.0)).build_ui_state(
        move |ui, active: &mut String| {
            install(ui.ctx(), &appearance);
            let groups = groups();
            let width = Rail::width_in(ui.ctx(), false);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 480.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, active).strip(true));
            });
        },
        "runs".to_owned(),
    );
    harness.run_steps(3);
    assert_eq!(Rail::width_in(&harness.ctx, false), 72.0);
    harness.get_by_label("Projects").click();
    harness.run_steps(3);
    harness.get_by_label("harbor").click();
    harness.run_steps(3);
    assert_eq!(harness.state(), "harbor");
}
