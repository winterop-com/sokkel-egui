use eframe::egui::{self, Ui};
use sokkel_egui::{Button, ButtonVariant, Icon, PageHeader, PageState, PageStateHeading, PageStateTone};

use super::{State, section};

pub fn page_header(_: &mut State, ui: &mut Ui) {
    section(ui, "A listing");
    PageHeader::new("Jobs")
        .count(5)
        .description("What runs, when it ran, and how it went.")
        .show(ui, |ui| {
            ui.add(Button::new("New").icon(Icon::Plus));
            ui.add(Button::new("Import").variant(ButtonVariant::Outline));
        });
    section(ui, "One thing, with its code");
    PageHeader::new("nightly-export").code("job_7f3a91").show(ui, |ui| {
        ui.add(Button::new("Run now").icon(Icon::Play));
    });
}

pub fn page_header_editable(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "A title and a description edited in place, the count beside the title",
    );
    PageHeader::new("Runs in October")
        .count("248 rows, 7 columns")
        .description("How Tidevann's jobs ran through the month, one row a run.")
        .edit_title("Name", |value| {
            value.trim().is_empty().then(|| "A dataset needs a name.".to_owned())
        })
        .edit_description("Description", "Add a description")
        .show(ui, |ui| {
            ui.add(Button::new("New chart").icon(Icon::ChartColumn));
        });
    section(ui, "No description yet");
    PageHeader::new("Harbor arrivals")
        .count("1,080 rows")
        .edit_title("Name", |_| None)
        .edit_description("Description", "Add a description")
        .show(ui, |_| {});
}

pub fn page_state(_: &mut State, ui: &mut Ui) {
    section(ui, "Loading");
    PageState::loading().show(ui);
    section(ui, "Refused, with its problems and a retry");
    PageState::refused("The token was revoked by ada at 09:12. Sign in again, or set `api.token` in the service.")
        .problems([
            "scheduler: the token is not valid",
            "worker: no `runs:read` access to harbor",
        ])
        .retry(true)
        .heading_level(PageStateHeading::H2)
        .show(ui);
    section(ui, "Not answering");
    PageState::unreachable("api.example.org did not answer within 10 seconds.")
        .retry(true)
        .show(ui);
    section(ui, "A part refused");
    PageState::refused("The run history is hidden from your role.")
        .tone(PageStateTone::Warning)
        .show(ui);
    section(ui, "Empty");
    PageState::empty("No runs yet. The first run of nightly-export starts at 02:00.").show(ui);
}

pub fn page_state_narrow(_: &mut State, ui: &mut Ui) {
    ui.allocate_ui(egui::vec2(360.0, 0.0), |ui| {
        PageState::refused("The token was revoked by ada at 09:12.")
            .problems([
                "scheduler: the token is not valid",
                "worker: no `runs:read` access to harbor, juniper or larkspur, which its schedules read",
            ])
            .show(ui);
    });
}

pub fn tour(state: &mut State, ui: &mut Ui) {
    use sokkel_egui::{ButtonSize, Card, TextRole, Tour, TourSide, TourStep, tokens, tour_target};
    let steps = [
        TourStep::new(
            "Welcome to Tidevann",
            "A short look at where your jobs run and how to start one.",
        ),
        TourStep::new(
            "Start a job",
            "New starts a job now: nightly-export, sync-inventory or one of your own.",
        )
        .target("tour-new"),
        TourStep::new(
            "Watch it run",
            "Each run shows here with its steps as it goes: fetch, transform, validate, upload, notify.",
        )
        .target("tour-runs")
        .side(TourSide::Top),
        TourStep::new("Ask for help", "Help opens the docs at the page you are on.")
            .target("tour-help")
            .side(TourSide::Left),
    ];
    let t = tokens(ui.ctx());
    PageHeader::new("Jobs")
        .description("What runs in harbor, and when.")
        .show(ui, |ui| {
            let new = ui.add(Button::new("New").size(ButtonSize::Sm));
            tour_target(ui.ctx(), "tour-new", new.rect);
            let help = ui.add(Button::new("Help").variant(ButtonVariant::Outline).size(ButtonSize::Sm));
            tour_target(ui.ctx(), "tour-help", help.rect);
        });
    ui.add_space(16.0);
    let runs = Card::new().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            TextRole::Body
                .rich(&t, "nightly-export ran at 02:00 and succeeded in 4 minutes.")
                .color(t.color("muted-foreground")),
        );
    });
    tour_target(ui.ctx(), "tour-runs", runs.response.rect);
    let (open, step) = &mut state.tour;
    if !*open {
        ui.add_space(16.0);
        if ui
            .add(
                Button::new("Take the tour")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            )
            .clicked()
        {
            *step = 0;
            *open = true;
        }
    }
    Tour::new("story-tour", &steps).show(ui.ctx(), open, step);
}
