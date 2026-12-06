//! The parts a wall of readings and alerts is made of: how fresh each reading is, and the latest
//! alerts one at a time in a strip, with Tidevann's jobs.

use eframe::egui::{Id, Ui};
use sokkel_egui::{
    AlertTicker, AlertTickerItem, AlertTone, ChipHue, Departure, DepartureBoard, DepartureBoardSize, DepartureStatus,
    DescriptionList, Freshness, FreshnessThresholds, Icon, ServiceNotice, ServiceNoticeKind, ServiceNoticeLine,
    ServiceNoticeLink, StatusTile, StatusWall, TaskAction, TaskActionConfirm, TaskCard, TaskEnd, TaskState, TextRole,
    TrackAffiliation, TrackGlyph, TrackGlyphSize, TrackKind, WALL_STATUSES, WallStatus, WallTile, tokens,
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
