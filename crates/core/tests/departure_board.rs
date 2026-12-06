//! The departure board: a region under its heading, each row one list item saying the whole
//! departure; wide, the rows on one grid and at least 40 tall; narrow, the stops or note under the
//! destination and the track column's head gone; large, rows at least 56; empty, its words under
//! the head; a note only in trouble; the words; and no keys.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    ChipHue, Departure, DepartureBoard, DepartureBoardSize, DepartureBoardWords, DepartureStatus, ServiceNoticeLine,
    install,
};

fn departures() -> Vec<Departure> {
    vec![
        Departure::new("d1", "11:59", "Larkspur")
            .line(
                ServiceNoticeLine::new("H1")
                    .hue(ChipHue::Blue)
                    .name("Harbor – Larkspur"),
            )
            .track("3")
            .via(["North quay", "Old town"]),
        Departure::new("d3", "12:05", "Airport")
            .line(ServiceNoticeLine::new("H2").hue(ChipHue::Teal))
            .track("5")
            .status(DepartureStatus::Cancelled)
            .note("Cancelled between Juniper and the airport"),
        Departure::new("d4", "12:09", "Old town")
            .expected("12:16")
            .line(ServiceNoticeLine::new("J4").hue(ChipHue::Green))
            .track("4")
            .via(["Juniper", "Market"]),
    ]
}

fn harness(
    width: f32,
    departures: Vec<Departure>,
    words: DepartureBoardWords,
    size: DepartureBoardSize,
) -> Harness<'static, ()> {
    let mut harness = Harness::builder().with_size([width, 600.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        DepartureBoard::new("board", &departures)
            .subtitle("Avganger")
            .clock("11:55")
            .size(size)
            .words(words.clone())
            .show(ui);
    });
    harness.run_steps(3);
    harness
}

fn rows_said(harness: &Harness<'static, ()>) -> Vec<String> {
    harness
        .get_all_by_role(Role::ListItem)
        .map(|node| node.accesskit_node().label().unwrap_or_default())
        .collect()
}

fn row_said(harness: &Harness<'static, ()>, start: &str) -> String {
    rows_said(harness)
        .into_iter()
        .find(|label| label.starts_with(start))
        .unwrap_or_else(|| panic!("no row starting {start}"))
}

#[test]
fn the_board_is_a_region_under_its_heading_with_one_list_item_a_departure() {
    let harness = harness(900.0, departures(), Default::default(), DepartureBoardSize::Md);
    harness.get_by_role_and_label(Role::Region, "Departures Avganger");
    harness.get_by_role_and_label(Role::Heading, "Departures Avganger");
    harness.get_by_role_and_label(Role::List, "Departures");
    harness.get_by_role_and_label(Role::Label, "11:55");
    harness.get_by_role_and_label(Role::Label, "Track");
    assert_eq!(
        rows_said(&harness),
        [
            "11:59, H1 Harbor – Larkspur, Larkspur, Track 3, via North quay · Old town",
            "12:05, H2, Airport, Track 5, Cancelled between Juniper and the airport, Cancelled",
            "12:09, J4, Old town, Track 4, via Juniper · Market, New time 12:16",
        ]
    );
}

#[test]
fn wide_the_rows_meet_at_their_rules_and_each_is_at_least_40_tall() {
    let harness = harness(900.0, departures(), Default::default(), DepartureBoardSize::Md);
    let rows: Vec<_> = harness.get_all_by_role(Role::ListItem).map(|n| n.rect()).collect();
    for row in &rows {
        assert!(row.height() >= 40.0 - 0.5, "a row is at least 40 tall: {row:?}");
    }
    // the late row holds two lines of time, so it is the tallest
    assert!(rows[2].height() > rows[0].height());
    let head = harness
        .get_by_role_and_label(Role::Heading, "Departures Avganger")
        .rect();
    assert!(head.bottom() <= rows[0].top() + 0.5, "the rows under the head");
    for pair in rows.windows(2) {
        assert!(
            (pair[1].top() - pair[0].bottom()).abs() < 0.5,
            "rows meet at their rule"
        );
        assert_eq!(pair[0].width(), pair[1].width(), "every row spans the board");
    }
}

