//! Sums of money, after sokkel-ui's `Money`, `MoneyField`, `MoneyChoiceField` and `LineItems` and
//! sokkel-design's `money`, `money-field`, `money-choice-field` and `line-items`: each sum held in
//! whole minor units of its currency and written by [`MoneyFormat`](crate::MoneyFormat).

use std::sync::Arc;

use egui::{Color32, Galley, Id, Rect, Response, Role, Sense, Stroke, TextFormat, Ui, Widget, WidgetInfo, pos2, vec2};

use super::{FieldSize, IssueTone, NumberField, NumberFieldWords, Segmented, SegmentedSize, SegmentedVariant};
use crate::money::{MoneyDisplay, MoneyFormat, MoneySign};
use crate::words::say;
use crate::{Catalog, TextRole, TextSpec, Weight, tokens};

/// The words a sum says.
#[derive(Clone, Debug)]
pub struct MoneyWords {
    /// A sum with the one it replaces, as a screen reader hears it: `{was}` and `{now}` the two
    /// sums (`money.was`).
    pub was: String,
}

impl Default for MoneyWords {
    fn default() -> Self {
        Self {
            was: "Was {was}, now {now}".into(),
        }
    }
}

impl MoneyWords {
    /// The words from `catalog`, under the web's `money.*` ids, English where it lacks one.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            was: catalog.word("money.was", &english.was),
        }
    }

    /// What a screen reader hears of a sum with the one it replaces.
    pub fn was(&self, was: &str, now: &str) -> String {
        say(&self.was, &[("was", was), ("now", now)])
    }
}

