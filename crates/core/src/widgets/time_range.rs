//! The range a dashboard covers and how it refreshes, after sokkel-ui's `TimeRangePicker` and
//! `RefreshControl` (`dashboard/TimeRange`).

use egui::{Popup, PopupCloseBehavior, Response, Sense, Stroke, StrokeKind, Ui, vec2};

use crate::{Button, ButtonSize, ButtonVariant, Day, Icon, RangeCalendar, TextRole, TimeField, icons, tokens};

/// The words a time range picker says, by their message ids (`timeRange.*`).
#[derive(Clone, Debug)]
pub struct TimeRangeWords {
    pub custom: String,
    pub apply: String,
    /// The time fields' labels, with times.
    pub start: String,
    pub end: String,
    /// A span's two ends, each already written: `{from}` to `{to}`.
    pub between: String,
    /// The default presets' names, `{count}` the hours or the days: one and other.
    pub last_hours_one: String,
    pub last_hours_other: String,
    pub last_days_one: String,
    pub last_days_other: String,
    /// The longest span a custom range may cover, with `max_days`: one and other.
    pub longest_one: String,
    pub longest_other: String,
}

impl Default for TimeRangeWords {
    fn default() -> Self {
        Self {
            custom: "Custom range".into(),
            apply: "Apply".into(),
            start: "Start time".into(),
            end: "End time".into(),
            between: "{from} to {to}".into(),
            last_hours_one: "Last hour".into(),
            last_hours_other: "Last {count} hours".into(),
            last_days_one: "Last day".into(),
            last_days_other: "Last {count} days".into(),
            longest_one: "At most {count} day".into(),
            longest_other: "At most {count} days".into(),
        }
    }
}

impl TimeRangeWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        let word = |key: &str, english: &str| catalog.word(&format!("timeRange.{key}"), english);
        let forms = |key: &str, one: &str, other: &str| {
            catalog
                .get(&format!("timeRange.{key}"))
                .map_or((one.to_owned(), other.to_owned()), crate::words::plural_forms)
        };
        let (last_hours_one, last_hours_other) = forms("lastHours", &english.last_hours_one, &english.last_hours_other);
        let (last_days_one, last_days_other) = forms("lastDays", &english.last_days_one, &english.last_days_other);
        let (longest_one, longest_other) = forms("longest", &english.longest_one, &english.longest_other);
        Self {
            custom: word("custom", &english.custom),
            apply: word("apply", &english.apply),
            start: word("start", &english.start),
            end: word("end", &english.end),
            between: word("between", &english.between),
            last_hours_one,
            last_hours_other,
            last_days_one,
            last_days_other,
            longest_one,
            longest_other,
        }
    }

    fn counted(one: &str, other: &str, count: u32) -> String {
        let phrase = if count == 1 { one } else { other };
        crate::words::say(phrase, &[("count", &crate::numbers::locale_number(f64::from(count)))])
    }

    /// The last `count` hours, as a default preset is named.
    pub fn last_hours(&self, count: u32) -> String {
        Self::counted(&self.last_hours_one, &self.last_hours_other, count)
    }

    /// The last `count` days, as a default preset is named.
    pub fn last_days(&self, count: u32) -> String {
        Self::counted(&self.last_days_one, &self.last_days_other, count)
    }

    /// The longest span a custom range may cover: `At most 14 days`.
    pub fn longest(&self, count: u32) -> String {
        Self::counted(&self.longest_one, &self.longest_other, count)
    }

    /// A span's two ends joined: `Oct 3 to Oct 17, 2026`.
    pub fn between(&self, from: &str, to: &str) -> String {
        crate::words::say(&self.between, &[("from", from), ("to", to)])
    }
}

/// A span of days said for a reader, as the web's `rangeLabel`: `Nov 3 to Nov 17, 2026`.
pub fn range_label(from: Day, to: Day) -> String {
    format!("{} to {}", from.short(), to.medium())
}

