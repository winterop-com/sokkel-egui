//! A date field reads a day in its format and writes it again once left, says a day past its
//! bounds with an action that puts the bound in, and its calendar is reached with the keys; a time
//! field reads `930` and a period word; an instant is read as its day in a zone; a period picker
//! says what is wrong with a typed id.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use sokkel_egui::periods::PeriodType;
use sokkel_egui::{DateField, Day, PeriodPicker, TimeField, Zone, install};

fn today() -> Day {
    Day::from_ymd(2026, 11, 9)
}

fn date_field(format: &'static str, min: Option<Day>) -> Harness<'static, Option<Day>> {
    Harness::builder().with_size([420.0, 480.0]).build_ui_state(
        move |ui, day: &mut Option<Day>| {
            install(ui.ctx(), &Default::default());
            DateField::new("first-run", "First run", day, today())
                .format(format)
                .min(min)
                .show(ui);
        },
        None,
    )
}

fn type_into(harness: &mut Harness<'_, impl Sized>, label: &str, text: &str) {
    harness.get_by_role_and_label(Role::TextInput, label).click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.get_by_role_and_label(Role::TextInput, label).type_text(text);
    harness.run_steps(2);
}

#[test]
fn a_day_is_read_in_the_fields_format() {
    let mut harness = date_field("DD.MM.YYYY", None);
    harness.run_steps(2);
    type_into(&mut harness, "First run", "9/11/2026");
    assert_eq!(*harness.state(), Some(Day::from_ymd(2026, 11, 9)));
    type_into(&mut harness, "First run", "31.11.2026");
    assert_eq!(
        *harness.state(),
        Some(Day::from_ymd(2026, 11, 9)),
        "text that is not a day keeps the day as it was"
    );
    assert!(
        harness.query_by_label_contains("Error: Enter a date").is_none(),
        "said only once the field is left"
    );
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("Error: Enter a date").is_some());
}

#[test]
fn a_day_before_the_first_is_kept_and_its_bound_put_in() {
    let mut harness = date_field("YYYY-MM-DD", Some(today()));
    harness.run_steps(2);
    type_into(&mut harness, "First run", "2026-11-02");
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert_eq!(*harness.state(), Some(Day::from_ymd(2026, 11, 2)), "kept, and said");
    harness.get_by_label("Error: Enter 2026-11-09 or later").click();
    harness.run_steps(3);
    harness.get_by_label("Use 2026-11-09").click();
    harness.run_steps(3);
    assert_eq!(*harness.state(), Some(today()));
}

#[test]
fn the_calendars_days_are_reached_with_the_keys() {
    let mut harness = date_field("YYYY-MM-DD", None);
    harness.state_mut().replace(Day::from_ymd(2026, 11, 12));
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::TextInput, "First run").click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(1);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(
        *harness.state(),
        Some(Day::from_ymd(2026, 11, 20)),
        "a day on, then a week on"
    );
}

#[test]
fn an_instant_is_its_day_in_the_zone() {
    let mut harness = Harness::builder().with_size([420.0, 300.0]).build_ui_state(
        |ui, at: &mut Option<String>| {
            install(ui.ctx(), &Default::default());
            DateField::instant("opens", "Opens", at, today(), Zone::fixed("Europe/Oslo", 60)).show(ui);
        },
        Some("2026-11-08T23:00:00Z".to_owned()),
    );
    harness.run_steps(2);
    assert!(
        harness.query_all_by_value("2026-11-09").next().is_some(),
        "the instant shown as its day in Oslo"
    );
    type_into(&mut harness, "Opens", "2026-11-10");
    assert_eq!(harness.state().as_deref(), Some("2026-11-09T23:00:00Z"));
}

#[test]
fn a_time_reads_as_it_is_typed_and_is_written_once_left() {
    let mut harness = Harness::builder().with_size([420.0, 300.0]).build_ui_state(
        |ui, at: &mut Option<String>| {
            install(ui.ctx(), &Default::default());
            TimeField::new("runs-at", "Runs at", at).twelve_hour(true).show(ui);
        },
        None,
    );
    harness.run_steps(2);
    type_into(&mut harness, "Runs at", "930");
    assert_eq!(harness.state().as_deref(), Some("09:30"));
    type_into(&mut harness, "Runs at", "9.30 pm");
    assert_eq!(harness.state().as_deref(), Some("21:30"));
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert!(
        harness.query_all_by_value("9:30 PM").next().is_some(),
        "written on the field's clock once left"
    );
}

#[test]
fn a_typed_period_of_another_type_is_said() {
    let mut harness = Harness::builder().with_size([420.0, 300.0]).build_ui_state(
        |ui, state: &mut (Option<String>, Option<String>)| {
            install(ui.ctx(), &Default::default());
            state.1 =
                PeriodPicker::new("period", PeriodType::Monthly, &mut state.0, Day::from_ymd(2026, 11, 8)).show(ui);
        },
        (Some("2026Q4".to_owned()), None),
    );
    harness.run_steps(2);
    assert_eq!(
        harness.state().1.as_deref(),
        Some("2026Q4 is a quarterly period; this one is monthly, such as 202611.")
    );
    assert!(
        harness
            .query_by_label_contains("Error: 2026Q4 is a quarterly period")
            .is_some(),
        "said by the issue mark at the input's end"
    );
}