/// One line of `text` in `spec` at `weight` and `ink`, its figures all one width, struck through
/// with `struck`.
fn figures(ui: &Ui, spec: &TextSpec, weight: f32, text: &str, ink: Color32, struck: bool) -> Arc<Galley> {
    let mut format = TextFormat {
        font_id: egui::FontId::proportional(spec.size),
        color: ink,
        line_height: Some(spec.line_height),
        extra_letter_spacing: spec.tracking * spec.size,
        ..Default::default()
    };
    format.coords.push("wght", weight);
    if struck {
        format.strikethrough = Stroke::new(1.0, ink);
    }
    let mut job = crate::tabular_job(ui.ctx(), text, format);
    job.wrap.max_width = f32::INFINITY;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Text in `spec` at `weight` and `ink`, wrapping at `width`.
fn wrapped(ui: &Ui, spec: &TextSpec, weight: f32, text: &str, ink: Color32, width: f32) -> Arc<Galley> {
    let mut format = TextFormat {
        font_id: egui::FontId::proportional(spec.size),
        color: ink,
        line_height: Some(spec.line_height),
        extra_letter_spacing: spec.tracking * spec.size,
        ..Default::default()
    };
    format.coords.push("wght", weight);
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = width.max(1.0);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A sum of money given in whole minor units of its currency, written in the locale with the
/// currency's decimals and its symbol or code, a negative sum with the minus sign (U+2212), in
/// tabular figures on one line, so a column of sums lines up: a stat's value, a table's cell, a
/// row's aside. With [`was`](Self::was), the sum it replaces stands before it, 6 apart, struck
/// through in `muted-foreground`, and the sum after it in `foreground`; a screen reader hears
/// `words.was` instead of the two figures.
///
/// It takes the ink and text of what holds it: the `Ui`'s text color and the body's text
/// (`text.sm`) unless given.
#[derive(Clone, Debug)]
#[must_use = "add it with `ui.add(...)`"]
pub struct Money {
    value: i64,
    format: MoneyFormat,
    locale: Option<String>,
    was: Option<i64>,
    role: TextRole,
    weight: Option<Weight>,
    ink: Option<Color32>,
    words: Option<MoneyWords>,
}

impl Money {
    /// `value` in whole minor units of `currency`, an ISO 4217 code: 7250 is 72.50 NOK.
    pub fn new(value: i64, currency: impl Into<String>) -> Self {
        Self {
            value,
            format: MoneyFormat::new(currency),
            locale: None,
            was: None,
            role: TextRole::Body,
            weight: None,
            ink: None,
            words: None,
        }
    }

    /// The sum this one replaces, in the same minor units: drawn before it struck through.
    pub fn was(mut self, was: i64) -> Self {
        self.was = Some(was);
        self
    }

    /// The digits after the decimal mark: the currency's own when not given (2 for NOK, 0 for JPY).
    pub fn exponent(mut self, exponent: u32) -> Self {
        self.format = self.format.exponent(Some(exponent));
        self
    }

    /// How the currency is named: its symbol by default.
    pub fn display(mut self, display: MoneyDisplay) -> Self {
        self.format = self.format.display(display);
        self
    }

    /// When the sum carries a sign: a minus alone by default, `Always` for a change (`+$4.00`).
    pub fn sign(mut self, sign: MoneySign) -> Self {
        self.format = self.format.sign(sign);
        self
    }

    /// A whole sum without its decimals: `50 kr` rather than `50,00 kr`.
    pub fn trim(mut self, trim: bool) -> Self {
        self.format = self.format.trim(trim);
        self
    }

    /// The locale the sum is written in; the app's ([`crate::locale`]) when not given.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// The text the sum is set in, as what holds it sets its own: the body's (`text.sm`) when not
    /// given, `Statistic` as a stat's value.
    pub fn role(mut self, role: TextRole) -> Self {
        self.role = role;
        self
    }

    /// The weight the sum is set at, where what holds it sets its own; the role's when not given.
    pub fn weight(mut self, weight: Weight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// The ink of what holds it, where that is not the `Ui`'s text color, such as a muted aside's.
    pub fn ink(mut self, ink: Color32) -> Self {
        self.ink = Some(ink);
        self
    }

    pub fn words(mut self, words: MoneyWords) -> Self {
        self.words = Some(words);
        self
    }
}

/// A sum laid out: the former before it, the sum, the ink and what a screen reader hears.
struct MoneyLaid {
    former: Option<Arc<Galley>>,
    sum: Arc<Galley>,
    ink: Color32,
    said: String,
}

impl MoneyLaid {
    /// The former, 6 apart, then the sum, on one baseline.
    const GAP: f32 = 6.0;

    fn lead(&self) -> f32 {
        self.former.as_ref().map_or(0.0, |f| f.size().x + Self::GAP)
    }

    fn size(&self) -> egui::Vec2 {
        vec2(self.lead() + self.sum.size().x, self.sum.size().y)
    }
}

impl Money {
    /// How wide and tall it is drawn in `ui`.
    pub(crate) fn size_in(&self, ui: &Ui) -> egui::Vec2 {
        self.clone().laid(ui).size()
    }

    fn laid(self, ui: &Ui) -> MoneyLaid {
        let t = tokens(ui.ctx());
        let format = self
            .format
            .locale(self.locale.unwrap_or_else(|| crate::locale(ui.ctx())));
        let spec = t.text(self.role.key());
        let weight = self.weight.map_or(spec.weight, |w| t.weight(w));
        let now = format.write(self.value);
        let (said, former, ink) = match self.was {
            Some(was) => {
                let before = format.write(was);
                let words = self
                    .words
                    .unwrap_or_else(|| MoneyWords::from_catalog(&Catalog::of(ui.ctx())));
                let former = figures(ui, &spec, weight, &before, t.color("muted-foreground"), true);
                (words.was(&before, &now), Some(former), t.color("foreground"))
            }
            None => (now.clone(), None, self.ink.unwrap_or_else(|| ui.visuals().text_color())),
        };
        let sum = figures(ui, &spec, weight, &now, ink, false);
        MoneyLaid { former, sum, ink, said }
    }
}

impl Widget for Money {
    fn ui(self, ui: &mut Ui) -> Response {
        let laid = self.laid(ui);
        let (rect, response) = ui.allocate_exact_size(laid.size(), Sense::hover());
        if ui.is_rect_visible(rect) {
            let lead = laid.lead();
            if let Some(former) = laid.former {
                ui.painter().galley(rect.min, former, laid.ink);
            }
            ui.painter()
                .galley(pos2(rect.left() + lead, rect.top()), laid.sum, laid.ink);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &laid.said));
        response
    }
}

/// A sum of money typed in and held in whole minor units of its currency (cents, øre, yen), as
/// sokkel-ui's `MoneyField`: a [`NumberField`] in the currency's major units with exactly its
/// decimals, written and read in the locale's marks and groups (`1,250.50` in en-US, `1 250,50` in
/// nb-NO) in tabular figures, the currency's symbol or code before or after it as the locale writes
/// a sum, in `muted-foreground`. A sum finer than one minor unit is said (`numberField.places`) and
/// not taken, and a bound is said with its currency (`Enter $500.00 or less`). `min`, `max` and
/// `step` are minor units too; the step is one whole unit unless given. Everything else is the
/// number field's: the stepper, the arrow keys, scrub and the sizes.
#[must_use = "add it with `ui.add(...)`"]
pub struct MoneyField<'a> {
    id: Id,
    label: String,
    value: &'a mut Option<i64>,
    format: MoneyFormat,
    locale: Option<String>,
    min: Option<i64>,
    max: Option<i64>,
    step: Option<i64>,
    stepper: bool,
    scrub: bool,
    size: FieldSize,
    placeholder: Option<String>,
    required: bool,
    bare: bool,
    enabled: bool,
    read_only: bool,
    hint: Option<String>,
    description: Option<String>,
    help: Option<String>,
    error: Option<String>,
    issues: Vec<(IssueTone, String)>,
    reason: Option<String>,
    below: bool,
    words: Option<NumberFieldWords>,
    focus: bool,
}

impl<'a> MoneyField<'a> {
    /// A sum in `currency`, an ISO 4217 code, held in `value` in whole minor units, or none.
    pub fn new(
        id: impl egui::AsIdSalt,
        label: impl Into<String>,
        value: &'a mut Option<i64>,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            format: MoneyFormat::new(currency),
            locale: None,
            min: None,
            max: None,
            step: None,
            stepper: false,
            scrub: false,
            size: FieldSize::Md,
            placeholder: None,
            required: false,
            bare: false,
            enabled: true,
            read_only: false,
            hint: None,
            description: None,
            help: None,
            error: None,
            issues: Vec::new(),
            reason: None,
            below: false,
            words: None,
            focus: false,
        }
    }

    /// The digits after the decimal mark, and so the minor units in one: the currency's own when
    /// not given.
    pub fn exponent(mut self, exponent: u32) -> Self {
        self.format = self.format.exponent(Some(exponent));
        self
    }

    /// How the currency is named beside the number: its symbol by default, its narrow symbol, its
    /// code, or nothing. A name is not drawn beside a field: it is taken as the symbol.
    pub fn display(mut self, display: MoneyDisplay) -> Self {
        let display = if display == MoneyDisplay::Name {
            MoneyDisplay::Symbol
        } else {
            display
        };
        self.format = self.format.display(display);
        self
    }

    /// The locale the sum is written and read in; the app's ([`crate::locale`]) when not given.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// The least sum, in minor units: one under it is kept and said with the bound in its currency.
    pub fn min(mut self, min: i64) -> Self {
        self.min = Some(min);
        self
    }

    /// The most, in minor units.
    pub fn max(mut self, max: i64) -> Self {
        self.max = Some(max);
        self
    }

    /// How far an arrow key, the stepper and a pixel of scrub move the sum, in minor units: one
    /// whole unit when not given (100 for NOK).
    pub fn step(mut self, step: i64) -> Self {
        self.step = Some(step);
        self
    }

    /// The number field's stepper.
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }

    /// The number field's scrub.
    pub fn scrub(mut self, scrub: bool) -> Self {
        self.scrub = scrub;
        self
    }

    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The control alone, as the number field's `bare`.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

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

    /// Why the app refuses the sum.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn issues(mut self, issues: impl IntoIterator<Item = (IssueTone, String)>) -> Self {
        self.issues = issues.into_iter().collect();
        self
    }

    /// Why the sum cannot be changed now: shut, and said on hover, focus and a tap.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    /// The issues said as lines under the input rather than behind its mark.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.below = below;
        self
    }

    /// The number field's words; its catalog's (`numberField.*`) when not given.
    pub fn words(mut self, words: NumberFieldWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Takes the focus on this frame, as the web's `autoFocus`.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }
}

