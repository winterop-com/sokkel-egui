//! A date and a time typed as one, after sokkel-ui's `DateTimeField`.

use egui::{Id, Rect, Response, Sense, Ui, vec2};

use crate::{Calendar, Day, Icon, Input, TextRole, WeekStart, icons, tokens};

/// A moment on the wall clock with no zone: a day and the minutes into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment {
    pub day: Day,
    pub minutes: u32,
}

impl Moment {
    pub fn new(day: Day, hour: u32, minute: u32) -> Self {
        Self {
            day,
            minutes: hour * 60 + minute,
        }
    }

    /// As the field writes it, and reads it back: `2026-11-17 02:00`.
    pub fn written(self) -> String {
        format!("{} {:02}:{:02}", self.day, self.minutes / 60, self.minutes % 60)
    }

    /// The moment `text` writes, or `None` where it is not a date and a time.
    pub fn read(text: &str) -> Option<Self> {
        let (day, time) = text.trim().split_once(' ')?;
        let day = Day::parse(day.trim())?;
        let (hour, minute) = time.trim().split_once(':')?;
        let (hour, minute) = (hour.parse::<u32>().ok()?, minute.parse::<u32>().ok()?);
        (hour < 24 && minute < 60).then(|| Self::new(day, hour, minute))
    }
}

/// The words a date and time field says.
#[derive(Clone, Debug)]
pub struct DateTimeFieldWords {
    pub unreadable: String,
    /// `{}` a moment written as the field writes it.
    pub example: String,
    /// `{}` the earliest moment.
    pub under: String,
    pub pick: String,
    pub times: String,
}

impl Default for DateTimeFieldWords {
    fn default() -> Self {
        Self {
            unreadable: "Enter a date and time".into(),
            example: "As in {}.".into(),
            under: "Enter {} or later".into(),
            pick: "Choose a date and time".into(),
            times: "Times".into(),
        }
    }
}

/// What a date and time field was asked this frame.
pub struct DateTimeFieldResponse {
    pub response: Response,
    /// Its moment changed, by typing or picking.
    pub changed: bool,
    /// What is wrong with what is typed, as the field says it under itself; `None` when it is right.
    pub issue: Option<String>,
}

/// A date and a time typed as one, `YYYY-MM-DD HH:MM`, with a button at its end opening a calendar
/// and, beside it, the day's times every `step` minutes. Text that is not a date and a time keeps
/// the moment as it was and is said under the field; a moment before `min` is kept and said too.
/// Picking a day keeps the time and leaves the picker open; picking a time closes it.
pub struct DateTimeField<'a> {
    id: Id,
    label: String,
    value: &'a mut Option<Moment>,
    min: Option<Moment>,
    today: Day,
    step: u32,
    words: DateTimeFieldWords,
}

#[derive(Clone, Default)]
struct Held {
    text: String,
    /// The moment the text was last written from, so a change from outside writes it again.
    from: Option<Moment>,
    open: bool,
}

