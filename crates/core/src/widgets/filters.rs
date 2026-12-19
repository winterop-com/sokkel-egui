//! Filters on a listing and the views it is saved as, after sokkel-ui's `lib/filters`,
//! `lib/list-views`, `FilterBar` and `SavedViews`: what a filter holds and how rows are matched
//! against it, the bar of chips that sets them, and the menu of the listing's saved setups.

use egui::{
    Id, Popup, PopupCloseBehavior, RectAlign, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, WidgetText, pos2,
    vec2,
};

use super::filter_chip::{ListRow, Marks, OptionList};
use super::{Button, ButtonSize, ButtonVariant, DateField, FilterChip, Input, Segmented, popup_frame};
use crate::dates::{ISO_DATE, format_date, read_date};
use crate::words::{Catalog, say};
use crate::{Day, Icon, TextRole, icons, tokens};

/// What a field holds, which decides the operators it offers and the editor it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterType {
    Text,
    Set,
    Number,
    Date,
}

/// How a filter compares, named as the web names it (`atMost`) where it is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilterOperator {
    Is,
    IsNot,
    Contains,
    OneOf,
    NoneOf,
    Between,
    AtLeast,
    AtMost,
    After,
    Before,
}

impl FilterType {
    /// The operators the type offers, the first the one a new filter starts with.
    pub fn operators(self) -> &'static [FilterOperator] {
        use FilterOperator::*;
        match self {
            FilterType::Text => &[Contains, Is, IsNot],
            FilterType::Set => &[OneOf, NoneOf],
            FilterType::Number => &[Between, AtLeast, AtMost],
            FilterType::Date => &[Between, After, Before],
        }
    }
}

/// One filter: the field it is on, how it compares, and what with, as strings: a number in plain
/// decimals, a day as `YYYY-MM-DD`; `Between` holds its two ends, either empty for an open end.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Filter {
    pub field: String,
    pub operator: FilterOperator,
    pub values: Vec<String>,
}

impl Filter {
    pub fn new(
        field: impl Into<String>,
        operator: FilterOperator,
        values: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            field: field.into(),
            operator,
            values: values.into_iter().map(Into::into).collect(),
        }
    }

    /// Whether it says enough to filter by: a value, one end of a range, or a chosen value.
    pub fn complete(&self) -> bool {
        let first = self.values.first().map_or("", String::as_str);
        let second = self.values.get(1).map_or("", String::as_str);
        match self.operator {
            FilterOperator::OneOf | FilterOperator::NoneOf => self.values.iter().any(|v| !v.is_empty()),
            FilterOperator::Between => !first.trim().is_empty() || !second.trim().is_empty(),
            _ => !first.trim().is_empty(),
        }
    }

    /// The filter moved to another operator, keeping what still fits.
    pub fn with_operator(&self, operator: FilterOperator) -> Self {
        let range = |one: FilterOperator| one == FilterOperator::Between;
        let mut next = self.clone();
        if operator == self.operator {
            return next;
        }
        next.operator = operator;
        if range(operator) && !range(self.operator) {
            next.values = vec![self.values.first().cloned().unwrap_or_default(), String::new()];
        } else if !range(operator) && range(self.operator) {
            next.values = self
                .values
                .iter()
                .find(|v| !v.trim().is_empty())
                .cloned()
                .into_iter()
                .collect();
        }
        next
    }
}

/// A field's value in a row, as the matching reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum FilterValue {
    Text(String),
    Number(f64),
    /// A day as `YYYY-MM-DD`.
    Day(String),
    Set(Vec<String>),
    None,
}

/// Whether a row's value passes one filter, as the web's `matchesFilter`: text without case, a set
/// by any chosen value, a number or a day within a range with its ends, `After` and `Before`
/// leaving the day itself out. A filter that does not say enough passes everything.
pub fn matches_filter(value: &FilterValue, filter: &Filter, kind: FilterType) -> bool {
    if !filter.complete() {
        return true;
    }
    let first = filter.values.first().map_or("", String::as_str).trim();
    let second = filter.values.get(1).map_or("", String::as_str).trim();
    use FilterOperator::*;
    if matches!(kind, FilterType::Text | FilterType::Set) {
        let fold = |s: &str| s.trim().to_lowercase();
        let texts: Vec<String> = match value {
            FilterValue::Text(t) | FilterValue::Day(t) => vec![fold(t)],
            FilterValue::Number(n) => vec![n.to_string()],
            FilterValue::Set(values) => values.iter().map(|v| fold(v)).collect(),
            FilterValue::None => Vec::new(),
        };
        let wanted: Vec<String> = filter
            .values
            .iter()
            .filter(|v| !v.is_empty())
            .map(|v| fold(v))
            .collect();
        let first = wanted.first().cloned().unwrap_or_default();
        return match filter.operator {
            Is => texts.contains(&first),
            IsNot => !texts.contains(&first),
            Contains => texts.iter().any(|t| t.contains(&first)),
            OneOf => texts.iter().any(|t| wanted.contains(t)),
            NoneOf => !texts.iter().any(|t| wanted.contains(t)),
            _ => true,
        };
    }
    // a number compared as one, a day as `YYYY-MM-DD`, which sorts as text
    let order = |a: &str, b: &str| -> Option<std::cmp::Ordering> {
        if kind == FilterType::Date {
            Some(
                a.chars()
                    .take(10)
                    .collect::<String>()
                    .cmp(&b.chars().take(10).collect::<String>()),
            )
        } else {
            a.parse::<f64>().ok()?.partial_cmp(&b.parse::<f64>().ok()?)
        }
    };
    let own = match value {
        FilterValue::Number(n) => n.to_string(),
        FilterValue::Day(d) | FilterValue::Text(d) => d.clone(),
        _ => return false,
    };
    // a value a range cannot read fails it
    if order(&own, &own).is_none() {
        return false;
    }
    let against =
        |end: &str, keep: fn(std::cmp::Ordering) -> bool| end.is_empty() || order(&own, end).is_some_and(keep);
    use std::cmp::Ordering::{Equal, Greater, Less};
    match filter.operator {
        Between => against(first, |o| o != Less) && against(second, |o| o != Greater),
        AtLeast => against(first, |o| o != Less),
        AtMost => against(first, |o| o != Greater),
        After => against(first, |o| o == Greater),
        Before => against(first, |o| o == Less),
        Is => against(first, |o| o == Equal),
        IsNot => against(first, |o| o != Equal),
        _ => true,
    }
}

