//! How an event repeats, as an event's form asks it, after sokkel-ui's `RepeatField` and its
//! `repeat` module: the rule, its line in English, and the days it falls on.

use std::sync::Arc;

use egui::{CornerRadius, Id, Sense, Stroke, StrokeKind, Ui, WidgetText, vec2};

use super::{Columns, DateField, DateFieldWords, Field, NumberField, NumberFieldWords, Select, focus_ring};
use crate::{Day, TextRole, WeekStart, tokens};

/// How often a repeating event comes round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RepeatFrequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl RepeatFrequency {
    /// The four, in the period select's order.
    pub const ALL: [RepeatFrequency; 4] = [Self::Daily, Self::Weekly, Self::Monthly, Self::Yearly];
}

/// How an event repeats, as sokkel-ui's `RepeatRule`: every `interval` days, weeks, months or years
/// from its first day, a weekly one on `weekdays`, a monthly one on its first day's date and a
/// yearly one on its first day; it ends on its last day (`until`), after a number of times
/// (`count`), or never.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepeatRule {
    pub frequency: RepeatFrequency,
    /// Every how many days, weeks, months or years; 1 is every one.
    pub interval: u32,
    /// The weekdays a weekly event falls on, 0 for Sunday to 6 for Saturday, as the web numbers
    /// them; its first day's weekday when empty.
    pub weekdays: Vec<u32>,
    /// The last day it may fall on.
    pub until: Option<Day>,
    /// How many times it happens in all, its first included.
    pub count: Option<u32>,
}

impl RepeatRule {
    /// Every one of `frequency`, with no end.
    pub fn new(frequency: RepeatFrequency) -> Self {
        Self {
            frequency,
            interval: 1,
            weekdays: Vec::new(),
            until: None,
            count: None,
        }
    }

    pub fn interval(mut self, interval: u32) -> Self {
        self.interval = interval;
        self
    }

    pub fn weekdays(mut self, weekdays: impl IntoIterator<Item = u32>) -> Self {
        self.weekdays = weekdays.into_iter().collect();
        self
    }

    pub fn until(mut self, until: Day) -> Self {
        self.until = Some(until);
        self
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }
}

/// A weekday toggle's size and the room between toggles: the spec's `layout.toggle` and
/// `layout.toggleGap` (the web's `size-8` and `gap-1.5`).
const TOGGLE: f32 = 32.0;
const TOGGLE_GAP: f32 = 6.0;

/// Monday to Friday, as a weekly rule's weekdays.
pub const WORKING_DAYS: [u32; 5] = [1, 2, 3, 4, 5];

/// The most steps `repeat_days` walks a rule, so a rule that never ends stops.
const STEPS: i32 = 20_000;

const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A day's weekday as the rule numbers it: 0 for Sunday to 6 for Saturday.
pub fn weekday_of(day: Day) -> u32 {
    (day.weekday() + 1) % 7
}

fn start_number(week_start: WeekStart) -> u32 {
    match week_start {
        WeekStart::Monday => 1,
        WeekStart::Sunday => 0,
    }
}

/// How far into the week from `week_start` a weekday (0 for Sunday) falls.
fn into_week(day: u32, week_start: WeekStart) -> u32 {
    (day + 7 - start_number(week_start)) % 7
}

/// The rule's interval, at least 1.
fn interval_of(rule: &RepeatRule) -> u32 {
    rule.interval.max(1)
}

/// A weekly rule's weekdays in the week's order from `week_start`, its first day's weekday
/// without them.
pub fn weekdays_of(rule: &RepeatRule, first: Day, week_start: WeekStart) -> Vec<u32> {
    let mut days = if rule.weekdays.is_empty() {
        vec![weekday_of(first)]
    } else {
        let mut days = rule.weekdays.clone();
        days.sort_unstable();
        days.dedup();
        days
    };
    days.sort_by_key(|day| into_week(*day, week_start));
    days
}

