//! The parts a wall of readings and alerts is made of: how fresh each reading is, and the latest
//! alerts one at a time in a strip, with Tidevann's jobs.

use eframe::egui::{Color32, Id, Mesh, Painter, Pos2, Rect, Shape, Stroke, Ui, vec2};
use sokkel_egui::{
    AlertTicker, AlertTickerItem, AlertTone, AsideWidth, ChipHue, ChipTone, Departure, DepartureBoard,
    DepartureBoardSize, DepartureStatus, DepartureTone, DescriptionList, Filter, FilterOperator, Freshness,
    FreshnessThresholds, Icon, IconButton, Kiosk, KioskScale, PlaybackTimeline, ServiceNotice, ServiceNoticeKind,
    ServiceNoticeLine, ServiceNoticeLink, Stat, StatusTile, StatusWall, TaskAction, TaskActionConfirm, TaskCard,
    TaskEnd, TaskState, TextRole, TrackAffiliation, TrackCard, TrackGlyph, TrackGlyphSize, TrackKind, TrackRoster,
    TrackRosterItem, TrackRosterState, TrackState, WALL_STATUSES, WallStatus, WallTile, tokens,
};

use super::{State, section};

/// The moment the wall's stories count from, so they draw the same every time:
/// 2026-11-20T14:30:00Z.
const WALL_NOW: i64 = 1_795_185_000_000;
const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;

/// A value the story holds between frames, in egui's memory.
fn held<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, from: impl FnOnce() -> T) -> T {
    ui.data(|d| d.get_temp(Id::unique(("wall-story", key))))
        .unwrap_or_else(from)
}

fn hold<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, value: T) {
    ui.data_mut(|d| d.insert_temp(Id::unique(("wall-story", key)), value));
}

/// The wall's latest alerts, the latest first, one in each tone.
fn alerts() -> Vec<AlertTickerItem> {
    vec![
        AlertTickerItem::new(
            "inventory-down",
            "sync-inventory failed three runs in a row on the harbor worker",
        )
        .tone(AlertTone::Critical)
        .when("14:21"),
        AlertTickerItem::new("export-slow", "nightly-export takes 18 min, six times its usual")
            .tone(AlertTone::Warning)
            .when("14:12"),
        AlertTickerItem::new("schedule", "ada moved the juniper schedule to 02:00 UTC")
            .tone(AlertTone::Info)
            .when("14:05"),
        AlertTickerItem::new("larkspur-back", "larkspur's worker is back after 4 minutes")
            .tone(AlertTone::Good)
            .when("13:48"),
        AlertTickerItem::new("export-done", "nightly-export finished in 3 min 12 s")
            .tone(AlertTone::Quiet)
            .when("13:30"),
    ]
}

/// Each state against the wall's fixed now, and the thresholds an app sets for a slower feed.
pub fn freshness(_: &mut State, ui: &mut Ui) {
    let width = 360.0_f32.min(ui.available_width());
    section(ui, "States");
    ui.scope(|ui| {
        ui.set_max_width(width);
        let mark = |ago: Option<i64>| {
            move |ui: &mut Ui| {
                ui.add(Freshness::new(ago.map(|ago| WALL_NOW - ago)).now(WALL_NOW));
            }
        };
        DescriptionList::new()
            .side(96.0)
            .item("Just in", mark(Some(SECOND)))
            .item("Seconds", mark(Some(12 * SECOND)))
            .item("Stale", mark(Some(2 * MINUTE)))
            .item("Lost", mark(Some(9 * MINUTE)))
            .item("Hours", mark(Some(3 * 60 * MINUTE)))
            .item("Days", mark(Some(2 * 24 * 60 * MINUTE)))
            .item("Never", mark(None))
            .item("No dot", move |ui: &mut Ui| {
                ui.add(Freshness::new(Some(WALL_NOW - 9 * MINUTE)).now(WALL_NOW).dot(false));
            })
            .show(ui);
    });
    section(
        ui,
        "Thresholds: live for a minute, stale after ten, lost after half an hour",
    );
    ui.scope(|ui| {
        ui.set_max_width(width);
        let slow = FreshnessThresholds {
            live: 60_000.0,
            stale: 600_000.0,
            lost: 1_800_000.0,
        };
        let mark = move |ago: i64| {
            move |ui: &mut Ui| {
                ui.add(Freshness::new(Some(WALL_NOW - ago)).now(WALL_NOW).thresholds(slow));
            }
        };
        DescriptionList::new()
            .side(96.0)
            .item("40 s", mark(40 * SECOND))
            .item("12 min", mark(12 * MINUTE))
            .item("45 min", mark(45 * MINUTE))
            .show(ui);
    });
}

/// One alert, each tone held still, the ticker running, alerts that are buttons, a narrow strip and
/// none at all.
pub fn alert_ticker(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let alerts = alerts();
    let width = 640.0_f32.min(ui.available_width());
    ui.scope(|ui| {
        ui.set_max_width(width);
        section(ui, "One alert: no place, never moves");
        AlertTicker::new("ticker-one", "Alerts", &alerts[1..2]).show(ui);
        section(ui, "Each tone, held");
        ui.spacing_mut().item_spacing.y = 8.0;
        for index in 0..alerts.len() {
            let mut shown = index;
            AlertTicker::new(("ticker-tone", index), "Alerts", &alerts)
                .index(&mut shown)
                .paused(true)
                .show(ui);
        }
        section(ui, "Running: the next every five seconds, held under the pointer");
        AlertTicker::new("ticker-running", "Alerts", &alerts).show(ui);
        section(ui, "Buttons, with an icon before a critical alert's words");
        let pressable: Vec<AlertTickerItem> = alerts
            .iter()
            .cloned()
            .map(|alert| {
                if alert.tone == AlertTone::Critical {
                    alert.icon(Icon::TriangleAlert)
                } else {
                    alert
                }
            })
            .collect();
        let opened = held(ui, "opened", || None::<String>);
        let pressed = AlertTicker::new("ticker-press", "Alerts", &pressable)
            .paused(true)
            .selectable(true)
            .show(ui);
        let opened = pressed.selected.or(opened);
        hold(ui, "opened", opened.clone());
        let said = opened.map_or_else(|| "Nothing opened yet".to_owned(), |id| format!("Opened {id}"));
        ui.label(TextRole::Help.rich(&t, said).color(t.color("muted-foreground")));
    });
    section(ui, "Narrow: the words cut, the time and place whole; and no alerts");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.vertical(|ui| {
            ui.set_width(320.0);
            AlertTicker::new("ticker-narrow", "Alerts", &alerts)
                .paused(true)
                .show(ui);
        });
        ui.vertical(|ui| {
            ui.set_width(304.0);
            AlertTicker::new("ticker-empty", "Alerts", &[]).show(ui);
        });
    });
}