/// Says one of a field's values on its chip.
pub type SaidValue<'a> = Box<dyn Fn(&str) -> String + 'a>;

/// One field a listing filters on: what it is called, what it holds, and how a row gives it.
pub struct FilterField<'a, T> {
    pub id: String,
    pub label: String,
    pub kind: FilterType,
    /// A set's values and their labels, which its editor lists to tick.
    pub options: Vec<(String, String)>,
    /// The operators offered, the first the one a new filter starts with; the type's own when empty.
    pub operators: Vec<FilterOperator>,
    pub icon: Option<Icon>,
    /// A number's unit, said after it on the chip and at its field's end: `s`, `rows`.
    pub unit: Option<String>,
    /// Says one of the field's values on the chip, such as a number in its own format.
    pub format: Option<SaidValue<'a>>,
    /// The field's value in a row.
    pub value: Box<dyn Fn(&T) -> FilterValue + 'a>,
    /// Paints a set's option's mark before its label in the editor, given the option's value.
    pub option_mark: Option<OptionMark<'a>>,
}

/// Paints a set's option's mark into a 16 square, given the option's value.
pub type OptionMark<'a> = Box<dyn Fn(&egui::Painter, egui::Rect, &str) + 'a>;

/// What a chip's menu row draws in place of its label: the painter, the room, the value and the ink.
pub type OptionRow<'a> = Box<dyn Fn(&egui::Painter, egui::Rect, &str, egui::Color32) + 'a>;

impl<'a, T> FilterField<'a, T> {
    pub fn new(id: &str, label: &str, kind: FilterType, value: impl Fn(&T) -> FilterValue + 'a) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            options: Vec::new(),
            operators: Vec::new(),
            icon: None,
            unit: None,
            format: None,
            value: Box::new(value),
            option_mark: None,
        }
    }

    pub fn options(mut self, options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        self.options = options.into_iter().map(|(v, l)| (v.into(), l.into())).collect();
        self
    }

    pub fn operators(mut self, operators: impl IntoIterator<Item = FilterOperator>) -> Self {
        self.operators = operators.into_iter().collect();
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A number's unit, said after it on the chip and at the end of its field: `s`, `rows`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// A mark before each of a set's options in its editor, as the web's option `icon`: a dot in
    /// the option's color, a glyph of its kind; painted into a 16 square for the option's value.
    pub fn option_mark(mut self, paint: impl Fn(&egui::Painter, egui::Rect, &str) + 'a) -> Self {
        self.option_mark = Some(Box::new(paint));
        self
    }

    pub fn format(mut self, format: impl Fn(&str) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    fn offered(&self) -> Vec<FilterOperator> {
        if self.operators.is_empty() {
            self.kind.operators().to_vec()
        } else {
            self.operators.clone()
        }
    }
}

/// The rows that pass every filter, in their order, as the web's `filterRows`.
pub fn filter_rows<'r, T>(
    rows: impl IntoIterator<Item = &'r T>,
    filters: &[Filter],
    fields: &[FilterField<'_, T>],
) -> Vec<&'r T>
where
    T: 'r,
{
    let rules: Vec<(&Filter, &FilterField<'_, T>)> = filters
        .iter()
        .filter(|f| f.complete())
        .filter_map(|f| fields.iter().find(|field| field.id == f.field).map(|field| (f, field)))
        .collect();
    rows.into_iter()
        .filter(|row| {
            rules
                .iter()
                .all(|(f, field)| matches_filter(&(field.value)(row), f, field.kind))
        })
        .collect()
}

/// Whether two lists of filters filter alike: the same complete filters, in any order.
pub fn same_filters(a: &[Filter], b: &[Filter]) -> bool {
    let keys = |filters: &[Filter]| {
        let mut keys: Vec<String> = filters
            .iter()
            .filter(|f| f.complete())
            .map(|f| {
                let mut values: Vec<String> = f.values.iter().map(|v| v.trim().to_owned()).collect();
                if matches!(f.operator, FilterOperator::OneOf | FilterOperator::NoneOf) {
                    values.retain(|v| !v.is_empty());
                    values.sort();
                }
                format!("{}|{:?}|{}", f.field, f.operator, values.join("\u{1}"))
            })
            .collect();
        keys.sort();
        keys
    };
    keys(a) == keys(b)
}

/// How a listing is set up, as sokkel-ui's `ListViewState`: its filters, its sort (a column's id
/// and whether it rises), its hidden columns' ids, the columns' order (a column not named follows
/// in its own order) and the widths they were dragged to. Kept as the web keeps it: the sort as
/// `{ column, direction }` or null.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ListViewState {
    pub filters: Vec<Filter>,
    #[serde(with = "view_sort")]
    pub sort: Option<(String, bool)>,
    pub hidden: Vec<String>,
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default)]
    pub widths: std::collections::BTreeMap<String, f32>,
}

impl ListViewState {
    /// Whether the listing now differs from this saved setup, as the web's `viewChanges` finds any:
    /// its complete filters in any order, its sort, its hidden columns in any order, the order, and
    /// the widths to the pixel.
    pub fn differs(&self, now: &ListViewState) -> bool {
        let hidden = |s: &ListViewState| {
            let mut h = s.hidden.clone();
            h.sort();
            h.dedup();
            h
        };
        let widths = |s: &ListViewState| -> Vec<(String, i64)> {
            s.widths
                .iter()
                .map(|(id, width)| (id.clone(), width.round() as i64))
                .collect()
        };
        !same_filters(&self.filters, &now.filters)
            || self.sort != now.sort
            || hidden(self) != hidden(now)
            || self.order != now.order
            || widths(self) != widths(now)
    }
}

/// A view's sort as the web keeps it: `{ "column": id, "direction": "asc" | "desc" }`, or null.
mod view_sort {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    struct ViewSort {
        column: String,
        direction: String,
    }