impl Widget for MoneyField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let format = self
            .format
            .locale(self.locale.unwrap_or_else(|| crate::locale(ui.ctx())));
        let unit = format.unit() as f64;
        let minor = |major: f64| (major * unit).round() as i64;
        let mut major = self.value.map(|m| m as f64 / unit);
        let words = self
            .words
            .unwrap_or_else(|| NumberFieldWords::from_catalog(&Catalog::of(ui.ctx())));
        let mark = format.mark();
        let (write, read, bound) = (format.clone(), format.clone(), format.clone());
        let mut field = NumberField::optional(self.id, &self.label, &mut major)
            .places(format.places())
            .tabular(true)
            .format(move |major| write.number(minor(major)))
            .parse(move |text| read.read(text))
            .bound_format(move |major| bound.write(minor(major)))
            .step(self.step.map_or(1.0, |s| s as f64 / unit))
            .stepper(self.stepper)
            .scrub(self.scrub)
            .size(self.size)
            .required(self.required)
            .bare(self.bare)
            .enabled(self.enabled)
            .read_only(self.read_only)
            .hint(self.hint)
            .description(self.description)
            .help(self.help)
            .error(self.error)
            .issues(self.issues)
            .reason(self.reason)
            .issues_below(self.below)
            .focus(self.focus)
            .words(words);
        if let Some(min) = self.min {
            field = field.min(min as f64 / unit);
        }
        if let Some(max) = self.max {
            field = field.max(max as f64 / unit);
        }
        if let Some(placeholder) = self.placeholder {
            field = field.placeholder(placeholder);
        }
        field = match mark {
            Some((mark, true)) => field.prefix(mark),
            Some((mark, false)) => field.suffix(mark),
            None => field,
        };
        let response = ui.add(field);
        if response.changed() {
            *self.value = major.map(minor);
        }
        response
    }
}