/// One source of the wall as a tile shows it.
struct Source {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    icon: Option<Icon>,
    status: WallStatus,
    latency: Option<u32>,
    detail: &'static str,
    series: &'static [f64],
    /// Milliseconds before the wall's now it last answered; none when it never has.
    lag: Option<i64>,
    simulated: bool,
}

/// The feeds and services on Tidevann's wall: most up, one slow, one gone, one not heard from yet.
const SOURCES: &[Source] = &[
    Source {
        id: "earthquakes",
        name: "Earthquakes",
        kind: "Feed",
        icon: Some(Icon::Activity),
        status: WallStatus::Up,
        latency: Some(182),
        detail: "14 events in the last hour",
        series: &[190., 176., 204., 181., 172., 188., 195., 179., 184., 170., 191., 182.],
        lag: Some(2 * SECOND),
        simulated: false,
    },
    Source {
        id: "vessels",
        name: "Vessels",
        kind: "Feed",
        icon: Some(Icon::Ship),
        status: WallStatus::Up,
        latency: Some(96),
        detail: "312 vessels in view",
        series: &[88., 92., 101., 97., 90., 94., 99., 103., 95., 91., 98., 96.],
        lag: Some(SECOND),
        simulated: true,
    },
    Source {
        id: "flights",
        name: "Flights",
        kind: "Feed",
        icon: Some(Icon::Plane),
        status: WallStatus::Degraded,
        latency: Some(1240),
        detail: "Slow answers since 14:12",
        series: &[
            210., 224., 218., 240., 390., 620., 810., 990., 1180., 1090., 1310., 1240.,
        ],
        lag: Some(48 * SECOND),
        simulated: false,
    },
    Source {
        id: "satellites",
        name: "Satellites",
        kind: "Feed",
        icon: Some(Icon::Satellite),
        status: WallStatus::Up,
        latency: Some(340),
        detail: "58 passes today",
        series: &[320., 335., 362., 348., 330., 341., 356., 338., 329., 344., 351., 340.],
        lag: Some(4 * SECOND),
        simulated: true,
    },
    Source {
        id: "weather",
        name: "Weather warnings",
        kind: "Feed",
        icon: Some(Icon::CloudLightning),
        status: WallStatus::Down,
        latency: None,
        detail: "No answer from feeds.example.org",
        series: &[
            410., 432., 398., 455., 470., 620., 900., 1400., 2800., 5000., 5000., 5000.,
        ],
        lag: Some(9 * MINUTE),
        simulated: false,
    },
    Source {
        id: "tides",
        name: "Tide gauges",
        kind: "Feed",
        icon: Some(Icon::Waves),
        status: WallStatus::Unknown,
        latency: None,
        detail: "Not checked yet",
        series: &[],
        lag: None,
        simulated: false,
    },
    Source {
        id: "api",
        name: "api",
        kind: "Service",
        icon: None,
        status: WallStatus::Up,
        latency: Some(41),
        detail: "api.example.org",
        series: &[38., 44., 40., 39., 47., 42., 36., 41., 45., 40., 43., 41.],
        lag: Some(SECOND),
        simulated: false,
    },
    Source {
        id: "worker",
        name: "worker",
        kind: "Service",
        icon: None,
        status: WallStatus::Up,
        latency: Some(67),
        detail: "3 jobs running",
        series: &[70., 64., 72., 69., 61., 66., 74., 68., 63., 71., 65., 67.],
        lag: Some(3 * SECOND),
        simulated: false,
    },
];

/// A source as a tile, every field it has filled in.
fn tile(source: &Source) -> StatusTile {
    let mut tile = StatusTile::new(source.id, source.name, source.status)
        .caption(source.kind)
        .detail(source.detail)
        .updated_at(source.lag.map(|lag| WALL_NOW - lag))
        .now(WALL_NOW);
    if let Some(icon) = source.icon {
        tile = tile.icon(icon);
    }
    if let Some(latency) = source.latency {
        tile = tile
            .value(sokkel_egui::numbers::locale_number(f64::from(latency)))
            .unit("ms");
    }
    if !source.series.is_empty() {
        tile = tile
            .series(source.series)
            .series_label(format!("{}: latency over the last hour", source.name));
    }
    if source.simulated {
        tile = tile.flag("Simulated");
    }
    tile
}

/// The four statuses with nothing but a name, one source alone, the wall with a tile picked, and
/// tiles that are links on the widest tiles.
pub fn status_wall(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Statuses: up, degraded, down and pulsing, unknown hollow and dashed",
    );
    let statuses: Vec<StatusTile> = WALL_STATUSES
        .iter()
        .map(|&status| StatusTile::new(status.key(), "api", status).caption("Service"))
        .collect();
    StatusWall::new("wall-statuses", "Statuses", &statuses)
        .tile(WallTile::Sm)
        .show(ui);
    section(ui, "A wall of tiles that are buttons: the one picked is ringed");
    let picked = held(ui, "picked", || "flights".to_owned());
    let tiles: Vec<StatusTile> = SOURCES
        .iter()
        .map(|source| tile(source).selectable(true).selected(source.id == picked))
        .collect();
    let shown = StatusWall::new("wall-sources", "Sources", &tiles).show(ui);
    if let Some(id) = shown.pressed {
        hold(ui, "picked", id);
    }
    section(ui, "One source alone, and links on the widest tiles");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.vertical(|ui| {
            ui.set_width(288.0);
            ui.add(tile(&SOURCES[0]));
        });
        ui.vertical(|ui| {
            let links: Vec<StatusTile> = SOURCES[2..5]
                .iter()
                .map(|source| tile(source).href(format!("https://status.example.org/{}", source.id)))
                .collect();
            StatusWall::new("wall-links", "Sources", &links)
                .tile(WallTile::Lg)
                .show(ui);
        });
    });
}

/// Three tiles in a wide room, keeping the places left at the row's end and sharing the row with
/// fill; then two of at most three to a row sharing theirs, and six at most three to a row.
pub fn status_wall_fill(_: &mut State, ui: &mut Ui) {
    let three: Vec<StatusTile> = SOURCES[..3].iter().map(tile).collect();
    section(ui, "Three tiles in a wide room: the row keeps its empty places");
    StatusWall::new("wall-three", "Sources", &three).show(ui);
    section(ui, "With fill, the three share the row");
    StatusWall::new("wall-three-fill", "Sources", &three)
        .fill(true)
        .show(ui);
    section(ui, "Two tiles, at most three to a row, filling it");
    StatusWall::new("wall-columns-fill", "Sources", &three[..2])
        .columns(3)
        .fill(true)
        .show(ui);
    section(ui, "Six tiles at most three to a row, each a third of it");
    let six: Vec<StatusTile> = SOURCES[..6].iter().map(tile).collect();
    StatusWall::new("wall-columns", "Sources", &six)
        .tile(WallTile::Sm)
        .columns(3)
        .show(ui);
    section(ui, "A detail of up to two lines, the second cut");
    let long = "Replication lag above the threshold since 14:02; the standby in juniper is catching up while harbor holds the writes";
    let two: Vec<StatusTile> = SOURCES[..3]
        .iter()
        .map(|source| tile(source).detail(long).detail_lines(2))
        .collect();
    StatusWall::new("wall-detail-lines", "Sources", &two)
        .tile(WallTile::Sm)
        .columns(3)
        .show(ui);
}

