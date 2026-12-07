//! Filters as chips, after sokkel-ui's `Patterns/Filter chip` and `Patterns/Filter bar` stories:
//! Tidevann's runs of one week and the values its toolbars filter on.

use eframe::egui::{Id, Ui, vec2};
use sokkel_egui::{
    Filter, FilterBar, FilterChip, FilterField, FilterOperator, FilterType, FilterValue, Icon, TextRole, tokens,
};

use super::State;

/// A value the story holds between frames, in egui's memory.
fn held<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, from: impl FnOnce() -> T) -> T {
    ui.data(|d| d.get_temp(Id::unique(("filters-story", key))))
        .unwrap_or_else(from)
}

fn hold<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, value: T) {
    ui.data_mut(|d| d.insert_temp(Id::unique(("filters-story", key)), value));
}

fn options(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values.iter().map(|(v, l)| ((*v).to_owned(), (*l).to_owned())).collect()
}

fn same(values: &[&str]) -> Vec<(String, String)> {
    values.iter().map(|v| ((*v).to_owned(), (*v).to_owned())).collect()
}

const STATUSES: [(&str, &str); 6] = [
    ("succeeded", "Succeeded"),
    ("failed", "Failed"),
    ("running", "Running"),
    ("queued", "Queued"),
    ("cancelled", "Cancelled"),
    ("skipped", "Skipped"),
];
const JOBS: [&str; 5] = [
    "nightly-export",
    "sync-inventory",
    "rebuild-index",
    "send-digest",
    "import-orders",
];
const PEOPLE: [&str; 4] = ["ada", "grace", "linus", "margaret"];
const PERIODS: [(&str, &str); 4] = [
    ("24h", "Last 24 hours"),
    ("7d", "Last 7 days"),
    ("30d", "Last 30 days"),
    ("90d", "Last 90 days"),
];
const REGIONS: [&str; 28] = [
    "Austria", "Bhutan", "Bolivia", "Cambodia", "Chile", "Ecuador", "Estonia", "Fiji", "Ghana", "Iceland", "Ireland",
    "Kenya", "Kiribati", "Laos", "Malawi", "Mongolia", "Nepal", "Norway", "Palau", "Paraguay", "Peru", "Portugal",
    "Rwanda", "Samoa", "Senegal", "Tonga", "Uruguay", "Vanuatu",
];

/// The status ink a run state's dot is drawn in.
fn status_token(state: &str) -> &'static str {
    match state {
        "succeeded" => "status-succeeded",
        "failed" => "status-failed",
        "running" => "status-running",
        "queued" => "status-queued",
        "cancelled" => "status-cancelled",
        _ => "status-skipped",
    }
}

/// A run state's dot, 8 across in its status ink, as a status chip leads with it.
fn status_dot(painter: &eframe::egui::Painter, rect: eframe::egui::Rect, state: &str) {
    let t = tokens(painter.ctx());
    let color = t.color_or(status_token(state), t.color("muted-foreground"));
    painter.circle_filled(rect.center(), 4.0, color);
}

/// One chip that holds its own choice, as the web's `defaultSelected`.
#[allow(clippy::too_many_arguments)]
fn chip(
    ui: &mut Ui,
    key: &str,
    facet: &str,
    values: &[(String, String)],
    multiple: bool,
    chosen: &[&str],
    icon: Option<Icon>,
    open: bool,
    dots: bool,
) {
    let mut selected: Vec<String> = held(ui, key, || chosen.iter().map(|v| (*v).to_owned()).collect());
    let mut chip = FilterChip::new(("filter-chip-story", key), facet)
        .options(values, &mut selected)
        .multiple(multiple)
        .default_open(open);
    if let Some(icon) = icon {
        chip = chip.icon(icon);
    }
    if dots {
        chip = chip.option_mark(status_dot);
    }
    chip.show(ui);
    hold(ui, key, selected);
}

/// A specimen: the chip over a quiet caption naming it.
fn specimen(ui: &mut Ui, label: &str, draw: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        draw(ui);
        ui.label(TextRole::Help.rich(&t, label).color(t.color("muted-foreground")));
    });
}

/// Chips not yet set: each offers its facet with a chevron, and opens the facet's values.
pub fn chip_unset(_: &mut State, ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        chip(
            ui,
            "unset-status",
            "Status",
            &options(&STATUSES),
            false,
            &[],
            None,
            false,
            true,
        );
        chip(ui, "unset-job", "Job", &same(&JOBS), true, &[], None, false, false);
        chip(
            ui,
            "unset-by",
            "Started by",
            &same(&PEOPLE),
            true,
            &[],
            None,
            false,
            false,
        );
        chip(
            ui,
            "unset-period",
            "Period",
            &options(&PERIODS),
            false,
            &[],
            None,
            false,
            false,
        );
    });
}

/// Chips set to one value, to two, and to more than two, which says the first and how many more;
/// and one with an icon before its facet.
pub fn chip_set(_: &mut State, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 32.0;
        specimen(ui, "one", |ui| {
            chip(
                ui,
                "set-one",
                "Status",
                &options(&STATUSES),
                false,
                &["failed"],
                None,
                false,
                true,
            );
        });
        specimen(ui, "two", |ui| {
            let jobs = same(&JOBS);
            chip(
                ui,
                "set-two",
                "Job",
                &jobs,
                true,
                &["nightly-export", "send-digest"],
                None,
                false,
                false,
            );
        });
        specimen(ui, "more", |ui| {
            let people = same(&PEOPLE);
            chip(
                ui,
                "set-more",
                "Started by",
                &people,
                true,
                &["ada", "grace", "linus"],
                None,
                false,
                false,
            );
        });
        specimen(ui, "icon", |ui| {
            let jobs = same(&JOBS);
            chip(
                ui,
                "set-icon",
                "Job",
                &jobs,
                false,
                &["rebuild-index"],
                Some(Icon::Workflow),
                false,
                false,
            );
        });
    });
}

