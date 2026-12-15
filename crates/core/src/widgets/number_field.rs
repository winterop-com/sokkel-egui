//! A number typed in with its unit after it, after sokkel-ui's `NumberField`.

use egui::{Id, Key, Modifiers, Rect, Response, Sense, Ui, Widget, pos2, vec2};

use super::scrub::{ScrubRange, row_focus, row_handle, scrub};
use super::{FieldSize, Input};
use crate::{Icon, icons, tokens};

/// The words a number field says.
#[derive(Clone, Debug)]
pub struct NumberFieldWords {
    /// Said when what is typed is not a number.
    pub unreadable: String,
    /// Said when a whole number is wanted and what is typed has a fraction.
    pub whole: String,
    /// Said when what is typed has more decimals than the field's `places`, of one place;
    /// `{count}` the places (`numberField.places`, one).
    pub places_one: String,
    /// The same, of any other number of places (`numberField.places`, other).
    pub places_other: String,
    /// Said of a number under `min`; `{}` the least, as the field writes it.
    pub under: String,
    /// Said of a number over `max`; `{}` the most, as the field writes it.
    pub over: String,
    /// The issue's action that puts in the bound a number passed; `{}` the bound, as the field
    /// writes it (`numberField.use`).
    pub use_bound: String,
    /// The stepper's button that steps the value up.
    pub increase: String,
    /// The stepper's button that steps the value down.
    pub decrease: String,
}

impl Default for NumberFieldWords {
    fn default() -> Self {
        Self {
            unreadable: "Enter a number".into(),
            whole: "Enter a whole number".into(),
            places_one: "Enter at most {count} decimal".into(),
            places_other: "Enter at most {count} decimals".into(),
            under: "Enter {} or more".into(),
            over: "Enter {} or less".into(),
            use_bound: "Use {}".into(),
            increase: "Increase".into(),
            decrease: "Decrease".into(),
        }
    }
}

impl NumberFieldWords {
    /// The words from `catalog`, under the web's `numberField.*` ids, English where it lacks one.
    pub fn from_catalog(catalog: &crate::Catalog) -> Self {
        let english = Self::default();
        let word = |key: &str, english: &str| catalog.word(&format!("numberField.{key}"), english);
        // the catalog names each argument (`{min}`); the field fills `{}`
        let bound = |key: &str, name: &str, english: &str| {
            catalog
                .get(&format!("numberField.{key}"))
                .map_or_else(|| english.to_owned(), |said| said.replace(&format!("{{{name}}}"), "{}"))
        };
        let (places_one, places_other) = catalog.get("numberField.places").map_or(
            (english.places_one.clone(), english.places_other.clone()),
            crate::words::plural_forms,
        );
        Self {
            unreadable: word("unreadable", &english.unreadable),
            whole: word("whole", &english.whole),
            places_one,
            places_other,
            under: bound("under", "min", &english.under),
            over: bound("over", "max", &english.over),
            use_bound: bound("use", "bound", &english.use_bound),
            increase: word("increase", &english.increase),
            decrease: word("decrease", &english.decrease),
        }
    }

    /// What is said of more decimals than `places`, the count as en-US writes it.
    pub fn places(&self, places: u32) -> String {
        let phrase = if places == 1 {
            &self.places_one
        } else {
            &self.places_other
        };
        crate::words::say(phrase, &[("count", &crate::numbers::locale_number(f64::from(places)))])
    }
}

/// What a number field finds wrong itself, as the web's `onIssueChange` is told it: text that is
/// not a number, a fraction in a whole-number field, or a number past a bound. Always critical.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberFieldIssue {
    pub tone: super::IssueTone,
    /// What the field says of it, in its words.
    pub text: String,
    /// The bound a number passed, which the field's issue action puts in; `None` for the others.
    pub bound: Option<f64>,
}