/// The lines the notices name.
fn line(code: &str) -> ServiceNoticeLine {
    match code {
        "H1" => ServiceNoticeLine::new("H1")
            .hue(ChipHue::Blue)
            .name("Harbor – Larkspur"),
        "H2" => ServiceNoticeLine::new("H2").hue(ChipHue::Teal).name("Harbor – Airport"),
        "J4" => ServiceNoticeLine::new("J4")
            .hue(ChipHue::Green)
            .name("Juniper – Old town"),
        "R10" => ServiceNoticeLine::new("R10")
            .hue(ChipHue::Chart1)
            .name("Larkspur – Riverside"),
        _ => ServiceNoticeLine::new("X1")
            .hue(ChipHue::Violet)
            .name("Airport express"),
    }
}

/// Folded, unfolded with all it holds, and a list of each kind.
pub fn service_notice(_: &mut State, ui: &mut Ui) {
    let width = 640.0_f32.min(ui.available_width());
    let operators = vec![
        ServiceNoticeLink::new("Tidevann trains", "https://example.org/trains"),
        ServiceNoticeLink::new("Tidevann buses", "https://example.org/buses"),
    ];
    let closed = "The line between harbor and juniper is closed while the tracks are renewed. Buses run in its place.";
    ui.scope(|ui| {
        ui.set_max_width(width);
        section(
            ui,
            "Folded: the kind's mark, the stretch, and when it runs and was changed",
        );
        ServiceNotice::new("notice-folded", "Harbor – Juniper", ServiceNoticeKind::Planned)
            .from("06.12 00:30")
            .to("08.12 05:00")
            .updated("28.11 14:02")
            .body(closed)
            .show(ui);
        section(
            ui,
            "Unfolded: what happens, the lines and stations it may touch, the links out",
        );
        ServiceNotice::new("notice-unfolded", "Harbor – Juniper", ServiceNoticeKind::Planned)
            .from("06.12 00:30")
            .to("08.12 05:00")
            .updated("28.11 14:02")
            .body(closed)
            .lines(vec![line("H1"), line("J4")])
            .stations(["Harbor", "North quay", "Old town", "Juniper"])
            .links(operators)
            .default_open(true)
            .show(ui);
        section(
            ui,
            "Each kind: an incident with no end yet, work under way at night, planned work",
        );
        ui.spacing_mut().item_spacing.y = 16.0;
        ServiceNotice::new("notice-incident", "Juniper – Airport", ServiceNoticeKind::Incident)
            .from("30.11 11:40")
            .updated("30.11 11:52")
            .body("A signal fault stops trains between juniper and the airport. We expect to know more at twelve.")
            .lines(vec![line("H2"), line("X1")])
            .stations(["Juniper", "Airport"])
            .show(ui);
        ServiceNotice::new("notice-work", "Larkspur – Riverside", ServiceNoticeKind::Work)
            .from("25.11 23:00")
            .to("13.12 05:00")
            .updated("24.11 09:15")
            .body("Work on the bridge at night: the last trains of each evening are replaced by buses.")
            .lines(vec![line("R10")])
            .show(ui);
        ServiceNotice::new("notice-planned", "Harbor station", ServiceNoticeKind::Planned)
            .from("14.12 10:00")
            .to("14.12 16:00")
            .updated("30.11 08:00")
            .body("Trains do not stop at harbor while its platforms are rebuilt.")
            .lines(vec![line("H1"), line("H2")])
            .stations(["Harbor"])
            .show(ui);
    });
}

/// A station's next departures at five to twelve, as sokkel-ui's stories show them: two on time,
/// one cancelled past juniper, one late, one replaced by a bus, one moved to another track.
fn departures() -> Vec<Departure> {
    vec![
        Departure::new("d1", "11:59", "Larkspur")
            .line(line("H1"))
            .track("3")
            .via(["North quay", "Old town", "Hillcrest"]),
        Departure::new("d2", "12:00", "Riverside")
            .line(line("R10"))
            .track("1")
            .via(["Juniper", "Mill bridge"]),
        Departure::new("d3", "12:05", "Airport")
            .line(line("H2"))
            .track("5")
            .status(DepartureStatus::Cancelled)
            .note("Cancelled between Juniper and the airport"),
        Departure::new("d4", "12:09", "Old town")
            .expected("12:16")
            .line(line("J4"))
            .track("4")
            .via(["Juniper", "Market"]),
        Departure::new("d5", "12:10", "Hillcrest")
            .line(line("H1"))
            .track("1")
            .status(DepartureStatus::Replaced)
            .note("A bus runs in its place from the station square"),
        Departure::new("d6", "12:12", "Airport")
            .line(line("X1"))
            .track("2")
            .status(DepartureStatus::Changed)
            .note("Leaves from track 2"),
        Departure::new("d7", "12:16", "Larkspur")
            .line(line("R10"))
            .track("5")
            .via(["Mill bridge"]),
        Departure::new("d8", "12:18", "Juniper")
            .line(line("J4"))
            .track("6")
            .via(["North quay", "Old town"]),
    ]
}

/// A morning's board in two languages, the same board narrow and empty, and large for a wall.
pub fn departure_board(_: &mut State, ui: &mut Ui) {
    let all = departures();
    section(
        ui,
        "A morning's board: each trouble in the warning color with its mark, its note in place of the stops",
    );
    DepartureBoard::new("board-wide", &all)
        .subtitle("Avganger")
        .clock("11:55")
        .show(ui);
    section(
        ui,
        "Narrow, at 390: the stops or note under the destination, the status said only to a screen reader",
    );
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        ui.allocate_ui(eframe::egui::vec2(390.0, 0.0), |ui| {
            ui.set_width(390.0);
            DepartureBoard::new("board-narrow", &all[..6]).clock("11:55").show(ui);
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 16.0;
            DepartureBoard::new("board-empty", &[]).clock("11:55").show(ui);
            let on_time: Vec<Departure> = all
                .iter()
                .filter(|one| one.status == DepartureStatus::OnTime)
                .cloned()
                .collect();
            DepartureBoard::new("board-no-via", &on_time)
                .clock("11:55")
                .show_via(false)
                .show(ui);
        });
    });
    section(ui, "Large, for a screen on a wall read from across a hall");
    DepartureBoard::new("board-wall", &all[2..6])
        .subtitle("Avganger")
        .clock("11:55")
        .size(DepartureBoardSize::Lg)
        .show(ui);
}