/// A time of day (`HH:mm`) as the trigger writes it, two figures for the hour, on the 24-hour clock
/// (`09:00`) or the 12-hour one (`09:00 AM`), as `Intl` with `hour: '2-digit'` writes it.
fn written_time(time: &str, twelve: bool) -> String {
    let mut parts = time.split(':');
    let hours: u32 = parts.next().and_then(|h| h.parse().ok()).unwrap_or(0);
    let minutes: u32 = parts.next().and_then(|m| m.parse().ok()).unwrap_or(0);
    if twelve {
        let period = if hours < 12 { "AM" } else { "PM" };
        let hour = match hours % 12 {
            0 => 12,
            other => other,
        };
        format!("{hour:02}:{minutes:02} {period}")
    } else {
        format!("{hours:02}:{minutes:02}")
    }
}

/// A custom span said for a reader with its times, as the web's `rangeLabel` with `times`: the days
/// alone while both ends are at midnight (`Oct 3 to Oct 17, 2026`), else `Oct 3, 09:00 to Oct 17,
/// 2026, 17:30`, or `Oct 3, 2026, 09:00 to 17:30` within one day, on the 12-hour clock with
/// `twelve`, joined by `words.between`.
pub fn range_label_at(from: (Day, &str), to: (Day, &str), twelve: bool, words: &TimeRangeWords) -> String {
    let midnight = |time: &str| time.is_empty() || written_time(time, false) == "00:00";
    if midnight(from.1) && midnight(to.1) {
        return words.between(&from.0.short(), &to.0.medium());
    }
    let (start, end) = (written_time(from.1, twelve), written_time(to.1, twelve));
    if from.0 == to.0 {
        return format!("{}, {}", from.0.medium(), words.between(&start, &end));
    }
    words.between(
        &format!("{}, {start}", from.0.short()),
        &format!("{}, {end}", to.0.medium()),
    )
}

/// How a default preset is named from the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PresetName {
    Hours(u32),
    Days(u32),
}

/// A named range a dashboard covers, as the web's `RangePreset`: relative, reaching back `days`
/// (a part of one for hours) and ending on today, or on `max` where that falls before today; or
/// absolute, covering its own days with [`between`](Self::between).
#[derive(Clone, Debug, PartialEq)]
pub struct RangePreset {
    pub id: String,
    pub label: String,
    /// How many days a relative preset reaches back, `1.0 / 24.0` for the last hour.
    pub days: Option<f64>,
    /// The first and last day an absolute preset covers.
    pub span: Option<(Day, Day)>,
    name: Option<PresetName>,
}

impl RangePreset {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            days: None,
            span: None,
            name: None,
        }
    }

    /// How many days a relative preset reaches back, so a picker with `min` or `max_days` turns it
    /// off where it reaches further.
    pub fn days(mut self, days: f64) -> Self {
        self.days = Some(days);
        self
    }

    /// The days an absolute preset covers, both counted whole.
    pub fn between(mut self, from: Day, to: Day) -> Self {
        self.span = Some((from, to));
        self
    }

    /// The default presets, as the web's `DEFAULT_PRESETS`: the last hour, 24 hours, 7, 30 and 90
    /// days (`1h`, `24h`, `7d`, `30d`, `90d`), named by the words' `last_hours` and `last_days`.
    pub fn defaults() -> Vec<Self> {
        [
            ("1h", PresetName::Hours(1), 1.0 / 24.0),
            ("24h", PresetName::Hours(24), 1.0),
            ("7d", PresetName::Days(7), 7.0),
            ("30d", PresetName::Days(30), 30.0),
            ("90d", PresetName::Days(90), 90.0),
        ]
        .into_iter()
        .map(|(id, name, days)| {
            let english = TimeRangeWords::default();
            let label = match name {
                PresetName::Hours(n) => english.last_hours(n),
                PresetName::Days(n) => english.last_days(n),
            };
            Self {
                name: Some(name),
                ..Self::new(id, label).days(days)
            }
        })
        .collect()
    }

    /// Its name: a default preset's from `words`, an app's own as given.
    pub fn name(&self, words: &TimeRangeWords) -> String {
        match self.name {
            Some(PresetName::Hours(n)) => words.last_hours(n),
            Some(PresetName::Days(n)) => words.last_days(n),
            None => self.label.clone(),
        }
    }

    /// How many days it covers: an absolute one's, both ends counted whole, or a relative one's.
    pub fn covers(&self) -> Option<f64> {
        match self.span {
            Some((from, to)) => Some(f64::from(to.0 - from.0 + 1)),
            None => self.days,
        }
    }

    /// The days it covers, as the web's `presetSpan`: an absolute one's own; a relative one's
    /// days (a part of one counting as its day) ending on `today`, or on `max` where that falls
    /// before today. `None` for a relative one whose days are not known.
    pub fn days_covered(&self, today: Day, max: Option<Day>) -> Option<(Day, Day)> {
        if let Some(span) = self.span {
            return Some(span);
        }
        let days = self.days?;
        let end = max.filter(|max| *max < today).unwrap_or(today);
        let count = days.ceil().max(1.0) as i32;
        Some((end.plus(1 - count), end))
    }

    /// Whether it keeps to the limits, as the web's `presetFits`; one whose days are unknown does.
    pub fn fits(&self, today: Day, min: Option<Day>, max: Option<Day>, max_days: Option<u32>) -> bool {
        self.days_covered(today, max)
            .is_none_or(|(from, to)| range_fits(from, to, min, max, max_days))
    }
}