/// Whether a weekly rule falls on Monday to Friday, every week.
pub fn is_working_days(rule: &RepeatRule, first: Day) -> bool {
    let days = weekdays_of(rule, first, WeekStart::Monday);
    rule.frequency == RepeatFrequency::Weekly && interval_of(rule) == 1 && days == WORKING_DAYS
}

/// The day `months` months after `day`, kept to the month's last day, as date-fns' `addMonths`.
fn add_months(day: Day, months: i32) -> Day {
    let (year, month, date) = day.ymd();
    let index = year * 12 + month as i32 - 1 + months;
    let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
    let next = (year * 12 + month as i32).div_euclid(12);
    let next_month = (year * 12 + month as i32).rem_euclid(12) as u32 + 1;
    let length = Day::from_ymd(next, next_month, 1).0 - Day::from_ymd(year, month, 1).0;
    Day::from_ymd(year, month, date.min(length as u32))
}

/// The days a rule falls on from `first` (the event's first day), in order, from `from` and before
/// `to`, as sokkel-ui's `repeatDates` gives their times: a monthly or yearly one skipping a month
/// or a year without its date (the 31st, February 29). Days before `from` still count
/// toward `count`. With no rule, the first day alone.
pub fn repeat_days(rule: Option<&RepeatRule>, first: Day, from: Day, to: Day, week_start: WeekStart) -> Vec<Day> {
    let Some(rule) = rule else {
        return if first >= from && first < to {
            vec![first]
        } else {
            Vec::new()
        };
    };
    let every = interval_of(rule) as i32;
    let mut found = Vec::new();
    let mut made = 0;
    // takes a day in order; false once the walk is past its end
    let mut take = |day: Day, found: &mut Vec<Day>| -> bool {
        if day >= to || rule.until.is_some_and(|until| day > until) || rule.count.is_some_and(|c| made >= c) {
            return false;
        }
        made += 1;
        if day >= from {
            found.push(day);
        }
        true
    };
    if rule.frequency == RepeatFrequency::Weekly {
        let days = weekdays_of(rule, first, week_start);
        let week_start_day = first.plus(-(into_week(weekday_of(first), week_start) as i32));
        let mut week = 0;
        while week < STEPS {
            for day in &days {
                let date = week_start_day.plus(week * 7 + into_week(*day, week_start) as i32);
                if date < first {
                    continue;
                }
                if !take(date, &mut found) {
                    return found;
                }
            }
            week += every;
        }
        return found;
    }
    let (_, _, date_of_first) = first.ymd();
    for step in 0..STEPS {
        let date = match rule.frequency {
            RepeatFrequency::Daily => first.plus(step * every),
            frequency => {
                let months = step * every * if frequency == RepeatFrequency::Yearly { 12 } else { 1 };
                let date = add_months(first, months);
                // a month without the date is skipped
                if date.ymd().2 != date_of_first {
                    if date >= to {
                        return found;
                    }
                    continue;
                }
                date
            }
        };
        if !take(date, &mut found) {
            return found;
        }
    }
    found
}

/// A day of the month in English: 1st, 2nd, 23rd.
pub fn ordinal(day: u32) -> String {
    let end = match (day % 10, day % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{day}{end}")
}

/// Names joined as en-US's conjunction list joins them: `Monday`, `Monday and Thursday`,
/// `Monday, Wednesday, and Friday`.
fn joined(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_string(),
        [a, b] => format!("{a} and {b}"),
        [head @ .., last] => format!("{}, and {last}", head.join(", ")),
    }
}

/// `December 3`, as the catalog's `{date, date, ::MMMMd}` writes it in en-US.
fn day_and_month(day: Day) -> String {
    let (_, month, date) = day.ymd();
    format!("{} {date}", MONTH_NAMES[month as usize - 1])
}

