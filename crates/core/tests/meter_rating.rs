//! A meter's tone against its bounds, and a rating chosen with a press and the arrows: pressing
//! the count given takes it back to none, the arrows wrap as a radio group's do, and a rating
//! turned off takes no press.

use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, MeterOptimum, MeterTone, Rating, install, meter_tone};

#[test]
fn a_meter_takes_its_tone_from_its_bounds() {
    use MeterOptimum::{High, Low};
    assert_eq!(meter_tone(42.0, None, None, Low), MeterTone::None);
    assert_eq!(meter_tone(46.0, Some(70.0), Some(90.0), Low), MeterTone::Good);
    assert_eq!(meter_tone(82.0, Some(70.0), Some(90.0), Low), MeterTone::Warning);
    assert_eq!(meter_tone(96.0, Some(70.0), Some(90.0), Low), MeterTone::Critical);
    // a battery: the full end is the good one
    assert_eq!(meter_tone(88.0, Some(20.0), Some(50.0), High), MeterTone::Good);
    assert_eq!(meter_tone(34.0, Some(20.0), Some(50.0), High), MeterTone::Warning);
    assert_eq!(meter_tone(12.0, Some(20.0), Some(50.0), High), MeterTone::Critical);
    // one bound alone stands for both
    assert_eq!(meter_tone(80.0, Some(70.0), None, Low), MeterTone::Critical);
}

struct Chosen {
    stars: u32,
    disabled: bool,
}

fn rating(stars: u32, disabled: bool) -> Harness<'static, Chosen> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([200.0, 40.0]).build_ui_state(
        move |ui, chosen: &mut Chosen| {
            install(ui.ctx(), &appearance);
            Rating::new("How was the export")
                .disabled(chosen.disabled)
                .show(ui, &mut chosen.stars);
        },
        Chosen { stars, disabled },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn a_press_gives_that_many_stars_and_again_none() {
    let mut harness = rating(3, false);
    harness.get_by_role_and_label(Role::RadioButton, "4 of 5 stars").click();
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 4);
    harness.get_by_role_and_label(Role::RadioButton, "4 of 5 stars").click();
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 0);
    harness.get_by_role_and_label(Role::RadioButton, "1 of 5 stars").click();
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 1);
}

#[test]
fn the_arrows_give_one_more_or_one_fewer() {
    let mut harness = rating(4, false);
    harness.get_by_role_and_label(Role::RadioButton, "4 of 5 stars").focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 5);
    // past the last, round to the first, as a radio group moves
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 1);
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 5);
    // the focused star, ringed
    let node = harness.get_by_role_and_label(Role::RadioButton, "5 of 5 stars");
    assert!(node.accesskit_node().is_focused());
    harness.snapshot("rating_focus");
}

#[test]
fn a_rating_turned_off_takes_no_press() {
    let mut harness = rating(2, true);
    harness.get_by_role_and_label(Role::RadioButton, "4 of 5 stars").click();
    harness.run_steps(2);
    assert_eq!(harness.state().stars, 2);
}

/// The star's word plurals on the total, as the contract's `rating.star`: `1 of 5 stars`, and
/// `1 of 1 star` only in a rating of one star.
#[test]
fn a_stars_word_plurals_on_the_total() {
    let mut harness = Harness::builder().with_size([200.0, 40.0]).build_ui_state(
        |ui, stars: &mut u32| {
            install(ui.ctx(), &Appearance::default());
            Rating::new("Keep it").max(1).show(ui, stars);
        },
        0,
    );
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::RadioButton, "1 of 1 star");
}
