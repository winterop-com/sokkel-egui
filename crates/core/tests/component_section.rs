//! A component section's chevron turns from right to down over motion-fast as the body opens,
//! rather than swapping one icon for the other.

use egui::vec2;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{ComponentSection, Icon, install};

#[test]
fn the_chevron_turns_as_the_body_opens() {
    let mut harness = Harness::builder()
        .with_size([240.0, 80.0])
        // frames 30 ms apart, so motion-fast's 100 ms is caught partway
        .with_step_dt(0.03)
        .build_ui(|ui| {
            install(ui.ctx(), &Default::default());
            ui.allocate_ui(vec2(220.0, 60.0), |ui| {
                ComponentSection::new("beam", "Beam light")
                    .icon(Icon::Lightbulb)
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label("Range");
                    });
            });
        });
    harness.run_steps(3);
    harness.snapshot("component_section_folded");
    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Beam light")
        .click();
    harness.hover_at(egui::pos2(230.0, 75.0));
    harness.step();
    harness.step();
    harness.snapshot("component_section_turning");
}