/// A single choice open: Any unsets the filter, and picking a state closes the menu.
pub fn chip_open(_: &mut State, ui: &mut Ui) {
    chip(
        ui,
        "open",
        "Status",
        &options(&STATUSES),
        false,
        &["failed"],
        Some(Icon::CircleDot),
        true,
        true,
    );
}

/// Several choices open: each person is ticked or unticked, and the menu stays open.
pub fn chip_several(_: &mut State, ui: &mut Ui) {
    chip(
        ui,
        "several",
        "Started by",
        &same(&PEOPLE),
        true,
        &["ada", "grace"],
        None,
        true,
        false,
    );
}

/// A long list of values: the menu holds a search over them, and the ticked ones lead it as it opens.
pub fn chip_search(_: &mut State, ui: &mut Ui) {
    chip(
        ui,
        "search",
        "Region",
        &same(&REGIONS),
        true,
        &["Kenya", "Norway"],
        None,
        true,
        false,
    );
}

/// One run of the week, as the filters read it.
pub struct Run;

/// The fields Tidevann's runs filter on, as sokkel-ui's `RUN_FIELDS`.
fn run_fields() -> Vec<FilterField<'static, Run>> {
    let none = |_: &Run| FilterValue::None;
    vec![
        FilterField::new("job", "Job", FilterType::Set, none)
            .options(same(&JOBS))
            .icon(Icon::Workflow),
        FilterField::new("state", "State", FilterType::Set, none)
            .options(options(&STATUSES))
            .icon(Icon::CircleDot)
            .option_mark(status_dot),
        FilterField::new("by", "Started by", FilterType::Set, none)
            .options(same(&["schedule", "ada", "grace", "linus", "margaret"]))
            .icon(Icon::User),
        FilterField::new("started", "Started", FilterType::Date, none).icon(Icon::CalendarDays),
        FilterField::new("duration", "Duration", FilterType::Number, none)
            .unit("s")
            .operators([FilterOperator::AtLeast, FilterOperator::AtMost, FilterOperator::Between])
            .icon(Icon::Timer),
        FilterField::new("region", "Region", FilterType::Set, none)
            .options(same(&REGIONS))
            .icon(Icon::Globe),
        FilterField::new("run", "Run", FilterType::Text, none).icon(Icon::Hash),
    ]
}

/// One filter of each kind: a set, a date range, a number bound and text.
fn set_filters() -> Vec<Filter> {
    vec![
        Filter::new("state", FilterOperator::OneOf, ["failed", "cancelled"]),
        Filter::new("job", FilterOperator::OneOf, ["nightly-export"]),
        Filter::new("started", FilterOperator::Between, ["2026-11-02", "2026-11-08"]),
        Filter::new("duration", FilterOperator::AtLeast, ["60"]),
        Filter::new("run", FilterOperator::Contains, ["8f3a"]),
    ]
}

/// A bar holding its own filters, as the web's `defaultFilters`.
fn bar(ui: &mut Ui, key: &str, filters: Vec<Filter>, menu: bool, editing: Option<&str>) {
    let fields = run_fields();
    let mut held_filters: Vec<Filter> = held(ui, key, || filters);
    let mut bar = FilterBar::new(("filter-bar-story", key), &fields, &mut held_filters).default_menu_open(menu);
    if let Some(field) = editing {
        bar = bar.default_editing(field);
    }
    bar.show(ui);
    hold(ui, key, held_filters);
}

/// Nothing set: the bar is the one button that adds a filter.
pub fn bar_empty(_: &mut State, ui: &mut Ui) {
    bar(ui, "empty", Vec::new(), false, None);
}

/// A filter of each kind set, each chip saying its field, how it compares and its value, with
/// Clear all after them.
pub fn bar_set(_: &mut State, ui: &mut Ui) {
    bar(ui, "set", set_filters(), false, None);
}

/// The menu of fields open; choosing one adds its filter and opens its editor.
pub fn bar_fields(_: &mut State, ui: &mut Ui) {
    bar(ui, "fields", set_filters()[..1].to_vec(), true, None);
}

/// A set's editor: any of or none of, over its values to tick.
pub fn bar_editing(_: &mut State, ui: &mut Ui) {
    bar(ui, "editing", set_filters()[..2].to_vec(), false, Some("state"));
}

/// A date range's editor: between, after or before, with the two days of the range.
pub fn bar_range(_: &mut State, ui: &mut Ui) {
    bar(ui, "range", set_filters()[2..4].to_vec(), false, Some("started"));
}

/// A number's editor: at least, at most or between, in the field's unit.
pub fn bar_bound(_: &mut State, ui: &mut Ui) {
    bar(ui, "bound", set_filters()[2..4].to_vec(), false, Some("duration"));
}

/// A set too long to scan, its values narrowed by the search over them.
pub fn bar_long_list(_: &mut State, ui: &mut Ui) {
    bar(
        ui,
        "long",
        vec![Filter::new("region", FilterOperator::OneOf, ["Norway", "Kenya"])],
        false,
        Some("region"),
    );
}
