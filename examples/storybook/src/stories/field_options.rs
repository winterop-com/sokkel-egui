//! The options every field takes from sokkel-ui's `Field`, on the text field, the secret field, the
//! select, the yes or no field and the number field: the required word, a key as the hint, the
//! fallback, issues with their details and actions behind the mark or under the control, busy,
//! read only, disabled, and shut with a reason.

use eframe::egui::{Id, Ui};
use sokkel_egui::{
    Badge, BadgeVariant, DetailPlacement, FieldIssue, Icon, IssueTone, NumberField, RequiredMark, SecretField, Select,
    TextField, TextLink, TextRole, YesNoField,
};

use super::{State, section};

/// A story's text held between frames, by its key.
fn held<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, start: T) -> (Id, T) {
    let id = Id::unique(("story-field-options", key));
    let value = ui.data(|d| d.get_temp(id)).unwrap_or(start);
    (id, value)
}

fn column(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        // a form's column, as the web's stories hold their fields (`max-w-md`)
        ui.set_max_width(448.0);
        ui.spacing_mut().item_spacing.y = 16.0;
        add(ui);
    });
}

pub fn text_field(_: &mut State, ui: &mut Ui) {
    section(ui, "Marks beside the label");
    column(ui, |ui| {
        let (id, mut name) = held(ui, "name", "nightly-export".to_owned());
        ui.add(
            TextField::new("Job name", &mut name)
                .required(true)
                .required_mark(RequiredMark::Word)
                .description("The name every run of the job is listed under.")
                .help("Lowercase words joined by dashes."),
        );
        ui.data_mut(|d| d.insert_temp(id, name));
        let (id, mut retries) = held(ui, "retries", String::new());
        ui.add(
            TextField::new("Retries", &mut retries)
                .hint("jobs.retries")
                .key_hint(true)
                .numeric(true)
                .placeholder("3")
                .fallback("Default is 3 retries."),
        );
        ui.data_mut(|d| d.insert_temp(id, retries));
    });
    section(ui, "Issues behind the mark and under the control");
    column(ui, |ui| {
        let (id, mut owner) = held(ui, "owner", "ada lovelace".to_owned());
        ui.add(
            TextField::new("Owner", &mut owner)
                .mono(true)
                .issues([FieldIssue::warning("No person goes by that handle.")
                    .detail("Handles are one word, such as ada.")
                    .action("Use ada")])
                .issue_open(Some(true)),
        );
        ui.data_mut(|d| d.insert_temp(id, owner));
    });
    ui.add_space(96.0);
    column(ui, |ui| {
        let (id, mut schedule) = held(ui, "schedule", "25:00".to_owned());
        ui.add(
            TextField::new("Schedule", &mut schedule)
                .error(Some("There is no hour 25."))
                .issues([(IssueTone::Warning, "Runs at night are batched.")])
                .issues_below(true)
                .help("A time of day, 24-hour."),
        );
        ui.data_mut(|d| d.insert_temp(id, schedule));
    });
}

pub fn text_field_notes(_: &mut State, ui: &mut Ui) {
    section(ui, "Words, a badge and a link beside the label");
    column(ui, |ui| {
        let (id, mut timeout) = held(ui, "timeout", "30".to_owned());
        ui.add(
            TextField::new("Timeout", &mut timeout)
                .hint("seconds")
                .note("Applies to the next run")
                .numeric(true),
        );
        ui.data_mut(|d| d.insert_temp(id, timeout));
        let (id, mut bucket) = held(ui, "bucket", "harbor-exports".to_owned());
        ui.add(
            TextField::new("Export bucket", &mut bucket)
                .required(true)
                .note_ui(|ui| {
                    ui.add(Badge::new("Beta").variant(BadgeVariant::Secondary));
                })
                .description("Where nightly-export writes each run's files."),
        );
        ui.data_mut(|d| d.insert_temp(id, bucket));
        let (id, mut schedule) = held(ui, "cron", "0 2 * * *".to_owned());
        ui.add(
            TextField::new("Schedule", &mut schedule)
                .hint("jobs.schedule")
                .key_hint(true)
                .mono(true)
                .note_ui(|ui| {
                    ui.add(TextLink::new("Cron syntax").role(TextRole::Help));
                })
                .help("Five fields: minute, hour, day, month, weekday."),
        );
        ui.data_mut(|d| d.insert_temp(id, schedule));
    });
}

pub fn text_field_states(_: &mut State, ui: &mut Ui) {
    section(ui, "Busy, read only, disabled and shut");
    column(ui, |ui| {
        let (id, mut tag) = held(ui, "tag", "harbor".to_owned());
        ui.add(TextField::new("Tag", &mut tag).busy(true));
        ui.data_mut(|d| d.insert_temp(id, tag));
        let mut path = "s3://tidevann/exports".to_owned();
        ui.add(TextField::new("Export path", &mut path).read_only(true));
        let mut region = "eu-north-1".to_owned();
        ui.add(TextField::new("Region", &mut region).enabled(false));
        let mut project = "juniper".to_owned();
        ui.add(TextField::new("Project", &mut project).reason(Some("Only an admin may move a job.")));
    });
    section(ui, "A text area held between rows");
    column(ui, |ui| {
        let (id, mut notes) = held(
            ui,
            "notes",
            "Runs after sync-inventory.\nSkips holidays.\nPages grace on failure.\nKeeps 30 days.\nWrites to harbor."
                .to_owned(),
        );
        ui.add(TextField::new("Notes", &mut notes).multiline(true).rows(2).max_rows(4));
        ui.data_mut(|d| d.insert_temp(id, notes));
    });
}