/// Whether a span keeps to the limits, as the web's `rangeFits`: no day before `min` or after
/// `max`, and no more than `max_days` days, its first and last each counted whole.
pub fn range_fits(from: Day, to: Day, min: Option<Day>, max: Option<Day>, max_days: Option<u32>) -> bool {
    if min.is_some_and(|min| from < min) || max.is_some_and(|max| to > max) {
        return false;
    }
    max_days.is_none_or(|most| (to.0 - from.0 + 1) as i64 <= i64::from(most))
}

/// A custom span's times of day, `HH:mm` at each end, as the picker's `times` takes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeTimes {
    pub start: String,
    pub end: String,
}

impl Default for RangeTimes {
    /// The whole of the span's days, `00:00` to `23:59`.
    fn default() -> Self {
        Self {
            start: "00:00".into(),
            end: "23:59".into(),
        }
    }
}

/// The range a dashboard covers, as the web's `TimeRangePicker`: an outline trigger naming it (a
/// calendar's glyph, the range, a chevron) opening at its end a column of presets, a pressed one
/// applying at once; with [`custom`](Self::custom), beside them from 640 a calendar over two months
/// for a custom span, applied with Apply. With [`times`](Self::times) the span starts and ends at a
/// time of day typed or picked under the calendar, on the 24 or the 12-hour clock. With `min`,
/// `max` and `max_days` the calendar shuts the days outside them and says the longest span beside
/// its heading, and a preset that would reach outside them is turned off. `chosen` is the preset's
/// id, empty while the range is a custom span; the response says when it changed.
pub struct TimeRangePicker<'a> {
    chosen: &'a mut String,
    presets: Vec<RangePreset>,
    custom: Option<(&'a mut Option<(Day, Day)>, Day)>,
    today: Option<Day>,
    times: Option<&'a mut RangeTimes>,
    twelve: bool,
    min: Option<Day>,
    max: Option<Day>,
    max_days: Option<u32>,
    open: Option<&'a mut bool>,
    words: Option<TimeRangeWords>,
}

impl<'a> TimeRangePicker<'a> {
    /// `presets` are each an id and its label, such as `("15m", "Last 15 minutes")`; their days
    /// unknown, they keep to any limits.
    pub fn new(chosen: &'a mut String, presets: &'a [(&'a str, &'a str)]) -> Self {
        Self::with_presets(
            chosen,
            presets
                .iter()
                .map(|(id, label)| RangePreset::new(*id, *label))
                .collect(),
        )
    }

    /// Presets that know their days, as the web's `presets`; [`RangePreset::defaults`] for its
    /// default ones.
    pub fn with_presets(chosen: &'a mut String, presets: Vec<RangePreset>) -> Self {
        Self {
            chosen,
            presets,
            custom: None,
            today: None,
            times: None,
            twelve: false,
            min: None,
            max: None,
            max_days: None,
            open: None,
            words: None,
        }
    }

