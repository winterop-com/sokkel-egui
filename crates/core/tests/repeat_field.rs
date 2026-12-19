//! The repeat field: the rule said in English as the spec's samples say it, the days a rule falls
//! on, the choice of ready rules named from the first day, Custom's every and period and weekday
//! toggles (the last one pressed staying pressed), how it ends, the stepper kept to its bounds,
//! the weekdays from the week's first, the line under it, and disabled.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    Day, RepeatField, RepeatFieldWords, RepeatFrequency, RepeatRule, WeekStart, describe_repeat, install, ordinal,
    repeat_days, repeat_line,
};

fn day(text: &str) -> Day {
    Day::parse(text).expect("a day")
}

/// Thursday, December 3, 2026, the event's first day.
fn first() -> Day {
    day("2026-12-03")
}

struct Setup {
    week_start: WeekStart,
    disabled: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            week_start: WeekStart::Monday,
            disabled: false,
        }
    }
}

fn harness(start: Option<RepeatRule>, setup: Setup) -> Harness<'static, Option<RepeatRule>> {
    let mut harness = Harness::builder().with_size([480.0, 520.0]).build_ui_state(
        move |ui, rule: &mut Option<RepeatRule>| {
            install(ui.ctx(), &Default::default());
            RepeatField::new("repeat", rule, first())
                .today(day("2026-12-01"))
                .week_start(setup.week_start)
                .disabled(setup.disabled)
                .show(ui);
        },
        start,
    );
    harness.run_steps(3);
    harness
}

fn custom() -> RepeatRule {
    RepeatRule::new(RepeatFrequency::Weekly)
        .interval(2)
        .weekdays([1, 4])
        .count(10)
}

#[test]
fn the_rule_is_said_as_the_spec_samples_say_it() {
    let words = RepeatFieldWords::default();
    assert_eq!((words.weekly)(first()), "Every week on Thursday");
    assert_eq!((words.monthly)(3), "Every month on the 3rd");
    assert_eq!((words.monthly)(21), "Every month on the 21st");
    assert_eq!((words.yearly)(first()), "Every year on December 3");
    assert_eq!((words.days)(1), "day");
    assert_eq!((words.weeks)(2), "weeks");
    assert_eq!((words.weekday)(1), "Mo");
    assert_eq!((words.weekday_name)(1), "Monday");
    assert_eq!(
        (words.describe)(&custom(), first()),
        "Every 2 weeks on Monday and Thursday"
    );
    assert_eq!((words.ends_count)(1), "once");
    assert_eq!((words.ends_count)(10), "10 times");
    assert_eq!((words.ends_until)("March 3, 2027"), "until March 3, 2027");
    assert_eq!((words.last_day)(day("2027-03-03")), "March 3, 2027");
    assert_eq!((words.with_end)("Every day", "10 times"), "Every day, 10 times");
    assert_eq!(
        describe_repeat(&custom(), first(), WeekStart::Monday),
        "Every 2 weeks on Monday and Thursday, 10 times"
    );
    let until = RepeatRule::new(RepeatFrequency::Monthly).until(day("2027-03-03"));
    assert_eq!(
        describe_repeat(&until, first(), WeekStart::Monday),
        "Every month on the 3rd, until March 3, 2027"
    );
    let working = RepeatRule::new(RepeatFrequency::Weekly).weekdays([1, 2, 3, 4, 5]);
    assert_eq!(repeat_line(&working, first(), WeekStart::Monday), "Every weekday");
    let three = RepeatRule::new(RepeatFrequency::Weekly).weekdays([5, 1, 3]);
    assert_eq!(
        repeat_line(&three, first(), WeekStart::Monday),
        "Every week on Monday, Wednesday, and Friday"
    );
}

#[test]
fn ordinals_are_english() {
    let said: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 31]
        .into_iter()
        .map(ordinal)
        .collect();
    assert_eq!(
        said,
        [
            "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd", "31st"
        ]
    );
}