/// A board whose departures carry their own tone and word, and a board on a wall fitted to its
/// height, saying how many more there are.
pub fn departure_board_tones(_: &mut State, ui: &mut Ui) {
    let toned = vec![
        Departure::new("t1", "11:59", "Larkspur")
            .line(line("H1"))
            .track("3")
            .tone(DepartureTone::Warning)
            .status_word("Boarding")
            .note("Boarding at the front of the train"),
        Departure::new("t2", "12:00", "Riverside")
            .line(line("R10"))
            .track("1")
            .via(["Juniper", "Mill bridge"]),
        Departure::new("t3", "12:04", "Airport")
            .expected("12:07")
            .line(line("X1"))
            .track("2")
            .tone(DepartureTone::Critical)
            .status_word("Last call")
            .note("Doors close in two minutes"),
        Departure::new("t4", "12:05", "Hillcrest")
            .line(line("H2"))
            .track("5")
            .status(DepartureStatus::Cancelled)
            .tone(DepartureTone::Critical)
            .note("Cancelled between Juniper and Hillcrest"),
        Departure::new("t5", "12:09", "Old town")
            .line(line("J4"))
            .track("4")
            .status(DepartureStatus::Changed)
            .tone(DepartureTone::Warning)
            .note("Leaves from track 4"),
    ];
    section(
        ui,
        "Tones: a warning departure in warning-ink with its mark, even on time; a critical one in critical-ink, its mark pulsing; each row's own word",
    );
    DepartureBoard::new("board-tones", &toned)
        .subtitle("Avganger")
        .clock("11:55")
        .show(ui);
    section(
        ui,
        "Fit, 260 tall: only the rows that fit, then how many more, counting the 12 the app did not send",
    );
    let all = departures();
    ui.allocate_ui(vec2(ui.available_width(), 260.0), |ui| {
        DepartureBoard::new("board-fit", &all)
            .clock("11:55")
            .fit(true)
            .more(12)
            .show(ui);
    });
}

/// One task of the harbor watch, as sokkel-ui's stories hold them: its id, what it is, its state,
/// who does it and what to, minutes since it started and how long it ran, its priority and who set
/// it.
struct WatchTask {
    id: &'static str,
    title: &'static str,
    state: TaskState,
    from: &'static str,
    to: &'static str,
    started: Option<i64>,
    ran: Option<i64>,
    priority: &'static str,
    by: &'static str,
}

const WATCH_TASKS: [WatchTask; 5] = [
    WatchTask {
        id: "task-41",
        title: "Follow",
        state: TaskState::Executing,
        from: "patrol-7",
        to: "contact-14",
        started: Some(18),
        ran: None,
        priority: "High",
        by: "ada",
    },
    WatchTask {
        id: "task-42",
        title: "Investigate",
        state: TaskState::Pending,
        from: "survey-1",
        to: "track-21",
        started: None,
        ran: None,
        priority: "Normal",
        by: "grace",
    },
    WatchTask {
        id: "task-39",
        title: "Report",
        state: TaskState::Paused,
        from: "radar-harbor",
        to: "new-33",
        started: Some(42),
        ran: None,
        priority: "Normal",
        by: "linus",
    },
    WatchTask {
        id: "task-36",
        title: "Investigate",
        state: TaskState::Done,
        from: "pilot-2",
        to: "contact-9",
        started: Some(95),
        ran: Some(34),
        priority: "Low",
        by: "margaret",
    },
    WatchTask {
        id: "task-35",
        title: "Follow",
        state: TaskState::Failed,
        from: "tug-ada",
        to: "cargo-larkspur",
        started: Some(130),
        ran: Some(12),
        priority: "Normal",
        by: "ada",
    },
];

/// A track of the watch as one end of a task's line: its name, and its glyph turned to its heading
/// in its affiliation's color, as sokkel-ui's story draws it.
fn track_end(id: &str) -> TaskEnd {
    use TrackAffiliation::{Friend, Hostile, Neutral, Pending, Unknown};
    use TrackKind::{Aircraft, Sensor, Vessel};
    let (name, kind, affiliation, heading) = match id {
        "patrol-7" => ("Patrol 7", Vessel, Friend, Some(20.0)),
        "contact-14" => ("Contact 14", Vessel, Hostile, Some(110.0)),
        "survey-1" => ("Survey 1", Aircraft, Friend, Some(0.0)),
        "track-21" => ("Track 21", Aircraft, Unknown, Some(60.0)),
        "radar-harbor" => ("Harbor radar", Sensor, Friend, None),
        "new-33" => ("New 33", Vessel, Pending, Some(330.0)),
        "pilot-2" => ("Pilot 2", Vessel, Friend, Some(250.0)),
        "contact-9" => ("Contact 9", Vessel, Unknown, Some(140.0)),
        "tug-ada" => ("Tug Ada", Vessel, Friend, Some(300.0)),
        _ => ("Cargo Larkspur", Vessel, Neutral, Some(290.0)),
    };
    let mut glyph = TrackGlyph::new(kind).affiliation(affiliation);
    if let Some(heading) = heading {
        glyph = glyph.heading(heading);
    }
    TaskEnd::new(name).track(glyph)
}

/// One task's card: its actions while it is open, Complete marking it done and Cancel, after its
/// question, marking it failed.
fn task(ui: &mut Ui, task: &WatchTask, selected: bool) {
    let key = format!("task-{}-{selected}", task.id);
    let state = held(ui, &key, || task.state);
    let open = matches!(state, TaskState::Pending | TaskState::Executing | TaskState::Paused);
    let mut card = TaskCard::new(("task-card", task.id, selected), task.title, state)
        .code(task.id)
        .now(WALL_NOW)
        .from(track_end(task.from))
        .to(track_end(task.to))
        .facts(
            DescriptionList::new()
                .text("Priority", task.priority)
                .text("Set by", task.by),
        )
        .selected(selected);
    if let Some(started) = task.started {
        card = card.started_at(WALL_NOW - started * MINUTE);
        if let Some(ran) = task.ran {
            card = card.ended_at(WALL_NOW - (started - ran) * MINUTE);
        }
    }
    if open {
        card = card.actions([
            TaskAction::new("Edit").icon(Icon::Pencil),
            TaskAction::new("Complete").icon(Icon::Check).primary(true),
            TaskAction::new("Cancel").icon(Icon::X).destructive(true).confirm(
                TaskActionConfirm::new(format!("Cancel {} {}?", task.title, task.id))
                    .detail("The task stops and is marked failed."),
            ),
        ]);
    }
    match card.show(ui).chosen {
        Some(1) => hold(ui, &key, TaskState::Done),
        Some(2) => hold(ui, &key, TaskState::Failed),
        _ => {}
    }
}

