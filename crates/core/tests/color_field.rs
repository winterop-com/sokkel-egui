//! A color field: a color typed reads as `#rrggbb`, text that is not one keeps the value and says
//! so once the field is left, the swatch opens the picker whose swatches and area pick a color,
//! and an optional field empties with its clear button.

use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, ColorField, ColorSwatch, install};

fn swatches() -> Vec<ColorSwatch> {
    [
        ("#006aa0", "Harbor blue"),
        ("#0e8a5f", "Juniper green"),
        ("#c0841a", "Larkspur amber"),
        ("#c92f33", "Signal red"),
        ("#7a4fc4", "Dusk violet"),
        ("#2a9bb0", "Tide teal"),
        ("#585e66", "Slate"),
        ("#0e1217", "Ink"),
    ]
    .into_iter()
    .map(|(value, name)| ColorSwatch::new(value, name))
    .collect()
}

fn field(value: Option<&str>, open: bool) -> Harness<'static, Option<String>> {
    let appearance = Appearance::default();
    let swatches = swatches();
    let mut harness = Harness::builder().with_size([360.0, 420.0]).build_ui_state(
        move |ui, value: &mut Option<String>| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(12).show(ui, |ui| {
                ColorField::new("accent", "Accent", value)
                    .swatches(&swatches)
                    .default_open(open)
                    .show(ui);
                // something else to move the focus to
                ui.add_space(240.0);
                let _ = ui.button("Save");
            });
        },
        value.map(str::to_owned),
    );
    harness.run_steps(3);
    harness
}

fn input<'h>(harness: &'h Harness<'_, Option<String>>) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::TextInput, "Accent")
}

#[test]
fn a_color_typed_reads_as_six_digits() {
    let mut harness = field(None, false);
    input(&harness).focus();
    harness.run_steps(1);
    harness.event(egui::Event::Text("rgb(0, 106, 160)".into()));
    harness.run_steps(2);
    assert_eq!(harness.state().as_deref(), Some("#006aa0"));
    harness.get_by_label("Save").focus();
    harness.run_steps(2);
    assert_eq!(input(&harness).accesskit_node().value().as_deref(), Some("#006aa0"));
}

#[test]
fn text_that_is_not_a_color_keeps_the_value_and_says_so() {
    let mut harness = field(Some("#006aa0"), false);
    input(&harness).focus();
    harness.run_steps(1);
    // text after the color that makes it no color at all
    harness.key_press(egui::Key::End);
    harness.event(egui::Event::Text(" teal".into()));
    harness.run_steps(2);
    assert_eq!(harness.state().as_deref(), Some("#006aa0"));
    harness.get_by_label("Save").focus();
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("Enter a color").is_some());
}

#[test]
fn a_swatch_and_the_area_pick_a_color() {
    let mut harness = field(Some("#006aa0"), true);
    harness.snapshot("color_field_open");
    harness.get_by_role_and_label(Role::Button, "Signal red").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_deref(), Some("#c92f33"));
    // the area's arrows: a tenth less brightness with Shift
    harness
        .get_by_role_and_label(Role::Slider, "Saturation and brightness")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    harness.run_steps(2);
    let now = harness.state().clone().expect("a color");
    let hsv = sokkel_egui::to_hsv(&now);
    let red = sokkel_egui::to_hsv("#c92f33");
    assert!((hsv.v - (red.v - 0.1)).abs() < 0.01, "{now}: {hsv:?} against {red:?}");
}

#[test]
fn the_clear_button_empties_an_optional_field() {
    let mut harness = field(Some("#006aa0"), false);
    harness.get_by_role_and_label(Role::Button, "Clear").click();
    harness.run_steps(2);
    assert_eq!(harness.state(), &None);
}
