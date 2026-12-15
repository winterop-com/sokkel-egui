//! Days, times and reporting periods a form asks for: the date field, the time field and the period
//! picker, after sokkel-ui's stories of the same names.

use eframe::egui::{Ui, vec2};
use sokkel_egui::periods::{PERIOD_TYPES, PeriodType, recent_periods};
use sokkel_egui::{DateField, Day, Field, PeriodPicker, TimeField, Zone};

use super::{State, section};

/// The day the date stories call today, as the web's do.
fn today() -> Day {
    Day::from_ymd(2026, 11, 9)
}

fn day(text: &str) -> Option<Day> {
    Day::parse(text)
}

/// What the date, time and period stories hold between frames.
pub struct DatesStory {
    pub days: [Option<Day>; 12],
    pub instant: Option<String>,
    pub times: [Option<String>; 11],
    pub periods: Vec<Option<String>>,
    pub typed: [Option<String>; 2],
}

impl Default for DatesStory {
    fn default() -> Self {
        Self {
            days: [
                day("2026-11-12"),
                None,
                day("2026-10-01"),
                day("2026-03-17"),
                day("2026-11-09"),
                day("2026-11-09"),
                day("2026-11-09"),
                day("2026-11-02"),
                day("2026-11-30"),
                day("2026-11-12"),
                day("2026-11-20"),
                day("2026-11-20"),
            ],
            instant: Some("2026-11-08T23:00:00Z".into()),
            times: [
                Some("02:00".into()),
                None,
                Some("17:30".into()),
                Some("23:59:30".into()),
                Some("22:00".into()),
                Some("23:45".into()),
                Some("23:00".into()),
                Some("09:30".into()),
                Some("06:30".into()),
                Some("06:30".into()),
                Some("06:30".into()),
            ],
            periods: PERIOD_TYPES
                .iter()
                .map(|kind| recent_periods(*kind, period_today(), 1).first().map(|p| p.id.clone()))
                .collect(),
            typed: [Some("202403".into()), Some("2026Q4".into())],
        }
    }
}

/// The column a field story stands in, as the web's `max-w-sm`.
fn column<R>(ui: &mut Ui, show: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui(vec2(384.0, 0.0), show).inner
}

pub fn date_field(state: &mut State, ui: &mut Ui) {
    let [start, until, since, created, .., shut, off] = &mut state.dates.days;
    column(ui, |ui| {
        section(ui, "A day, an empty optional one, a required one and one read only");
        DateField::new("plain-start", "First run", start, today()).show(ui);
        ui.add_space(16.0);
        DateField::new("plain-until", "Pause until", until, today())
            .help("Runs are skipped until this day.")
            .show(ui);
        ui.add_space(16.0);
        DateField::new("plain-since", "Backfill from", since, today())
            .required(true)
            .show(ui);
        ui.add_space(16.0);
        DateField::new("plain-created", "Created", created, today())
            .read_only(true)
            .show(ui);
        section(ui, "Shut while the run is paused, and disabled");
        DateField::new("shut-start", "Next run", shut, today())
            .reason(Some("grace paused nightly-export until the export is fixed."))
            .show(ui);
        ui.add_space(16.0);
        DateField::new("off-start", "Next run", off, today())
            .enabled(false)
            .show(ui);
    });
}

pub fn date_field_formats(state: &mut State, ui: &mut Ui) {
    let [.., iso, dots, us, _, _, _, _, _] = &mut state.dates.days;
    column(ui, |ui| {
        section(ui, "The same day in three formats");
        DateField::new("formats-iso", "ISO", iso, today())
            .hint("YYYY-MM-DD")
            .show(ui);
        ui.add_space(16.0);
        DateField::new("formats-dots", "Day first", dots, today())
            .hint("DD.MM.YYYY")
            .format("DD.MM.YYYY")
            .show(ui);
        ui.add_space(16.0);
        DateField::new("formats-us", "Month first", us, today())
            .hint("MM/DD/YYYY")
            .format("MM/DD/YYYY")
            .show(ui);
        section(ui, "An instant, read as its day in Oslo");
        DateField::instant(
            "formats-instant",
            "Window opens",
            &mut state.dates.instant,
            today(),
            Zone::fixed("Europe/Oslo", 60),
        )
        .hint("Europe/Oslo")
        .help("Kept as 2026-11-08T23:00:00Z, the day's first moment in Oslo.")
        .show(ui);
    });
}

pub fn date_field_bounds(state: &mut State, ui: &mut Ui) {
    let [.., early, fine, _, _, _] = &mut state.dates.days;
    let (min, max) = (Some(today()), day("2026-12-09"));
    column(ui, |ui| {
        section(ui, "Before the first day: said at once, its mark offering the bound");
        DateField::new("bounds-start", "First run", early, today())
            .description("From today, up to a month ahead.")
            .min(min)
            .max(max)
            .issue_open(Some(true))
            .show(ui);
        ui.add_space(96.0);
        section(ui, "Within the bounds");
        DateField::new("bounds-ok", "Last run", fine, today())
            .min(min)
            .max(max)
            .show(ui);
    });
}