/// A task under way with its actions, every state in its tone, and the task chosen.
pub fn task_card(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Executing: following a contact for eighteen minutes, its actions at its foot; Cancel asks first",
    );
    ui.scope(|ui| {
        ui.set_max_width(448.0);
        task(ui, &WATCH_TASKS[0], false);
    });
    section(
        ui,
        "Every state in its tone; the ended ones with the time they ran and no actions",
    );
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        ui.vertical(|ui| {
            ui.set_width(448.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            for one in &WATCH_TASKS {
                task(ui, one, false);
            }
        });
        ui.vertical(|ui| {
            ui.set_width(448.0);
            ui.label(
                TextRole::Help
                    .rich(&tokens(ui.ctx()), "The task chosen: edged and ringed in primary")
                    .color(tokens(ui.ctx()).color("muted-foreground")),
            );
            task(ui, &WATCH_TASKS[2], true);
        });
    });
}

/// Every kind's glyph in every affiliation's color, as the map draws them; then the sizes, a
/// glyph turned through a full circle, and glyphs with no affiliation in the ink around them.
pub fn track_glyphs(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Every kind in every affiliation's color, large, the aircraft turned to 45",
    );
    for affiliation in TrackAffiliation::ALL {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            for kind in TrackKind::ALL {
                let mut glyph = TrackGlyph::new(kind)
                    .affiliation(affiliation)
                    .size(TrackGlyphSize::Lg)
                    .named();
                if kind == TrackKind::Aircraft {
                    glyph = glyph.heading(45.0);
                }
                ui.add(glyph);
            }
        });
        ui.add_space(4.0);
    }
    section(ui, "Small, medium and large: 14, 16 and 20 square");
    for size in [TrackGlyphSize::Sm, TrackGlyphSize::Md, TrackGlyphSize::Lg] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for kind in TrackKind::ALL {
                ui.add(TrackGlyph::new(kind).affiliation(TrackAffiliation::Friend).size(size));
            }
        });
    }
    section(
        ui,
        "A hostile vessel and a neutral aircraft turned every 45 degrees from north; an unknown sensor, which never turns",
    );
    for (kind, affiliation) in [
        (TrackKind::Vessel, TrackAffiliation::Hostile),
        (TrackKind::Aircraft, TrackAffiliation::Neutral),
        (TrackKind::Sensor, TrackAffiliation::Unknown),
    ] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            for step in 0..8 {
                ui.add(
                    TrackGlyph::new(kind)
                        .affiliation(affiliation)
                        .heading(step as f32 * 45.0)
                        .size(TrackGlyphSize::Lg),
                );
            }
        });
        ui.add_space(4.0);
    }
    section(ui, "No affiliation: the ink around it, beside the names that say it");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let t = tokens(ui.ctx());
        for (kind, name) in [
            (TrackKind::Vessel, "Ferry Juniper"),
            (TrackKind::Vehicle, "Shore unit 3"),
            (TrackKind::Satellite, "Harbor relay"),
        ] {
            ui.add(TrackGlyph::new(kind));
            ui.label(TextRole::Body.rich(&t, name));
            ui.add_space(18.0);
        }
    });
}

/// One track of the harbor watch as a card shows it, as sokkel-ui's `WATCH_TRACKS`.
struct WatchTrack {
    id: &'static str,
    name: &'static str,
    kind: TrackKind,
    affiliation: TrackAffiliation,
    heading: Option<f32>,
    /// Knots.
    speed: Option<f32>,
    /// How long before the watch's now it was last heard from.
    lag: i64,
    states: &'static [(&'static str, Option<ChipTone>)],
    thumbnail: Option<fn(&Painter, Rect)>,
}

/// A track a task is on.
const TASKED: (&str, Option<ChipTone>) = ("Tasked", Some(ChipTone::Info));

/// The harbor watch's tracks, as sokkel-ui's `WATCH_TRACKS`: harbor, juniper and larkspur's own,
/// the traffic between them, and what is not known yet.
const WATCH_TRACKS: [WatchTrack; 13] = [
    WatchTrack {
        id: "pilot-2",
        name: "Pilot 2",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Friend,
        heading: Some(250.0),
        speed: Some(14.0),
        lag: SECOND,
        states: &[],
        thumbnail: None,
    },
    WatchTrack {
        id: "patrol-7",
        name: "Patrol 7",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Friend,
        heading: Some(20.0),
        speed: Some(22.0),
        lag: 2 * SECOND,
        states: &[TASKED],
        thumbnail: None,
    },
    WatchTrack {
        id: "tug-ada",
        name: "Tug Ada",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Friend,
        heading: Some(300.0),
        speed: Some(8.0),
        lag: 12 * SECOND,
        states: &[],
        thumbnail: None,
    },
    WatchTrack {
        id: "survey-1",
        name: "Survey 1",
        kind: TrackKind::Aircraft,
        affiliation: TrackAffiliation::Friend,
        heading: Some(0.0),
        speed: Some(180.0),
        lag: 3 * SECOND,
        states: &[("Simulated", None)],
        thumbnail: None,
    },
    WatchTrack {
        id: "shore-3",
        name: "Shore unit 3",
        kind: TrackKind::Vehicle,
        affiliation: TrackAffiliation::Friend,
        heading: Some(80.0),
        speed: Some(30.0),
        lag: 45 * SECOND,
        states: &[],
        thumbnail: None,
    },
    WatchTrack {
        id: "radar-harbor",
        name: "Harbor radar",
        kind: TrackKind::Sensor,
        affiliation: TrackAffiliation::Friend,
        heading: None,
        speed: None,
        lag: SECOND / 2,
        states: &[],
        thumbnail: Some(lighthouse),
    },
    WatchTrack {
        id: "contact-14",
        name: "Contact 14",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Hostile,
        heading: Some(110.0),
        speed: Some(16.0),
        lag: 4 * SECOND,
        states: &[TASKED],
        thumbnail: None,
    },
    WatchTrack {
        id: "ferry-juniper",
        name: "Ferry Juniper",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Neutral,
        heading: Some(200.0),
        speed: Some(20.0),
        lag: 30 * SECOND,
        states: &[],
        thumbnail: Some(harbor_dusk),
    },
    WatchTrack {
        id: "cargo-larkspur",
        name: "Cargo Larkspur",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Neutral,
        heading: Some(290.0),
        speed: Some(12.0),
        lag: 3 * MINUTE,
        states: &[],
        thumbnail: None,
    },
    WatchTrack {
        id: "flight-312",
        name: "Flight 312",
        kind: TrackKind::Aircraft,
        affiliation: TrackAffiliation::Neutral,
        heading: Some(15.0),
        speed: Some(420.0),
        lag: 2 * SECOND,
        states: &[],
        thumbnail: None,
    },
    WatchTrack {
        id: "contact-9",
        name: "Contact 9",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Unknown,
        heading: Some(140.0),
        speed: Some(10.0),
        lag: 9 * MINUTE,
        states: &[],
        thumbnail: None,
    },
    WatchTrack {
        id: "track-21",
        name: "Track 21",
        kind: TrackKind::Aircraft,
        affiliation: TrackAffiliation::Unknown,
        heading: Some(60.0),
        speed: Some(260.0),
        lag: 20 * SECOND,
        states: &[("Simulated", None)],
        thumbnail: None,
    },
    WatchTrack {
        id: "new-33",
        name: "New 33",
        kind: TrackKind::Vessel,
        affiliation: TrackAffiliation::Pending,
        heading: Some(330.0),
        speed: Some(9.0),
        lag: 6 * SECOND,
        states: &[],
        thumbnail: None,
    },
];