/// A rule in English without its end, as sokkel-ui's `repeatLine`: `Every week on Monday and
/// Thursday`, `Every 2 months on the 5th`.
pub fn repeat_line(rule: &RepeatRule, first: Day, week_start: WeekStart) -> String {
    let every = interval_of(rule);
    let unit = match rule.frequency {
        RepeatFrequency::Daily => "day",
        RepeatFrequency::Weekly => "week",
        RepeatFrequency::Monthly => "month",
        RepeatFrequency::Yearly => "year",
    };
    let head = if every == 1 {
        format!("Every {unit}")
    } else {
        format!("Every {every} {unit}s")
    };
    if is_working_days(rule, first) {
        return "Every weekday".into();
    }
    match rule.frequency {
        RepeatFrequency::Weekly => {
            let names: Vec<&str> = weekdays_of(rule, first, week_start)
                .into_iter()
                .map(|day| WEEKDAY_NAMES[day as usize])
                .collect();
            format!("{head} on {}", joined(&names))
        }
        RepeatFrequency::Monthly => format!("{head} on the {}", ordinal(first.ymd().2)),
        RepeatFrequency::Yearly => format!("{head} on {}", day_and_month(first)),
        RepeatFrequency::Daily => head,
    }
}

/// A rule in English, as a line under the event, as sokkel-ui's `describeRepeat`: `Every week on
/// Monday and Thursday, until January 14, 2027`, `Every 2 months on the 5th, 10 times`.
pub fn describe_repeat(rule: &RepeatRule, first: Day, week_start: WeekStart) -> String {
    let words = RepeatFieldWords {
        describe: Arc::new(move |rule, first| repeat_line(rule, first, week_start)),
        ..RepeatFieldWords::default()
    };
    sayable(&words, rule, first)
}

/// Words said of a value.
type Say<T> = Arc<dyn Fn(T) -> String + Send + Sync>;
/// A rule said from its first day.
type Describe = Arc<dyn Fn(&RepeatRule, Day) -> String + Send + Sync>;
/// A line and its end said as one.
type WithEnd = Arc<dyn Fn(&str, &str) -> String + Send + Sync>;

/// The words a repeat field says, English by default, as sokkel-ui's `REPEAT_FIELD_WORDS`.
#[derive(Clone)]
pub struct RepeatFieldWords {
    /// The choice's label (`repeatField.label`).
    pub label: String,
    pub never: String,
    pub daily: String,
    pub weekdays: String,
    /// The choice that repeats on the first day's weekday: `Every week on Thursday`.
    pub weekly: Say<Day>,
    /// The choice that repeats on the first day's date, given as its number: `Every month on the 3rd`.
    pub monthly: Say<u32>,
    /// The choice that repeats on the first day: `Every year on December 3` (`repeatField.yearly`).
    pub yearly: Say<Day>,
    pub custom: String,
    pub every: String,
    pub period: String,
    /// The periods, by how many: `day`, `days`.
    pub days: Say<u32>,
    pub weeks: Say<u32>,
    pub months: Say<u32>,
    pub years: Say<u32>,
    /// What the weekdays of a custom weekly rule are called.
    pub on: String,
    /// A weekday's short name on its toggle, 0 for Sunday: `Mo`.
    pub weekday: Say<u32>,
    /// A weekday's full name, its toggle's label: `Monday`.
    pub weekday_name: Say<u32>,
    pub ends: String,
    pub ends_never: String,
    pub ends_on: String,
    pub ends_after: String,
    /// The last day's field.
    pub until: String,
    /// The times' field.
    pub count: String,
    /// The rule in a line under the field, without its end.
    pub describe: Describe,
    /// An end after a number of times: `once`, `10 times`.
    pub ends_count: Say<u32>,
    /// An end on a last day, by the day as `last_day` writes it: `until March 3, 2027`.
    pub ends_until: Arc<dyn Fn(&str) -> String + Send + Sync>,
    /// A last day written out (`repeatField.lastDay`): `March 3, 2027`.
    pub last_day: Say<Day>,
    /// The rule's line with its end after it: `{line}, {end}`.
    pub with_end: WithEnd,
    /// The number fields' own words (their bounds, the stepper's buttons).
    pub number: NumberFieldWords,
    /// The last day's field's own words.
    pub date: DateFieldWords,
}