pub fn secret_field(_: &mut State, ui: &mut Ui) {
    column(ui, |ui| {
        let (id, mut value) = held(ui, "secret-warning", "hunter2hunter2".to_owned());
        ui.add(
            SecretField::new("story-secret-warning", "Password", &mut value)
                .description("Used to sign in to the harbor console.")
                .required(true)
                .required_mark(RequiredMark::Word)
                .issues([(IssueTone::Warning, "This password was found in a breach.")]),
        );
        ui.data_mut(|d| d.insert_temp(id, value));
        let (id, mut value) = held(ui, "secret-below", "short".to_owned());
        ui.add(
            SecretField::new("story-secret-below", "Signing key", &mut value)
                .error(Some("At least 32 characters."))
                .issues_below(true),
        );
        ui.data_mut(|d| d.insert_temp(id, value));
        let (id, mut value) = held(ui, "secret-now", String::new());
        // set two days before the moment it is counted from
        let now = 1_765_800_000_000.0;
        ui.add(
            SecretField::new("story-secret-now", "Webhook secret", &mut value)
                .sealed(true)
                .set_at_time(now - 2.0 * 86_400_000.0)
                .now(now),
        );
        ui.data_mut(|d| d.insert_temp(id, value));
        let (id, mut value) = held(ui, "secret-shut", String::new());
        ui.add(
            SecretField::new("story-secret-shut", "Deploy key", &mut value)
                .sealed(true)
                .set_at("in March")
                .reason(Some("Keys are rotated by the platform team.")),
        );
        ui.data_mut(|d| d.insert_temp(id, value));
    });
}

pub fn select(_: &mut State, ui: &mut Ui) {
    let runners = ["harbor-1", "harbor-2", "juniper-1", "larkspur-1"];
    section(
        ui,
        "As wide as the widest, icons, details and a choice that cannot be made",
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        let (id, mut chosen) = held(ui, "order", 0_usize);
        ui.add(
            Select::new(&mut chosen, ["Newest", "Oldest", "Name"], "Order")
                .quiet(true)
                .widest(["Newest", "Oldest", "Name"])
                .icons([Some(Icon::ArrowDown), Some(Icon::ArrowUp), Some(Icon::ArrowDownAz)]),
        );
        ui.data_mut(|d| d.insert_temp(id, chosen));
        let (id, mut chosen) = held(ui, "retention", 1_usize);
        ui.add(
            Select::new(&mut chosen, ["7 days", "30 days", "Forever"], "Retention")
                .details([Some("the team's"), None, Some("admins only")])
                .chosen_detail(true)
                .disabled_options([false, false, true]),
        );
        ui.data_mut(|d| d.insert_temp(id, chosen));
    });
    section(ui, "Invalid, read only, disabled and shut");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        for (key, at, invalid, read_only, enabled, reason) in [
            ("invalid", usize::MAX, true, false, true, None),
            ("read-only", 0, false, true, true, None),
            ("disabled", 1, false, false, false, None),
            ("shut", 2, false, false, true, Some("Runners are set by the workspace.")),
        ] {
            let (id, mut chosen) = held(ui, key, at);
            ui.add(
                Select::new(&mut chosen, runners, "Runner")
                    .mono(true)
                    .placeholder("Choose a runner")
                    .invalid(invalid)
                    .read_only(read_only)
                    .enabled(enabled)
                    .reason(reason),
            );
            ui.data_mut(|d| d.insert_temp(id, chosen));
        }
    });
}

pub fn select_groups(_: &mut State, ui: &mut Ui) {
    let runners = ["harbor-1", "harbor-2", "juniper-1", "larkspur-1"];
    let (id, mut chosen) = held(ui, "over", 3_usize);
    ui.add(
        Select::new(&mut chosen, runners, "Runner")
            .width(220.0)
            .groups([(0, "Harbor"), (2, "Elsewhere")])
            .details([
                Some("8 cores, idle"),
                Some("8 cores, busy"),
                Some("4 cores"),
                Some("2 cores, slow disks"),
            ])
            .detail_placement(DetailPlacement::Below)
            .default_open(true),
    );
    ui.data_mut(|d| d.insert_temp(id, chosen));
    ui.add_space(240.0);
}

pub fn yes_no_and_number(_: &mut State, ui: &mut Ui) {
    column(ui, |ui| {
        let (id, mut treated) = held(ui, "treated", Some(true));
        YesNoField::new("Water treated", &mut treated)
            .help(Some("Asked of every site visit."))
            .enabled(false)
            .show(ui);
        ui.data_mut(|d| d.insert_temp(id, treated));
        let (id, mut sampled) = held(ui, "sampled", None::<bool>);
        YesNoField::new("Sample taken", &mut sampled)
            .reason(Some("Closed: the visit was signed off."))
            .show(ui);
        ui.data_mut(|d| d.insert_temp(id, sampled));
        let (id, mut failed) = held(ui, "failed", Some(4.0_f64));
        ui.add(
            NumberField::optional("story-shut-failed", "Samples failed", &mut failed)
                .integer(true)
                .reason(Some("Counted by the lab.")),
        );
        ui.data_mut(|d| d.insert_temp(id, failed));
        let (id, mut reach) = held(ui, "reach", Some(640.0_f64));
        ui.add(
            NumberField::optional("story-below-reach", "Beam reach", &mut reach)
                .max(500.0)
                .suffix("m")
                .issues_below(true),
        );
        ui.data_mut(|d| d.insert_temp(id, reach));
    });
}