    /// A custom span of days beside the presets, picked on two months and applied with Apply, as
    /// the web's: `span` holds it, `chosen` empty while it is the range; `today` is marked, and the
    /// relative presets end on it.
    pub fn custom(mut self, span: &'a mut Option<(Day, Day)>, today: Day) -> Self {
        self.custom = Some((span, today));
        self.today.get_or_insert(today);
        self
    }

    /// The day the relative presets end on and the calendar marks: the clock's day when not given.
    pub fn today(mut self, today: Day) -> Self {
        self.today = Some(today);
        self
    }

    /// A custom span starts and ends at a time of day, in two fields under the calendar, as the
    /// web's `times`: `times` holds them (the whole of the days by default), and Apply waits for an
    /// end after the start.
    pub fn times(mut self, times: &'a mut RangeTimes) -> Self {
        self.times = Some(times);
        self
    }

    /// The clock the times are written on, in the fields and the trigger: 12 or 24 (the default).
    pub fn clock(mut self, clock: u8) -> Self {
        self.twelve = clock == 12;
        self
    }

    /// The earliest day a range may start on.
    pub fn min(mut self, min: Day) -> Self {
        self.min = Some(min);
        self
    }

    /// The latest day a range may end on; where it falls before today, the relative presets end on it.
    pub fn max(mut self, max: Day) -> Self {
        self.max = Some(max);
        self
    }

    /// The most days a custom span may cover, its first and last day each counted whole.
    pub fn max_days(mut self, days: u32) -> Self {
        self.max_days = Some(days);
        self
    }

