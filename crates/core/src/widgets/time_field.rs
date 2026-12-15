//! A time of day typed on a 24 or a 12-hour clock with a list of times beside it, after sokkel-ui's
//! `TimeField`.

use egui::{Id, Rect, Sense, Ui, pos2, vec2};

use super::entry::{EntryLook, EntrySpec, Picked, PickerKeys, typed_field};
use super::{FieldIssue, FieldWords, RequiredMark};
use crate::dates::{TimeFormat, fit_seconds, format_time, read_time_in, time_before, times_of_day};
use crate::{Catalog, Icon, tokens};

/// The words a time field says, by their message ids (`timeField.*`), with its field's own.
#[derive(Clone, Debug)]
pub struct TimeFieldWords {
    /// Said of text that is not a time (`timeField.unreadable`).
    pub unreadable: String,
    /// How a time is written, `{sample}` one written that way (`timeField.example`).
    pub example: String,
    /// Said of a time before `min`, `{min}` the bound as the field writes it (`timeField.under`).
    pub under: String,
    /// Said of a time after `max`, `{max}` the bound (`timeField.over`).
    pub over: String,
    /// The action that puts the bound in, `{bound}` the bound (`timeField.use`).
    pub use_bound: String,
    /// The button that opens the list, and the list's name (`timeField.pick`).
    pub pick: String,
    /// The button that empties the field (`timeField.clear`).
    pub clear: String,
    /// The 12-hour clock's words before and after noon (`timeField.periods.0`, `.1`).
    pub periods: [String; 2],
}

impl Default for TimeFieldWords {
    fn default() -> Self {
        Self {
            unreadable: "Enter a time".into(),
            example: "As in {sample}.".into(),
            under: "Enter {min} or later".into(),
            over: "Enter {max} or earlier".into(),
            use_bound: "Use {bound}".into(),
            pick: "Choose a time".into(),
            clear: "Clear".into(),
            periods: ["AM".into(), "PM".into()],
        }
    }
}

impl TimeFieldWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = Catalog::of(ctx);
        let english = Self::default();
        Self {
            unreadable: catalog.word("timeField.unreadable", &english.unreadable),
            example: catalog.word("timeField.example", &english.example),
            under: catalog.word("timeField.under", &english.under),
            over: catalog.word("timeField.over", &english.over),
            use_bound: catalog.word("timeField.use", &english.use_bound),
            pick: catalog.word("timeField.pick", &english.pick),
            clear: catalog.word("timeField.clear", &english.clear),
            periods: [
                catalog.word("timeField.periods.0", &english.periods[0]),
                catalog.word("timeField.periods.1", &english.periods[1]),
            ],
        }
    }
}

/// What a time field answers: whether its time changed, what it finds wrong itself, and whether its
/// list and its issue mark are open.
#[derive(Clone, Debug, Default)]
pub struct TimeFieldResponse {
    pub changed: bool,
    /// The field's own issue (a time it cannot read, a time out of its bounds), or `None` once it
    /// is put right, each frame, as the web's `onIssueChange` hears it.
    pub issue: Option<FieldIssue>,
    /// Whether the list is open after this frame, for an app holding it with `open`.
    pub open: bool,
    pub issue_open: bool,
    /// An action pressed on an issue the app gave: its place among `issues` and the action's.
    pub action: Option<(usize, usize)>,
}

/// `hh:mm` on the 24-hour clock typed as the field reads it (`930`, `9.30`, `9:30 pm`), or `None`.
pub fn read_time(text: &str) -> Option<String> {
    read_time_in(text, &TimeFormat::default())
}

