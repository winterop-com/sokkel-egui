//! The departure board: a region under its heading, each row one list item saying the whole
//! departure; wide, the rows on one grid and at least 40 tall; narrow, the stops or note under the
//! destination and the track column's head gone; large, rows at least 56; empty, its words under
//! the head; a note only in trouble; a tone's note and the row's own word; fit drawing only the
//! rows that fit and then how many more; the words; and no keys.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    ChipHue, Departure, DepartureBoard, DepartureBoardSize, DepartureBoardWords, DepartureStatus, DepartureTone,
    ServiceNoticeLine, install, rows_that_fit,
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
            "11:59, H1 Harbor – Larkspur, Larkspur, 3, via North quay · Old town",
            "12:05, H2, Airport, 5, Cancelled between Juniper and the airport, Cancelled",
            "12:09, 12:16, J4, Old town, 4, via Juniper · Market, New time 12:16",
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
    assert!(row_said(&board, "11:59").contains(", 3,"));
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
    assert_eq!(words.more(4), "and 4 more");
    assert_eq!(words.more(1200), "and 1,200 more");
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

#[test]
fn a_tone_gives_an_on_time_departure_its_mark_and_note_and_a_word_of_its_own_stands_in() {
    let mark = |status: DepartureStatus, tone| status.mark_with(tone).map(|icon| format!("{icon:?}"));
    assert_eq!(mark(DepartureStatus::OnTime, None), None);
    assert_eq!(
        mark(DepartureStatus::OnTime, Some(DepartureTone::Warning)).as_deref(),
        Some("Info")
    );
    assert_eq!(
        mark(DepartureStatus::Delayed, Some(DepartureTone::Critical)).as_deref(),
        Some("TriangleAlert")
    );
    assert_eq!(
        mark(DepartureStatus::Replaced, Some(DepartureTone::Critical)).as_deref(),
        Some("Bus"),
        "the status names its own mark"
    );
    let rows = vec![
        Departure::new("a", "12:00", "Riverside")
            .via(["Juniper"])
            .tone(DepartureTone::Warning)
            .note("Boarding at the front"),
        Departure::new("b", "12:10", "Hillcrest")
            .status(DepartureStatus::Cancelled)
            .tone(DepartureTone::Critical)
            .status_word("Gone")
            .note("Cancelled to Hillcrest"),
        Departure::new("c", "12:20", "Airport").status_word("Boarding"),
    ];
    let mut harness = Harness::builder().with_size([900.0, 500.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        DepartureBoard::new("a", &rows).show(ui);
    });
    harness.run_steps(3);
    assert_eq!(
        rows_said(&harness),
        [
            "12:00, Riverside, Boarding at the front",
            "12:10, Hillcrest, Cancelled to Hillcrest, Gone",
            "12:20, Airport, Boarding",
        ]
    );
}

#[test]
fn rows_that_fit_leave_room_for_the_line_saying_how_many_more() {
    // rows 40 tall, a line of 33
    let bottoms = [40.0, 81.0, 122.0, 163.0];
    assert_eq!(rows_that_fit(&bottoms, 163.0, 33.0, 0), 4, "all fit, nothing more");
    assert_eq!(
        rows_that_fit(&bottoms, 150.0, 33.0, 0),
        2,
        "the line takes the last row's room"
    );
    assert_eq!(rows_that_fit(&bottoms, 400.0, 33.0, 3), 4, "all fit above the line");
    assert_eq!(rows_that_fit(&bottoms, 163.0, 33.0, 3), 3);
    assert_eq!(rows_that_fit(&[], 100.0, 33.0, 0), 0);
}

#[test]
fn fit_draws_the_rows_that_fit_the_height_then_how_many_more() {
    let rows: Vec<Departure> = (0..12)
        .map(|i| Departure::new(format!("d{i}"), format!("12:{:02}", i * 5), "Riverside").track("1"))
        .collect();
    let mut harness = Harness::builder().with_size([900.0, 600.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        ui.allocate_ui(egui::vec2(ui.available_width(), 260.0), |ui| {
            DepartureBoard::new("fit", &rows).fit(true).more(5).show(ui);
        });
    });
    harness.run_steps(3);
    let said = rows_said(&harness);
    let shown = said.iter().filter(|s| s.starts_with("12:")).count();
    assert!((3..12).contains(&shown), "{said:?}");
    assert_eq!(
        said.last().map(String::as_str),
        Some(format!("and {} more", 12 - shown + 5).as_str())
    );
    let board = harness.get_by_role_and_label(Role::Region, "Departures").rect();
    assert!(
        (board.height() - 260.0).abs() < 0.5,
        "the board fills the height given: {board:?}"
    );

    // without fit every row is drawn, and more alone says how many the app left out
    let rows: Vec<Departure> = (0..3)
        .map(|i| Departure::new(format!("d{i}"), format!("12:{:02}", i * 5), "Riverside"))
        .collect();
    let mut harness = Harness::builder().with_size([900.0, 600.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        DepartureBoard::new("more", &rows).more(7).show(ui);
    });
    harness.run_steps(3);
    assert_eq!(rows_said(&harness).last().map(String::as_str), Some("and 7 more"));
    assert_eq!(rows_said(&harness).len(), 4);
}

#[test]
fn a_badge_shows_its_lines_name_on_hover() {
    let mut harness = harness(900.0, departures(), Default::default(), DepartureBoardSize::Md);
    let row = harness.get_all_by_role(Role::ListItem).next().expect("a row").rect();
    // across the row's start, the pointer reaches the badge, which says its line's name
    let mut shown = false;
    for step in 0..40 {
        let x = row.min.x + 4.0 * step as f32;
        harness.event(egui::Event::PointerMoved(egui::pos2(x, (row.min.y + row.max.y) / 2.0)));
        harness.run_steps(8);
        if harness.query_by_label("Harbor – Larkspur").is_some() {
            shown = true;
            break;
        }
    }
    assert!(shown, "the badge never showed its line's name");
}