    /// Whether the popover is open, held by the app, as the web's `open` with `onOpenChange`.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn words(mut self, words: TimeRangeWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| TimeRangeWords::from_catalog(ui.ctx()));
        let twelve = self.twelve;
        let span = self.custom.as_ref().and_then(|(span, _)| **span);
        let label = match (self.chosen.is_empty(), span) {
            (true, Some((from, to))) => match self.times.as_deref() {
                Some(times) => range_label_at((from, &times.start), (to, &times.end), twelve, &words),
                None => words.between(&from.short(), &to.medium()),
            },
            _ => self
                .presets
                .iter()
                .find(|preset| preset.id == *self.chosen)
                .map_or(self.chosen.clone(), |preset| preset.name(&words)),
        };
        let mut response = ui.add(
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .icon(Icon::CalendarRange)
                .trailing(Icon::ChevronDown),
        );
        let mut picked = None;
        let mut applied = None;
        let draft_id = response.id.with("draft");
        let times_id = response.id.with("times");
        let custom = self.custom.as_ref().map(|(span, today)| (**span, *today));
        let today = self.today.unwrap_or_else(Day::today);
        let (min, max, max_days) = (self.min, self.max, self.max_days);
        let presets = &self.presets;
        let chosen_now = self.chosen.clone();
        let held_times = self.times.as_deref().cloned();
        // the custom column stands beside the presets from sm (640)
        let wide = ui.ctx().content_rect().width() >= 640.0;
        let mut open_now = self.open.as_deref().copied();
        let popup = Popup::menu(&response)
            .frame(super::popup_frame(&t).inner_margin(egui::Margin::ZERO))
            .align(egui::RectAlign::BOTTOM_END)
            .gap(4.0)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        let popup = match open_now.as_mut() {
            Some(open) => {
                // held by the app: a press on the trigger opens or shuts it
                if response.clicked() {
                    *open = !*open;
                }
                popup.open_bool(open)
            }
            None => popup,
        };
        popup.show(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.horizontal_top(|ui| {
                // the presets in a column of 160, a rule after it
                let column = ui.vertical(|ui| {
                    ui.set_width(160.0);
                    egui::Frame::new().inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let rows = PresetRows {
                            presets,
                            chosen: &chosen_now,
                            words: &words,
                            today,
                            limits: (min, max, max_days),
                        };
                        if let Some(id) = rows.show(ui, &t) {
                            picked = Some(id);
                            ui.close();
                        }
                    });
                });
                let Some((span, today)) = custom.filter(|_| wide) else {
                    return;
                };
                let rule = column.response.rect;
                ui.vertical(|ui| {
                    let mut draft: (Option<Day>, Option<Day>) = ui
                        .data(|d| d.get_temp(draft_id))
                        .unwrap_or(span.map_or((None, None), |(from, to)| (Some(from), Some(to))));
                    let mut draft_times: Option<RangeTimes> =
                        ui.data(|d| d.get_temp(times_id)).or_else(|| held_times.clone());
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 12,
                            right: 12,
                            top: 10,
                            bottom: 0,
                        })
                        .show(ui, |ui| {
                            ui.set_width(RangeCalendar::size().x - 24.0);
                            // one line of text.xs, as tall as its words
                            ui.spacing_mut().interact_size.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                ui.label(
                                    TextRole::Help
                                        .rich(&t, &words.custom)
                                        .variation("wght", t.weight(crate::Weight::Medium))
                                        .color(t.color("muted-foreground")),
                                );
                                if let Some(most) = max_days {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(
                                            TextRole::Help
                                                .rich(&t, words.longest(most))
                                                .color(t.color("muted-foreground")),
                                        );
                                    });
                                }
                            });
                        });
                    ui.add(
                        RangeCalendar::new(draft_id.with("calendar"), &mut draft.0, &mut draft.1, today)
                            .limits(min, max, max_days),
                    );
                    // the times, under a rule, two fields 12 apart
                    if let Some(times) = draft_times.as_mut() {
                        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                        ui.painter()
                            .hline(line.x_range(), line.center().y, Stroke::new(1.0, t.color("border")));
                        egui::Frame::new()
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = 12.0;
                                    let half = (RangeCalendar::size().x - 24.0 - 12.0) / 2.0;
                                    for (key, label, value) in [
                                        ("start", &words.start, &mut times.start),
                                        ("end", &words.end, &mut times.end),
                                    ] {
                                        ui.vertical(|ui| {
                                            ui.set_width(half);
                                            let mut held = Some(value.clone());
                                            TimeField::new(times_id.with(key), label.as_str(), &mut held)
                                                .twelve_hour(twelve)
                                                .show(ui);
                                            if let Some(time) = held {
                                                *value = time;
                                            }
                                        });
                                    }
                                });
                            });
                    }
                    // the footer: a rule, then Apply at the end once a span keeps to the limits
                    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter()
                        .hline(line.x_range(), line.center().y, Stroke::new(1.0, t.color("border")));
                    egui::Frame::new().inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let ready = match draft {
                                (Some(from), Some(to)) => {
                                    range_fits(from, to, min, max, max_days)
                                        && draft_times.as_ref().is_none_or(|times| {
                                            from < to
                                                || written_time(&times.start, false) < written_time(&times.end, false)
                                        })
                                }
                                _ => false,
                            };
                            let apply = Button::new(&words.apply).size(ButtonSize::Sm).enabled(ready);
                            if ui.add(apply).clicked()
                                && let (Some(from), Some(to)) = draft
                            {
                                applied = Some(((from, to), draft_times.clone()));
                                ui.close();
                            }
                        });
                    });
                    ui.data_mut(|d| {
                        d.insert_temp(draft_id, draft);
                        if let Some(times) = draft_times {
                            d.insert_temp(times_id, times);
                        }
                    });
                });
                // the presets' rule down the popover's whole height
                ui.painter().vline(
                    rule.right(),
                    rule.top()..=ui.min_rect().bottom(),
                    Stroke::new(1.0, t.color("border")),
                );
            });
        });
        if let (Some(held), Some(now)) = (self.open, open_now) {
            *held = now;
        }
        if let Some((span, times)) = applied
            && let Some((held, _)) = self.custom
        {
            *held = Some(span);
            if let (Some(held), Some(times)) = (self.times, times) {
                *held = times;
            }
            self.chosen.clear();
            ui.data_mut(|d| {
                d.remove::<(Option<Day>, Option<Day>)>(draft_id);
                d.remove::<RangeTimes>(times_id);
            });
            response.mark_changed();
        }
        if let Some(id) = picked
            && id != *self.chosen
        {
            *self.chosen = id;
            response.mark_changed();
        }
        response
    }
}