/// A time of day, after sokkel-ui's `TimeField`: typed on the 24-hour clock (`14:30`) or the
/// 12-hour one (`2:30 PM`), with or without seconds, the value `HH:mm` (`HH:mm:ss`) either way.
/// `930`, `9.30` and `9:30 pm` all read, and what reads is written on the field's clock once the
/// field is left; text that is not a time keeps the value as it was and is said with the issue mark
/// once the field is left. A time outside `min` and `max` is kept and said, its action putting the
/// bound in. The clock at its end opens the day's times every `step` minutes within the bounds,
/// scrolled to the chosen one; Alt and the down arrow open it from the input, and its times are
/// reached with the keys. `zone` names the zone after the input, in words only.
pub struct TimeField<'a> {
    id: Id,
    label: String,
    value: &'a mut Option<String>,
    step: u32,
    twelve: bool,
    seconds: bool,
    zone: Option<String>,
    min: Option<String>,
    max: Option<String>,
    placeholder: Option<String>,
    look: EntryLook,
    words: Option<TimeFieldWords>,
}

impl<'a> TimeField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut Option<String>) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            step: 30,
            twelve: false,
            seconds: false,
            zone: None,
            min: None,
            max: None,
            placeholder: None,
            look: EntryLook {
                enabled: true,
                ..Default::default()
            },
            words: None,
        }
    }

    /// The minutes between the times the list offers: 30 by default.
    pub fn step(mut self, minutes: u32) -> Self {
        self.step = minutes.max(1);
        self
    }

    /// Written on the 12-hour clock, `2:30 PM`, with the words' periods, as the web's `clock={12}`.
    pub fn twelve_hour(mut self, twelve: bool) -> Self {
        self.twelve = twelve;
        self
    }

    /// The time takes seconds: `HH:mm:ss`, read and written.
    pub fn seconds(mut self, seconds: bool) -> Self {
        self.seconds = seconds;
        self
    }

    /// The zone the time is read in, written after the input (`UTC`); words only, the value carries
    /// no zone.
    pub fn zone(mut self, zone: Option<impl Into<String>>) -> Self {
        self.zone = zone.map(Into::into);
        self
    }

    /// The earliest time allowed, `HH:mm`: one before it is kept and said, with an action that puts
    /// it in, and the list offers none before it.
    pub fn min(mut self, min: Option<impl Into<String>>) -> Self {
        self.min = min.map(Into::into);
        self
    }

    /// The latest time allowed, as `min` is the earliest.
    pub fn max(mut self, max: Option<impl Into<String>>) -> Self {
        self.max = max.map(Into::into);
        self
    }

    /// The input's placeholder; the clock's pattern when not given.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Marks the label and takes away the clear button.
    pub fn required(mut self, required: bool) -> Self {
        self.look.required = required;
        self
    }

    pub fn required_mark(mut self, mark: RequiredMark) -> Self {
        self.look.required_mark = mark;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.look.hint = Some(hint.into());
        self
    }

    pub fn description(mut self, description: Option<impl Into<String>>) -> Self {
        self.look.description = description.map(Into::into);
        self
    }

    pub fn help(mut self, help: Option<impl Into<String>>) -> Self {
        self.look.help = help.map(Into::into);
        self
    }

    /// What applies when the field is left empty: a line under the help.
    pub fn fallback(mut self, fallback: impl Into<String>) -> Self {
        self.look.fallback = Some(fallback.into());
        self
    }

    /// Why the time is refused, as one critical issue beside the field's own.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.look.error = error.map(Into::into);
        self
    }

    /// The app's issues, with the field's own: the issue mark says the worst.
    pub fn issues<I: Into<FieldIssue>>(mut self, issues: impl IntoIterator<Item = I>) -> Self {
        self.look.issues = issues.into_iter().map(Into::into).collect();
        self
    }

    pub fn issue_open(mut self, open: Option<bool>) -> Self {
        self.look.issue_open = open;
        self
    }

    /// The issues said as lines under the frame rather than behind its mark.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.look.below = below;
        self
    }

    /// The time in the code face.
    pub fn mono(mut self, mono: bool) -> Self {
        self.look.mono = mono;
        self
    }

    /// Shows the time with no buttons; focusable and selectable.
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

    /// Whether the list is open, held from outside; `None` leaves the field to hold it.
    pub fn open(mut self, open: Option<bool>) -> Self {
        self.look.open = open;
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: TimeFieldWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The field's own words, from the installed catalog when not given.
    pub fn field_words(mut self, words: FieldWords) -> Self {
        self.look.field_words = Some(words);
        self
    }

    /// Draws the field; true when its time changed.
    pub fn show(self, ui: &mut Ui) -> bool {
        self.show_full(ui).changed
    }

    /// Draws the field, and answers what changed and what it finds wrong.
    pub fn show_full(self, ui: &mut Ui) -> TimeFieldResponse {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| TimeFieldWords::from_catalog(ui.ctx()));
        let format = TimeFormat {
            twelve: self.twelve,
            seconds: self.seconds,
            periods: words.periods.clone(),
        };
        let seconds = self.seconds;
        let min = self.min.as_deref().map(|m| fit_seconds(m, seconds));
        let max = self.max.as_deref().map(|m| fit_seconds(m, seconds));
        let times: Vec<String> = times_of_day(self.step)
            .into_iter()
            .filter(|time| {
                min.as_deref().is_none_or(|m| !time_before(time, m))
                    && max.as_deref().is_none_or(|m| !time_before(m, time))
            })
            .collect();
        let write = |v: &String| format_time(v, &format);
        let read = |text: &str| read_time_in(text, &format);
        let before = |a: &String, b: &String| time_before(a, b);
        let sample = format_time(if seconds { "14:30:00" } else { "14:30" }, &format);
        let under = |bound: &str| crate::words::say(&words.under, &[("min", bound)]);
        let over = |bound: &str| crate::words::say(&words.over, &[("max", bound)]);
        let use_bound = |bound: &str| crate::words::say(&words.use_bound, &[("bound", bound)]);
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| match (self.twelve, seconds) {
                (false, false) => "hh:mm".into(),
                (false, true) => "hh:mm:ss".into(),
                (true, _) => format!("h:mm {}", words.periods[0]),
            });
        let spec = EntrySpec {
            id: self.id,
            label: &self.label,
            read: &read,
            write: &write,
            before: &before,
            min: min.clone(),
            max: max.clone(),
            unreadable: FieldIssue::critical(words.unreadable.clone())
                .detail(crate::words::say(&words.example, &[("sample", &sample)])),
            under: &under,
            over: &over,
            use_bound: &use_bound,
            clear: &words.clear,
            pick: &words.pick,
            pick_icon: Icon::Clock,
            placeholder,
            suffix: self.zone.clone(),
        };
        let list_id = self.id.with("times");
        let list_format = TimeFormat {
            seconds: false,
            ..format.clone()
        };
        let pick_word = words.pick.clone();
        let out = typed_field(ui, &spec, &self.look, self.value, |ui, chosen, keys, cursor| {
            time_list(
                ui,
                &t,
                list_id,
                &times,
                chosen.as_deref(),
                keys,
                cursor,
                &list_format,
                &pick_word,
                seconds,
            )
        });
        if !out.open {
            // closed, the list scrolls to its chosen time when it opens next
            time_list_forget(ui.ctx(), self.id);
        }
        TimeFieldResponse {
            changed: out.changed,
            issue: out.issue,
            open: out.open,
            issue_open: out.issue_open,
            action: out.action,
        }
    }
}