#[test]
fn a_rule_falls_on_its_days() {
    let to = day("2028-01-01");
    let days = repeat_days(Some(&custom()), first(), first(), to, WeekStart::Monday);
    let said: Vec<String> = days.iter().map(ToString::to_string).collect();
    assert_eq!(
        said[..4],
        ["2026-12-03", "2026-12-14", "2026-12-17", "2026-12-28"],
        "every second week on Monday and Thursday, from the first"
    );
    assert_eq!(days.len(), 10, "ten times");
    // the 31st skips the months without it
    let monthly = RepeatRule::new(RepeatFrequency::Monthly);
    let days = repeat_days(
        Some(&monthly),
        day("2027-01-31"),
        day("2027-01-01"),
        day("2027-06-01"),
        WeekStart::Monday,
    );
    let said: Vec<String> = days.iter().map(ToString::to_string).collect();
    assert_eq!(said, ["2027-01-31", "2027-03-31", "2027-05-31"]);
    // a last day is the last it may fall on
    let daily = RepeatRule::new(RepeatFrequency::Daily).until(day("2026-12-05"));
    assert_eq!(
        repeat_days(Some(&daily), first(), first(), to, WeekStart::Monday).len(),
        3
    );
    // no rule: the first day alone
    assert_eq!(repeat_days(None, first(), first(), to, WeekStart::Monday), [first()]);
}

#[test]
fn at_rest_it_is_the_choice_alone_named_from_the_first_day() {
    let mut harness = harness(None, Setup::default());
    assert!(harness.query_by_label("Ends").is_none());
    harness.get_by_role_and_label(Role::ComboBox, "Repeats").click();
    harness.run_steps(2);
    for name in [
        "Does not repeat",
        "Every day",
        "Every weekday",
        "Every week on Thursday",
        "Every month on the 3rd",
        "Every year on December 3",
        "Custom",
    ] {
        assert!(harness.query_by_role_and_label(Role::Button, name).is_some(), "{name}");
    }
    harness
        .get_by_role_and_label(Role::Button, "Every month on the 3rd")
        .click();
    harness.run_steps(3);
    assert_eq!(*harness.state(), Some(RepeatRule::new(RepeatFrequency::Monthly)));
    assert!(harness.query_by_role_and_label(Role::ComboBox, "Ends").is_some());
    let line = harness.get_by_role(Role::Status);
    assert_eq!(line.accesskit_node().label().as_deref(), Some("Every month on the 3rd"));
}

#[test]
fn a_ready_rule_keeps_the_end_it_had() {
    let mut harness = harness(
        Some(RepeatRule::new(RepeatFrequency::Monthly).count(4)),
        Setup::default(),
    );
    harness.get_by_role_and_label(Role::ComboBox, "Repeats").click();
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "Every day").click();
    harness.run_steps(3);
    assert_eq!(*harness.state(), Some(RepeatRule::new(RepeatFrequency::Daily).count(4)));
}

#[test]
fn the_weekday_toggles_are_a_group_named_on() {
    let harness = harness(Some(custom()), Setup::default());
    let group = harness.get_by_role_and_label(Role::Group, "On");
    let names: Vec<String> = group
        .children()
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(names.len(), 7, "{names:?}");
    assert_eq!(names[0], "Monday");
}