/// The presets as rows 32 tall, as the web's: the chosen one on the secondary ground at weight 450,
/// a hovered one on hover, one that would reach outside the limits turned off (faded, taking no
/// press, said with the longest span where it is too long).
struct PresetRows<'p> {
    presets: &'p [RangePreset],
    chosen: &'p str,
    words: &'p TimeRangeWords,
    today: Day,
    limits: (Option<Day>, Option<Day>, Option<u32>),
}

impl PresetRows<'_> {
    /// Draws the rows; the one pressed.
    fn show(&self, ui: &mut Ui, t: &crate::Tokens) -> Option<String> {
        let (min, max, max_days) = self.limits;
        let mut picked = None;
        for preset in self.presets {
            let is_chosen = preset.id == self.chosen;
            let off = !preset.fits(self.today, min, max, max_days);
            let too_long =
                max_days.is_some_and(|most| preset.covers().is_some_and(|days| days.ceil() > f64::from(most)));
            let label = preset.name(self.words);
            let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, !off, is_chosen, &label));
            if off
                && too_long
                && let Some(most) = max_days
            {
                let said = self.words.longest(most);
                ui.ctx()
                    .accesskit_node_builder(hit.id, |node| node.set_description(said));
            }
            if off && hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
            }
            let ground = if is_chosen {
                Some(t.color("secondary"))
            } else if hit.hovered() && !off {
                Some(t.color("hover"))
            } else {
                None
            };
            if let Some(ground) = ground {
                ui.painter().rect_filled(row, t.radius("md"), ground);
            }
            let rich = TextRole::Body.rich(t, &label);
            let rich = if is_chosen {
                rich.variation("wght", t.weight(crate::Weight::Medium))
            } else {
                rich
            };
            let galley = egui::WidgetText::from(rich).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                row.width() - 16.0,
                TextRole::Body.font(t),
            );
            ui.painter().galley(
                egui::pos2(row.left() + 8.0, row.center().y - galley.size().y / 2.0),
                galley,
                super::dim(t.color("popover-foreground"), !off),
            );
            if hit.has_focus() {
                ui.painter().rect_stroke(
                    row,
                    t.radius("md"),
                    Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                    StrokeKind::Outside,
                );
            }
            if hit.clicked() && !off {
                picked = Some(preset.id.clone());
            }
        }
        picked
    }
}

/// The words a refresh control says; `seconds` and `minutes` write an interval, `{value}` its
/// count.
#[derive(Clone, Debug)]
pub struct RefreshWords {
    pub refresh: String,
    pub every: String,
    pub off: String,
    pub pause: String,
    pub resume: String,
    /// An interval under a minute, in whole seconds: `{value}s`.
    pub seconds: String,
    /// An interval of a minute or more, in minutes: `{value}m`.
    pub minutes: String,
}

impl Default for RefreshWords {
    fn default() -> Self {
        Self {
            refresh: "Refresh".into(),
            every: "Refresh every".into(),
            off: "Off".into(),
            pause: "Pause".into(),
            resume: "Resume".into(),
            seconds: "{value}s".into(),
            minutes: "{value}m".into(),
        }
    }
}

impl RefreshWords {
    /// The words from the catalog installed on `ctx` (`refresh.*`), English where it lacks one;
    /// `refresh.seconds` selects its unit, `second` or `minute`.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        let word = |id: &str, english: &str| catalog.word(&format!("refresh.{id}"), english);
        let interval = catalog.get("refresh.seconds");
        let unit = |unit: &str, english: &str| {
            interval.map_or_else(
                || english.to_owned(),
                |message| crate::words::select_form(message, unit),
            )
        };
        Self {
            refresh: word("refresh", &english.refresh),
            every: word("every", &english.every),
            off: word("off", &english.off),
            pause: word("pause", &english.pause),
            resume: word("resume", &english.resume),
            seconds: unit("second", &english.seconds),
            minutes: unit("minute", &english.minutes),
        }
    }

    /// An interval of `seconds` as the menu writes it, as the web's `refreshInterval`: `off` for
    /// 0, whole seconds under a minute and minutes from one.
    pub fn interval(&self, seconds: u32) -> String {
        if seconds == 0 {
            return self.off.clone();
        }
        let (message, value) = if seconds < 60 {
            (&self.seconds, f64::from(seconds))
        } else {
            (&self.minutes, f64::from(seconds) / 60.0)
        };
        crate::words::say(message, &[("value", &crate::numbers::locale_number(value))])
    }
}