impl<'a> DateTimeField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut Option<Moment>, today: Day) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            min: None,
            today,
            step: 15,
            words: DateTimeFieldWords::default(),
        }
    }

    /// The earliest moment it takes.
    pub fn min(mut self, min: Moment) -> Self {
        self.min = Some(min);
        self
    }

    /// Minutes between the times listed beside the calendar; 15 by default.
    pub fn step(mut self, step: u32) -> Self {
        self.step = step.max(1);
        self
    }

    pub fn words(mut self, words: DateTimeFieldWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> DateTimeFieldResponse {
        let t = tokens(ui.ctx());
        let mut held: Held = ui.data(|d| d.get_temp(self.id)).unwrap_or_default();
        if held.from != *self.value || (held.text.is_empty() && self.value.is_some()) {
            held.text = self.value.map(Moment::written).unwrap_or_default();
            held.from = *self.value;
        }
        let mut changed = false;
        let width = ui.available_width();
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.label(TextRole::Label.rich(&t, &self.label).color(t.color("foreground")));
            let typed_before = held.text.clone();
            let read = Moment::read(&held.text);
            let issue = match (read, self.min) {
                (None, _) if !held.text.trim().is_empty() => Some(format!(
                    "{} {}",
                    self.words.unreadable,
                    self.words.example.replace(
                        "{}",
                        &Moment::new(self.min.map_or(self.today, |m| m.day), 14, 30).written()
                    )
                )),
                (Some(at), Some(min)) if at < min => Some(self.words.under.replace("{}", &min.written())),
                _ => None,
            };
            let field = ui.add(
                Input::new(&mut held.text)
                    .name(&self.label)
                    .width(width)
                    .invalid(issue.is_some()),
            );
            // the picker's button inside the field's end, 28 square
            let button = Rect::from_center_size(
                egui::pos2(field.rect.right() - 4.0 - 14.0, field.rect.center().y),
                vec2(28.0, 28.0),
            );
            let hit = ui.interact(button, self.id.with("pick"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.pick));
            if hit.hovered() {
                ui.painter().rect_filled(button, t.radius("md"), t.color("hover"));
            }
            icons::paint(
                ui.painter(),
                button.center(),
                Icon::CalendarClock,
                14.0,
                t.color("muted-foreground"),
            );
            super::focus_ring(ui.painter(), &t, button, t.radius("md"), &hit);
            if hit.clicked() {
                held.open = !held.open;
            }
            if held.text != typed_before
                && let Some(at) = Moment::read(&held.text)
            {
                *self.value = Some(at);
                held.from = Some(at);
                changed = true;
            }
            if let Some(issue) = &issue {
                ui.label(TextRole::Help.rich(&t, issue).color(t.color("critical-ink")));
            }
            if held.open {
                let picked = self.picker(ui, field.rect, &mut held);
                if let Some(at) = picked {
                    *self.value = Some(at);
                    held.text = at.written();
                    held.from = Some(at);
                    changed = true;
                }
            }
            (field, issue)
        });
        ui.data_mut(|d| d.insert_temp(self.id, held));
        let (response, issue) = inner.inner;
        DateTimeFieldResponse {
            response,
            changed,
            issue,
        }
    }

    /// The picker under the field: the calendar, and beside it the times; a moment picked.
    fn picker(&self, ui: &Ui, field: Rect, held: &mut Held) -> Option<Moment> {
        let t = tokens(ui.ctx());
        let mut picked = None;
        let current = *self.value;
        let area = egui::Area::new(self.id.with("picker"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(field.left(), field.bottom() + 4.0))
            .show(ui.ctx(), |ui| {
                super::popup_frame(&t).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let mut day = current.map(|m| m.day);
                        let before = day;
                        ui.add(Calendar::new(self.id.with("calendar"), &mut day, self.today));
                        if day != before
                            && let Some(day) = day
                        {
                            // a day picked keeps the time, midnight where there is none
                            picked = Some(Moment {
                                day,
                                minutes: current.map_or(0, |m| m.minutes),
                            });
                        }
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .id_salt(self.id.with("times"))
                            .max_height(Calendar::size().y)
                            .show(ui, |ui| {
                                // the times one under another, whatever the row around the list lays out
                                ui.vertical(|ui| {
                                    ui.set_width(112.0 - 16.0);
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    let row = t.density("control");
                                    let day = picked.map(|m| m.day).or(current.map(|m| m.day)).unwrap_or(self.today);
                                    let mut minutes = 0;
                                    while minutes < 24 * 60 {
                                        let at = Moment { day, minutes };
                                        let chosen = current == Some(at);
                                        let shut = self.min.is_some_and(|min| at < min);
                                        let (rect, hit) = ui.allocate_exact_size(
                                            vec2(ui.available_width(), row),
                                            if shut { Sense::hover() } else { Sense::click() },
                                        );
                                        let words = format!("{:02}:{:02}", minutes / 60, minutes % 60);
                                        hit.widget_info(|| {
                                            egui::WidgetInfo::selected(egui::Role::Button, !shut, chosen, &words)
                                        });
                                        if chosen {
                                            ui.painter().rect_filled(rect, t.radius("md"), t.color("primary"));
                                        } else if hit.hovered() && !shut {
                                            ui.painter().rect_filled(rect, t.radius("md"), t.color("accent"));
                                        }
                                        let ink = if chosen {
                                            t.color("primary-foreground")
                                        } else if shut {
                                            t.color("faint")
                                        } else {
                                            t.color("popover-foreground")
                                        };
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            &words,
                                            TextRole::Body.font(&t),
                                            ink,
                                        );
                                        if chosen && held.open {
                                            hit.scroll_to_me(Some(egui::Align::Center));
                                        }
                                        if hit.clicked() {
                                            picked = Some(at);
                                            held.open = false;
                                        }
                                        minutes += self.step;
                                    }
                                });
                            });
                    });
                });
            });
        // a press outside the picker and the field closes it
        if ui.input(|i| i.pointer.any_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
            && !area.response.rect.contains(pos)
            && !field.contains(pos)
        {
            held.open = false;
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            held.open = false;
        }
        picked
    }
}