fn watch_track(id: &str) -> &'static WatchTrack {
    WATCH_TRACKS
        .iter()
        .find(|track| track.id == id)
        .expect("a track of the watch")
}

/// A track's speed and heading as one quiet line, as sokkel-ui's `motionOf`: "16 kn · 110°".
fn motion_of(speed: Option<f32>, heading: Option<f32>) -> Option<String> {
    let speed = speed.filter(|speed| *speed != 0.0)?;
    let way = heading.map_or(String::new(), |heading| format!(" · {:03}°", heading.round() as i64));
    Some(format!("{} kn{way}", speed.round() as i64))
}

/// A watch track's card, the app's words for it filled in.
fn track_card(track: &WatchTrack, salt: &str) -> TrackCard<'static> {
    let mut card = TrackCard::new(
        ("track-card", track.id, salt),
        track.name,
        track.kind,
        track.affiliation,
    )
    .code(track.id)
    .states(track.states.iter().map(|(label, tone)| {
        let state = TrackState::new(*label);
        match tone {
            Some(tone) => state.tone(*tone),
            None => state,
        }
    }))
    .updated_at(WALL_NOW - track.lag)
    .now(WALL_NOW);
    if let Some(heading) = track.heading {
        card = card.heading(heading);
    }
    if let Some(detail) = motion_of(track.speed, track.heading) {
        card = card.detail(detail);
    }
    if let Some(paint) = track.thumbnail {
        card = card.thumbnail(paint);
    }
    card
}

/// A picture's 400 by 300 scene covering `rect`, as an image's `object-cover` crops it.
struct Scene {
    origin: Pos2,
    scale: f32,
}

impl Scene {
    fn cover(rect: Rect) -> Self {
        let scale = (rect.width() / 400.0).max(rect.height() / 300.0);
        let origin = rect.center() - vec2(200.0, 150.0) * scale;
        Self { origin, scale }
    }

    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn sky(&self, painter: &Painter, top: Color32, bottom: Color32) {
        let mut mesh = Mesh::default();
        for (x, y, color) in [
            (0.0, 0.0, top),
            (400.0, 0.0, top),
            (400.0, 300.0, bottom),
            (0.0, 300.0, bottom),
        ] {
            mesh.colored_vertex(self.at(x, y), color);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(mesh);
    }

    fn shape(&self, painter: &Painter, points: &[(f32, f32)], color: Color32) {
        let points = points.iter().map(|(x, y)| self.at(*x, *y)).collect();
        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
    }

    /// Land whose top runs through `ridge`, down to the scene's foot, drawn a strip at a time.
    fn land(&self, painter: &Painter, ridge: &[(f32, f32)], color: Color32) {
        for pair in ridge.windows(2) {
            let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
            self.shape(painter, &[(x0, y0), (x1, y1), (x1, 300.0), (x0, 300.0)], color);
        }
    }

    fn circle(&self, painter: &Painter, x: f32, y: f32, r: f32, color: Color32) {
        painter.circle_filled(self.at(x, y), r * self.scale, color);
    }

    fn line(&self, painter: &Painter, from: (f32, f32), to: (f32, f32), color: Color32) {
        painter.line_segment(
            [self.at(from.0, from.1), self.at(to.0, to.1)],
            Stroke::new(2.0 * self.scale, color),
        );
    }
}

/// A coastline by day: cliffs, a lighthouse, and a calm sea, as sokkel-ui's `LIGHTHOUSE`.
fn lighthouse(painter: &Painter, rect: Rect) {
    let s = Scene::cover(rect);
    let hex = |h: &str| Color32::from_hex(h).unwrap_or_default();
    s.sky(painter, hex("#8ecae6"), hex("#d6eef7"));
    s.shape(
        painter,
        &[(0.0, 180.0), (400.0, 180.0), (400.0, 300.0), (0.0, 300.0)],
        hex("#219ebc"),
    );
    s.land(
        painter,
        &[
            (0.0, 150.0),
            (60.0, 130.0),
            (110.0, 140.0),
            (150.0, 110.0),
            (200.0, 150.0),
        ],
        hex("#5b7553"),
    );
    s.land(
        painter,
        &[(0.0, 190.0), (70.0, 180.0), (130.0, 194.0), (200.0, 190.0)],
        hex("#3d5a40"),
    );
    s.shape(
        painter,
        &[(118.0, 70.0), (136.0, 70.0), (136.0, 130.0), (118.0, 130.0)],
        hex("#f1f1f1"),
    );
    for top in [85.0, 105.0] {
        s.shape(
            painter,
            &[(118.0, top), (136.0, top), (136.0, top + 10.0), (118.0, top + 10.0)],
            hex("#d1495b"),
        );
    }
    s.shape(painter, &[(114.0, 70.0), (127.0, 56.0), (140.0, 70.0)], hex("#d1495b"));
    s.circle(painter, 127.0, 62.0, 4.0, hex("#ffd166"));
    let wave = hex("#e0f4fb").gamma_multiply(0.6);
    for (from, to, y) in [(220.0, 380.0, 230.0), (250.0, 370.0, 250.0), (230.0, 380.0, 270.0)] {
        s.line(painter, (from, y), (to, y), wave);
    }
    s.circle(painter, 330.0, 60.0, 20.0, hex("#fff8e1"));
}

/// A harbor at dusk: a low sun, a breakwater and two boats on the water, as sokkel-ui's
/// `HARBOR_DUSK`.
pub(super) fn harbor_dusk(painter: &Painter, rect: Rect) {
    let s = Scene::cover(rect);
    let hex = |h: &str| Color32::from_hex(h).unwrap_or_default();
    s.sky(painter, hex("#f7b267"), hex("#f4845f"));
    s.circle(painter, 290.0, 150.0, 38.0, hex("#fde4a6"));
    s.shape(
        painter,
        &[(0.0, 168.0), (400.0, 168.0), (400.0, 300.0), (0.0, 300.0)],
        hex("#355070"),
    );
    s.shape(
        painter,
        &[(0.0, 168.0), (400.0, 168.0), (400.0, 174.0), (0.0, 174.0)],
        hex("#6d597a").gamma_multiply(0.6),
    );
    s.shape(
        painter,
        &[(170.0, 196.0), (188.0, 186.0), (228.0, 186.0), (228.0, 196.0)],
        hex("#2a3d55"),
    );
    for (x, y) in [(60.0, 230.0), (250.0, 250.0)] {
        let wide = if x < 100.0 { 60.0 } else { 70.0 };
        s.shape(
            painter,
            &[(x, y), (x + wide, y), (x + wide - 10.0, y + 12.0), (x + 10.0, y + 12.0)],
            hex("#1d2b3d"),
        );
    }
    s.shape(painter, &[(88.0, 230.0), (88.0, 196.0), (110.0, 226.0)], hex("#e8e1d5"));
    s.shape(
        painter,
        &[(282.0, 250.0), (282.0, 220.0), (300.0, 246.0)],
        hex("#e8e1d5"),
    );
    let glint = hex("#fde4a6").gamma_multiply(0.45);
    for (from, to, y) in [(180.0, 400.0, 205.0), (120.0, 240.0, 222.0), (240.0, 390.0, 270.0)] {
        s.line(painter, (from, y), (to, y), glint);
    }
}

/// One contact: its glyph turned to its heading in the hostile color, its name and id, live, its
/// affiliation and how it moves; then the card chosen, and the watch's tracks as a list's rows.
pub fn track_card_story(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "A hostile contact, tasked, live, its speed and heading under its chips",
    );
    ui.scope(|ui| {
        ui.set_max_width(384.0);
        track_card(watch_track("contact-14"), "card").show(ui);
    });
    section(ui, "The card chosen: edged and ringed in primary");
    ui.scope(|ui| {
        ui.set_max_width(384.0);
        track_card(watch_track("survey-1"), "chosen")
            .selectable(true)
            .selected(true)
            .show(ui);
    });
    section(ui, "Unframed, as a list's rows: no edge, ground or padding of its own");
    ui.scope(|ui| {
        ui.set_max_width(384.0);
        ui.spacing_mut().item_spacing.y = 12.0;
        for id in ["contact-14", "radar-harbor", "contact-9"] {
            track_card(watch_track(id), "row").framed(false).show(ui);
        }
    });
}