/// What a refresh control was asked this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct RefreshAsked {
    /// Refresh now was pressed.
    pub refresh: bool,
    /// The interval or the pause changed.
    pub changed: bool,
}

/// Refreshing a dashboard, as the web's `RefreshControl`: when it last did, then in one bordered
/// group a button that refreshes now, a pause while an interval is set, and a menu of how often it
/// refreshes by itself (`0` is off).
pub struct RefreshControl<'a> {
    interval: &'a mut u32,
    paused: &'a mut bool,
    intervals: &'a [u32],
    updated: Option<String>,
    refreshing: bool,
    words: Option<RefreshWords>,
}

impl<'a> RefreshControl<'a> {
    pub fn new(interval: &'a mut u32, paused: &'a mut bool, intervals: &'a [u32]) -> Self {
        Self {
            interval,
            paused,
            intervals,
            updated: None,
            refreshing: false,
            words: None,
        }
    }

    /// Whether a refresh runs: the refresh icon turns while it does.
    pub fn refreshing(mut self, refreshing: bool) -> Self {
        self.refreshing = refreshing;
        self
    }

    /// When it last refreshed, already written for a reader: `updated 09:00:05`.
    pub fn updated(mut self, updated: impl Into<String>) -> Self {
        self.updated = Some(updated.into());
        self
    }