    pub fn serialize<S: Serializer>(sort: &Option<(String, bool)>, serializer: S) -> Result<S::Ok, S::Error> {
        sort.as_ref()
            .map(|(column, rises)| ViewSort {
                column: column.clone(),
                direction: if *rises { "asc" } else { "desc" }.to_owned(),
            })
            .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<(String, bool)>, D::Error> {
        let sort = Option::<ViewSort>::deserialize(deserializer)?;
        Ok(sort.map(|one| (one.column, one.direction != "desc")))
    }
}

/// How each operator is said, in the editor and on the chip, each looked up by its id
/// (`filterBar.operators.atLeast`) in the app's [`Catalog`].
#[derive(Clone, Debug)]
pub struct FilterOperatorWords {
    pub is: String,
    pub is_not: String,
    pub contains: String,
    pub one_of: String,
    pub none_of: String,
    pub between: String,
    pub at_least: String,
    pub at_most: String,
    pub after: String,
    pub before: String,
}

impl Default for FilterOperatorWords {
    fn default() -> Self {
        use FilterOperator::*;
        Self {
            is: operator_word(Is).into(),
            is_not: operator_word(IsNot).into(),
            contains: operator_word(Contains).into(),
            one_of: operator_word(OneOf).into(),
            none_of: operator_word(NoneOf).into(),
            between: operator_word(Between).into(),
            at_least: operator_word(AtLeast).into(),
            at_most: operator_word(AtMost).into(),
            after: operator_word(After).into(),
            before: operator_word(Before).into(),
        }
    }
}

impl FilterOperatorWords {
    /// How `operator` is said.
    pub fn say(&self, operator: FilterOperator) -> &str {
        use FilterOperator::*;
        match operator {
            Is => &self.is,
            IsNot => &self.is_not,
            Contains => &self.contains,
            OneOf => &self.one_of,
            NoneOf => &self.none_of,
            Between => &self.between,
            AtLeast => &self.at_least,
            AtMost => &self.at_most,
            After => &self.after,
            Before => &self.before,
        }
    }
}

/// The words a filter bar says, each looked up by its id (`filterBar.add`) in the app's
/// [`Catalog`]; a phrase names its arguments in braces.
#[derive(Clone, Debug)]
pub struct FilterBarWords {
    /// The button that adds the first filter (`filterBar.add`).
    pub add: String,
    /// The same button once filters are set, drawn as an icon (`filterBar.addMore`).
    pub add_more: String,
    /// The search over the menu of fields (`filterBar.fields`).
    pub fields: String,
    /// Said when the search matches no field (`filterBar.noField`).
    pub no_field: String,
    /// Removes every filter (`filterBar.clear`).
    pub clear: String,
    /// A chip's remove button, with the field (`filterBar.remove`): "Remove {field}".
    pub remove: String,
    /// The bar's name for a screen reader (`filterBar.label`).
    pub label: String,
    /// How each operator is said (`filterBar.operators.*`).
    pub operators: FilterOperatorWords,
    /// The editor's operator choice, for a screen reader (`filterBar.operator`).
    pub operator: String,
    /// The value's field, for a screen reader (`filterBar.value`).
    pub value: String,
    /// A range's two fields (`filterBar.from`, `filterBar.to`).
    pub from: String,
    pub to: String,
    /// A date range open at its end or its start, said on the chip: `from Nov 2`, `until Nov 8`
    /// (`filterBar.since`, `filterBar.until`).
    pub since: String,
    pub until: String,
    /// The search over a set's values (`filterBar.search`).
    pub search: String,
    /// Said when the search matches no value (`filterBar.empty`).
    pub empty: String,
    /// Said after the first value when more than two are chosen (`filterBar.more`): "+{count}".
    pub more: String,
    /// A range's two ends said on the chip (`filterBar.range`): "{from} – {to}".
    pub range: String,
}

impl Default for FilterBarWords {
    fn default() -> Self {
        Self {
            add: "Filter".into(),
            add_more: "Add filter".into(),
            fields: "Filter by".into(),
            no_field: "No field matches.".into(),
            clear: "Clear all".into(),
            remove: "Remove {field}".into(),
            label: "Filters".into(),
            operators: FilterOperatorWords::default(),
            operator: "Compare".into(),
            value: "Value".into(),
            from: "From".into(),
            to: "To".into(),
            since: "from".into(),
            until: "until".into(),
            search: "Search".into(),
            empty: "Nothing matches.".into(),
            more: "+{count}".into(),
            range: "{from} – {to}".into(),
        }
    }
}

impl FilterBarWords {
    /// The words as `catalog` holds them under `filterBar.*`, English where it lacks one.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        let word = |key: &str, english: &str| catalog.word(&format!("filterBar.{key}"), english);
        let o = &english.operators;
        let operator = |key: &str, english: &str| word(&format!("operators.{key}"), english);
        Self {
            add: word("add", &english.add),
            add_more: word("addMore", &english.add_more),
            fields: word("fields", &english.fields),
            no_field: word("noField", &english.no_field),
            clear: word("clear", &english.clear),
            remove: word("remove", &english.remove),
            label: word("label", &english.label),
            operators: FilterOperatorWords {
                is: operator("is", &o.is),
                is_not: operator("isNot", &o.is_not),
                contains: operator("contains", &o.contains),
                one_of: operator("oneOf", &o.one_of),
                none_of: operator("noneOf", &o.none_of),
                between: operator("between", &o.between),
                at_least: operator("atLeast", &o.at_least),
                at_most: operator("atMost", &o.at_most),
                after: operator("after", &o.after),
                before: operator("before", &o.before),
            },
            operator: word("operator", &english.operator),
            value: word("value", &english.value),
            from: word("from", &english.from),
            to: word("to", &english.to),
            since: word("since", &english.since),
            until: word("until", &english.until),
            search: word("search", &english.search),
            empty: word("empty", &english.empty),
            more: word("more", &english.more),
            range: word("range", &english.range),
        }
    }

    /// A chip's remove button's name for `field`.
    pub fn remove_for(&self, field: &str) -> String {
        say(&self.remove, &[("field", field)])
    }
}

/// How an operator is said in English, in the editor and on the chip.
pub fn operator_word(operator: FilterOperator) -> &'static str {
    use FilterOperator::*;
    match operator {
        Is => "is",
        IsNot => "is not",
        Contains => "contains",
        OneOf => "is any of",
        NoneOf => "is none of",
        Between => "between",
        AtLeast => "at least",
        AtMost => "at most",
        After => "after",
        Before => "before",
    }
}

