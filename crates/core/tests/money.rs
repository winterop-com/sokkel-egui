//! Sums of money: a sum with the one it replaces is said in one phrase, a money field takes whole
//! minor units and refuses a sum finer than one, saying a bound in its currency, a money choice
//! field opens its typed field with Other, and line items name each line with its sum.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Catalog, LineItem, LineItems, Money, MoneyChoiceField, MoneyField, install, install_locale};

#[test]
fn a_sum_with_the_one_it_replaces_is_said_in_one_phrase() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(Money::new(7_200, "USD").was(9_000));
        ui.add(Money::new(-1_500, "USD"));
    });
    assert!(harness.query_by_label("Was $90.00, now $72.00").is_some());
    assert!(harness.query_by_label("\u{2212}$15.00").is_some());
}

#[test]
fn a_sum_takes_the_apps_locale_and_catalog() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        install_locale(ui.ctx(), "nb-NO");
        Catalog::new([("money.was", "Var {was}, nå {now}")]).install(ui.ctx());
        ui.add(Money::new(7_200, "NOK").was(9_000));
    });
    assert!(harness.query_by_label("Var 90,00\u{a0}kr, nå 72,00\u{a0}kr").is_some());
}

fn field() -> Harness<'static, Option<i64>> {
    Harness::builder().with_size([420.0, 300.0]).build_ui_state(
        |ui, budget: &mut Option<i64>| {
            install(ui.ctx(), &Default::default());
            ui.add(
                MoneyField::new("budget", "Monthly budget", budget, "USD")
                    .min(0)
                    .max(50_000),
            );
        },
        Some(25_000),
    )
}

fn type_in(harness: &mut Harness<'static, Option<i64>>, text: &str) {
    harness.get_by_role_and_label(Role::TextInput, "Monthly budget").click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness
        .get_by_role_and_label(Role::TextInput, "Monthly budget")
        .type_text(text);
    harness.run_steps(2);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
}

#[test]
fn a_money_field_holds_whole_minor_units() {
    let mut harness = field();
    harness.run_steps(3);
    type_in(&mut harness, "1,250.5");
    assert_eq!(
        *harness.state(),
        Some(25_000),
        "a sum over the bound is kept, not taken"
    );
    assert!(harness.query_by_label("Error: Enter $500.00 or less").is_some());
    type_in(&mut harness, "72.5");
    assert_eq!(*harness.state(), Some(7_250));
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Monthly budget")
            .is_some_and(|node| node.value().as_deref() == Some("72.50")),
        "the sum is written again with the currency's decimals"
    );
}

#[test]
fn a_sum_finer_than_one_minor_unit_is_refused() {
    let mut harness = field();
    harness.run_steps(3);
    type_in(&mut harness, "72.505");
    assert_eq!(*harness.state(), Some(25_000));
    assert!(harness.query_by_label("Error: Enter at most 2 decimals").is_some());
}

#[test]
fn other_opens_the_typed_field_with_the_focus_in_it() {
    let mut harness = Harness::builder().with_size([480.0, 320.0]).build_ui_state(
        |ui, budget: &mut Option<i64>| {
            install(ui.ctx(), &Default::default());
            ui.add(
                MoneyChoiceField::new("budget", "Monthly budget", budget, [5_000, 10_000, 25_000], "USD").min(1_000),
            );
        },
        None,
    );
    harness.run_steps(3);
    assert!(
        harness.query_by_label("Other amount").is_none(),
        "nothing is chosen until a press"
    );
    harness.get_by_label("$100").click();
    harness.run_steps(2);
    assert_eq!(*harness.state(), Some(10_000));
    harness.get_by_label("Other").click();
    harness.run_steps(3);
    let typed = harness.get_by_role_and_label(Role::TextInput, "Other amount");
    assert!(typed.is_focused(), "the typed field takes the focus");
    assert_eq!(typed.value().as_deref(), Some("100.00"));
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness
        .get_by_role_and_label(Role::TextInput, "Other amount")
        .type_text("1000");
    harness.run_steps(2);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert_eq!(*harness.state(), Some(100_000));
}

#[test]
fn a_value_none_of_the_sums_offered_opens_other() {
    let harness = Harness::builder().with_size([480.0, 320.0]).build_ui_state(
        |ui, budget: &mut Option<i64>| {
            install(ui.ctx(), &Default::default());
            ui.add(MoneyChoiceField::new(
                "budget",
                "Monthly budget",
                budget,
                [5_000, 10_000, 25_000],
                "USD",
            ));
        },
        Some(7_250),
    );
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Other amount")
            .is_some_and(|node| node.value().as_deref() == Some("72.50"))
    );
}

#[test]
fn line_items_name_each_line_with_its_sum_and_the_total() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(
            LineItems::new(
                [
                    LineItem::new("Worker hours", 5_040).detail("42 hours at $1.20"),
                    LineItem::new("Credit", -1_000),
                ],
                "USD",
            )
            .label("November 2026"),
        );
    });
    assert!(harness.query_by_role_and_label(Role::List, "November 2026").is_some());
    assert!(
        harness
            .query_by_label("Worker hours 42 hours at $1.20: $50.40")
            .is_some()
    );
    assert!(harness.query_by_label("Credit: \u{2212}$10.00").is_some());
    assert!(harness.query_by_label("Total: $40.40").is_some());
}
