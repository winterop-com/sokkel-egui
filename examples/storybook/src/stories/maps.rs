use eframe::egui::{Ui, vec2};
use sokkel_egui::tokens;
use sokkel_egui_maps::{
    CoverageLayer, CoverageSweep, LinkLayer, LinkPath, MapCorner, MapFollow, MapGoTo, MapLink, MapTone, MapView,
    Marker, RangeRings, Route, SensorCone,
};

use super::{State, section};

/// Sites in the Nordic region, by plain geography.
fn sites() -> Vec<Marker> {
    vec![
        Marker::new(59.9139, 10.7522, "Oslo"),
        Marker::new(60.3913, 5.3221, "Bergen").series(1),
        Marker::new(63.4305, 10.3951, "Trondheim").series(2),
        Marker::new(59.3293, 18.0686, "Stockholm").series(3),
        Marker::new(57.7089, 11.9746, "Gothenburg").series(4),
    ]
}

pub fn map(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    section(ui, "Sites and the routes between them");
    let routes = [
        Route::new([(59.9139, 10.7522), (60.3913, 5.3221)]),
        Route::new([(59.9139, 10.7522), (63.4305, 10.3951)]).series(2),
        Route::new([(59.9139, 10.7522), (57.7089, 11.9746), (59.3293, 18.0686)]).series(3),
    ];
    state.map.show(ui, vec2(width, 460.0), &sites(), &routes);
}

/// The maps the follow and go-to stories draw, each its own camera, and what their parts hold.
pub struct MapTools {
    follow: sokkel_egui_maps::MapView,
    following: bool,
    follow_corner: sokkel_egui_maps::MapView,
    go_to: [sokkel_egui_maps::MapView; 3],
    fields: [sokkel_egui_maps::MapGoToState; 3],
}

impl Default for MapTools {
    fn default() -> Self {
        let harbor = || sokkel_egui_maps::MapView::new(60.40, 5.26, 9.0);
        Self {
            follow: harbor(),
            following: true,
            follow_corner: harbor(),
            go_to: [harbor(), harbor(), harbor()],
            fields: [
                Default::default(),
                sokkel_egui_maps::MapGoToState {
                    text: "harbor".into(),
                    invalid: true,
                },
                sokkel_egui_maps::MapGoToState {
                    text: "60.39, 5.32".into(),
                    invalid: false,
                },
            ],
        }
    }
}

/// Where a patrol is on its round of the harbor, a step every two seconds.
fn patrol(step: usize) -> (f64, f64) {
    const ROUND: [(f64, f64); 6] = [
        (60.400, 5.262),
        (60.404, 5.250),
        (60.410, 5.240),
        (60.414, 5.252),
        (60.410, 5.266),
        (60.405, 5.270),
    ];
    ROUND[step % ROUND.len()]
}

pub fn follow(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    let tools = &mut state.map_tools;
    let step = (ui.input(|i| i.time) / 2.0) as usize;
    ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
    let (lat, lon) = patrol(step);
    let markers = [
        Marker::new(lat, lon, "Patrol 7").id("patrol-7"),
        Marker::new(60.37, 5.33, "Ferry 12").id("ferry-12").series(1),
    ];
    section(ui, "Following a patrol");
    ui.push_id("follow", |ui| {
        tools.follow.show(ui, vec2(width, 360.0), &markers, &[]);
        if tools.following {
            if MapFollow::new(lat, lon, "Patrol 7")
                .zoom(9.0)
                .show(ui, &mut tools.follow)
            {
                tools.following = false;
            }
        } else if ui.add(sokkel_egui::Button::new("Follow Patrol 7")).clicked() {
            tools.following = true;
        }
    });
    section(ui, "In the bottom right, its name cut short");
    ui.push_id("follow-corner", |ui| {
        tools.follow_corner.show(ui, vec2(280.0, 220.0), &markers, &[]);
        let _ = MapFollow::new(lat, lon, "Patrol 7 out of the north harbor on its night round")
            .corner(MapCorner::BottomRight)
            .show(ui, &mut tools.follow_corner);
    });
}