/// A day (`YYYY-MM-DD`) said short: `Nov 2`.
fn short_day(value: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let parts: Vec<i32> = value.split('-').filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [_, m, d] if (1..=12).contains(m) => format!("{} {d}", MONTHS[(*m - 1) as usize]),
        _ => value.to_owned(),
    }
}

/// A number typed as text said as `en-US` writes it, with its unit; text that is not a number as it is.
fn say_number(value: &str, unit: Option<&str>) -> String {
    let said = value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && !value.trim().is_empty())
        .map_or_else(|| value.to_owned(), crate::numbers::locale_number);
    match unit {
        Some(unit) => format!("{said} {unit}"),
        None => said,
    }
}

/// How a filter is said on its chip, as the web's `saidFilter`: the operator, then its value.
pub fn said_filter<T>(filter: &Filter, field: &FilterField<'_, T>, words: &FilterBarWords) -> (String, String) {
    let one = |value: &str| match &field.format {
        Some(format) => format(value),
        None => match field.kind {
            FilterType::Date => short_day(value),
            FilterType::Number => say_number(value, field.unit.as_deref()),
            _ => value.to_owned(),
        },
    };
    let chosen: Vec<String> = filter.values.iter().filter(|v| !v.is_empty()).cloned().collect();
    use FilterOperator::*;
    match filter.operator {
        OneOf | NoneOf => {
            let options: Vec<(String, String)> = if field.options.is_empty() {
                chosen.iter().map(|v| (v.clone(), v.clone())).collect()
            } else {
                field.options.clone()
            };
            let value = super::said_options(&options, &chosen, &words.more).unwrap_or_default();
            let single = chosen.len() == 1;
            let operator = match (filter.operator, single) {
                (OneOf, true) => Is,
                (OneOf, false) => OneOf,
                (_, true) => IsNot,
                _ => NoneOf,
            };
            (words.operators.say(operator).into(), value)
        }
        Between => {
            let from = filter.values.first().map_or("", |v| v.trim());
            let to = filter.values.get(1).map_or("", |v| v.trim());
            let date = field.kind == FilterType::Date;
            if !from.is_empty() && !to.is_empty() {
                // a number range says its unit once, at its end
                let start = if field.kind == FilterType::Number && field.format.is_none() {
                    say_number(from, None)
                } else {
                    one(from)
                };
                (String::new(), say(&words.range, &[("from", &start), ("to", &one(to))]))
            } else if !from.is_empty() {
                (
                    if date {
                        words.since.clone()
                    } else {
                        words.operators.at_least.clone()
                    },
                    one(from),
                )
            } else {
                (
                    if date {
                        words.until.clone()
                    } else {
                        words.operators.at_most.clone()
                    },
                    if to.is_empty() { String::new() } else { one(to) },
                )
            }
        }
        _ => (
            words.operators.say(filter.operator).into(),
            chosen.first().map_or(String::new(), |v| one(v)),
        ),
    }
}

/// Filters on a listing, as sokkel-ui's `FilterBar`: each a [`FilterChip`] that says what it keeps
/// (the field, how it compares and the value) with a button that takes it away. Filter adds one
/// from a menu of the fields (with a search over more than eight); choosing a field adds its
/// filter and opens its editor at once. The editor offers the field's operators over its value,
/// which applies as it is changed; Enter in a value's field closes it, and closing it with nothing
/// filled in takes its filter away. Clear all removes every filter. Add and Clear all wrap
/// together after the last chip. A date's value, and a between's From and To, are each a
/// [`DateField`] with its calendar, the filter's text read as a day and written back as
/// `YYYY-MM-DD`.
pub struct FilterBar<'a, 'f, T> {
    id: Id,
    fields: &'a [FilterField<'f, T>],
    filters: &'a mut Vec<Filter>,
    words: Option<FilterBarWords>,
    default_menu_open: bool,
    default_editing: Option<String>,
    today: Option<Day>,
}