/// Cards of a few tracks: a sensor with a picture, a ferry gone quiet (stale), a contact lost for
/// minutes, and a simulated aircraft, in two columns.
pub fn track_cards_several(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "A sensor with its picture, a ferry gone stale, a contact lost for minutes, a simulated aircraft",
    );
    let ids = ["radar-harbor", "ferry-juniper", "contact-9", "survey-1"];
    for pair in ids.chunks(2) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for id in pair {
                ui.vertical(|ui| {
                    ui.set_width(380.0);
                    track_card(watch_track(id), "several").show(ui);
                });
            }
        });
        ui.add_space(8.0);
    }
}

/// A pending track whose affiliation chip is a menu: choosing one judges it, and the glyph and
/// chip follow. Pressing the card picks it.
pub fn track_card_judge(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Pending: its affiliation chip a menu of the five; pressing the card picks it",
    );
    let pending = watch_track("new-33");
    let affiliation = held(ui, "track-judge-affiliation", || pending.affiliation);
    let selected = held(ui, "track-judge-selected", || false);
    ui.scope(|ui| {
        ui.set_max_width(384.0);
        let mut card = TrackCard::new("track-judge", pending.name, pending.kind, affiliation)
            .code(pending.id)
            .updated_at(WALL_NOW - pending.lag)
            .now(WALL_NOW)
            .affiliation_menu(true)
            .selectable(true)
            .selected(selected);
        if let Some(heading) = pending.heading {
            card = card.heading(heading);
        }
        if let Some(detail) = motion_of(pending.speed, pending.heading) {
            card = card.detail(detail);
        }
        let shown = card.show(ui);
        if let Some(chosen) = shown.affiliation {
            hold(ui, "track-judge-affiliation", chosen);
        }
        if shown.pressed {
            hold(ui, "track-judge-selected", !selected);
        }
    });
}

/// The watch's tracks as a roster lists them at the wall's now, each with the affiliation the
/// story judged it to, as sokkel-ui's `watchRoster`.
fn watch_roster(judged: &[(String, TrackAffiliation)]) -> Vec<TrackRosterItem> {
    WATCH_TRACKS
        .iter()
        .map(|track| {
            let affiliation = judged
                .iter()
                .rev()
                .find(|(id, _)| id == track.id)
                .map_or(track.affiliation, |(_, a)| *a);
            let mut item = TrackRosterItem::new(track.id, track.name, track.kind, affiliation)
                .states(track.states.iter().map(|(label, tone)| {
                    let state = TrackState::new(*label);
                    match tone {
                        Some(tone) => state.tone(*tone),
                        None => state,
                    }
                }))
                .updated_at(WALL_NOW - track.lag);
            if let Some(heading) = track.heading {
                item = item.heading(heading);
            }
            if let Some(detail) = motion_of(track.speed, track.heading) {
                item = item.detail(detail);
            }
            if let Some(paint) = track.thumbnail {
                item = item.thumbnail(paint);
            }
            item
        })
        .collect()
}

/// A roster of the watch filling the canvas: a press picks a track, a card's affiliation menu
/// judges it, as sokkel-ui's `Roster` story.
fn roster(ui: &mut Ui, key: &str, selected: Option<&str>, filters: Vec<Filter>) {
    let state_key = format!("{key}-state");
    let picked_key = format!("{key}-picked");
    let judged_key = format!("{key}-judged");
    let mut state = held(ui, &state_key, || TrackRosterState::default().filtered(filters));
    let picked: Option<String> = held(ui, &picked_key, || selected.map(str::to_owned));
    let mut judged: Vec<(String, TrackAffiliation)> = held(ui, &judged_key, Vec::new);
    let tracks = watch_roster(&judged);
    let shown = TrackRoster::new(("track-roster", key), &tracks, &mut state)
        .selected(picked.as_deref())
        .affiliation_menu(true)
        .now(WALL_NOW)
        .stretch(true)
        .show(ui);
    if let Some(id) = shown.selected {
        hold(ui, &picked_key, Some(id));
    }
    if let Some(change) = shown.affiliation {
        judged.push(change);
        hold(ui, &judged_key, judged);
    }
    hold(ui, &state_key, state);
}

/// The harbor watch's tracks under their affiliations, friend first, each head with its count
/// and folding its group; a search, filters and a sort menu in the bar.
pub fn track_roster_list(_: &mut State, ui: &mut Ui) {
    roster(ui, "list", None, Vec::new());
}

/// A contact picked, as a press on the map picks it: its row drawn as chosen.
pub fn track_roster_selected(_: &mut State, ui: &mut Ui) {
    roster(ui, "selected", Some("contact-14"), Vec::new());
}