    /// Its words, over the catalog's.
    pub fn words(mut self, words: RefreshWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> RefreshAsked {
        let t = tokens(ui.ctx());
        let mut asked = RefreshAsked::default();
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| RefreshWords::from_catalog(ui.ctx()));
        let written = |seconds: u32| words.interval(seconds);
        let side = t.density("control-sm");
        let pausable = *self.interval > 0;
        let menu_label = written(*self.interval);
        let menu_galley =
            ui.painter()
                .layout_no_wrap(menu_label.clone(), TextRole::Badge.font(&t), t.color("foreground"));
        let menu_width = 8.0 + menu_galley.size().x + 4.0 + 14.0 + 8.0;
        // an icon alone in a small button: 10 either side of a 16 glyph's room, as `size="sm"`
        let button = 10.0 + 16.0 + 10.0;
        let width = button + if pausable { button } else { 0.0 } + menu_width;
        let updated_width = self.updated.as_ref().map_or(0.0, |u| {
            ui.painter()
                .layout_no_wrap(u.clone(), TextRole::Help.font(&t), t.color("muted-foreground"))
                .size()
                .x
                + 8.0
        });
        // left to right in a row of its own, whichever way the row around it runs
        ui.allocate_ui_with_layout(
            vec2(updated_width + width, side),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(updated) = &self.updated {
                    ui.label(TextRole::Help.rich(&t, updated).color(t.color("muted-foreground")));
                }
                let (group, held) = ui.allocate_exact_size(vec2(width, side), Sense::hover());
                // each part's id from the group's own, so two controls on one page stay apart
                let base = held.id;
                let painter = ui.painter().clone();
                let radius = t.radius("control");
                let mut x = group.left();
                let mut part = |ui: &mut Ui, w: f32, label: &str, id: &str| {
                    let rect = egui::Rect::from_min_size(egui::pos2(x, group.top()), vec2(w, side));
                    x += w;
                    let hit = ui.interact(rect, base.with(("refresh", id)), Sense::click());
                    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                    if hit.hovered() {
                        painter.rect_filled(rect.shrink(1.0), radius, t.color("hover"));
                    }
                    (rect, hit)
                };
                let (rect, hit) = part(ui, button, &words.refresh, "now");
                if self.refreshing {
                    // a turn a second, as the web's `animate-spin`
                    let turn = (ui.input(|i| i.time) % 1.0) as f32 * std::f32::consts::TAU;
                    icons::paint_turned(
                        &painter,
                        rect.center(),
                        Icon::RefreshCw,
                        14.0,
                        t.color("foreground"),
                        turn,
                    );
                    ui.ctx().request_repaint();
                } else {
                    icons::paint(&painter, rect.center(), Icon::RefreshCw, 14.0, t.color("foreground"));
                }
                asked.refresh = hit.on_hover_text(&words.refresh).clicked();
                if pausable {
                    let label = if *self.paused { &words.resume } else { &words.pause };
                    let (rect, hit) = part(ui, button, label, "pause");
                    painter.vline(rect.left() + 0.5, rect.y_range(), Stroke::new(1.0, t.color("border")));
                    let icon = if *self.paused { Icon::Play } else { Icon::Pause };
                    icons::paint(&painter, rect.center(), icon, 14.0, t.color("foreground"));
                    if hit.on_hover_text(label.as_str()).clicked() {
                        *self.paused = !*self.paused;
                        asked.changed = true;
                    }
                }
                let (rect, hit) = part(ui, menu_width, &words.every, "every");
                painter.vline(rect.left() + 0.5, rect.y_range(), Stroke::new(1.0, t.color("border")));
                let ink = if pausable && *self.paused {
                    t.color("muted-foreground")
                } else {
                    t.color("foreground")
                };
                painter.galley(
                    egui::pos2(rect.left() + 8.0, rect.center().y - menu_galley.size().y / 2.0),
                    menu_galley,
                    ink,
                );
                icons::paint(
                    &painter,
                    egui::pos2(rect.right() - 8.0 - 7.0, rect.center().y),
                    Icon::ChevronDown,
                    14.0,
                    t.color("muted-foreground"),
                );
                painter.rect_stroke(group, radius, Stroke::new(1.0, t.color("border")), StrokeKind::Inside);
                let mut picked = None;
                Popup::menu(&hit)
                    .frame(super::popup_frame(&t).inner_margin(egui::Margin::same(4)))
                    .align(egui::RectAlign::BOTTOM_END)
                    .gap(4.0)
                    .width(144.0)
                    .show(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for seconds in self.intervals {
                            let chosen = *seconds == *self.interval;
                            let words = written(*seconds);
                            let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                            hit.widget_info(|| {
                                egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, &words)
                            });
                            if hit.hovered() {
                                ui.painter().rect_filled(row, t.radius("md"), t.color("accent"));
                            }
                            if chosen {
                                icons::paint(
                                    ui.painter(),
                                    egui::pos2(row.left() + 14.0, row.center().y),
                                    Icon::Check,
                                    16.0,
                                    t.color("popover-foreground"),
                                );
                            }
                            ui.painter().text(
                                egui::pos2(row.left() + 28.0, row.center().y),
                                egui::Align2::LEFT_CENTER,
                                &words,
                                TextRole::Body.font(&t),
                                t.color("popover-foreground"),
                            );
                            if hit.clicked() {
                                picked = Some(*seconds);
                                ui.close();
                            }
                        }
                    });
                if let Some(seconds) = picked
                    && seconds != *self.interval
                {
                    *self.interval = seconds;
                    asked.changed = true;
                }
            },
        );
        asked
    }
}

#[cfg(test)]
mod refresh_tests {
    use super::*;

    #[test]
    fn an_interval_is_written_in_seconds_under_a_minute_and_minutes_from_one() {
        let words = RefreshWords::default();
        assert_eq!(words.interval(0), "Off");
        assert_eq!(words.interval(10), "10s");
        assert_eq!(words.interval(30), "30s");
        assert_eq!(words.interval(60), "1m");
        assert_eq!(words.interval(300), "5m");
    }

    #[test]
    fn the_catalog_selects_the_interval_by_its_unit() {
        let ctx = egui::Context::default();
        crate::Catalog::new([(
            "refresh.seconds",
            "{unit, select, minute {{value} min} other {{value} sek}}",
        )])
        .install(&ctx);
        let words = RefreshWords::from_catalog(&ctx);
        assert_eq!(words.interval(10), "10 sek");
        assert_eq!(words.interval(300), "5 min");
        assert_eq!(words.refresh, "Refresh");
    }
}