/// The words a money choice field says.
#[derive(Clone, Debug)]
pub struct MoneyChoiceFieldWords {
    /// The choice that opens the field for a sum of one's own (`moneyChoiceField.other`).
    pub other: String,
    /// The label of the field Other opens (`moneyChoiceField.amount`).
    pub amount: String,
}

impl Default for MoneyChoiceFieldWords {
    fn default() -> Self {
        Self {
            other: "Other".into(),
            amount: "Other amount".into(),
        }
    }
}

impl MoneyChoiceFieldWords {
    /// The words from `catalog`, under the web's `moneyChoiceField.*` ids, English where it lacks
    /// one.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            other: catalog.word("moneyChoiceField.other", &english.other),
            amount: catalog.word("moneyChoiceField.amount", &english.amount),
        }
    }
}

/// What a money choice field keeps between frames: whether Other is chosen, and whether it was
/// just pressed, so the typed field takes the focus.
#[derive(Clone, Copy, Debug, Default)]
struct Choosing {
    other: bool,
    pressed: bool,
}

/// A sum of money chosen from a few or typed, as sokkel-ui's `MoneyChoiceField`: the sums offered
/// as one [`Segmented`] choice at `Md` filling the field's width, each written as [`Money`] writes
/// it with `trim` (`50 kr`, `$100`), and Other last, which opens a [`MoneyField`] 12 under the
/// choices labeled `words.amount`, held to `min` and `max`, with the focus in it. The value is in
/// whole minor units either way; nothing is chosen until a press unless a value is given, and a
/// value none of the sums offered opens Other with it. The help stands under the choices, or under
/// the typed field while Other is chosen.
#[must_use = "add it with `ui.add(...)`"]
pub struct MoneyChoiceField<'a> {
    id: Id,
    label: String,
    value: &'a mut Option<i64>,
    amounts: Vec<i64>,
    format: MoneyFormat,
    locale: Option<String>,
    min: Option<i64>,
    max: Option<i64>,
    variant: SegmentedVariant,
    required: bool,
    enabled: bool,
    placeholder: Option<String>,
    hint: Option<String>,
    description: Option<String>,
    help: Option<String>,
    words: Option<MoneyChoiceFieldWords>,
}