impl Default for RepeatFieldWords {
    fn default() -> Self {
        let plural = |one: &'static str, other: &'static str| -> Say<u32> {
            Arc::new(move |count| if count == 1 { one } else { other }.to_string())
        };
        Self {
            label: "Repeats".into(),
            never: "Does not repeat".into(),
            daily: "Every day".into(),
            weekdays: "Every weekday".into(),
            weekly: Arc::new(|day| format!("Every week on {}", WEEKDAY_NAMES[weekday_of(day) as usize])),
            monthly: Arc::new(|date| format!("Every month on the {}", ordinal(date))),
            yearly: Arc::new(|day| format!("Every year on {}", day_and_month(day))),
            custom: "Custom".into(),
            every: "Every".into(),
            period: "Period".into(),
            days: plural("day", "days"),
            weeks: plural("week", "weeks"),
            months: plural("month", "months"),
            years: plural("year", "years"),
            on: "On".into(),
            weekday: Arc::new(|day| WEEKDAY_NAMES[day as usize % 7][..2].to_string()),
            weekday_name: Arc::new(|day| WEEKDAY_NAMES[day as usize % 7].to_string()),
            ends: "Ends".into(),
            ends_never: "Never".into(),
            ends_on: "On a day".into(),
            ends_after: "After a number of times".into(),
            until: "Last day".into(),
            count: "Times".into(),
            describe: Arc::new(|rule, first| repeat_line(rule, first, WeekStart::Monday)),
            ends_count: Arc::new(|count| {
                if count == 1 {
                    "once".into()
                } else {
                    format!("{} times", super::table::thousands(count as usize))
                }
            }),
            ends_until: Arc::new(|day| format!("until {day}")),
            last_day: Arc::new(|day| {
                let (year, _, _) = day.ymd();
                format!("{}, {year}", day_and_month(day))
            }),
            with_end: Arc::new(|line, end| format!("{line}, {end}")),
            number: NumberFieldWords::default(),
            date: DateFieldWords::default(),
        }
    }
}

/// The rule's line with its end, in the field's words.
fn sayable(words: &RepeatFieldWords, rule: &RepeatRule, first: Day) -> String {
    let line = (words.describe)(rule, first);
    if let Some(last) = rule.until {
        let day = (words.last_day)(last);
        return (words.with_end)(&line, &(words.ends_until)(&day));
    }
    if let Some(count) = rule.count {
        return (words.with_end)(&line, &(words.ends_count)(count));
    }
    line
}

/// The field's choices, in the select's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Never,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
    Yearly,
    Custom,
}

const CHOICES: [Choice; 7] = [
    Choice::Never,
    Choice::Daily,
    Choice::Weekdays,
    Choice::Weekly,
    Choice::Monthly,
    Choice::Yearly,
    Choice::Custom,
];

/// Which ready choice a rule is, or custom for any other.
fn choice_of(rule: Option<&RepeatRule>, first: Day) -> Choice {
    let Some(rule) = rule else { return Choice::Never };
    if interval_of(rule) != 1 {
        return Choice::Custom;
    }
    match rule.frequency {
        RepeatFrequency::Daily => Choice::Daily,
        RepeatFrequency::Monthly => Choice::Monthly,
        RepeatFrequency::Yearly => Choice::Yearly,
        RepeatFrequency::Weekly if is_working_days(rule, first) => Choice::Weekdays,
        RepeatFrequency::Weekly => {
            if weekdays_of(rule, first, WeekStart::Monday) == [weekday_of(first)] {
                Choice::Weekly
            } else {
                Choice::Custom
            }
        }
    }
}