pub fn go_to(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    let tools = &mut state.map_tools;
    let titles = [
        "Empty",
        "What is no position, marked and said",
        "In the bottom left, holding a position",
    ];
    for (i, title) in titles.into_iter().enumerate() {
        section(ui, title);
        let map = &mut tools.go_to[i];
        let field = &mut tools.fields[i];
        ui.push_id(i, |ui| {
            map.show(ui, vec2(width, 180.0), &sites(), &[]);
            let corner = if i == 2 {
                MapCorner::BottomLeft
            } else {
                MapCorner::TopLeft
            };
            MapGoTo::new(field).corner(corner).show(ui, map);
        });
    }
}

thread_local! {
    /// Each tracks and effects story's map, by its story, made the first time it is drawn.
    static WATCH_MAPS: std::cell::RefCell<std::collections::HashMap<&'static str, MapView>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The map a story keeps between frames, looking at `lat`, `lon` at `zoom` when first drawn.
fn watch_map(story: &'static str, lat: f64, lon: f64, zoom: f64, show: impl FnOnce(&mut MapView)) {
    watch_map_selected(story, lat, lon, zoom, None, show);
}

/// [`watch_map`] with `selected` chosen when it is first drawn.
fn watch_map_selected(
    story: &'static str,
    lat: f64,
    lon: f64,
    zoom: f64,
    selected: Option<&str>,
    show: impl FnOnce(&mut MapView),
) {
    WATCH_MAPS.with_borrow_mut(|maps| {
        show(maps.entry(story).or_insert_with(|| {
            let mut map = MapView::new(lat, lon, zoom);
            map.selected = selected.map(str::to_owned);
            map
        }))
    });
}

/// Tidevann's three harbors on the coast, `(lat, lon)`.
const HARBOR: (f64, f64) = (60.4, 5.27);
const JUNIPER: (f64, f64) = (59.0, 5.62);
const LARKSPUR: (f64, f64) = (62.48, 6.05);

/// The radars at the harbors, as the watch's tracks mark them, in the friend color.
fn radars(ui: &Ui) -> Vec<Marker> {
    let friend = tokens(ui.ctx()).color("track-friend");
    [
        (HARBOR, "Harbor radar"),
        (JUNIPER, "Juniper radar"),
        (LARKSPUR, "Larkspur radar"),
    ]
    .into_iter()
    .map(|((lat, lon), label)| Marker::new(lat, lon, label).color(friend))
    .collect()
}

/// Each harbor's radar a wedge out to sea.
fn radar_cones() -> Vec<SensorCone> {
    vec![
        SensorCone::new("radar-harbor", HARBOR.0, HARBOR.1, 90_000.0)
            .wedge(270.0, 140.0)
            .tone(MapTone::Friend),
        SensorCone::new("radar-juniper", JUNIPER.0, JUNIPER.1, 80_000.0)
            .wedge(255.0, 120.0)
            .tone(MapTone::Friend),
        SensorCone::new("radar-larkspur", LARKSPUR.0, LARKSPUR.1, 100_000.0)
            .wedge(290.0, 110.0)
            .tone(MapTone::Friend),
    ]
}

pub fn coverage(_: &mut State, ui: &mut Ui) {
    section(ui, "What the three radars cover, each a wedge fading out to its range");
    let width = ui.available_width();
    let markers = radars(ui);
    let mut layer = CoverageLayer::new().cones(radar_cones());
    watch_map("coverage", 60.75, 4.9, 5.9, |map| {
        map.show_with(ui, vec2(width, 660.0), &markers, &[], &mut [&mut layer]);
    });
}

pub fn range_rings(_: &mut State, ui: &mut Ui) {
    section(ui, "Every 20 km from harbor, written on the sea side");
    let width = ui.available_width();
    let markers = radars(ui);
    let mut layer = CoverageLayer::new().rings([RangeRings::new(
        "harbor-rings",
        HARBOR.0,
        HARBOR.1,
        [20_000.0, 40_000.0, 60_000.0, 80_000.0],
    )
    .label_bearing(250.0)]);
    watch_map("range rings", 60.5, 4.6, 7.6, |map| {
        map.show_with(ui, vec2(width, 660.0), &markers, &[], &mut [&mut layer]);
    });
}

/// The watch's tracks that go after another, and those they go after, `(id, lat, lon, label, tone)`.
const TRACKS: [(&str, f64, f64, &str, MapTone); 6] = [
    ("patrol-7", 61.0, 3.9, "Patrol 7", MapTone::Friend),
    ("contact-14", 61.6, 2.5, "Contact 14", MapTone::Hostile),
    ("survey-1", 59.85, 3.6, "Survey 1", MapTone::Friend),
    ("track-21", 59.4, 2.2, "Track 21", MapTone::Unknown),
    ("pilot-2", 60.15, 4.6, "Pilot 2", MapTone::Neutral),
    ("new-33", 60.55, 3.5, "New 33", MapTone::Pending),
];

fn track(id: &str) -> (f64, f64) {
    TRACKS
        .iter()
        .find(|(one, ..)| *one == id)
        .map_or((0.0, 0.0), |(_, lat, lon, ..)| (*lat, *lon))
}

pub fn links(_: &mut State, ui: &mut Ui) {
    section(ui, "Who goes after whom, and the radars harbor reads");
    let width = ui.available_width();
    let t = tokens(ui.ctx());
    let mut markers = radars(ui);
    markers.extend(
        TRACKS
            .iter()
            .map(|(id, lat, lon, label, tone)| Marker::new(*lat, *lon, *label).id(*id).color(t.color(tone.token()))),
    );
    let mut links = vec![
        MapLink::new("harbor-juniper", HARBOR, JUNIPER)
            .tone(MapTone::Friend)
            .measure(true),
        MapLink::new("harbor-larkspur", HARBOR, LARKSPUR)
            .tone(MapTone::Friend)
            .measure(true),
    ];
    links.extend(
        [
            ("patrol-7", "contact-14"),
            ("survey-1", "track-21"),
            ("pilot-2", "new-33"),
        ]
        .map(|(from, to)| {
            let tone = TRACKS
                .iter()
                .find(|(id, ..)| *id == to)
                .map_or(MapTone::Plain, |each| each.4);
            MapLink::new(format!("{from}-{to}"), track(from), track(to))
                .tone(tone)
                .path(LinkPath::Straight)
                .dashed(true)
                .measure(true)
        }),
    );
    let mut layer = LinkLayer::new(links);
    watch_map_selected("links", 60.9, 4.0, 6.5, Some("survey-1-track-21"), |map| {
        map.show_with(ui, vec2(width, 660.0), &markers, &[], &mut [&mut layer]);
    });
}

/// Tidevann's three coastal stations and its inland site on another coast, `(lat, lon)`.
const COAST_HARBOR: (f64, f64) = (6.31, -10.8);
const COAST_JUNIPER: (f64, f64) = (6.75, -11.37);
const COAST_LARKSPUR: (f64, f64) = (5.01, -9.04);
const INLAND: (f64, f64) = (7.05, -9.6);

pub fn radar_sweep(_: &mut State, ui: &mut Ui) {
    section(ui, "Three coastal radars and an inland one, sweeping");
    let width = ui.available_width();
    let mut layer = CoverageLayer::new()
        .cones([
            SensorCone::new("radar-harbor", COAST_HARBOR.0, COAST_HARBOR.1, 170_000.0)
                .wedge(215.0, 150.0)
                .tone(MapTone::Friend),
            SensorCone::new("radar-juniper", COAST_JUNIPER.0, COAST_JUNIPER.1, 140_000.0)
                .wedge(230.0, 120.0)
                .tone(MapTone::Friend),
            SensorCone::new("radar-larkspur", COAST_LARKSPUR.0, COAST_LARKSPUR.1, 160_000.0)
                .wedge(200.0, 130.0)
                .tone(MapTone::Friend),
            SensorCone::new("radar-inland", INLAND.0, INLAND.1, 120_000.0).tone(MapTone::Neutral),
        ])
        .rings([
            RangeRings::new("inland-rings", INLAND.0, INLAND.1, [40_000.0, 80_000.0, 120_000.0]).label_bearing(160.0),
        ])
        .sweep(CoverageSweep::default());
    watch_map("radar sweep", 5.9, -10.4, 7.4, |map| {
        map.show_with(ui, vec2(width, 660.0), &[], &[], &mut [&mut layer]);
    });
}

/// A small seeded generator, so the links are the same every time, as the web story's.
fn seeded(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state.wrapping_add(0x6d2b_79f5);
        let mut mixed = (state ^ (state >> 15)).wrapping_mul(1 | state);
        mixed = (mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(61 | mixed))) ^ mixed;
        f64::from(mixed ^ (mixed >> 14)) / 4_294_967_296.0
    }
}