impl<'a> MoneyChoiceField<'a> {
    /// `amounts` offered in `currency`, in minor units, the sum chosen or typed held in `value`.
    pub fn new(
        id: impl egui::AsIdSalt,
        label: impl Into<String>,
        value: &'a mut Option<i64>,
        amounts: impl IntoIterator<Item = i64>,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            amounts: amounts.into_iter().collect(),
            format: MoneyFormat::new(currency),
            locale: None,
            min: None,
            max: None,
            variant: SegmentedVariant::Track,
            required: false,
            enabled: true,
            placeholder: None,
            hint: None,
            description: None,
            help: None,
            words: None,
        }
    }

    /// The digits after the decimal mark: the currency's own when not given.
    pub fn exponent(mut self, exponent: u32) -> Self {
        self.format = self.format.exponent(Some(exponent));
        self
    }

    /// How the currency is named, in the choices and the typed field: its symbol by default.
    pub fn display(mut self, display: MoneyDisplay) -> Self {
        let display = if display == MoneyDisplay::Name {
            MoneyDisplay::Symbol
        } else {
            display
        };
        self.format = self.format.display(display);
        self
    }

    /// The locale the sums are written in; the app's when not given.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// The least sum that may be typed, in minor units.
    pub fn min(mut self, min: i64) -> Self {
        self.min = Some(min);
        self
    }

    /// The most that may be typed, in minor units.
    pub fn max(mut self, max: i64) -> Self {
        self.max = Some(max);
        self
    }

    /// How the choices are drawn: the segmented control's track by default.
    pub fn variant(mut self, variant: SegmentedVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Marks the label, and the typed field's.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The typed field's placeholder.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// A short note beside the label.
    pub fn hint(mut self, hint: Option<impl Into<String>>) -> Self {
        self.hint = hint.map(Into::into);
        self
    }

    /// A sentence between the label and the choices: what the question asks.
    pub fn description(mut self, description: Option<impl Into<String>>) -> Self {
        self.description = description.map(Into::into);
        self
    }

    /// A sentence under the choices, or under the typed field while Other is chosen.
    pub fn help(mut self, help: Option<impl Into<String>>) -> Self {
        self.help = help.map(Into::into);
        self
    }

    pub fn words(mut self, words: MoneyChoiceFieldWords) -> Self {
        self.words = Some(words);
        self
    }
}

impl Widget for MoneyChoiceField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let locale = self.locale.unwrap_or_else(|| crate::locale(ui.ctx()));
        let format = self.format.locale(&locale);
        let words = self
            .words
            .unwrap_or_else(|| MoneyChoiceFieldWords::from_catalog(&Catalog::of(ui.ctx())));
        let key = self.id.with("choosing");
        let offered = |sum: Option<i64>| sum.is_some_and(|sum| self.amounts.contains(&sum));
        let current = *self.value;
        let mut choosing = ui.data(|d| d.get_temp::<Choosing>(key)).unwrap_or(Choosing {
            other: current.is_some() && !offered(current),
            pressed: false,
        });
        // a value set from outside that none of the sums offered opens Other with it
        if current.is_some() && !offered(current) {
            choosing.other = true;
        }
        let count = self.amounts.len();
        let was = if choosing.other {
            count
        } else {
            current
                .and_then(|sum| self.amounts.iter().position(|a| *a == sum))
                .unwrap_or(usize::MAX)
        };
        let mut chosen = was;
        let trimmed = format.clone().trim(true);
        let options: Vec<String> = self
            .amounts
            .iter()
            .map(|sum| trimmed.write(*sum))
            .chain([words.other.clone()])
            .collect();
        let mut changed = false;
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut field = super::Field::new(&self.label)
                .required(self.required)
                .hint(self.hint.clone())
                .help_if(if choosing.other { None } else { self.help.clone() });
            if let Some(description) = &self.description {
                field = field.description(description);
            }
            let mut response = field.show(ui, |ui| {
                ui.add(
                    Segmented::new(&mut chosen, options)
                        .label(&self.label)
                        .size(SegmentedSize::Md)
                        .fill(true)
                        .variant(self.variant)
                        .enabled(self.enabled),
                )
            });
            if chosen != was {
                if chosen == count {
                    choosing.other = true;
                    choosing.pressed = true;
                } else if let Some(sum) = self.amounts.get(chosen) {
                    choosing.other = false;
                    if *self.value != Some(*sum) {
                        *self.value = Some(*sum);
                        changed = true;
                    }
                }
            }
            if choosing.other {
                ui.add_space(12.0);
                let mut field = MoneyField::new(self.id.with("other"), &words.amount, self.value, format.currency())
                    .locale(&locale)
                    .help(self.help.clone())
                    .required(self.required)
                    .enabled(self.enabled)
                    .focus(choosing.pressed);
                field.format = format.clone();
                if let Some(min) = self.min {
                    field = field.min(min);
                }
                if let Some(max) = self.max {
                    field = field.max(max);
                }
                if let Some(placeholder) = &self.placeholder {
                    field = field.placeholder(placeholder);
                }
                choosing.pressed = false;
                if ui.add(field).changed() {
                    changed = true;
                }
            }
            if changed {
                response.mark_changed();
            }
            response
        });
        ui.data_mut(|d| d.insert_temp(key, choosing));
        inner.inner
    }
}