#[test]
fn narrow_rows_take_the_stops_under_the_destination_and_grow() {
    let wide = harness(900.0, departures(), Default::default(), DepartureBoardSize::Md);
    let narrow = harness(390.0, departures(), Default::default(), DepartureBoardSize::Md);
    let first = |h: &Harness<'static, ()>| h.get_all_by_role(Role::ListItem).next().unwrap().rect();
    assert!(
        first(&narrow).height() > first(&wide).height(),
        "the stops under the destination make a narrow row taller"
    );
    assert!(first(&narrow).right() <= 390.0 + 0.5, "no wider than its room");
    // narrow, the track column's head goes, and the status is still said
    assert!(narrow.query_by_role_and_label(Role::Label, "Track").is_none());
    assert!(row_said(&narrow, "12:05").ends_with("Cancelled"));
}

#[test]
fn large_rows_are_at_least_56_tall() {
    let harness = harness(1000.0, departures(), Default::default(), DepartureBoardSize::Lg);
    for row in harness.get_all_by_role(Role::ListItem) {
        assert!(row.rect().height() >= 56.0 - 0.5);
    }
}

#[test]
fn empty_it_says_so_under_the_head() {
    let harness = harness(600.0, Vec::new(), Default::default(), DepartureBoardSize::Md);
    let head = harness
        .get_by_role_and_label(Role::Heading, "Departures Avganger")
        .rect();
    let empty = harness.get_by_label("No departures").rect();
    assert!(empty.top() > head.bottom());
    assert!(harness.query_by_role(Role::ListItem).is_none());
}

#[test]
fn the_words_are_its_own() {
    let words = DepartureBoardWords {
        title: "Avganger".into(),
        track: "Spor".into(),
        cancelled: "Innstilt".into(),
        delayed: "Ny tid {time}".into(),
        empty: "Ingen avganger".into(),
        ..Default::default()
    };
    let board = harness(900.0, departures(), words.clone(), DepartureBoardSize::Md);
    board.get_by_role_and_label(Role::Label, "Spor");
    assert!(row_said(&board, "12:05").ends_with("Innstilt"));
    assert!(row_said(&board, "12:09").ends_with("Ny tid 12:16"));
    assert!(row_said(&board, "11:59").contains("Spor 3"));
    let empty = harness(600.0, Vec::new(), words, DepartureBoardSize::Md);
    empty.get_by_label("Ingen avganger");
}

#[test]
fn the_default_words_are_the_contracts() {
    let words = DepartureBoardWords::default();
    assert_eq!(words.title, "Departures");
    assert_eq!(words.track, "Track");
    assert_eq!(words.cancelled, "Cancelled");
    assert_eq!(words.replaced, "Replacement bus");
    assert_eq!(words.changed, "New track");
    assert_eq!(words.via, "via");
    assert_eq!(words.empty, "No departures");
    let late = Departure::new("d", "12:09", "Old town").expected("12:16");
    assert_eq!(words.status(&late).as_deref(), Some("New time 12:16"));
    assert_eq!(
        words.stops(&["Juniper".into(), "Market".into()]),
        "via Juniper · Market"
    );
    // late without a new time says nothing, nor does on time
    let late_unknown = Departure::new("d", "12:09", "Old town").status(DepartureStatus::Delayed);
    assert_eq!(words.status(&late_unknown), None);
    assert_eq!(words.status(&Departure::new("d", "12:09", "Old town")), None);
}

#[test]
fn a_note_stands_in_for_the_stops_only_in_trouble_and_show_via_hides_the_stops() {
    let rows = vec![
        Departure::new("a", "12:00", "Riverside")
            .via(["Juniper"])
            .note("Not said on time"),
        Departure::new("b", "12:10", "Hillcrest")
            .via(["Juniper"])
            .status(DepartureStatus::Replaced)
            .note("A bus runs in its place"),
    ];
    let mut harness = Harness::builder().with_size([900.0, 500.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        DepartureBoard::new("a", &rows).show(ui);
        DepartureBoard::new("b", &rows).show_via(false).show(ui);
    });
    harness.run_steps(3);
    assert_eq!(
        rows_said(&harness),
        [
            "12:00, Riverside, via Juniper",
            "12:10, Hillcrest, A bus runs in its place, Replacement bus",
            "12:00, Riverside",
            "12:10, Hillcrest, A bus runs in its place, Replacement bus",
        ]
    );
}

#[test]
fn it_takes_no_keys() {
    let mut harness = harness(900.0, departures(), Default::default(), DepartureBoardSize::Md);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_all_by_role(Role::ListItem)
            .all(|n| !n.accesskit_node().is_focused()),
        "no row takes focus"
    );
}