/// Filtered to the hostile and unknown tracks, the count saying how many are shown.
pub fn track_roster_filtered(_: &mut State, ui: &mut Ui) {
    roster(
        ui,
        "filtered",
        None,
        vec![Filter::new(
            "affiliation",
            FilterOperator::OneOf,
            ["hostile", "unknown"],
        )],
    );
}

/// The harbor watch's activity over six hours, in 36 bins, as sokkel-ui's `WATCH_ACTIVITY`.
fn watch_activity() -> Vec<f64> {
    (0..36)
        .map(|index| {
            let i = index as f64;
            (14.0 + 9.0 * (i / 3.2).sin() + 6.0 * (i / 1.3 + 1.0).sin() + if index > 28 { 8.0 } else { 0.0 }).round()
        })
        .collect()
}

const HOUR: i64 = 60 * MINUTE;

/// A playback timeline over the watch ending at the wall's now, holding its own time from `start`,
/// as sokkel-ui's `Timeline` story.
fn playback(ui: &mut Ui, key: &str, start: Option<i64>, activity: bool, span: i64) {
    let value_key = format!("{key}-value");
    let value: Option<i64> = held(ui, &value_key, || start);
    let counts = if activity { watch_activity() } else { Vec::new() };
    let shown = PlaybackTimeline::new(("playback", key), (WALL_NOW - span * HOUR, WALL_NOW), value)
        .label("Harbor watch")
        .activity(&counts)
        .show(ui);
    if let Some(next) = shown.value {
        hold(ui, &value_key, next);
    }
}

pub fn playback_live(_: &mut State, ui: &mut Ui) {
    playback(ui, "live", None, true, 6);
}

pub fn playback_back(_: &mut State, ui: &mut Ui) {
    playback(ui, "back", Some(WALL_NOW - 2 * HOUR), true, 6);
}

pub fn playback_days(_: &mut State, ui: &mut Ui) {
    playback(ui, "days", Some(WALL_NOW - 30 * HOUR), false, 48);
}

/// What stands on the stage in the kiosk's stories, where an app puts its map: a well on the
/// panel's ground that fills the stage.
fn kiosk_stage(ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let rect = ui.max_rect();
    let radius = t.radius("surface");
    ui.painter().rect_filled(rect, radius, t.color("panel-ground"));
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, t.color("border")),
        eframe::egui::StrokeKind::Inside,
    );
    let words = "The stage: a map fills it";
    let galley = eframe::egui::WidgetText::from(TextRole::Body.rich(&t, words)).into_galley(
        ui,
        Some(eframe::egui::TextWrapMode::Truncate),
        (rect.width() - 48.0).max(1.0),
        TextRole::Body.font(&t),
    );
    let at = rect.center() - galley.size() / 2.0;
    let said = ui.interact(
        Rect::from_min_size(at, galley.size()),
        ui.unique_id().with("kiosk-stage-words"),
        eframe::egui::Sense::hover(),
    );
    said.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Label, true, words));
    ui.painter().galley(at, galley, t.color("muted-foreground"));
}

/// Tidevann's mark, a drop over a wave, 24 across in the foreground ink.
fn kiosk_mark(ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let white = super::TIDEVANN_MARK.replace("currentColor", "#ffffff");
    ui.add(
        eframe::egui::Image::from_bytes("bytes://kiosk-mark.svg", white.into_bytes())
            .tint(t.color("foreground"))
            .fit_to_exact_size(vec2(24.0, 24.0)),
    );
}

/// A kiosk as wide as the story's canvas and as tall as is left of it, at least `least`.
fn kiosk_room(ui: &mut Ui, width: f32, least: f32) -> Rect {
    let height = ui.available_height().max(least);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), eframe::egui::Sense::hover());
    rect
}

/// The frame alone: a mark, a title and a clock over a stage that takes all the room left.
pub fn kiosk_frame(_: &mut State, ui: &mut Ui) {
    let rect = kiosk_room(ui, ui.available_width(), 480.0);
    Kiosk::new("kiosk-frame", "Tidevann")
        .label("Wall")
        .mark(kiosk_mark)
        .clock("14:30")
        .framed(true)
        .show(ui, rect, kiosk_stage);
}

/// A whole wall in a room `width` wide: counters under the head, the stage with a status wall
/// beside it, and the alert ticker along the bottom.
fn kiosk_wall(ui: &mut Ui, id: &str, width: f32) {
    let t = tokens(ui.ctx());
    let count = |status: WallStatus| SOURCES.iter().filter(|s| s.status == status).count();
    let figures = vec![
        Stat::new("Sources up", count(WallStatus::Up)).dot(t.color("good")),
        Stat::new("Degraded", count(WallStatus::Degraded)).dot(t.color("warning")),
        Stat::new("Down", count(WallStatus::Down))
            .dot(t.color("critical"))
            .emphasis(true),
        Stat::new("Vessels", "312").note("in view"),
        Stat::new("Flights", "1,204").note("in the air"),
        Stat::new("Alerts", alerts().len()).note("last hour"),
    ];
    let tiles: Vec<StatusTile> = SOURCES.iter().map(tile).collect();
    let alerts = alerts();
    let rect = kiosk_room(ui, width, 640.0);
    Kiosk::new(id, "Tidevann operations")
        .label("Operations wall")
        .mark(kiosk_mark)
        .clock("14:30:00")
        .actions(|ui| {
            ui.add(IconButton::new(Icon::Maximize2, "Full screen"));
            ui.add(IconButton::new(Icon::X, "Leave the wall"));
        })
        .figures(figures)
        .aside(|ui| {
            StatusWall::new((id, "sources"), "Sources", &tiles)
                .tile(WallTile::Sm)
                .show(ui);
        })
        .aside_width(AsideWidth::Lg)
        .foot(|ui| {
            AlertTicker::new((id, "alerts"), "Alerts", &alerts)
                .paused(true)
                .show(ui);
        })
        .framed(true)
        .show(ui, rect, kiosk_stage);
}

pub fn kiosk_whole(_: &mut State, ui: &mut Ui) {
    kiosk_wall(ui, "kiosk-wall", ui.available_width());
}

/// The wall with the room scale: on a screen 1920 by 1080 and up everything grows with it, 1.25
/// times at 1920 by 1080; in a smaller window it stands at the page's own size.
pub fn kiosk_scaled(_: &mut State, ui: &mut Ui) {
    let rect = kiosk_room(ui, ui.available_width(), 480.0);
    Kiosk::new("kiosk-room", "Tidevann")
        .label("Wall")
        .mark(kiosk_mark)
        .clock("14:30")
        .scale(KioskScale::Room)
        .framed(true)
        .show(ui, rect, kiosk_stage);
}

/// The same wall in a phone's room: everything in one column, scrolling down.
pub fn kiosk_narrow(_: &mut State, ui: &mut Ui) {
    kiosk_wall(ui, "kiosk-narrow", 390.0);
}
