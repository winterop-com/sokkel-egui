//! The settings over the page: opened from the rail and from the account menu at Appearance, a
//! setting changed and put back by Reset to defaults, the tour taken again over the wall, and
//! what is kept between visits.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::{Appearance, DetectionLook};

fn render(path: &str) -> Harness<'static, CamerasApp> {
    let mut app = CamerasApp::at(DEMO_START, Appearance::default());
    app.go(path);
    app.wait(1_000);
    let mut harness = Harness::builder().with_size([1440.0, 900.0]).build_ui_state(
        |ui, app: &mut CamerasApp| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ui, |ui| app.show(ui));
        },
        app,
    );
    harness.run_steps(4);
    harness
}

#[test]
fn the_settings() {
    let mut results = SnapshotResults::new();
    let mut harness = render("wall");
    harness.get_by_label_contains("Settings").click();
    harness.run_steps(4);
    // a dialog over the page it was opened from
    assert!(harness.state().settings_open);
    assert_eq!(harness.state().path, ["wall"]);
    results.add(harness.try_snapshot("cameras_settings"));
    // the dialog's section, drawn over the rail's entry of the same name
    harness.get_all_by_label("Alerts").last().expect("the section").click();
    harness.run_steps(3);
    results.add(harness.try_snapshot("cameras_settings_alerts"));
}

#[test]
fn the_account_menu_opens_appearance() {
    let mut harness = render("alerts");
    harness.get_by_label("Account").click();
    harness.run_steps(3);
    harness.snapshot("cameras_account");
    harness.get_by_label("Appearance").click();
    harness.run_steps(4);
    let app = harness.state();
    assert!(app.settings_open);
    assert_eq!(app.settings_section, "appearance");
    assert_eq!(app.path, ["alerts"]);
}

#[test]
fn a_setting_changed_and_put_back() {
    let mut harness = render("settings");
    harness.get_by_label("Outline").click();
    harness.run_steps(3);
    assert_eq!(harness.state().watch.settings.look, DetectionLook::Box);
    // the switch, drawn before its row's title
    harness
        .get_all_by_label("Ids on the boxes")
        .next()
        .expect("the switch")
        .click();
    harness.run_steps(3);
    assert!(harness.state().watch.settings.ids);
    harness.get_by_label("Reset to defaults").click();
    harness.run_steps(3);
    // the reset asks once more
    harness.get_by_label("Reset").click();
    harness.run_steps(3);
    let options = harness.state().watch.settings;
    assert_eq!(options.look, DetectionLook::Brackets);
    assert!(!options.ids);
}

#[test]
fn the_tour_again() {
    let mut harness = render("settings/alerts");
    harness.state_mut().go("alerts");
    harness.state_mut().go("settings/alerts");
    harness.run_steps(3);
    harness.get_by_label("Take the tour").click();
    harness.run_steps(4);
    let app = harness.state();
    assert!(!app.settings_open);
    assert!(app.touring);
    assert_eq!(app.path, ["wall"]);
}

#[test]
fn what_is_kept() {
    let mut app = CamerasApp::at(DEMO_START, Appearance::default());
    app.watch.settings.look = DetectionLook::Marker;
    app.watch.settings.toasts = false;
    let kept = app.kept();
    let back = cameras::settings::Settings::default().with(kept.settings.as_ref().expect("the settings"));
    assert_eq!(back.look, DetectionLook::Marker);
    assert!(!back.toasts);
}