/// How an event repeats, as an event's form asks it, after sokkel-ui's `RepeatField`: a select of
/// the ready rules named from the event's first day (does not repeat, every day, every weekday,
/// every week on its weekday, every month on its date, every year on its day) and Custom; a custom
/// rule's every so many days, weeks, months or years and, weekly, the weekdays toggled; then when it
/// ends (never, on a last day, or after a number of times), and the rule said in a line under it.
/// The value is a `RepeatRule`, or none for an event that does not repeat, which `repeat_days`
/// turns into the days it falls on.
pub struct RepeatField<'a> {
    id: Id,
    value: &'a mut Option<RepeatRule>,
    first: Day,
    week_start: WeekStart,
    today: Option<Day>,
    disabled: bool,
    words: RepeatFieldWords,
}

impl<'a> RepeatField<'a> {
    /// `value` the rule, held by the caller; `first` the event's first day, which the ready rules
    /// are named from.
    pub fn new(id: impl egui::AsIdSalt, value: &'a mut Option<RepeatRule>, first: Day) -> Self {
        Self {
            id: Id::unique(id),
            value,
            first,
            week_start: WeekStart::Monday,
            today: None,
            disabled: false,
            words: RepeatFieldWords::default(),
        }
    }

    /// The weekday the toggles and the last day's calendar start on, Monday by default.
    pub fn week_start(mut self, week_start: WeekStart) -> Self {
        self.week_start = week_start;
        self
    }

    /// The day the last day's calendar marks as today; the clock's when not given.
    pub fn today(mut self, today: Day) -> Self {
        self.today = Some(today);
        self
    }