/// A number written plainly: no trailing zeros after the point, none at all for a whole number.
pub fn write_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// What is typed read as a number: digits with a point, a minus before them; `None` otherwise.
pub fn read_number(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    if text.is_empty() {
        return None;
    }
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A labeled field of one number, its unit after it as a `suffix`, as sokkel-ui's `NumberField`:
/// what is typed is read once the field is left and written again plainly; text that is not a
/// number, or a number outside `min` and `max`, keeps the value and says so. Up and Down step it
/// by `step`, ten steps with Shift or with Page Up and Page Down, kept within the bounds; `stepper`
/// adds buttons at the input's end that do the same, and `scrub` makes the label a handle a drag
/// sideways moves it with.
#[must_use = "add it with `ui.add(...)`"]
pub struct NumberField<'a> {
    id: Id,
    label: String,
    value: Held<'a>,
    suffix: String,
    prefix: String,
    step: f64,
    width: Option<f32>,
    own_width: bool,
    integer: bool,
    required: bool,
    hint: Option<String>,
    description: Option<String>,
    help: Option<String>,
    error: Option<String>,
    issues: Vec<(super::IssueTone, String)>,
    words: NumberFieldWords,
    places: Option<u32>,
    placeholder: Option<String>,
    tabular: bool,
    focus: bool,
    bound_format: Option<Write<'a>>,
    format: Option<Write<'a>>,
    parse: Option<Read<'a>>,
    mono: bool,
    bare: bool,
    min: Option<f64>,
    max: Option<f64>,
    stepper: bool,
    scrub: bool,
    size: FieldSize,
    enabled: bool,
    read_only: bool,
    square_start: bool,
    keep_emptied: bool,
    focus_from_row: bool,
    own_issue: Option<&'a mut Option<NumberFieldIssue>>,
    reason: Option<String>,
    below: bool,
}

/// How a number field writes its value, as the web's `format`.
type Write<'a> = Box<dyn Fn(f64) -> String + 'a>;
/// How it reads what is typed, as the web's `parse`.
type Read<'a> = Box<dyn Fn(&str) -> Option<f64> + 'a>;

/// The value a number field holds: always a number, or a number or none.
enum Held<'a> {
    Always(&'a mut f64),
    Maybe(&'a mut Option<f64>),
}

impl Held<'_> {
    fn get(&self) -> Option<f64> {
        match self {
            Held::Always(v) => Some(**v),
            Held::Maybe(v) => **v,
        }
    }

    fn set(&mut self, value: Option<f64>) {
        match self {
            Held::Always(v) => {
                if let Some(value) = value {
                    **v = value;
                }
            }
            Held::Maybe(v) => **v = value,
        }
    }
}