impl<'a, 'f, T> FilterBar<'a, 'f, T> {
    pub fn new(id: impl egui::AsIdSalt, fields: &'a [FilterField<'f, T>], filters: &'a mut Vec<Filter>) -> Self {
        Self {
            id: Id::unique(id),
            fields,
            filters,
            words: None,
            default_menu_open: false,
            default_editing: None,
            today: None,
        }
    }

    /// The day a date's calendar marks as today and opens on when the filter holds none; the
    /// system clock's (UTC) when not given.
    pub fn today(mut self, today: Day) -> Self {
        self.today = Some(today);
        self
    }

    /// The bar's words, over the catalog's.
    pub fn words(mut self, words: FilterBarWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Opens the menu of fields at first.
    pub fn default_menu_open(mut self, open: bool) -> Self {
        self.default_menu_open = open;
        self
    }

    /// The field whose filter's editor is open at first.
    pub fn default_editing(mut self, field: impl Into<String>) -> Self {
        self.default_editing = Some(field.into());
        self
    }

    /// Draws the bar; true when the filters changed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| FilterBarWords::from_catalog(&Catalog::of(&ctx)));
        let before = self.filters.clone();
        let editing_id = self.id.with("editing");
        let fields_popup = self.id.with("fields");
        let seen_id = self.id.with("seen");
        let first = !ctx.data(|d| d.get_temp::<bool>(seen_id).unwrap_or(false));
        ctx.data_mut(|d| d.insert_temp(seen_id, true));
        let mut editing: Option<String> = if first {
            self.default_editing.clone()
        } else {
            ctx.data(|d| d.get_temp(editing_id)).flatten()
        };
        if first && self.default_menu_open {
            Popup::open_id(&ctx, fields_popup);
        }
        let control = super::finger_tall(&ctx, &t, t.density("control"));
        let today = self.today.unwrap_or_else(Day::today);
        let shown = ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            let mut remove = None;
            let mut focus_add = false;
            // each chip's face, by its filter's place, for the focus a removal by the keys moves on to
            let mut faces: Vec<Option<Response>> = vec![None; self.filters.len()];
            let mut keyed_removal = false;
            for index in 0..self.filters.len() {
                let Some(field) = self.fields.iter().find(|f| f.id == self.filters[index].field) else {
                    continue;
                };
                let (operator, value) = if self.filters[index].complete() {
                    said_filter(&self.filters[index], field, &words)
                } else {
                    (String::new(), String::new())
                };
                let chip_id = self.id.with(("chip", &field.id));
                let mut open = editing.as_deref() == Some(field.id.as_str());
                let mut done = false;
                let filter = &mut self.filters[index];
                let words = &words;
                let mut chip = FilterChip::new(chip_id, &field.label)
                    .operator(operator)
                    .value(value)
                    .removable(true)
                    .remove_label(words.remove_for(&field.label))
                    .editor_label(&field.label)
                    .open(&mut open)
                    .editor(|ui| done = editor(ui, field, filter, words, chip_id, today));
                if let Some(icon) = field.icon {
                    chip = chip.icon(icon);
                }
                let chip = chip.show(ui);
                faces[index] = Some(chip.face.clone());
                if !chip.open {
                    ctx.data_mut(|d| d.insert_temp(chip_id.with("editor-shown"), false));
                }
                if chip.cleared {
                    remove = Some(index);
                    keyed_removal = chip.remove.as_ref().is_some_and(Response::has_focus);
                }
                let mine = editing.as_deref() == Some(field.id.as_str());
                if chip.open && !mine && !done {
                    editing = Some(field.id.clone());
                } else if mine && (done || chip.closed || !chip.open) {
                    // it closed: an editor left with nothing filled in takes its filter away
                    if done {
                        Popup::close_id(&ctx, FilterChip::popup_id(chip_id));
                    }
                    editing = None;
                    if !self.filters[index].complete() {
                        remove = Some(index);
                        focus_add = focus_add || chip.face.has_focus();
                    }
                }
            }
            if let Some(index) = remove {
                self.filters.remove(index);
                if keyed_removal {
                    // removed by its keys: the focus goes on to the next chip, or Add after the last
                    match faces.get(index + 1..).and_then(|rest| rest.iter().flatten().next()) {
                        Some(next) => next.request_focus(),
                        None => focus_add = true,
                    }
                }
            }

            // Filter, or plus once some are set, and Clear all: one piece that wraps together
            let empty = self.filters.is_empty();
            let lay = |ui: &Ui, text: &str| {
                WidgetText::from(TextRole::Action.rich(&t, text)).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Action.font(&t),
                )
            };
            let add_words = empty.then(|| lay(ui, &words.add));
            let add_width = match &add_words {
                Some(g) => 8.0 + 16.0 + 6.0 + g.size().x + 8.0,
                None => control,
            };
            let clear_words = (!empty).then(|| lay(ui, &words.clear));
            let clear_width = clear_words.as_ref().map(|g| 10.0 + g.size().x + 10.0);
            let (group, _) = ui.allocate_exact_size(
                vec2(add_width + clear_width.map_or(0.0, |w| 8.0 + w), control),
                Sense::hover(),
            );
            let add_rect = egui::Rect::from_min_size(group.min, vec2(add_width, control));
            let add = ui.interact(add_rect, self.id.with("add"), Sense::click());
            let add_name = if empty { &words.add } else { &words.add_more };
            add.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, add_name));
            let add = if empty { add } else { add.on_hover_text(&words.add_more) };
            let was_open = Popup::is_id_open(&ctx, fields_popup);
            if add.clicked() {
                Popup::toggle_id(&ctx, fields_popup);
            }
            if add.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
                Popup::open_id(&ctx, fields_popup);
            }
            let menu_open = Popup::is_id_open(&ctx, fields_popup);
            bar_button(
                ui,
                &t,
                add_rect,
                &add,
                "add",
                menu_open,
                Some(if empty { Icon::ListFilter } else { Icon::Plus }),
                add_words,
            );
            if let (Some(galley), Some(width)) = (clear_words, clear_width) {
                let rect = egui::Rect::from_min_size(pos2(add_rect.right() + 8.0, group.top()), vec2(width, control));
                let clear = ui.interact(rect, self.id.with("clear"), Sense::click());
                clear.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words.clear));
                bar_button(ui, &t, rect, &clear, "clear", false, None, Some(galley));
                if clear.clicked() {
                    focus_add = focus_add || clear.has_focus();
                    self.filters.clear();
                    editing = None;
                }
            }
            // the menu of fields under Filter, a search over more than eight
            let fresh = menu_open && !was_open;
            let mut picked = None;
            Popup::new(fields_popup, ctx.clone(), add_rect, ui.layer_id())
                .open_memory(None)
                .align(RectAlign::BOTTOM_START)
                .frame(popup_frame(&t).inner_margin(0))
                .gap(4.0)
                .width(256.0)
                .accessible_name(words.add_more.clone())
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.set_width(256.0);
                    let rows: Vec<ListRow<'_>> = self
                        .fields
                        .iter()
                        .map(|field| ListRow {
                            value: &field.id,
                            label: &field.label,
                            icon: field.icon,
                            mark: None,
                            row: None,
                        })
                        .collect();
                    picked = OptionList {
                        id: fields_popup.with("list"),
                        rows: &rows,
                        chosen: &[],
                        marks: Marks::None,
                        // the web's fields menu always holds its search
                        search: Some((&words.fields, &words.no_field)),
                        width: 256.0,
                        fresh,
                    }
                    .show(ui);
                });
            if let Some(id) = picked
                && let Some(field) = self.fields.iter().find(|f| f.id == id)
            {
                Popup::close_id(&ctx, fields_popup);
                if !self.filters.iter().any(|f| f.field == field.id) {
                    let operator = field.offered()[0];
                    self.filters
                        .push(Filter::new(field.id.clone(), operator, Vec::<String>::new()));
                }
                editing = Some(field.id.clone());
            } else if was_open
                && !Popup::is_id_open(&ctx, fields_popup)
                && ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                focus_add = true;
            }
            if focus_add {
                add.request_focus();
            }
        });
        shown
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &words.label));
        ctx.data_mut(|d| d.insert_temp(editing_id, editing));
        *self.filters != before
    }
}