/// The words a date field says, by their message ids (`dateField.*`), with its field's own.
#[derive(Clone, Debug)]
pub struct DateFieldWords {
    /// Said of text that is not a date (`dateField.unreadable`).
    pub unreadable: String,
    /// How a date is written, `{sample}` one written that way (`dateField.example`).
    pub example: String,
    /// Said of a date before `min`, `{min}` the bound as the field writes it (`dateField.under`).
    pub under: String,
    /// Said of a date after `max`, `{max}` the bound (`dateField.over`).
    pub over: String,
    /// The action that puts the bound in, `{bound}` the bound (`dateField.use`).
    pub use_bound: String,
    /// The button that opens the calendar (`dateField.pick`).
    pub pick: String,
    /// The button that empties the field (`dateField.clear`).
    pub clear: String,
}

impl Default for DateFieldWords {
    fn default() -> Self {
        Self {
            unreadable: "Enter a date".into(),
            example: "As in {sample}.".into(),
            under: "Enter {min} or later".into(),
            over: "Enter {max} or earlier".into(),
            use_bound: "Use {bound}".into(),
            pick: "Choose a date".into(),
            clear: "Clear".into(),
        }
    }
}

impl DateFieldWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            unreadable: catalog.word("dateField.unreadable", &english.unreadable),
            example: catalog.word("dateField.example", &english.example),
            under: catalog.word("dateField.under", &english.under),
            over: catalog.word("dateField.over", &english.over),
            use_bound: catalog.word("dateField.use", &english.use_bound),
            pick: catalog.word("dateField.pick", &english.pick),
            clear: catalog.word("dateField.clear", &english.clear),
        }
    }
}

/// What a date field answers: whether its day changed, what it finds wrong itself, and whether its
/// calendar and its issue mark are open.
#[derive(Clone, Debug, Default)]
pub struct DateFieldResponse {
    pub changed: bool,
    /// The field's own issue (a date it cannot read, a date out of its bounds), or `None` once it
    /// is put right, each frame, as the web's `onIssueChange` hears it: told at once, before the
    /// field shows it.
    pub issue: Option<super::FieldIssue>,
    /// Whether the calendar is open after this frame, for an app holding it with `open`.
    pub open: bool,
    /// Whether the issue mark's popover is open after this frame.
    pub issue_open: bool,
    /// An action pressed on an issue the app gave: its place among `issues` and the action's.
    pub action: Option<(usize, usize)>,
    /// Enter pressed in the input as it was left, the calendar shut: for a field in a popover
    /// that Enter closes, as a filter's editor.
    pub entered: bool,
}