pub fn date_field_open(state: &mut State, ui: &mut Ui) {
    let open = &mut state.dates.days[9];
    column(ui, |ui| {
        section(ui, "The calendar open on the chosen day, the days past the bounds shut");
        DateField::new("open-start", "First run", open, today())
            .min(Some(today()))
            .max(day("2026-12-09"))
            .open(Some(true))
            .show(ui);
        ui.add_space(300.0);
    });
}

pub fn time_field(state: &mut State, ui: &mut Ui) {
    let [at, quiet, twelve, seconds, zone, ..] = &mut state.dates.times;
    column(ui, |ui| {
        section(
            ui,
            "A time, an empty optional one, the 12-hour clock, seconds and a zone",
        );
        TimeField::new("plain-at", "Runs at", at).show(ui);
        ui.add_space(16.0);
        TimeField::new("plain-quiet", "Quiet from", quiet)
            .help(Some("No digest is sent after this time."))
            .show(ui);
        ui.add_space(16.0);
        TimeField::new("plain-twelve", "Digest at", twelve)
            .twelve_hour(true)
            .show(ui);
        ui.add_space(16.0);
        TimeField::new("plain-seconds", "Cut-off", seconds)
            .seconds(true)
            .required(true)
            .show(ui);
        ui.add_space(16.0);
        TimeField::new("plain-zone", "Window opens", zone)
            .zone(Some("UTC"))
            .show(ui);
    });
}

pub fn time_field_bounds(state: &mut State, ui: &mut Ui) {
    let [.., late, fine, _, _, shut, off] = &mut state.dates.times;
    column(ui, |ui| {
        section(ui, "After the latest time: said at once, as a line under the frame");
        TimeField::new("bounds-at", "Runs at", late)
            .description(Some("Within the night window."))
            .min(Some("22:00"))
            .max(Some("23:30"))
            .issues_below(true)
            .show(ui);
        ui.add_space(16.0);
        TimeField::new("bounds-ok", "Retries until", fine)
            .min(Some("22:00"))
            .max(Some("23:30"))
            .show(ui);
        section(ui, "Shut, read only and disabled");
        TimeField::new("shut-at", "Runs at", shut)
            .reason(Some("Only an admin may move sync-inventory."))
            .show(ui);
        ui.add_space(16.0);
        TimeField::new("off-at", "Runs at", off).enabled(false).show(ui);
    });
}

pub fn time_field_open(state: &mut State, ui: &mut Ui) {
    let open = &mut state.dates.times[7];
    column(ui, |ui| {
        section(ui, "The list every 15 minutes between the bounds, on the chosen time");
        TimeField::new("open-at", "Runs at", open)
            .min(Some("06:00"))
            .max(Some("22:00"))
            .step(15)
            .open(Some(true))
            .show(ui);
        ui.add_space(272.0);
    });
}

/// The day the period stories count back from, as the web's do.
fn period_today() -> Day {
    Day::from_ymd(2026, 11, 8)
}

fn period_field(ui: &mut Ui, id: &str, kind: PeriodType, value: &mut Option<String>, description: Option<&str>) {
    let mut issue = None;
    let chosen = value.clone();
    Field::new("Reporting period")
        .required(true)
        .hint(Some(kind.label()))
        .description_if(description)
        .show(ui, |ui| {
            issue = PeriodPicker::new(id, kind, value, period_today()).show(ui);
        });
    if issue.is_none() {
        let t = sokkel_egui::tokens(ui.ctx());
        ui.label(
            sokkel_egui::TextRole::Help
                .rich(&t, format!("Chosen: {}", chosen.as_deref().unwrap_or("none")))
                .color(t.color("muted-foreground")),
        );
    }
}

pub fn period_picker(state: &mut State, ui: &mut Ui) {
    ui.columns(3, |columns| {
        for (at, kind) in PERIOD_TYPES.iter().enumerate() {
            let ui = &mut columns[at % 3];
            period_field(
                ui,
                &format!("period-{}", kind.key()),
                *kind,
                &mut state.dates.periods[at],
                None,
            );
            ui.add_space(24.0);
        }
    });
}

pub fn period_picker_typed(state: &mut State, ui: &mut Ui) {
    let [older, refused] = &mut state.dates.typed;
    ui.allocate_ui(vec2(448.0, 0.0), |ui| {
        section(ui, "A period older than the list holds, on the typed input");
        period_field(ui, "period-older", PeriodType::Monthly, older, None);
        section(ui, "An id of another type, refused with the issue mark");
        period_field(
            ui,
            "period-refused",
            PeriodType::Monthly,
            refused,
            Some("The month the counts are for. The report is filed under it."),
        );
        section(ui, "Disabled");
        let mut shut = Some("202610".to_owned());
        PeriodPicker::new("period-off", PeriodType::Monthly, &mut shut, period_today())
            .enabled(false)
            .show(ui);
    });
}