/// Add or Clear all: a ghost button in the bar's quiet ink, `filter-bar.base.<state>.<piece>`
/// painting it, its words (and Add's icon) centered.
#[allow(clippy::too_many_arguments)]
fn bar_button(
    ui: &Ui,
    t: &crate::Tokens,
    rect: egui::Rect,
    response: &Response,
    piece: &str,
    open: bool,
    icon: Option<Icon>,
    galley: Option<std::sync::Arc<egui::Galley>>,
) {
    let state = if open {
        "open"
    } else if response.hovered() {
        "hover"
    } else {
        "rest"
    };
    let paint = t.paint(&format!("filter-bar.base.{state}.{piece}"));
    let rest = state == "rest";
    let fill = paint.and_then(|p| p.ground).unwrap_or_else(|| {
        if rest {
            egui::Color32::TRANSPARENT
        } else {
            t.color("hover")
        }
    });
    let color = paint
        .and_then(|p| p.ink)
        .unwrap_or_else(|| t.color(if rest { "muted-foreground" } else { "foreground" }));
    let radius = t.radius("control");
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    let lead = if icon.is_some() && galley.is_some() {
        16.0 + 6.0
    } else {
        0.0
    };
    let width = lead
        + galley
            .as_ref()
            .map_or(if icon.is_some() { 16.0 } else { 0.0 }, |g| g.size().x);
    let x = rect.center().x - width / 2.0;
    if let Some(icon) = icon {
        let at = if galley.is_some() { x + 8.0 } else { rect.center().x };
        icons::paint(painter, pos2(at, rect.center().y), icon, 16.0, color);
    }
    if let Some(galley) = galley {
        painter.galley(pos2(x + lead, rect.center().y - galley.size().y / 2.0), galley, color);
    }
    if response.has_focus() {
        let (ring, width, offset) = t
            .paint(&format!("filter-bar.base.focus.{piece}"))
            .and_then(|p| p.outline)
            .unwrap_or((t.color("ring"), 2.0, 2.0));
        painter.rect_stroke(
            rect.expand(offset),
            egui::CornerRadius::from(radius.nw.saturating_add(offset as u8)),
            Stroke::new(width, ring),
            StrokeKind::Outside,
        );
    }
}

/// A date's field in a filter's editor, as the web's date input: a bare [`DateField`] named by
/// `name`, the filter's text read as a day and written back as `YYYY-MM-DD` (empty when cleared),
/// its calendar marking `today`. A range's half, too narrow for it, has no clear button (`required`
/// takes it away; a bare field marks nothing), as the browser's date input has none: its text is
/// emptied by deleting it. It answers its response.
fn date_value(
    ui: &mut Ui,
    id: Id,
    value: &mut String,
    name: &str,
    today: Day,
    focus: bool,
    clearable: bool,
) -> super::DateFieldResponse {
    let mut day = read_date(value.trim(), ISO_DATE);
    let out = DateField::new(id, name, &mut day, today)
        .bare(true)
        .required(!clearable)
        .focus(focus)
        .show_full(ui);
    if out.changed {
        *value = day.map(|d| format_date(d, ISO_DATE)).unwrap_or_default();
    }
    out
}

/// A filter's editor: its operators over its value, which applies as it is changed. True when
/// Enter in a value's field asks it to close.
fn editor<T>(
    ui: &mut Ui,
    field: &FilterField<'_, T>,
    filter: &mut Filter,
    words: &FilterBarWords,
    id: Id,
    today: Day,
) -> bool {
    let t = tokens(ui.ctx());
    let shown_id = id.with("editor-shown");
    let fresh = !ui.data(|d| d.get_temp::<bool>(shown_id).unwrap_or(false));
    ui.data_mut(|d| d.insert_temp(shown_id, true));
    let operators = field.offered();
    // whether a date's calendar is open over the editor after this frame
    let mut picking = false;
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    if operators.len() > 1 {
        let mut at = operators.iter().position(|o| *o == filter.operator).unwrap_or(0);
        egui::Frame::new().inner_margin(8).show(ui, |ui| {
            let labels: Vec<&str> = operators.iter().map(|o| words.operators.say(*o)).collect();
            let choice = ui.add(Segmented::new(&mut at, labels).fill(true));
            choice.widget_info(|| egui::WidgetInfo::labeled(egui::Role::RadioGroup, true, &words.operator));
            if choice.changed() {
                *filter = filter.with_operator(operators[at]);
            }
        });
        let y = ui.cursor().top();
        ui.painter()
            .hline(ui.max_rect().x_range(), y, Stroke::new(1.0, t.color("border")));
    }
    let number = field.kind == FilterType::Number;
    let date = field.kind == FilterType::Date;
    let invalid = |value: &str| number && !value.trim().is_empty() && value.trim().parse::<f64>().is_err();
    let unit = if number { field.unit.clone() } else { None };
    let mut done = false;
    match field.kind {
        FilterType::Set => {
            let mark = field.option_mark.as_deref();
            let rows: Vec<ListRow<'_>> = field
                .options
                .iter()
                .map(|(value, label)| ListRow {
                    value,
                    label,
                    icon: None,
                    mark,
                    row: None,
                })
                .collect();
            if rows.is_empty() {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.label(TextRole::Body.rich(&t, &words.empty).color(t.color("muted-foreground")));
                    });
            }
            let picked = OptionList {
                id: id.with("values"),
                rows: &rows,
                chosen: &filter.values,
                marks: Marks::Tick,
                // the web's set always holds its search
                search: Some((&words.search, &words.empty)),
                width: 320.0,
                fresh,
            }
            .show(ui);
            if let Some(value) = picked {
                let mut chosen: Vec<String> = filter.values.iter().filter(|v| !v.is_empty()).cloned().collect();
                if chosen.contains(&value) {
                    chosen.retain(|v| *v != value);
                } else {
                    chosen = field
                        .options
                        .iter()
                        .map(|(v, _)| v.clone())
                        .filter(|v| *v == value || chosen.contains(v))
                        .collect();
                }
                filter.values = chosen;
            }
        }
        _ if filter.operator == FilterOperator::Between => {
            while filter.values.len() < 2 {
                filter.values.push(String::new());
            }
            egui::Frame::new().inner_margin(8).show(ui, |ui| {
                ui.set_width(304.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let dash = WidgetText::from(TextRole::Body.rich(&t, "–")).into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextRole::Body.font(&t),
                    );
                    let each = ((304.0 - 16.0 - dash.size().x) / 2.0).floor();
                    let (from, to) = filter.values.split_at_mut(1);
                    if date {
                        let day_for = |ui: &mut Ui, value: &mut String, word: &str, salt: &str, focus: bool| {
                            // the frame's own height, finger tall on a phone, so both halves line up
                            let height = super::FieldSize::Md.height(ui.ctx(), &t);
                            ui.allocate_ui(vec2(each, height), |ui| {
                                ui.set_width(each);
                                date_value(ui, id.with(salt), value, word, today, focus, false)
                            })
                            .inner
                        };
                        let first = day_for(ui, &mut from[0], &words.from, "from", fresh);
                        ui.label(TextRole::Body.rich(&t, "–").color(t.color("muted-foreground")));
                        let second = day_for(ui, &mut to[0], &words.to, "to", false);
                        done = first.entered || second.entered;
                        picking = first.open || second.open;
                        return;
                    }
                    let field_for = |ui: &mut Ui, value: &mut String, word: &str, salt: &str| {
                        let bad = invalid(value);
                        let mut input = Input::new(value).placeholder(word).name(word).width(each).invalid(bad);
                        if let Some(unit) = &unit {
                            input = input.suffix(unit);
                        }
                        ui.push_id(id.with(salt), |ui| ui.add(input)).inner
                    };
                    let first = field_for(ui, &mut from[0], &words.from, "from");
                    ui.label(TextRole::Body.rich(&t, "–").color(t.color("muted-foreground")));
                    let second = field_for(ui, &mut to[0], &words.to, "to");
                    if fresh {
                        first.request_focus();
                    }
                    done = [first, second]
                        .iter()
                        .any(|r| r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                });
            });
        }
        _ => {
            if filter.values.is_empty() {
                filter.values.push(String::new());
            }
            egui::Frame::new().inner_margin(8).show(ui, |ui| {
                ui.set_width(304.0);
                if date {
                    let out = date_value(
                        ui,
                        id.with("value"),
                        &mut filter.values[0],
                        &words.value,
                        today,
                        fresh,
                        true,
                    );
                    done = out.entered;
                    picking = out.open;
                    return;
                }
                let bad = invalid(&filter.values[0]);
                let mut input = Input::new(&mut filter.values[0])
                    .name(&words.value)
                    .width(304.0)
                    .invalid(bad);
                if let Some(unit) = &unit {
                    input = input.suffix(unit);
                }
                let response = ui.add(input);
                if fresh {
                    response.request_focus();
                }
                done = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            });
        }
    }
    FilterChip::hold_editor(ui.ctx(), FilterChip::popup_id(id), picking);
    done
}

