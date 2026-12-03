//! A line badge says its code then the line's name to a screen reader, as the web's `aria-label`,
//! and its code alone without one.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{ChipHue, LineBadge, install};

#[test]
fn a_line_badge_says_its_code_and_its_name() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(LineBadge::new("H1").hue(ChipHue::Blue).name("Harbor – Larkspur"));
        ui.add(LineBadge::new("N9"));
    });
    assert!(harness.query_by_label("H1 Harbor – Larkspur").is_some());
    assert!(harness.query_by_label("N9").is_some());
}