    /// Turns every field and toggle off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn words(mut self, words: RepeatFieldWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the field; true when the rule changed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let t = tokens(ui.ctx());
        let id = self.id;
        let first = self.first;
        let words = &self.words;
        let value = self.value;
        let before = value.clone();
        let open_id = id.with("custom-open");
        let custom_open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        let ready = choice_of(value.as_ref(), first);
        let choice = if value.is_some() && custom_open {
            Choice::Custom
        } else {
            ready
        };
        // the spec's layout.gap, the web's `Stack gap="md"`
        let gap = super::Gap::Md.length(&t);
        ui.add_enabled_ui(!self.disabled, |ui| {
            if self.disabled {
                ui.multiply_opacity(t.number("disabled-opacity").unwrap_or(super::DISABLED));
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = gap;
                let width = ui.available_width();

                // the choice
                let names: Vec<String> = CHOICES
                    .iter()
                    .map(|choice| match choice {
                        Choice::Never => words.never.clone(),
                        Choice::Daily => words.daily.clone(),
                        Choice::Weekdays => words.weekdays.clone(),
                        Choice::Weekly => (words.weekly)(first),
                        Choice::Monthly => (words.monthly)(first.ymd().2),
                        Choice::Yearly => (words.yearly)(first),
                        Choice::Custom => words.custom.clone(),
                    })
                    .collect();
                let mut chosen = CHOICES.iter().position(|c| *c == choice).unwrap_or(0);
                Field::new(&words.label).show(ui, |ui| {
                    ui.push_id(id.with("choice"), |ui| {
                        ui.add(Select::new(&mut chosen, names, &words.label).width(width));
                    });
                });
                if CHOICES[chosen] != choice {
                    let next = CHOICES[chosen];
                    ui.data_mut(|d| d.insert_temp(open_id, next == Choice::Custom));
                    // the end kept from the rule before
                    let ended = |rule: RepeatRule| RepeatRule {
                        until: value.as_ref().and_then(|v| v.until),
                        count: value.as_ref().and_then(|v| v.count),
                        ..rule
                    };
                    *value =
                        match next {
                            Choice::Never => None,
                            Choice::Custom => Some(value.clone().unwrap_or_else(|| {
                                RepeatRule::new(RepeatFrequency::Weekly).weekdays([weekday_of(first)])
                            })),
                            Choice::Daily => Some(ended(RepeatRule::new(RepeatFrequency::Daily))),
                            Choice::Weekdays => {
                                Some(ended(RepeatRule::new(RepeatFrequency::Weekly).weekdays(WORKING_DAYS)))
                            }
                            Choice::Weekly => Some(ended(RepeatRule::new(RepeatFrequency::Weekly))),
                            Choice::Monthly => Some(ended(RepeatRule::new(RepeatFrequency::Monthly))),
                            Choice::Yearly => Some(ended(RepeatRule::new(RepeatFrequency::Yearly))),
                        };
                }
                let custom = CHOICES[chosen] == Choice::Custom;
                let Some(rule) = value.as_mut() else { return };

                // with Custom: every so many of the period
                if custom {
                    let every = interval_of(rule);
                    let mut count = f64::from(every);
                    let mut period = RepeatFrequency::ALL
                        .iter()
                        .position(|f| *f == rule.frequency)
                        .unwrap_or(1);
                    let periods: Vec<String> = RepeatFrequency::ALL
                        .iter()
                        .map(|f| match f {
                            RepeatFrequency::Daily => (words.days)(every),
                            RepeatFrequency::Weekly => (words.weeks)(every),
                            RepeatFrequency::Monthly => (words.months)(every),
                            RepeatFrequency::Yearly => (words.years)(every),
                        })
                        .collect();
                    let mut periods = Some(periods);
                    Columns::new(2).min(160.0).fields(true).show(ui, 2, |ui, index, width| {
                        if index == 0 {
                            ui.add(
                                NumberField::new(id.with("every"), &words.every, &mut count)
                                    .min(1.0)
                                    .max(99.0)
                                    .integer(true)
                                    .stepper(true)
                                    .required(true)
                                    .words(words.number.clone()),
                            );
                        } else if let Some(periods) = periods.take() {
                            Field::new(&words.period).show(ui, |ui| {
                                ui.push_id(id.with("period"), |ui| {
                                    ui.add(Select::new(&mut period, periods, &words.period).width(width));
                                });
                            });
                        }
                    });
                    if count.fract() == 0.0 && (1.0..=99.0).contains(&count) && count as u32 != every {
                        rule.interval = count as u32;
                    }
                    if let Some(next) = RepeatFrequency::ALL.get(period)
                        && *next != rule.frequency
                    {
                        rule.frequency = *next;
                    }
                }

                // with Custom and weeks: the weekdays toggled
                if custom && rule.frequency == RepeatFrequency::Weekly {
                    weekday_toggles(ui, words, rule, first, self.week_start);
                }

                // how it ends
                let ends = if rule.until.is_some() {
                    1
                } else if rule.count.is_some() {
                    2
                } else {
                    0
                };
                let mut ending = ends;
                let mut until = rule.until;
                let mut times = f64::from(rule.count.unwrap_or(10));
                let today = self.today.unwrap_or_else(Day::today);
                let mut until_changed = false;
                let mut times_changed = false;
                Columns::new(2)
                    .min(160.0)
                    .fields(true)
                    .show(ui, if ends == 0 { 1 } else { 2 }, |ui, index, width| {
                        if index == 0 {
                            let options = [&words.ends_never, &words.ends_on, &words.ends_after];
                            Field::new(&words.ends).show(ui, |ui| {
                                ui.push_id(id.with("ends"), |ui| {
                                    ui.add(Select::new(&mut ending, options, &words.ends).width(width));
                                });
                            });
                        } else if ends == 1 {
                            until_changed = DateField::new(id.with("until"), &words.until, &mut until, today)
                                .min(Some(first))
                                .week_start(self.week_start)
                                .required(true)
                                .words(words.date.clone())
                                .show(ui);
                        } else {
                            let shown = ui.add(
                                NumberField::new(id.with("count"), &words.count, &mut times)
                                    .min(1.0)
                                    .max(999.0)
                                    .integer(true)
                                    .stepper(true)
                                    .required(true)
                                    .words(words.number.clone()),
                            );
                            times_changed = shown.changed();
                        }
                    });
                if ending != ends {
                    match ending {
                        1 => {
                            rule.until = Some(add_months(first, 1));
                            rule.count = None;
                        }
                        2 => {
                            rule.count = Some(10);
                            rule.until = None;
                        }
                        _ => {
                            rule.until = None;
                            rule.count = None;
                        }
                    }
                } else if until_changed && let Some(day) = until {
                    rule.until = Some(day);
                } else if times_changed && times.fract() == 0.0 && (1.0..=999.0).contains(&times) {
                    rule.count = Some(times as u32);
                }

                // the rule in a line, said again to a screen reader as it changes
                let line = sayable(words, rule, first);
                let galley = WidgetText::from(TextRole::Body.rich(&t, &line)).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    width,
                    TextRole::Body.font(&t),
                );
                let (place, said) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(
                    place.min,
                    galley,
                    super::ink(&t, "repeat-field.base.rest.summary", "muted-foreground"),
                );
                said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Status, true, &line));
                ui.ctx().accesskit_node_builder(said.id, |node| {
                    node.set_live(egui::accesskit::Live::Polite);
                });
            });
        });
        *value != before
    }
}

