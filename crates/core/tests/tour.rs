//! A tour of a small page: the first step stands in the middle of the dimmed page, Next and Enter
//! move on to steps beside their targets, Back goes back, the page under the dim takes no presses,
//! and Escape ends the tour.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Button, ButtonSize, ButtonVariant, Tour, TourSide, TourStep, install, tour_target};

fn steps() -> Vec<TourStep> {
    vec![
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
    ]
}

#[derive(Default)]
struct Page {
    open: bool,
    step: usize,
    started: usize,
}

fn page() -> Harness<'static, Page> {
    let appearance = Appearance::default();
    let steps = steps();
    let mut harness = Harness::builder().with_size([720.0, 480.0]).build_ui_state(
        move |ui, page: &mut Page| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Jobs");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let new = ui.add(Button::new("New").size(ButtonSize::Sm));
                        tour_target(ui.ctx(), "tour-new", new.rect);
                        if new.clicked() {
                            page.started += 1;
                        }
                        ui.add(Button::new("Help").variant(ButtonVariant::Outline).size(ButtonSize::Sm));
                    });
                });
                ui.add_space(200.0);
                let runs = ui.label("nightly-export ran at 02:00 and succeeded in 4 minutes.");
                tour_target(ui.ctx(), "tour-runs", runs.rect);
            });
            Tour::new("tour", &steps).show(ui.ctx(), &mut page.open, &mut page.step);
        },
        Page {
            open: true,
            ..Page::default()
        },
    );
    harness.run_steps(4);
    harness
}

#[test]
fn the_first_step_stands_in_the_middle() {
    let mut harness = page();
    assert!(harness.query_by_label("1 of 3").is_some());
    harness.snapshot("tour_centered");
}

#[test]
fn next_and_enter_move_on_and_back_goes_back() {
    let mut harness = page();
    harness.get_by_role_and_label(Role::Button, "Next").click();
    harness.run_steps(4);
    assert_eq!(harness.state().step, 1);
    harness.snapshot("tour_beside_its_target");
    // Next has the focus on each step
    harness.key_press(egui::Key::Enter);
    harness.run_steps(4);
    assert_eq!(harness.state().step, 2);
    assert!(harness.query_by_label("Done").is_some());
    harness.get_by_role_and_label(Role::Button, "Back").click();
    harness.run_steps(4);
    assert_eq!(harness.state().step, 1);
}

#[test]
fn the_page_under_the_dim_takes_no_presses_and_escape_ends() {
    let mut harness = page();
    harness.get_by_role_and_label(Role::Button, "New").click();
    harness.run_steps(3);
    assert_eq!(harness.state().started, 0);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().open);
    assert_eq!(harness.state().step, 0);
    harness.get_by_role_and_label(Role::Button, "New").click();
    harness.run_steps(3);
    assert_eq!(harness.state().started, 1);
}