/// A listing's setup kept under a name, as sokkel-ui's `SavedView`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedView {
    pub id: String,
    pub name: String,
    pub state: ListViewState,
    /// The app's own view: picked and saved as a new one, never changed, renamed or deleted.
    pub locked: bool,
}

/// What the saved views were asked this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum SavedViewsAsked {
    /// A view picked, or the chosen one again on Reset: the app sets the listing to its state.
    Picked(String),
    /// The listing now kept in the chosen view.
    Save,
    /// The listing now kept as a new view under this name.
    SaveNew(String),
    Rename(String),
    Delete,
}

/// The words the saved views say.
#[derive(Clone, Debug)]
pub struct SavedViewsWords {
    pub views: String,
    pub none: String,
    pub changed: String,
    pub save: String,
    pub save_new: String,
    pub rename: String,
    pub delete: String,
    pub reset: String,
    pub name: String,
    pub cancel: String,
    pub name_taken: String,
    pub delete_detail: String,
}

impl Default for SavedViewsWords {
    fn default() -> Self {
        Self {
            views: "Views".into(),
            none: "Views".into(),
            changed: "Changed".into(),
            save: "Save".into(),
            save_new: "Save as new view".into(),
            rename: "Rename".into(),
            delete: "Delete".into(),
            reset: "Reset".into(),
            name: "Name".into(),
            cancel: "Cancel".into(),
            name_taken: "A view has this name already.".into(),
            delete_detail: "The listing stays as it is now.".into(),
        }
    }
}

/// The saved views of a listing, as sokkel-ui's `SavedViews`: a menu that names the chosen view,
/// lists the others to pick, and saves the listing now as a new view, renames the chosen one or
/// deletes it. While the listing differs from the chosen view the trigger says so, and Reset and
/// Save stand beside it. The app keeps the views.
pub struct SavedViews<'a> {
    id: Id,
    views: &'a [SavedView],
    chosen: Option<&'a str>,
    current: &'a ListViewState,
    words: SavedViewsWords,
}

impl<'a> SavedViews<'a> {
    pub fn new(
        id: impl egui::AsIdSalt,
        views: &'a [SavedView],
        chosen: Option<&'a str>,
        current: &'a ListViewState,
    ) -> Self {
        Self {
            id: Id::unique(id),
            views,
            chosen,
            current,
            words: SavedViewsWords::default(),
        }
    }