/// The words line items say.
#[derive(Clone, Debug)]
pub struct LineItemsWords {
    /// The total's label, where [`LineItems::total_label`] gives none (`lineItems.total`).
    pub total: String,
}

impl Default for LineItemsWords {
    fn default() -> Self {
        Self { total: "Total".into() }
    }
}

impl LineItemsWords {
    /// The words from `catalog`, under the web's `lineItems.*` ids, English where it lacks one.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            total: catalog.word("lineItems.total", &english.total),
        }
    }
}

/// One line of [`LineItems`]: what it is and its sum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineItem {
    /// What names the line among the others; its place when not given.
    pub id: Option<String>,
    pub label: String,
    /// A line under the label in the muted ink, such as how the sum was made: `42 hours at $1.20`.
    pub detail: Option<String>,
    /// The sum in whole minor units of the list's currency; a negative one (a credit, a discount)
    /// is drawn in the good ink.
    pub amount: i64,
}

impl LineItem {
    pub fn new(label: impl Into<String>, amount: i64) -> Self {
        Self {
            id: None,
            label: label.into(),
            detail: None,
            amount,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// The total line items draw: the lines' sum, one given, or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Total {
    #[default]
    Sum,
    Given(i64),
    None,
}

/// Lines of money with their total, as a bill or a receipt lists them, after sokkel-ui's
/// `LineItems`: two columns in `text.sm`, the labels taking the room (wrapping, a detail under one
/// in `text.help` and `muted-foreground`) and the sums as wide as the widest, 16 across and 6
/// between lines, each sum as [`Money`] writes it at the column's end in tabular figures, a negative
/// one in `good-ink`. After a rule in `border` (10 above it, 10 below), `words.total` and the total
/// at 600, the lines' sum unless given; a note under the list, 6 below it, in `text.help` and
/// `muted-foreground`.
#[must_use = "add it with `ui.add(...)`"]
pub struct LineItems {
    items: Vec<LineItem>,
    format: MoneyFormat,
    locale: Option<String>,
    total: Total,
    total_label: Option<String>,
    note: Option<String>,
    label: Option<String>,
    words: Option<LineItemsWords>,
}

impl LineItems {
    /// `items` in `currency`, an ISO 4217 code.
    pub fn new(items: impl IntoIterator<Item = LineItem>, currency: impl Into<String>) -> Self {
        Self {
            items: items.into_iter().collect(),
            format: MoneyFormat::new(currency),
            locale: None,
            total: Total::Sum,
            total_label: None,
            note: None,
            label: None,
            words: None,
        }
    }

    /// The total in minor units, in place of the lines' sum.
    pub fn total(mut self, total: i64) -> Self {
        self.total = Total::Given(total);
        self
    }

    /// No total, as the web's `total={null}`.
    pub fn without_total(mut self) -> Self {
        self.total = Total::None;
        self
    }

    /// What the total is called, in `words.total`'s place, such as `Due`.
    pub fn total_label(mut self, label: impl Into<String>) -> Self {
        self.total_label = Some(label.into());
        self
    }

    /// A line under the list, such as the tax the total includes.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// What the list is called, for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The digits after the decimal mark: the currency's own when not given.
    pub fn exponent(mut self, exponent: u32) -> Self {
        self.format = self.format.exponent(Some(exponent));
        self
    }

    /// How the currency is named, as [`Money::display`].
    pub fn display(mut self, display: MoneyDisplay) -> Self {
        self.format = self.format.display(display);
        self
    }

    /// The locale the sums are written in; the app's when not given.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn words(mut self, words: LineItemsWords) -> Self {
        self.words = Some(words);
        self
    }
}

/// One line laid out: its label and detail, its sum, and what a screen reader hears of it.
struct Laid {
    label: Arc<Galley>,
    detail: Option<Arc<Galley>>,
    sum: Arc<Galley>,
    said: String,
}

impl Laid {
    fn height(&self) -> f32 {
        let label = self.label.size().y + self.detail.as_ref().map_or(0.0, |d| d.size().y);
        label.max(self.sum.size().y)
    }
}

impl Widget for LineItems {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let format = self
            .format
            .locale(self.locale.unwrap_or_else(|| crate::locale(ui.ctx())));
        let words = self
            .words
            .unwrap_or_else(|| LineItemsWords::from_catalog(&Catalog::of(ui.ctx())));
        let body = t.text("body");
        let help = t.text("help");
        let strong = t.weight(Weight::Semibold);
        // the labels, the sums and the total in the ink of what holds them, as a money sum's
        let (fg, muted) = (ui.visuals().text_color(), t.color("muted-foreground"));
        let total = match self.total {
            Total::Sum => Some(self.items.iter().map(|item| item.amount).sum()),
            Total::Given(total) => Some(total),
            Total::None => None,
        };
        // the sums' column as wide as the widest, the labels taking the rest, 16 across
        let sums: Vec<(String, Arc<Galley>)> = self
            .items
            .iter()
            .map(|item| {
                let written = format.write(item.amount);
                let ink = if item.amount < 0 { t.color("good-ink") } else { fg };
                let galley = figures(ui, &body, body.weight, &written, ink, false);
                (written, galley)
            })
            .collect();
        let total_sum = total.map(|total| {
            let written = format.write(total);
            let galley = figures(ui, &body, strong, &written, fg, false);
            (written, galley)
        });
        let column = sums
            .iter()
            .chain(total_sum.iter())
            .map(|(_, g)| g.size().x)
            .fold(0.0, f32::max);
        let width = ui.available_width();
        let room = (width - column - 16.0).max(1.0);
        let lines: Vec<Laid> = self
            .items
            .iter()
            .zip(sums)
            .map(|(item, (written, sum))| Laid {
                label: wrapped(ui, &body, body.weight, &item.label, fg, room),
                detail: item
                    .detail
                    .as_ref()
                    .map(|detail| wrapped(ui, &help, help.weight, detail, muted, room)),
                said: match &item.detail {
                    Some(detail) => format!("{} {detail}: {written}", item.label),
                    None => format!("{}: {written}", item.label),
                },
                sum,
            })
            .collect();
        let total_line = total_sum.map(|(written, sum)| {
            let label = self.total_label.clone().unwrap_or_else(|| words.total.clone());
            Laid {
                said: format!("{label}: {written}"),
                label: wrapped(ui, &body, strong, &label, fg, room),
                detail: None,
                sum,
            }
        });
        let note = self
            .note
            .as_ref()
            .map(|note| wrapped(ui, &help, help.weight, note, muted, width));
        // the height: lines 6 apart, the rule 10 under the last (6 and 4 more) and the total 10
        // under it, the note 6 under the list
        let mut height: f32 = lines.iter().map(Laid::height).sum::<f32>() + 6.0 * lines.len().saturating_sub(1) as f32;
        if let Some(total) = &total_line {
            if !lines.is_empty() {
                height += 10.0;
            }
            height += 1.0 + 10.0 + total.height();
        }
        if let Some(note) = &note {
            height += 6.0 + note.size().y;
        }
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let painter = ui.painter_at(rect.expand(2.0));
        let mut y = rect.top();
        let row = |ui: &mut Ui, index: usize, line: &Laid, y: f32| {
            let at = Rect::from_min_size(pos2(rect.left(), y), vec2(width, line.height()));
            painter.galley(at.min, line.label.clone(), fg);
            if let Some(detail) = &line.detail {
                painter.galley(pos2(at.left(), at.top() + line.label.size().y), detail.clone(), muted);
            }
            // the sum at the column's end, on the label's first line
            painter.galley(pos2(at.right() - line.sum.size().x, at.top()), line.sum.clone(), fg);
            let node = ui.interact(at, response.id.with(("line", index)), Sense::hover());
            node.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, &line.said));
        };
        for (index, line) in lines.iter().enumerate() {
            if index > 0 {
                y += 6.0;
            }
            row(ui, index, line, y);
            y += line.height();
        }
        if let Some(total) = &total_line {
            if !lines.is_empty() {
                y += 10.0;
            }
            painter.hline(rect.x_range(), y + 0.5, Stroke::new(1.0, t.color("border")));
            y += 11.0;
            row(ui, lines.len(), total, y);
            y += total.height();
        }
        if let Some(note) = note {
            painter.galley(pos2(rect.left(), y + 6.0), note, muted);
        }
        let label = self.label.unwrap_or_default();
        response.widget_info(|| WidgetInfo::labeled(Role::List, true, &label));
        response
    }
}
