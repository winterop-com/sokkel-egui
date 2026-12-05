//! The service notice: folded, the kind's name said before the stretch and the times under it;
//! Enter and Space unfold it; unfolded, the times first, what happens, the lines, the stations and
//! the links each under its head, Tab reaching the row and then each link, which says it opens
//! another site; and the words.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    ChipHue, ServiceNotice, ServiceNoticeKind, ServiceNoticeLine, ServiceNoticeLink, ServiceNoticeWords, install,
};

fn harness(open: bool, words: ServiceNoticeWords) -> Harness<'static, bool> {
    let mut harness = Harness::builder().with_size([640.0, 600.0]).build_ui_state(
        move |ui, open: &mut bool| {
            install(ui.ctx(), &Default::default());
            ServiceNotice::new("notice", "Juniper – Airport", ServiceNoticeKind::Incident)
                .from("30.11 11:40")
                .updated("30.11 11:52")
                .body("A signal fault stops trains between juniper and the airport.")
                .lines(vec![
                    ServiceNoticeLine::new("H2").hue(ChipHue::Teal).name("Harbor – Airport"),
                ])
                .stations(["Juniper", "Airport"])
                .links(vec![
                    ServiceNoticeLink::new("Tidevann trains", "https://example.org/trains"),
                    ServiceNoticeLink::new("Tidevann buses", "https://example.org/buses"),
                ])
                .open(open)
                .words(words.clone())
                .show(ui);
        },
        open,
    );
    harness.run_steps(2);
    harness
}

#[test]
fn folded_it_says_its_kind_before_the_stretch_and_its_times_under_it() {
    let harness = harness(false, ServiceNoticeWords::default());
    let row = harness.get_by_role_and_label(Role::Button, "Incident: Juniper – Airport");
    assert_eq!(row.accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
    let from = harness.get_by_label("From 30.11 11:40").rect();
    let updated = harness.get_by_label("Updated 30.11 11:52").rect();
    assert!(
        harness.query_by_label_contains("To ").is_none(),
        "an incident with no end has no To"
    );
    assert_eq!(from.top(), updated.top());
    assert!((updated.left() - from.right() - 12.0).abs() < 0.5, "times 12 apart");
    assert!(from.top() > row.rect().bottom() - 8.0, "under the row");
    assert!(
        harness.query_by_label_contains("signal fault").is_none(),
        "what happens is folded away"
    );
}

#[test]
fn enter_and_space_unfold_and_fold_it() {
    let mut harness = harness(false, ServiceNoticeWords::default());
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert!(*harness.state(), "Enter unfolds it");
    assert!(harness.query_by_label_contains("signal fault").is_some());
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert!(!*harness.state(), "Space folds it");
}

#[test]
fn unfolded_it_holds_its_sections_and_tab_reaches_each_link() {
    let mut harness = harness(true, ServiceNoticeWords::default());
    let times = harness.get_by_label("From 30.11 11:40").rect();
    let body = harness.get_by_label_contains("signal fault").rect();
    let lines = harness.get_by_label("Lines that may be affected").rect();
    let stations = harness.get_by_label("Stations that may be affected").rect();
    let links = harness.get_by_label("More about your journey").rect();
    assert!(times.bottom() <= body.top(), "the times first");
    assert!((body.top() - times.bottom() - 12.0).abs() < 0.5, "12 apart");
    assert!(body.bottom() < lines.top() && lines.bottom() < stations.top() && stations.bottom() < links.top());
    assert!(
        harness.query_by_label("H2 Harbor – Airport").is_some(),
        "the line's badge says where it runs"
    );
    assert!(
        harness.query_by_label("Juniper, Airport").is_some(),
        "the stations joined by commas"
    );
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    let trains = harness.get_by_role_and_label(Role::Link, "Tidevann trains (Opens another site)");
    assert!(
        trains.accesskit_node().is_focused(),
        "Tab reaches the row, then the first link"
    );
    let buses = harness.get_by_role_and_label(Role::Link, "Tidevann buses (Opens another site)");
    assert!(
        (buses.rect().left() - trains.rect().right() - 16.0).abs() < 0.5,
        "links 16 apart"
    );
}

#[test]
fn the_words_are_the_apps_to_give() {
    let norsk = ServiceNoticeWords {
        from: "Fra".into(),
        updated: "Oppdatert".into(),
        lines: "Linjer som kan bli berørt".into(),
        leaves: "Åpner et annet nettsted".into(),
        incident: "Hendelse".into(),
        ..Default::default()
    };
    let harness = harness(true, norsk);
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Hendelse: Juniper – Airport")
            .is_some()
    );
    assert!(harness.query_by_label("Fra 30.11 11:40").is_some());
    assert!(harness.query_by_label("Linjer som kan bli berørt").is_some());
    assert!(
        harness
            .query_by_role_and_label(Role::Link, "Tidevann trains (Åpner et annet nettsted)")
            .is_some()
    );
    let words = ServiceNoticeWords::default();
    assert_eq!(
        (
            words.kind(ServiceNoticeKind::Work),
            words.kind(ServiceNoticeKind::Planned)
        ),
        ("Work under way", "Planned work")
    );
}