/// What a date field holds: a day with no zone, or an instant read as its day in a zone.
enum DateValue<'a> {
    Day(&'a mut Option<Day>),
    Instant(&'a mut Option<String>, crate::Zone),
}

/// A day typed in one format with a calendar beside it, after sokkel-ui's `DateField`: `YYYY-MM-DD`
/// by default, or such as `DD.MM.YYYY`, read by that format alone (a pasted ISO day always reads)
/// and written in it again once the field is left. Text that is not a date keeps the day as it was
/// and is said with the issue mark once the field is left; a day outside `min` and `max` is kept
/// and said, the mark's action putting the bound in, and the calendar shuts the days past them. An
/// optional field empties with a clear button before the calendar's; Alt and the down arrow open
/// the calendar from the input, and its days are reached with the keys. With [`Self::instant`] the
/// value is an instant, read as the day it falls on in a zone.
pub struct DateField<'a> {
    id: Id,
    label: String,
    value: DateValue<'a>,
    today: Day,
    format: String,
    min: Option<Day>,
    max: Option<Day>,
    min_instant: Option<String>,
    max_instant: Option<String>,
    week_start: WeekStart,
    placeholder: Option<String>,
    look: super::entry::EntryLook,
    words: Option<DateFieldWords>,
}

impl<'a> DateField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut Option<Day>, today: Day) -> Self {
        Self::with_value(id, label, DateValue::Day(value), today)
    }

    /// A field whose value is an ISO 8601 instant, as the web's `valueAs="instant"`: read as the day
    /// it falls on in `zone`, and given back as that day's first moment there
    /// (`2026-11-08T23:00:00Z` for 9 November in Oslo). Its bounds are instants too
    /// ([`Self::min_instant`], [`Self::max_instant`]).
    pub fn instant(
        id: impl egui::AsIdSalt,
        label: impl Into<String>,
        value: &'a mut Option<String>,
        today: Day,
        zone: crate::Zone,
    ) -> Self {
        Self::with_value(id, label, DateValue::Instant(value, zone), today)
    }

    fn with_value(id: impl egui::AsIdSalt, label: impl Into<String>, value: DateValue<'a>, today: Day) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            today,
            format: crate::dates::ISO_DATE.into(),
            min: None,
            max: None,
            min_instant: None,
            max_instant: None,
            week_start: WeekStart::Monday,
            placeholder: None,
            look: super::entry::EntryLook {
                enabled: true,
                ..Default::default()
            },
            words: None,
        }
    }

    /// How the day is written and read: `YYYY-MM-DD` by default, or such as `DD.MM.YYYY` or
    /// `MM/DD/YYYY`; `M` and `D` without a leading zero. The value is a day in every format.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = format.into();
        self
    }

    /// The first day allowed, as the web's `min`: a day before it is kept and said, with an action
    /// that puts it in, and the calendar shuts the days before it.
    pub fn min(mut self, min: Option<Day>) -> Self {
        self.min = min;
        self
    }

    /// The last day allowed, as `min` is the first.
    pub fn max(mut self, max: Option<Day>) -> Self {
        self.max = max;
        self
    }

    /// The first instant allowed, for a field made with [`Self::instant`]: read as its day.
    pub fn min_instant(mut self, min: Option<impl Into<String>>) -> Self {
        self.min_instant = min.map(Into::into);
        self
    }

    /// The last instant allowed, for a field made with [`Self::instant`].
    pub fn max_instant(mut self, max: Option<impl Into<String>>) -> Self {
        self.max_instant = max.map(Into::into);
        self
    }

    /// The weekday the calendar's weeks start on, as the web's `weekStartsOn`.
    pub fn week_start(mut self, week_start: WeekStart) -> Self {
        self.week_start = week_start;
        self
    }

    /// The input's placeholder; the format in lower case when not given.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Marks the label and takes away the clear button.
    pub fn required(mut self, required: bool) -> Self {
        self.look.required = required;
        self
    }

    /// How `required` is marked: the star, or the word after the label.
    pub fn required_mark(mut self, mark: super::RequiredMark) -> Self {
        self.look.required_mark = mark;
        self
    }

    /// A short note beside the label, such as the format.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.look.hint = Some(hint.into());
        self
    }

    /// A sentence under the label saying what the day is.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.look.description = Some(description.into());
        self
    }

    /// Small words under the field.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.look.help = Some(help.into());
        self
    }

    /// What applies when the field is left empty: a line under the help.
    pub fn fallback(mut self, fallback: impl Into<String>) -> Self {
        self.look.fallback = Some(fallback.into());
        self
    }

    /// Why the day is refused, as one critical issue beside the field's own.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.look.error = error.map(Into::into);
        self
    }

    /// The app's issues, with the field's own: the issue mark says the worst.
    pub fn issues<I: Into<super::FieldIssue>>(mut self, issues: impl IntoIterator<Item = I>) -> Self {
        self.look.issues = issues.into_iter().map(Into::into).collect();
        self
    }

    /// Whether the issue mark's popover is open, held from outside.
    pub fn issue_open(mut self, open: Option<bool>) -> Self {
        self.look.issue_open = open;
        self
    }

    /// The issues said as lines under the frame rather than behind its mark.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.look.below = below;
        self
    }

    /// The date in the code face.
    pub fn mono(mut self, mono: bool) -> Self {
        self.look.mono = mono;
        self
    }

    /// Shows the date with no buttons; focusable and selectable.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.look.read_only = read_only;
        self
    }

    /// Cannot be used: faded, no buttons.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.look.enabled = enabled;
        self
    }

    /// Why it cannot be used now: shut, yet one stop named by its label that says the reason.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.look.reason = reason.map(Into::into);
        self
    }

    /// Whether the calendar is open, held from outside; [`DateFieldResponse::open`] says what a
    /// press or a key made it. `None` leaves the field to hold it.
    pub fn open(mut self, open: Option<bool>) -> Self {
        self.look.open = open;
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: DateFieldWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The field's own words, from the installed catalog when not given.
    pub fn field_words(mut self, words: super::FieldWords) -> Self {
        self.look.field_words = Some(words);
        self
    }

    /// The frame alone, its label naming the input to a screen reader only, as `NumberField`'s
    /// `bare`: for a place that says what the day is, such as a filter's editor. Its own issue and a
    /// critical one given edge the input rather than standing behind a mark.
    pub fn bare(mut self, bare: bool) -> Self {
        self.look.bare = bare;
        self
    }

    /// The input takes the focus on this frame, as the web's `autoFocus` on the frame it mounts.
    pub fn focus(mut self, focus: bool) -> Self {
        self.look.focus = focus;
        self
    }

    /// Draws the field; true when its day changed, by typing, picking, clearing or an action.
    pub fn show(self, ui: &mut Ui) -> bool {
        self.show_full(ui).changed
    }

    /// Draws the field, and answers what changed and what it finds wrong.
    pub fn show_full(self, ui: &mut Ui) -> DateFieldResponse {
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| DateFieldWords::from_catalog(ui.ctx()));
        let format = self.format.clone();
        let (mut day, zone) = match &self.value {
            DateValue::Day(value) => (**value, None),
            DateValue::Instant(value, zone) => (
                value.as_deref().and_then(|v| crate::dates::day_of_instant(v, zone)),
                Some(zone.clone()),
            ),
        };
        let (min, max) = match &zone {
            Some(zone) => (
                self.min_instant
                    .as_deref()
                    .and_then(|v| crate::dates::day_of_instant(v, zone))
                    .or(self.min),
                self.max_instant
                    .as_deref()
                    .and_then(|v| crate::dates::day_of_instant(v, zone))
                    .or(self.max),
            ),
            None => (self.min, self.max),
        };
        let write = |d: &Day| crate::dates::format_date(*d, &format);
        let read = |text: &str| crate::dates::read_date(text, &format);
        let before = |a: &Day, b: &Day| a < b;
        let sample = write(&min.unwrap_or(self.today));
        let under = |bound: &str| crate::words::say(&words.under, &[("min", bound)]);
        let over = |bound: &str| crate::words::say(&words.over, &[("max", bound)]);
        let use_bound = |bound: &str| crate::words::say(&words.use_bound, &[("bound", bound)]);
        let spec = super::entry::EntrySpec {
            id: self.id,
            label: &self.label,
            read: &read,
            write: &write,
            before: &before,
            min,
            max,
            unreadable: super::FieldIssue::critical(words.unreadable.clone())
                .detail(crate::words::say(&words.example, &[("sample", &sample)])),
            under: &under,
            over: &over,
            use_bound: &use_bound,
            clear: &words.clear,
            pick: &words.pick,
            pick_icon: Icon::CalendarDays,
            placeholder: self.placeholder.clone().unwrap_or_else(|| format.to_lowercase()),
            suffix: None,
        };
        let calendar_id = self.id.with("calendar");
        let today = self.today;
        let week_start = self.week_start;
        let out = super::entry::typed_field(ui, &spec, &self.look, &mut day, |ui, chosen, keys, cursor| {
            let shut = |d: Day| min.is_some_and(|m| d < m) || max.is_some_and(|m| d > m);
            let moved = keys.up
                || keys.down
                || keys.left
                || keys.right
                || keys.page_up
                || keys.page_down
                || keys.home
                || keys.end;
            let start = || {
                let mut d = chosen.unwrap_or(today);
                if let Some(m) = min {
                    d = d.max(m);
                }
                if let Some(m) = max {
                    d = d.min(m);
                }
                d
            };
            let mut at = cursor.map_or_else(start, |c| Day(c as i32));
            if moved {
                at = calendar_key(at, keys, week_start, &shut);
                *cursor = Some(i64::from(at.0));
            }
            let mut picked = None;
            if keys.pick && !shut(at) {
                picked = Some(at);
            }
            let mut shown = *chosen;
            ui.add(
                Calendar::new(calendar_id, &mut shown, today)
                    .week_start(week_start)
                    .min(min)
                    .max(max)
                    .focused(cursor.map(|c| Day(c as i32))),
            );
            if shown != *chosen {
                picked = shown;
            }
            super::entry::Picked { value: picked }
        });
        if !out.open {
            // closed, the calendar opens next on its chosen day's month
            super::calendar_forget(ui.ctx(), calendar_id);
        }
        if out.changed {
            match self.value {
                DateValue::Day(value) => *value = day,
                DateValue::Instant(value, zone) => {
                    *value = day.map(|d| crate::dates::instant_of_day(d, &zone));
                }
            }
        }
        DateFieldResponse {
            changed: out.changed,
            issue: out.issue,
            open: out.open,
            issue_open: out.issue_open,
            action: out.action,
            entered: out.entered,
        }
    }
}