#[test]
fn custom_shows_every_the_period_and_the_weekdays_from_the_weeks_first() {
    let harness = harness(Some(custom()), Setup::default());
    assert!(harness.query_by_label("Every").is_some());
    assert!(harness.query_by_role_and_label(Role::ComboBox, "Period").is_some());
    let names: Vec<String> = harness
        .get_all_by_role(Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .filter(|name| name.ends_with("day"))
        .collect();
    assert_eq!(
        names,
        [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday"
        ]
    );
    let monday = harness.get_by_role_and_label(Role::Button, "Monday");
    let tuesday = harness.get_by_role_and_label(Role::Button, "Tuesday");
    assert_eq!(monday.accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(tuesday.accesskit_node().toggled(), Some(Toggled::False));
    assert!((monday.rect().width() - 32.0).abs() < 0.5, "32 across");
    assert!(
        (tuesday.rect().left() - monday.rect().right() - 6.0).abs() < 0.5,
        "6 apart"
    );
}

#[test]
fn the_week_can_start_on_sunday() {
    let harness = harness(
        Some(custom()),
        Setup {
            week_start: WeekStart::Sunday,
            ..Default::default()
        },
    );
    let sunday = harness.get_by_role_and_label(Role::Button, "Sunday").rect();
    let monday = harness.get_by_role_and_label(Role::Button, "Monday").rect();
    assert!(sunday.left() < monday.left());
}

#[test]
fn a_weekday_toggles_and_the_last_one_stays_pressed() {
    let mut harness = harness(Some(custom()), Setup::default());
    harness.get_by_role_and_label(Role::Button, "Friday").click();
    harness.run_steps(2);
    assert_eq!(
        harness.state().as_ref().map(|r| r.weekdays.clone()),
        Some(vec![1, 4, 5])
    );
    harness.get_by_role_and_label(Role::Button, "Monday").click();
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "Thursday").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_ref().map(|r| r.weekdays.clone()), Some(vec![5]));
    harness.get_by_role_and_label(Role::Button, "Friday").click();
    harness.run_steps(2);
    assert_eq!(
        harness.state().as_ref().map(|r| r.weekdays.clone()),
        Some(vec![5]),
        "the last stays"
    );
    // Space toggles the one with the focus
    harness.get_by_role_and_label(Role::Button, "Saturday").focus();
    harness.run_steps(1);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().as_ref().map(|r| r.weekdays.clone()), Some(vec![5, 6]));
}

#[test]
fn the_stepper_steps_every_and_stops_at_its_bounds() {
    let mut harness = harness(
        Some(RepeatRule::new(RepeatFrequency::Weekly).interval(98).weekdays([1, 4])),
        Setup::default(),
    );
    let increase = || "Increase";
    harness.get_all_by_label(increase()).next().expect("a stepper").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_ref().map(|r| r.interval), Some(99));
    let at_max = harness.get_all_by_label(increase()).next().expect("a stepper");
    assert!(at_max.accesskit_node().is_disabled(), "off at 99");
    harness.get_all_by_label("Decrease").next().expect("a stepper").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_ref().map(|r| r.interval), Some(98));
    // the period is said in the count chosen
    harness.get_by_role_and_label(Role::ComboBox, "Period").click();
    harness.run_steps(2);
    assert!(harness.query_by_role_and_label(Role::Button, "months").is_some());
}

#[test]
fn how_it_ends_sets_a_last_day_or_a_number_of_times() {
    let mut harness = harness(Some(RepeatRule::new(RepeatFrequency::Weekly)), Setup::default());
    harness.get_by_role_and_label(Role::ComboBox, "Ends").click();
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "On a day").click();
    harness.run_steps(3);
    assert_eq!(
        *harness.state(),
        Some(RepeatRule::new(RepeatFrequency::Weekly).until(day("2027-01-03"))),
        "a month after the first day"
    );
    assert!(harness.query_by_label("Last day").is_some());
    harness.get_by_role_and_label(Role::ComboBox, "Ends").click();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "After a number of times")
        .click();
    harness.run_steps(3);
    assert_eq!(
        *harness.state(),
        Some(RepeatRule::new(RepeatFrequency::Weekly).count(10))
    );
    let line = harness.get_by_role(Role::Status);
    assert_eq!(
        line.accesskit_node().label().as_deref(),
        Some("Every week on Thursday, 10 times")
    );
}

#[test]
fn tab_reaches_the_choice_then_each_field_and_toggle() {
    let mut harness = harness(Some(custom()), Setup::default());
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_role_and_label(Role::ComboBox, "Repeats").is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_label("Every").is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_role_and_label(Role::ComboBox, "Period").is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_role_and_label(Role::Button, "Monday").is_focused());
}

#[test]
fn disabled_nothing_answers() {
    let mut harness = harness(
        Some(custom()),
        Setup {
            disabled: true,
            ..Default::default()
        },
    );
    let monday = harness.get_by_role_and_label(Role::Button, "Monday");
    assert!(monday.accesskit_node().is_disabled());
    monday.click();
    harness.run_steps(2);
    assert_eq!(*harness.state(), Some(custom()));
}