/// On, then a round toggle for each weekday from the week's first, 32 across and 6 apart; the
/// last weekday pressed stays pressed.
fn weekday_toggles(ui: &mut Ui, words: &RepeatFieldWords, rule: &mut RepeatRule, first: Day, week_start: WeekStart) {
    let t = tokens(ui.ctx());
    let (size, apart) = (TOGGLE, TOGGLE_GAP);
    let chosen = weekdays_of(rule, first, week_start);
    let mut toggled = None;
    ui.vertical(|ui| {
        // the label 8 over the toggles, as the web's `gap-2`
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.label(TextRole::Label.rich(&t, &words.on).color(t.color("foreground")));
        ui.horizontal_wrapped(|ui| {
            // the toggles a group named by On, as the web's role=group labelled by it
            let group = ui.unique_id();
            let on_name = words.on.clone();
            ui.ctx().accesskit_node_builder(group, |node| {
                node.set_role(egui::accesskit::Role::Group);
                node.set_label(on_name);
            });
            ui.spacing_mut().item_spacing = vec2(apart, apart);
            for at in 0..7 {
                let day = (at + start_number(week_start)) % 7;
                let on = chosen.contains(&day);
                let (place, hit) = ui.allocate_exact_size(vec2(size, size), Sense::click());
                let name = (words.weekday_name)(day);
                let enabled = ui.is_enabled();
                hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, on, &name));
                let radius = CornerRadius::same((size / 2.0) as u8);
                let key = if on {
                    "repeat-field.base.pressed.weekdays"
                } else {
                    "repeat-field.base.rest.weekdays"
                };
                let (mut ground, edge, ink) = if on {
                    (
                        super::ground(&t, key, "primary"),
                        super::edge(&t, key, "primary"),
                        super::ink(&t, key, "primary-foreground"),
                    )
                } else {
                    (
                        super::ground(&t, key, "field"),
                        super::edge(&t, key, "input"),
                        super::ink(&t, key, "foreground"),
                    )
                };
                if !on && enabled && hit.hovered() {
                    ground = t.color("hover");
                }
                ui.painter()
                    .rect(place, radius, ground, Stroke::new(1.0, edge), StrokeKind::Inside);
                let galley = WidgetText::from(TextRole::Head.rich(&t, (words.weekday)(day))).into_galley(
                    ui,
                    None,
                    f32::INFINITY,
                    TextRole::Head.font(&t),
                );
                ui.painter().galley(place.center() - galley.size() / 2.0, galley, ink);
                focus_ring(ui.painter(), &t, place, radius, &hit);
                if hit.clicked() {
                    toggled = Some(day);
                }
            }
        });
    });
    if let Some(day) = toggled {
        let next: Vec<u32> = if chosen.contains(&day) {
            chosen.iter().copied().filter(|one| *one != day).collect()
        } else {
            chosen.iter().copied().chain([day]).collect()
        };
        if !next.is_empty() {
            rule.weekdays = next;
        }
    }
}
