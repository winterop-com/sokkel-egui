//! A section is a region labelled by its heading, boxed or flat: a screen reader hears the region
//! named by the title, the title a heading at level 2, and the section's controls inside the region;
//! `heading_id` names the heading for something else to point at.

use egui::{Id, accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, Button, Section, install};

fn sections() -> Harness<'static> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(640.0, 480.0)).build_ui(move |ui| {
        install(ui.ctx(), &appearance);
        Section::new("Recent runs").meta("4").show(ui, |ui| {
            ui.add(Button::new("Rerun nightly-export"));
        });
        ui.add_space(16.0);
        Section::new("Schedule")
            .flat(true)
            .heading_id(Id::unique("schedule-heading"))
            .show(ui, |ui| {
                ui.add(Button::new("Change the schedule"));
            });
    });
    harness.run_steps(2);
    harness
}

/// The nodes `node` is labelled by.
fn labels(node: &egui_kittest::Node<'_>) -> Vec<egui::accesskit::NodeId> {
    node.accesskit_node().labelled_by().map(|by| by.locate().0).collect()
}

#[test]
fn a_boxed_section_is_a_region_labelled_by_its_heading() {
    let harness = sections();
    let region = harness.get_by_role_and_label(Role::Region, "Recent runs");
    let heading = harness.get_by_role_and_label(Role::Heading, "Recent runs");
    assert_eq!(heading.accesskit_node().level(), Some(2));
    assert_eq!(labels(&region), vec![heading.accesskit_node().locate().0]);
    // the section's controls are the region's
    region.get_by_label("Rerun nightly-export");
}

#[test]
fn a_flat_section_is_labelled_by_the_heading_its_heading_id_names() {
    let harness = sections();
    let region = harness.get_by_role_and_label(Role::Region, "Schedule");
    let heading = harness.get_by_role_and_label(Role::Heading, "Schedule");
    assert_eq!(
        heading.accesskit_node().locate().0,
        Id::unique("schedule-heading").accesskit_id()
    );
    assert_eq!(labels(&region), vec![heading.accesskit_node().locate().0]);
    region.get_by_label("Change the schedule");
}