/// The list of times, as the web's `TimeList`: 128 wide, padded 6, the times 2 apart, each 32 tall
/// in `text.sm` 8 in from its start on `radius-md`, the chosen one on `secondary` at 450, the hover
/// ground under the pointer; at most 256 tall, then it scrolls, opening on the chosen time or the
/// first after it. Up and down move between the times, Home and End go to the first and the last.
#[allow(clippy::too_many_arguments)]
fn time_list(
    ui: &mut Ui,
    t: &crate::Tokens,
    id: Id,
    times: &[String],
    chosen: Option<&str>,
    keys: &PickerKeys,
    cursor: &mut Option<i64>,
    format: &TimeFormat,
    name: &str,
    seconds: bool,
) -> Picked<String> {
    let chosen_short = chosen.map(|c| c[..5.min(c.len())].to_owned());
    // the time the list opens on: the chosen one, else the first after it, else the first
    let reached = chosen_short
        .as_ref()
        .and_then(|c| times.iter().position(|time| time == c))
        .or_else(|| {
            chosen_short
                .as_ref()
                .and_then(|c| times.iter().position(|time| time.as_str() >= c.as_str()))
        })
        .unwrap_or(0);
    let last = times.len().saturating_sub(1);
    let mut at = cursor.map_or(reached, |c| (c.max(0) as usize).min(last));
    let moved = keys.up || keys.down || keys.home || keys.end;
    if keys.up {
        at = at.saturating_sub(1);
    } else if keys.down {
        at = (at + 1).min(last);
    } else if keys.home {
        at = 0;
    } else if keys.end {
        at = last;
    }
    if moved || cursor.is_some() {
        *cursor = Some(at as i64);
    }
    let mut picked = None;
    if keys.pick && !times.is_empty() {
        picked = Some(times[at].clone());
    }
    let opened_id = id.with("opened");
    let first_frame = !ui.data(|d| d.get_temp::<bool>(opened_id).unwrap_or(false));
    let row = 32.0;
    let gap = 2.0;
    let pad = 6.0;
    ui.set_width(128.0);
    let scroll = egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(256.0 - 2.0 * pad)
        .auto_shrink([false, true]);
    let scroll = if first_frame {
        // scrolled to the time it opens on, centered
        let top = reached as f32 * (row + gap) - (256.0 - 2.0 * pad - row) / 2.0;
        scroll.vertical_scroll_offset(top.max(0.0))
    } else {
        scroll
    };
    let frame = egui::Frame::new().inner_margin(pad);
    frame.show(ui, |ui| {
        ui.set_width(128.0 - 2.0 * pad);
        scroll.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = gap;
            let list = ui.interact(
                Rect::from_min_size(ui.cursor().min, vec2(0.0, 0.0)),
                id.with("list"),
                Sense::hover(),
            );
            list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, name));
            for (place, time) in times.iter().enumerate() {
                let is_chosen = chosen_short.as_deref() == Some(time.as_str());
                let (rect, hit) = ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::click());
                hit.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, is_chosen, format_time(time, format))
                });
                if is_chosen {
                    ui.painter().rect_filled(rect, t.radius("md"), t.color("secondary"));
                } else if hit.hovered() {
                    ui.painter().rect_filled(rect, t.radius("md"), t.color("hover"));
                }
                // `text.sm` in tabular figures, at 450 when chosen
                let written = format_time(time, format);
                let mut text = t.text("sm").rich(&written).color(t.color("popover-foreground"));
                if is_chosen {
                    text = text.variation("wght", 450.0);
                }
                let style = ui.style().clone();
                let figures = egui::WidgetText::from(text)
                    .into_layout_job(&style, egui::FontSelection::Default, egui::Align::Center)
                    .sections
                    .first()
                    .map(|section| section.format.clone())
                    .unwrap_or_default();
                let job = crate::tabular_job(ui.ctx(), &written, figures);
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                ui.painter().galley(
                    pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0),
                    galley,
                    t.color("popover-foreground"),
                );
                if cursor.is_some_and(|c| c as usize == place) {
                    ui.painter().rect_stroke(
                        rect,
                        t.radius("md"),
                        egui::Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                        egui::StrokeKind::Inside,
                    );
                    if moved {
                        hit.scroll_to_me(None);
                    }
                }
                if hit.clicked() {
                    picked = Some(time.clone());
                }
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(opened_id, true));
    let value = picked.map(|time| if seconds { format!("{time}:00") } else { time });
    Picked { value }
}

/// Forget that a time list has opened, so it scrolls to its chosen time when it opens next.
pub(crate) fn time_list_forget(ctx: &egui::Context, id: Id) {
    ctx.data_mut(|d| d.remove::<bool>(id.with("times").with("opened")));
}
