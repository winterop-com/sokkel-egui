//! The agenda: the days with something on them under their heads, Today and Tomorrow said beside
//! the date, the empty days left out or said to be empty, one line when nothing is on, the line at
//! now among today's events, the events reached by Tab and their details opened by Enter, a press,
//! and shut by Escape or a press away, and no focus ring after a press.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Agenda, CalendarEvent, Day, EmptyDays, Moment, events_on, install};

fn day(date: u32) -> Day {
    Day::from_ymd(2026, 11, date)
}

fn at(date: u32, hour: u32) -> Moment {
    Moment::new(day(date), hour, 0)
}

fn event(id: &str, title: &str, start: Moment, end: Moment) -> CalendarEvent {
    CalendarEvent {
        id: id.into(),
        title: title.into(),
        start,
        end,
        all_day: false,
        color: "blue",
        detail: None,
        muted: false,
    }
}

/// Monday, November 16 to Thursday, November 19, as sokkel-ui's agenda test has them.
fn days() -> Vec<Day> {
    (16..=19).map(day).collect()
}

fn events() -> Vec<CalendarEvent> {
    vec![
        event("export", "nightly-export", at(16, 2), at(16, 3)),
        event("digest", "send-digest", at(18, 8), at(18, 9)),
    ]
}

struct Book {
    events: Vec<CalendarEvent>,
    now: Option<Moment>,
    empty_days: EmptyDays,
    details: bool,
    pressed: Vec<usize>,
    open: Option<String>,
}

fn book(events: Vec<CalendarEvent>) -> Book {
    Book {
        events,
        now: Some(at(17, 12)),
        empty_days: EmptyDays::Hide,
        details: false,
        pressed: Vec::new(),
        open: None,
    }
}

fn harness(state: Book) -> Harness<'static, Book> {
    let mut harness = Harness::builder().with_size([480.0, 640.0]).build_ui_state(
        |ui, book: &mut Book| {
            install(ui.ctx(), &sokkel_egui::Appearance::default());
            let days = days();
            let mut agenda = Agenda::new("agenda", &days, &book.events).empty_days(book.empty_days);
            if let Some(now) = book.now {
                agenda = agenda.now(now);
            }
            if book.details {
                agenda = agenda.detail(|ui, event| {
                    ui.label(format!("About {}", event.title));
                });
            }
            let response = agenda.open_event(&mut book.open).show(ui);
            book.pressed.extend(response.pressed);
        },
        state,
    );
    harness.run_steps(3);
    harness
}

fn heads(harness: &Harness<'_, Book>) -> Vec<String> {
    harness
        .query_all_by_role(Role::Heading)
        .map(|head| head.accesskit_node().label().unwrap_or_default())
        .collect()
}

#[test]
fn it_lists_the_days_with_something_on_them_saying_today_and_tomorrow() {
    let harness = harness(book(events()));
    assert_eq!(
        heads(&harness),
        ["Monday, November 16", "Wednesday, November 18, Tomorrow"]
    );
    harness.get_by_label("08:00 09:00 send-digest");
}

#[test]
fn it_lists_the_empty_days_too_when_asked() {
    let mut state = book(events());
    state.empty_days = EmptyDays::Show;
    let harness = harness(state);
    assert_eq!(
        heads(&harness),
        [
            "Monday, November 16",
            "Tuesday, November 17, Today",
            "Wednesday, November 18, Tomorrow",
            "Thursday, November 19",
        ]
    );
    assert_eq!(harness.query_all_by_label("Nothing scheduled").count(), 2);
}

#[test]
fn it_says_once_that_nothing_is_scheduled() {
    let mut state = book(Vec::new());
    state.now = None;
    let harness = harness(state);
    assert!(heads(&harness).is_empty());
    assert_eq!(harness.query_all_by_label("Nothing scheduled").count(), 1);
}

#[test]
fn a_day_lists_all_day_events_first_then_by_start() {
    let mut away = event("away", "ada away", at(15, 0), at(17, 0));
    away.all_day = true;
    let list = vec![
        event("late", "rebuild-index", at(16, 9), at(16, 10)),
        event("night", "nightly-export", at(15, 23), at(16, 1)),
        away,
        event("other", "send-digest", at(18, 8), at(18, 9)),
    ];
    assert_eq!(events_on(&list, day(16)), [2, 1, 0]);
    assert_eq!(events_on(&list, day(17)), [2]);
    assert_eq!(events_on(&list, day(18)), [3]);
}

#[test]
fn the_line_at_now_stands_between_the_past_and_the_rest() {
    let mut state = book(vec![
        event("early", "nightly-export", at(17, 2), at(17, 3)),
        event("late", "send-digest", at(17, 15), at(17, 16)),
    ]);
    state.now = Some(at(17, 12));
    let harness = harness(state);
    let y = |label: &str| harness.get_by_label(label).rect().center().y;
    let now = y("Now");
    assert!(y("02:00 03:00 nightly-export") < now);
    assert!(now < y("15:00 16:00 send-digest"));
}

#[test]
fn tab_reaches_each_event_and_enter_opens_its_details() {
    let mut state = book(events());
    state.details = true;
    let mut harness = harness(state);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("02:00 03:00 nightly-export").is_focused());
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("08:00 09:00 send-digest").is_focused());
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().open.as_deref(), Some("digest"));
    assert_eq!(harness.state().pressed, [1]);
    harness.get_by_label("About send-digest");
    harness.snapshot("agenda_details");
    // Escape shuts them, the focus back on the event
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().open, None);
    assert!(harness.query_by_label("About send-digest").is_none());
    assert!(harness.get_by_label("08:00 09:00 send-digest").is_focused());
}

#[test]
fn a_press_opens_the_details_without_a_focus_ring_and_a_press_away_shuts_them() {
    let mut state = book(events());
    state.details = true;
    let mut harness = harness(state);
    harness.get_by_label("02:00 03:00 nightly-export").click();
    harness.run();
    assert_eq!(harness.state().open.as_deref(), Some("export"));
    harness.get_by_label("About nightly-export");
    assert!(harness.ctx.memory(|m| m.focused()).is_none(), "a press gives no focus");
    // a press on another event opens its details instead
    harness.get_by_label("08:00 09:00 send-digest").click();
    harness.run();
    assert_eq!(harness.state().open.as_deref(), Some("digest"));
    // a press away shuts them
    harness.hover_at(egui::pos2(240.0, 620.0));
    harness.run();
    harness.event(egui::Event::PointerButton {
        pos: egui::pos2(240.0, 620.0),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run();
    assert_eq!(harness.state().open, None);
}

#[test]
fn without_details_a_press_is_reported_alone() {
    let mut harness = harness(book(events()));
    harness.get_by_label("08:00 09:00 send-digest").click();
    harness.run();
    assert_eq!(harness.state().pressed, [1]);
    assert_eq!(harness.state().open, None);
}