    pub fn words(mut self, words: SavedViewsWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Option<SavedViewsAsked> {
        let t = tokens(ui.ctx());
        let chosen = self.views.iter().find(|v| Some(v.id.as_str()) == self.chosen);
        let changed = chosen.is_some_and(|v| v.state.differs(self.current));
        let own = chosen.is_some_and(|v| !v.locked);
        let mut asked = None;
        let naming_id = self.id.with("naming");
        let mut naming: Option<(bool, String)> = ui.data(|d| d.get_temp(naming_id)).flatten();
        let deleting_id = self.id.with("deleting");
        let mut deleting = ui.data(|d| d.get_temp::<bool>(deleting_id)).unwrap_or(false);
        let trigger = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let name = chosen.map_or(self.words.none.as_str(), |v| v.name.as_str());
                let mut button = Button::new(name)
                    .icon(Icon::Bookmark)
                    .variant(ButtonVariant::Outline)
                    .trailing(Icon::ChevronDown);
                if changed {
                    button = button.note(&self.words.changed);
                }
                let trigger = ui.add(button);
                if changed {
                    if ui
                        .add(Button::new(&self.words.reset).variant(ButtonVariant::Ghost).muted(true))
                        .clicked()
                        && let Some(view) = chosen
                    {
                        asked = Some(SavedViewsAsked::Picked(view.id.clone()));
                    }
                    let locked = chosen.is_some_and(|v| v.locked);
                    if own || locked {
                        let label = if own { &self.words.save } else { &self.words.save_new };
                        if ui.add(Button::new(label).variant(ButtonVariant::Secondary)).clicked() {
                            if own {
                                asked = Some(SavedViewsAsked::Save);
                            } else {
                                naming = Some((true, String::new()));
                            }
                        }
                    }
                }
                trigger
            })
            .inner;
        let mut items = vec![super::MenuItem::Label(self.words.views.clone())];
        for view in self.views {
            let mut item = super::MenuItem::action(view.name.clone());
            if Some(view.id.as_str()) == self.chosen {
                item = item.icon(Icon::Check);
            }
            items.push(item);
        }
        items.push(super::MenuItem::Separator);
        let mut actions = Vec::new();
        if own {
            items.push(
                super::MenuItem::action(self.words.save.clone())
                    .icon(Icon::Save)
                    .disabled(!changed),
            );
            actions.push(0);
        }
        items.push(super::MenuItem::action(self.words.save_new.clone()).icon(Icon::Plus));
        actions.push(1);
        if own {
            items.push(super::MenuItem::action(self.words.rename.clone()).icon(Icon::Pencil));
            actions.push(2);
            items.push(
                super::MenuItem::action(self.words.delete.clone())
                    .icon(Icon::Trash2)
                    .destructive(),
            );
            actions.push(3);
        }
        if let Some(index) = super::DropdownMenu::new(&items).width(256.0).show(&trigger) {
            let first_action = 1 + self.views.len() + 1;
            if (1..=self.views.len()).contains(&index) {
                asked = Some(SavedViewsAsked::Picked(self.views[index - 1].id.clone()));
            } else if index >= first_action {
                match actions.get(index - first_action) {
                    Some(0) => asked = Some(SavedViewsAsked::Save),
                    Some(1) => naming = Some((true, String::new())),
                    Some(2) => naming = Some((false, chosen.map_or(String::new(), |v| v.name.clone()))),
                    Some(3) => deleting = true,
                    _ => {}
                }
            }
        }
        // a name asked under the trigger, for a new view or a rename
        if let Some((new, mut name)) = naming.take() {
            let trimmed = name.trim().to_lowercase();
            let taken = self
                .views
                .iter()
                .any(|v| v.name.trim().to_lowercase() == trimmed && (new || Some(v.id.as_str()) != self.chosen));
            let mut keep = true;
            egui::Area::new(naming_id.with("area"))
                .order(egui::Order::Foreground)
                .fixed_pos(trigger.rect.left_bottom() + vec2(0.0, 4.0))
                .show(ui.ctx(), |ui| {
                    popup_frame(&t).inner_margin(12).show(ui, |ui| {
                        ui.set_width(256.0);
                        ui.label(TextRole::Label.rich(&t, &self.words.name));
                        ui.add_space(6.0);
                        let field = ui.add(Input::new(&mut name).name(&self.words.name).width(256.0).invalid(taken));
                        if taken {
                            ui.label(
                                TextRole::Help
                                    .rich(&t, &self.words.name_taken)
                                    .color(t.color("critical-ink")),
                            );
                        }
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let label = if new { &self.words.save } else { &self.words.rename };
                            let ok = !name.trim().is_empty() && !taken;
                            if (ui.add(Button::new(label).size(ButtonSize::Sm).enabled(ok)).clicked() || enter) && ok {
                                asked = Some(if new {
                                    SavedViewsAsked::SaveNew(name.trim().to_owned())
                                } else {
                                    SavedViewsAsked::Rename(name.trim().to_owned())
                                });
                                keep = false;
                            }
                            if ui
                                .add(
                                    Button::new(&self.words.cancel)
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm),
                                )
                                .clicked()
                            {
                                keep = false;
                            }
                        });
                    });
                });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                keep = false;
            }
            if keep {
                naming = Some((new, name));
            }
        }
        if deleting && let Some(view) = chosen {
            match super::ConfirmDialog::new(
                deleting_id.with("dialog"),
                format!("Delete {}?", view.name),
                &self.words.delete,
            )
            .detail(&self.words.delete_detail)
            .destructive(true)
            .show(ui.ctx())
            {
                Some(super::ConfirmAnswer::Confirm) => {
                    asked = Some(SavedViewsAsked::Delete);
                    deleting = false;
                }
                Some(_) => deleting = false,
                None => {}
            }
        }
        ui.data_mut(|d| {
            d.insert_temp(naming_id, naming);
            d.insert_temp(deleting_id, deleting);
        });
        asked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_matched_as_the_web_matches_them() {
        let set = Filter::new("status", FilterOperator::OneOf, ["failed"]);
        assert!(matches_filter(
            &FilterValue::Text("Failed".into()),
            &set,
            FilterType::Set
        ));
        assert!(!matches_filter(
            &FilterValue::Text("paid".into()),
            &set,
            FilterType::Set
        ));
        let least = Filter::new("amount", FilterOperator::AtLeast, ["1500"]);
        assert!(matches_filter(&FilterValue::Number(1500.0), &least, FilterType::Number));
        assert!(!matches_filter(
            &FilterValue::Number(1499.0),
            &least,
            FilterType::Number
        ));
        let days = Filter::new("date", FilterOperator::Between, ["2026-11-01", ""]);
        assert!(matches_filter(
            &FilterValue::Day("2026-11-01".into()),
            &days,
            FilterType::Date
        ));
        assert!(!matches_filter(
            &FilterValue::Day("2026-10-31".into()),
            &days,
            FilterType::Date
        ));
        let after = Filter::new("date", FilterOperator::After, ["2026-11-01"]);
        assert!(!matches_filter(
            &FilterValue::Day("2026-11-01".into()),
            &after,
            FilterType::Date
        ));
        // a filter still being filled in passes everything
        let open = Filter::new("amount", FilterOperator::AtLeast, Vec::<String>::new());
        assert!(matches_filter(&FilterValue::Number(1.0), &open, FilterType::Number));
        assert!(same_filters(
            &[Filter::new("a", FilterOperator::OneOf, ["x", "y"])],
            &[Filter::new("a", FilterOperator::OneOf, ["y", "x"]), open]
        ));
    }
}