/// Where Tidevann's links start: its home site in northern Europe, `(lat, lon)`.
const HOME: (f64, f64) = (59.91, 10.75);

/// Cities round the world the sites stand near, `(lon, lat, weight)`: how many links each draws.
const CITIES: [(f64, f64, u32); 52] = [
    (-0.13, 51.51, 8),
    (2.35, 48.86, 6),
    (13.4, 52.52, 6),
    (4.9, 52.37, 5),
    (8.68, 50.11, 6),
    (-3.7, 40.42, 3),
    (12.5, 41.9, 3),
    (18.07, 59.33, 4),
    (24.94, 60.17, 3),
    (21.01, 52.23, 3),
    (16.37, 48.21, 3),
    (28.98, 41.01, 3),
    (37.62, 55.75, 2),
    (-74.0, 40.71, 10),
    (-77.04, 38.9, 5),
    (-87.63, 41.88, 4),
    (-122.42, 37.77, 8),
    (-118.24, 34.05, 5),
    (-122.33, 47.61, 4),
    (-79.38, 43.65, 4),
    (-73.57, 45.5, 2),
    (-99.13, 19.43, 3),
    (-46.63, -23.55, 5),
    (-58.38, -34.6, 3),
    (-70.65, -33.45, 2),
    (-77.04, -12.05, 2),
    (-74.07, 4.71, 2),
    (139.69, 35.69, 8),
    (126.98, 37.57, 5),
    (121.47, 31.23, 5),
    (114.17, 22.32, 6),
    (103.82, 1.35, 7),
    (100.5, 13.76, 3),
    (106.85, -6.21, 3),
    (72.88, 19.08, 5),
    (77.21, 28.61, 4),
    (77.59, 12.97, 4),
    (55.27, 25.2, 5),
    (51.53, 25.29, 2),
    (46.68, 24.71, 2),
    (151.21, -33.87, 5),
    (144.96, -37.81, 3),
    (174.76, -36.85, 2),
    (115.86, -31.95, 2),
    (18.42, -33.92, 3),
    (28.05, -26.2, 3),
    (36.82, -1.29, 2),
    (3.38, 6.52, 3),
    (31.24, 30.04, 3),
    (-7.59, 33.57, 2),
    (-21.94, 64.15, 2),
    (-17.45, 14.69, 2),
];