impl<'a> NumberField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut f64) -> Self {
        Self::holding(id, label, Held::Always(value))
    }

    /// A number that may be left empty: emptied, it holds none, as an unanswered question.
    pub fn optional(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut Option<f64>) -> Self {
        Self::holding(id, label, Held::Maybe(value))
    }

    fn holding(id: impl egui::AsIdSalt, label: impl Into<String>, value: Held<'a>) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            suffix: String::new(),
            prefix: String::new(),
            step: 1.0,
            width: None,
            own_width: false,
            integer: false,
            required: false,
            hint: None,
            description: None,
            help: None,
            error: None,
            issues: Vec::new(),
            words: NumberFieldWords::default(),
            places: None,
            placeholder: None,
            tabular: false,
            focus: false,
            bound_format: None,
            format: None,
            parse: None,
            mono: false,
            bare: false,
            min: None,
            max: None,
            stepper: false,
            scrub: false,
            size: FieldSize::Md,
            enabled: true,
            read_only: false,
            square_start: false,
            keep_emptied: false,
            focus_from_row: true,
            own_issue: None,
            reason: None,
            below: false,
        }
    }

    /// Why the number cannot be changed now, as the web's `reason`: shut as disabled (no buttons,
    /// no scrub), yet one stop named by the label that says the reason on hover, focus and a tap.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    /// The issues said as lines under the input rather than behind its mark, as the web's
    /// `issuePlacement="below"`; the bound's action is then a link under its line.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.below = below;
        self
    }

    /// The label as a scrub handle, as the web's `scrub`: a drag sideways on it moves the number a
    /// step a pixel to the right and back to the left, a tenth of a step with Shift, on the step
    /// grid and within `min` and `max`, once the pointer has moved 3 pixels. Drawn `bare` in a
    /// [`PropertyRow`](super::PropertyRow), the row's label is the handle. Off while disabled or
    /// read only.
    pub fn scrub(mut self, scrub: bool) -> Self {
        self.scrub = scrub;
        self
    }

    /// The frame's height, inset and text, as the web's `size`: `Md` in a form, `Sm` and `Xs` in a
    /// dense row such as an inspector's.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Off, as the web's `disabled`: faded, no buttons, no scrub.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The number shown and never changed, as the web's `readOnly`: no buttons and no scrub.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// The frame's start corners square, for a field a tag stands before.
    pub(crate) fn square_start(mut self, square: bool) -> Self {
        self.square_start = square;
        self
    }

    /// Whether a press on the label of the property row it is drawn in focuses it: true by
    /// default, off for a vector's later axes, which the label does not name.
    pub(crate) fn focus_from_row(mut self, takes: bool) -> Self {
        self.focus_from_row = takes;
        self
    }

    /// Emptied, the field keeps its number and writes it again once left, as a vector's axis does.
    pub(crate) fn keep_emptied(mut self, keep: bool) -> Self {
        self.keep_emptied = keep;
        self
    }

    /// The least number it takes: one under it is kept in the field and said, never given.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// The most it takes: one over it is kept in the field and said, never given.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// Buttons at the input's end that step the value down and up, as the web's `stepper`: each
    /// `control-xs` square, 4 apart and 4 from the end, off at a bound, never taking the focus.
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }

    /// How the value is written in the field, as the web's `format`, such as a time as a timecode;
    /// plainly when not given.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// How what is typed is read, as the web's `parse`, such as a timecode read back to seconds;
    /// as a plain number when not given.
    pub fn parse(mut self, parse: impl Fn(&str) -> Option<f64> + 'a) -> Self {
        self.parse = Some(Box::new(parse));
        self
    }

    /// The number in the code face, as the web's `mono`, for a timecode or an id.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// The input alone, its label naming it to a screen reader only, as the web's `bare`: for a
    /// field whose row already says what it is, such as a setting's.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// At most this many digits after the point, as the web's `places`: a number typed with more
    /// is said (`words.places`) and not taken; `0` takes whole numbers alone, as `integer`.
    pub fn places(mut self, places: u32) -> Self {
        self.places = Some(places);
        self
    }

    /// Shown in the empty input.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Its figures all one width, as a sum's are typed.
    pub(crate) fn tabular(mut self, tabular: bool) -> Self {
        self.tabular = tabular;
        self
    }

    /// Takes the focus on this frame, as the web's `autoFocus` on the frame it mounts.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    /// How a bound is written where the field says it (`Enter $500.00 or less`) and in its issue's
    /// action, as a money field writes it with its currency; as the field writes it otherwise.
    pub(crate) fn bound_format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.bound_format = Some(Box::new(format));
        self
    }

    /// Whole numbers only: a fraction typed is said to be one.
    pub fn integer(mut self, integer: bool) -> Self {
        self.integer = integer;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// A short word after the label, such as the unit.
    pub fn hint(mut self, hint: Option<impl Into<String>>) -> Self {
        self.hint = hint.map(Into::into);
        self
    }

    pub fn description(mut self, description: Option<impl Into<String>>) -> Self {
        self.description = description.map(Into::into);
        self
    }

    pub fn help(mut self, help: Option<impl Into<String>>) -> Self {
        self.help = help.map(Into::into);
        self
    }

    /// The app's own word on the value, such as one past the range a form takes.
    /// What is wrong with the value, each in its tone, on the field's issue mark.
    pub fn issues(mut self, issues: impl IntoIterator<Item = (super::IssueTone, String)>) -> Self {
        self.issues = issues.into_iter().collect();
        self
    }

    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Words after the number, such as its unit: `ms`, `%`.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Words before the number, such as a currency: `$`. Muted and never selected.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// How far the arrow keys move the value, 1 when not given.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// A width of its own, rather than the room it is given.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// As wide as the web's input at its own size, its unit after it, where nothing stretches it,
    /// as a setting's control: see [`Input::own_width`]. A `width` given wins.
    pub fn own_width(mut self, own: bool) -> Self {
        self.own_width = own;
        self
    }

    /// Where the field tells the app what it finds wrong itself, as the web's `onIssueChange`:
    /// each frame it is drawn it puts its own issue there, or `None` once it is put right, so the
    /// app sees it change by what it held before. It is told at once, while the number is typed,
    /// before the field says it; a `bare` field says it nowhere else, so the app can say it in its
    /// own words (and give them back through [`issues`](Self::issues), which edge a bare field).
    pub fn own_issue(mut self, issue: &'a mut Option<NumberFieldIssue>) -> Self {
        self.own_issue = Some(issue);
        self
    }

    pub fn words(mut self, words: NumberFieldWords) -> Self {
        self.words = words;
        self
    }
}