/// Where a key moves the calendar's day: a day or a week before or after, past the shut days; the
/// same day a month before or after; the first or the last day of the week.
fn calendar_key(at: Day, keys: &super::entry::PickerKeys, week_start: WeekStart, shut: &dyn Fn(Day) -> bool) -> Day {
    let step = |from: Day, by: i32| {
        let mut next = from.plus(by);
        // past the shut days, within a year
        let mut tries = 0;
        while shut(next) && tries < 366 {
            next = next.plus(by.signum());
            tries += 1;
        }
        if shut(next) { from } else { next }
    };
    let month = |from: Day, by: i32| {
        let (y, m, d) = from.ymd();
        let index = y * 12 + m as i32 - 1 + by;
        let (y, m) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
        let last = Day::from_ymd(if m == 12 { y + 1 } else { y }, if m == 12 { 1 } else { m + 1 }, 1)
            .plus(-1)
            .ymd()
            .2;
        let next = Day::from_ymd(y, m, d.min(last));
        if shut(next) { from } else { next }
    };
    let first_weekday = match week_start {
        WeekStart::Monday => 0,
        WeekStart::Sunday => 6,
    };
    let into_week = (at.weekday() + 7 - first_weekday) % 7;
    if keys.left {
        step(at, -1)
    } else if keys.right {
        step(at, 1)
    } else if keys.up {
        step(at, -7)
    } else if keys.down {
        step(at, 7)
    } else if keys.page_up {
        month(at, -1)
    } else if keys.page_down {
        month(at, 1)
    } else if keys.home {
        let d = at.plus(-(into_week as i32));
        if shut(d) { at } else { d }
    } else if keys.end {
        let d = at.plus(6 - into_week as i32);
        if shut(d) { at } else { d }
    } else {
        at
    }
}