/// Two hundred links from home to sites near the cities, each city's sites within about a degree
/// of it, spread by weight; each link's rate skewed low, so a few busy links stand out. Most are
/// known peers, some unknown and a few flagged.
fn network_links() -> Vec<MapLink> {
    let mut next = seeded(20_261_120);
    let total: u32 = CITIES.iter().map(|city| city.2).sum();
    (0..200)
        .map(|index| {
            let mut pick = next() * f64::from(total);
            let city = CITIES
                .iter()
                .find(|city| {
                    pick -= f64::from(city.2);
                    pick < 0.0
                })
                .unwrap_or(&CITIES[0]);
            let lon = city.0 + (next() - 0.5) * 2.0;
            let lat = city.1 + (next() - 0.5) * 1.4;
            let rate = (next().powf(2.2) * 1000.0).round() / 1000.0;
            let draw = next();
            let tone = if draw < 0.05 {
                MapTone::Hostile
            } else if draw < 0.17 {
                MapTone::Unknown
            } else {
                MapTone::Friend
            };
            MapLink::new(format!("site-{:03}", index + 1), HOME, (lat, lon))
                .tone(tone)
                .rate(rate as f32)
        })
        .collect()
}

pub fn flowing_links(_: &mut State, ui: &mut Ui) {
    section(ui, "Two hundred links from home, light running along each by its rate");
    let width = ui.available_width();
    let mut layer = LinkLayer::new(network_links())
        .path(LinkPath::Straight)
        .width(1.0)
        .arc(sokkel_egui_maps::ARC_HEIGHT)
        .flow(true);
    watch_map("flowing links", 22.0, 20.0, 2.35, |map| {
        map.show_with(ui, vec2(width, 660.0), &[], &[], &mut [&mut layer]);
    });
}