/// What is being typed into a number field, kept while it has the focus.
#[derive(Clone, Default)]
struct Typing {
    text: String,
    unreadable: bool,
}

impl Widget for NumberField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        if self.reason.is_some() {
            // shut: drawn as disabled, the field's stop saying why
            self.enabled = false;
        }
        let key = self.id.with("typing");
        let shown = self.value.get();
        let format = self.format.take();
        let parse = self.parse.take();
        let bound_format = self.bound_format.take();
        let write = |value: f64| format.as_ref().map_or_else(|| write_number(value), |f| f(value));
        let read = |text: &str| parse.as_ref().map_or_else(|| read_number(text), |p| p(text));
        let mut typing = ui.data(|d| d.get_temp::<Typing>(key)).unwrap_or_else(|| Typing {
            text: shown.map(write).unwrap_or_default(),
            unreadable: false,
        });
        // its own width, the web's input at its own size, or the room it is given (`w-full`)
        let width = match (self.width, self.own_width) {
            (Some(width), _) => Some(width),
            (None, true) => None,
            (None, false) => Some(ui.available_width()),
        };
        let mut changed = false;
        // a number the field takes: whole where whole numbers are wanted, within its places
        let integer = self.integer || self.places == Some(0);
        let places = self.places;
        let whole = |v: f64| {
            if integer {
                v.fract() == 0.0
            } else {
                places.is_none_or(|p| crate::money::within_places(v, p))
            }
        };
        let said_bound = |v: f64| bound_format.as_ref().map_or_else(|| write(v), |f| f(v));
        let (min, max, step) = (self.min, self.max, self.step);
        let within = |v: f64| min.is_none_or(|m| v >= m) && max.is_none_or(|m| v <= m);
        // a step from `from` on the grid from `min` (or 0), kept within the bounds
        let stepped = move |from: Option<f64>, by: f64| {
            let clamp = |v: f64| {
                let v = min.map_or(v, |m| v.max(m));
                max.map_or(v, |m| v.min(m))
            };
            let Some(from) = from else { return clamp(0.0) };
            let origin = min.unwrap_or(0.0);
            let at = (from - origin) / step;
            let near = at.round();
            let steps = if (at - near).abs() < 1e-9 {
                near + by
            } else if by > 0.0 {
                at.floor() + by
            } else {
                at.ceil() + by
            };
            clamp(origin + steps * step)
        };
        // what the field finds wrong itself: text that does not read (said once the field is left,
        // or at once when `now`), a fraction where a whole number is wanted, or a number past a
        // bound, said with an action that puts the bound in
        let own = |typing: &Typing, now: bool| {
            let typed = read(&typing.text);
            let unreadable = typing.unreadable || (now && typed.is_none() && !typing.text.trim().is_empty());
            let (text, bound) = if unreadable {
                (self.words.unreadable.clone(), None)
            } else if typed.is_some_and(|v| !whole(v)) {
                if integer {
                    (self.words.whole.clone(), None)
                } else {
                    (self.words.places(places.unwrap_or(0)), None)
                }
            } else if let Some(m) = min.filter(|m| typed.is_some_and(|v| v < *m)) {
                (self.words.under.replace("{}", &said_bound(m)), Some(m))
            } else {
                let m = max.filter(|m| typed.is_some_and(|v| v > *m))?;
                (self.words.over.replace("{}", &said_bound(m)), Some(m))
            };
            Some(NumberFieldIssue {
                tone: super::IssueTone::Critical,
                text,
                bound,
            })
        };
        let said = own(&typing, false);
        let bound = said.as_ref().and_then(|i| i.bound);
        let issue = said.map(|i| i.text).or_else(|| self.error.clone());
        let fix = bound.filter(|_| self.enabled && !self.read_only).map(|m| {
            (
                self.words.use_bound.replace("{}", &said_bound(m)),
                serde_json::Value::from(m),
            )
        });
        let stepper = self.stepper && !self.read_only;
        // the field's issue mark stands at the control's end: the unit and the stepper keep clear
        // of it, as the web's `pr-9`
        let mark = if !self.bare && !self.below && (issue.is_some() || !self.issues.is_empty()) {
            32.0
        } else {
            0.0
        };
        let changes = self.enabled && !self.read_only;
        let scrubs = self.scrub && changes;
        let label_key = self.id.with("label");
        let words = self.words.clone();
        // drawn bare, the app's issues edge the input: its error, or a critical one given
        let invalid = self.bare
            && (self.error.is_some() || self.issues.iter().any(|(tone, _)| *tone == super::IssueTone::Critical));
        let input = |ui: &mut Ui, typing: &mut Typing, value: &mut Held<'_>, changed: &mut bool| {
            // the label, or the row's, scrubs the number before the input writes it
            let handle = match scrubs && ui.is_enabled() {
                false => None,
                true if self.bare => row_handle(ui),
                true => ui.data(|d| d.get_temp::<Response>(label_key)),
            };
            // a press on the row's label focuses the input, unless it ended a scrub
            let mut focus = self.bare && self.focus_from_row && row_focus(ui);
            if let Some(handle) = handle {
                let range = ScrubRange { step, min, max };
                let scrubbed = scrub(ui, &handle, read(&typing.text).or(value.get()), range);
                focus &= !scrubbed.moved;
                if let Some(next) = scrubbed.value {
                    value.set(Some(next));
                    typing.text = write(next);
                    typing.unreadable = false;
                    *changed = true;
                }
            }
            let mut text = typing.text.clone();
            let side = if self.size == FieldSize::Xs {
                16.0
            } else {
                tokens(ui.ctx()).density("control-xs")
            };
            let scoped = ui.push_id(self.id, |ui| {
                let field = Input::new(&mut text).own_width(width.is_none()).tabular(self.tabular);
                let field = match &self.placeholder {
                    Some(placeholder) => field.placeholder(placeholder),
                    None => field,
                };
                let field = match width {
                    Some(width) => field.width(width),
                    None => field,
                };
                ui.add(
                    field
                        .name(&self.label)
                        .mono(self.mono)
                        .size(self.size)
                        .square_start(self.square_start)
                        .enabled(self.enabled)
                        .read_only(self.read_only)
                        .invalid(invalid)
                        .prefix(self.prefix.trim())
                        .suffix(self.suffix.trim())
                        .end_room(match (stepper, mark > 0.0) {
                            (true, _) => 2.0 * side + 4.0 + mark,
                            (false, true) => mark - 4.0,
                            (false, false) => 0.0,
                        }),
                )
            });
            let frame = scoped.response.rect;
            let mut response = scoped.inner;
            if (focus || self.focus) && self.enabled {
                response.request_focus();
            }
            typing.text = text;
            if stepper {
                let t = tokens(ui.ctx());
                let right = frame.right() - 4.0 - mark;
                let y = frame.center().y;
                let held = read(&typing.text).or(value.get());
                for (index, by, icon, word, stop) in [
                    (
                        1,
                        -1.0,
                        Icon::Minus,
                        &words.decrease,
                        min.is_some_and(|m| held.is_some_and(|v| v <= m)),
                    ),
                    (
                        0,
                        1.0,
                        Icon::Plus,
                        &words.increase,
                        max.is_some_and(|m| held.is_some_and(|v| v >= m)),
                    ),
                ] {
                    let place = Rect::from_min_size(
                        pos2(right - side - index as f32 * (side + 4.0), y - side / 2.0),
                        vec2(side, side),
                    );
                    let enabled = ui.is_enabled() && self.enabled && !stop;
                    let hit = ui.interact(place, self.id.with(("step", index)), Sense::CLICK);
                    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, word));
                    let lit = enabled && hit.hovered();
                    if lit {
                        ui.painter().rect_filled(place, t.radius("sm"), t.color("hover"));
                    }
                    let ink = t.color(if lit { "foreground" } else { "muted-foreground" });
                    icons::paint(ui.painter(), place.center(), icon, 14.0, super::dim(ink, enabled));
                    if enabled && hit.clicked() {
                        let next = stepped(held, by);
                        value.set(Some(next));
                        typing.text = write(next);
                        typing.unreadable = false;
                        *changed = true;
                    }
                }
            }
            if response.has_focus() && changes {
                // the arrows step the value, ten steps with Shift
                let steps = ui.input_mut(|i| {
                    let mut steps = 0.0;
                    for (modifiers, by) in [(Modifiers::NONE, 1.0), (Modifiers::SHIFT, 10.0)] {
                        if i.consume_key(modifiers, Key::ArrowUp) {
                            steps += by;
                        }
                        if i.consume_key(modifiers, Key::ArrowDown) {
                            steps -= by;
                        }
                    }
                    // Page Up and Page Down step ten
                    if i.consume_key(Modifiers::NONE, Key::PageUp) {
                        steps += 10.0;
                    }
                    if i.consume_key(Modifiers::NONE, Key::PageDown) {
                        steps -= 10.0;
                    }
                    steps
                });
                if steps != 0.0 {
                    let next = stepped(read(&typing.text).or(shown), steps);
                    value.set(Some(next));
                    typing.text = write(next);
                    typing.unreadable = false;
                    *changed = true;
                }
            }
            if response.lost_focus() || response.changed() {
                let empty = typing.text.trim().is_empty();
                match read(&typing.text) {
                    // a number past a bound, or with more places than the field takes, is kept in
                    // the field and said, the value as it was
                    Some(next) if !within(next) || (self.places.is_some() && !whole(next)) => typing.unreadable = false,
                    Some(next) => {
                        if Some(next) != value.get() {
                            value.set(Some(next));
                            *changed = true;
                        }
                        typing.unreadable = false;
                        if response.lost_focus() {
                            typing.text = write(next);
                        }
                    }
                    None if empty && matches!(value, Held::Maybe(_)) => {
                        if value.get().is_some() {
                            value.set(None);
                            *changed = true;
                        }
                        typing.unreadable = false;
                    }
                    // emptied, a vector's axis keeps its number and writes it again once left
                    None if empty && self.keep_emptied => {
                        if response.lost_focus() {
                            typing.text = value.get().map(write).unwrap_or_default();
                        }
                        typing.unreadable = false;
                    }
                    None => typing.unreadable = response.lost_focus() || typing.unreadable,
                }
            }
            if *changed {
                response.mark_changed();
            }
            response
        };
        let response = if self.bare {
            input(ui, &mut typing, &mut self.value, &mut changed)
        } else {
            let mut field = super::Field::new(&self.label)
                .required(self.required)
                .hint(self.hint.clone())
                .help_if(self.help.clone())
                .error(issue.clone())
                .error_fix(fix, self.id.with("fix"))
                .issues(self.issues.clone())
                .issues_below(self.below)
                .reason(self.reason.clone());
            if let Some(description) = &self.description {
                field = field.description(description);
            }
            if scrubs {
                field = field.label_handle(label_key);
            }
            let mut response = field.show(ui, |ui| input(ui, &mut typing, &mut self.value, &mut changed));
            // the issue's action put the bound in
            let fixed = ui.data_mut(|d| d.remove_temp::<serde_json::Value>(self.id.with("fix")));
            if let Some(next) = fixed.and_then(|v| v.as_f64()) {
                self.value.set(Some(next));
                typing.text = write(next);
                typing.unreadable = false;
                response.mark_changed();
            }
            response
        };
        if let Some(slot) = self.own_issue.take() {
            *slot = own(&typing, true);
        }
        // away from the field it shows the value as given, so a value set elsewhere shows
        let past = read(&typing.text).is_some_and(|v| !within(v) || (places.is_some() && !whole(v)));
        if response.has_focus() || typing.unreadable || past {
            ui.data_mut(|d| d.insert_temp(key, typing));
        } else {
            ui.data_mut(|d| d.remove::<Typing>(key));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::{read_number, write_number};

    #[test]
    fn numbers_are_read_and_written_plainly() {
        assert_eq!(write_number(80.0), "80");
        assert_eq!(write_number(0.5), "0.5");
        assert_eq!(read_number(" 12,5 "), Some(12.5));
        assert_eq!(read_number("ten"), None);
        assert_eq!(read_number(""), None);
    }
}
