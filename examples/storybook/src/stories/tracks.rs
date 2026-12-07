//! Tidevann's harbor watch, as sokkel-ui's `Maps/Tracks` and `Maps/Effects` stories draw it: three
//! harbors on a coast, harbor, juniper and larkspur, what moves between them, and the areas the
//! watch keeps.

use std::cell::RefCell;
use std::collections::HashMap;

use eframe::egui::{Ui, vec2};
use sokkel_egui::{TrackAffiliation, TrackKind, TrackNameWords};
use sokkel_egui_maps::geodesy::{arc, bearing, destination, distance};
use sokkel_egui_maps::{
    Basemap, MapLegend, MapPopup, MapPopupRow, MapTone, MapView, Track, TrackCluster, TrackLayer, Zone, ZoneEdge,
    ZoneFill, ZoneLayer,
};

use super::{State, section};

/// A position as latitude and longitude.
type LatLon = (f64, f64);

/// A circle of `steps` positions round `center`, `meters` out.
fn ring(center: LatLon, meters: f64, steps: usize) -> Vec<LatLon> {
    arc(center, meters, 0.0, 360.0, steps)
}

/// One thing the watch follows: who it is, and the loop of waypoints it goes round at a steady
/// speed, starting a share of the way round.
struct Route {
    id: String,
    label: String,
    affiliation: TrackAffiliation,
    kind: TrackKind,
    knots: f64,
    waypoints: Vec<(f64, f64)>,
    start: f64,
}

fn route(
    id: &str,
    label: &str,
    affiliation: TrackAffiliation,
    kind: TrackKind,
    knots: f64,
    waypoints: &[(f64, f64)],
    start: f64,
) -> Route {
    Route {
        id: id.into(),
        label: label.into(),
        affiliation,
        kind,
        knots,
        waypoints: waypoints.to_vec(),
        start,
    }
}

const HARBOR: (f64, f64) = (60.4, 5.27);
const JUNIPER: (f64, f64) = (59.0, 5.62);
const LARKSPUR: (f64, f64) = (62.48, 6.05);

fn routes() -> Vec<Route> {
    use TrackAffiliation::{Friend, Hostile, Neutral, Pending, Unknown};
    use TrackKind::{Aircraft, Sensor, Vehicle, Vessel};
    vec![
        route(
            "pilot-2",
            "Pilot 2",
            Friend,
            Vessel,
            14.0,
            &[(60.38, 4.6), (60.33, 4.35), (60.5, 4.3), (60.52, 4.6)],
            0.0,
        ),
        route(
            "patrol-7",
            "Patrol 7",
            Friend,
            Vessel,
            22.0,
            &[(60.45, 4.5), (61.4, 4.3), (62.3, 4.7), (61.4, 4.3)],
            0.1,
        ),
        route(
            "tug-ada",
            "Tug Ada",
            Friend,
            Vessel,
            8.0,
            &[(59.02, 5.35), (59.1, 5.15), (59.2, 5.25)],
            0.0,
        ),
        route(
            "survey-1",
            "Survey 1",
            Friend,
            Aircraft,
            180.0,
            &[(59.6, 4.2), (61.6, 4.2), (61.6, 3.6), (59.6, 3.6)],
            0.3,
        ),
        route(
            "contact-14",
            "Contact 14",
            Hostile,
            Vessel,
            16.0,
            &[(60.9, 3.9), (60.7, 4.5), (60.2, 4.3)],
            0.2,
        ),
        route(
            "ferry-juniper",
            "Ferry Juniper",
            Neutral,
            Vessel,
            20.0,
            &[
                (59.05, 5.15),
                (59.6, 4.8),
                (60.3, 4.8),
                (60.42, 4.85),
                (60.3, 4.8),
                (59.6, 4.8),
            ],
            0.35,
        ),
        route(
            "cargo-larkspur",
            "Cargo Larkspur",
            Neutral,
            Vessel,
            12.0,
            &[(62.55, 5.75), (62.9, 4.6), (63.3, 3.4), (62.9, 4.6)],
            0.15,
        ),
        route(
            "flight-312",
            "Flight 312",
            Neutral,
            Aircraft,
            420.0,
            &[(59.1, 5.6), (62.4, 6.1)],
            0.4,
        ),
        route(
            "contact-9",
            "Contact 9",
            Unknown,
            Vessel,
            10.0,
            &[(59.4, 4.1), (59.3, 4.4), (59.6, 4.6)],
            0.0,
        ),
        route(
            "track-21",
            "Track 21",
            Unknown,
            Aircraft,
            260.0,
            &[(61.0, 2.6), (61.9, 4.4), (62.6, 3.0)],
            0.5,
        ),
        route(
            "new-33",
            "New 33",
            Pending,
            Vessel,
            9.0,
            &[(61.75, 4.4), (61.95, 4.7), (61.7, 4.55)],
            0.0,
        ),
        route(
            "shore-3",
            "Shore unit 3",
            Friend,
            Vehicle,
            30.0,
            &[(60.45, 5.5), (60.6, 6.0), (60.4, 6.4)],
            0.0,
        ),
        route("radar-harbor", "Harbor radar", Friend, Sensor, 0.0, &[HARBOR], 0.0),
        route("radar-juniper", "Juniper radar", Friend, Sensor, 0.0, &[JUNIPER], 0.0),
        route(
            "radar-larkspur",
            "Larkspur radar",
            Friend,
            Sensor,
            0.0,
            &[LARKSPUR],
            0.0,
        ),
    ]
}

/// Meters a minute in a knot.
const KNOT: f64 = 1852.0 / 60.0;

/// Where a route stands after `minute` minutes, and the way it is going.
fn along(route: &Route, minute: f64) -> ((f64, f64), Option<f64>) {
    let points = &route.waypoints;
    if points.len() == 1 || route.knots == 0.0 {
        return (points[0], None);
    }
    let legs: Vec<(LatLon, LatLon, f64)> = (0..points.len())
        .map(|i| {
            let (from, to) = (points[i], points[(i + 1) % points.len()]);
            (from, to, distance(from, to))
        })
        .collect();
    let total: f64 = legs.iter().map(|leg| leg.2).sum();
    let mut left = (route.start * total + route.knots * KNOT * minute).rem_euclid(total);
    for &(from, to, meters) in &legs {
        if left <= meters {
            let position = destination(from, bearing(from, to), left);
            let heading = if meters - left < 1.0 {
                bearing(from, to)
            } else {
                bearing(position, to)
            };
            return (position, Some(heading));
        }
        left -= meters;
    }
    (legs[0].0, Some(bearing(legs[0].0, legs[0].1)))
}

/// The harbor watch at `minute`, each track's trail the twelve reports before it.
fn watch_at(minute: f64, trails: bool, routes: &[Route]) -> Vec<Track> {
    routes
        .iter()
        .map(|route| {
            let (position, heading) = along(route, minute);
            let mut track =
                Track::new(route.id.clone(), position, route.affiliation, route.kind).label(route.label.clone());
            if let Some(heading) = heading {
                track = track.heading(heading as f32);
            }
            let moving = route.knots > 0.0 && route.waypoints.len() > 1;
            if trails && moving {
                let every = if route.kind == TrackKind::Aircraft { 0.5 } else { 5.0 };
                track = track.trail((0..12).map(|i| along(route, minute - (12 - i) as f64 * every).0));
            }
            track
        })
        .collect()
}

/// A small seeded generator, so the busy day is the same every time.
fn seeded(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state.wrapping_add(0x6d2b_79f5);
        let mut t = state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// A busy day off the coast: `count` small loops at sea gathered near the three harbors.
fn dense_routes(count: usize) -> Vec<Route> {
    let mut next = seeded(20_261_120);
    let centers = [(60.4, 4.85), (59.05, 5.2), (62.6, 5.6)];
    (0..count)
        .map(|i| {
            let center = centers[i % centers.len()];
            let reach = 4_000.0 + next() * 30_000.0;
            let from = destination(center, next() * 360.0, reach);
            let to = destination(from, next() * 360.0, 2_000.0 + next() * 6_000.0);
            let aircraft = next() < 0.1;
            let share = next();
            let affiliation = [
                (TrackAffiliation::Neutral, 0.5),
                (TrackAffiliation::Friend, 0.22),
                (TrackAffiliation::Unknown, 0.16),
                (TrackAffiliation::Pending, 0.1),
                (TrackAffiliation::Hostile, 0.02),
            ]
            .iter()
            .scan(0.0, |sum, &(a, part)| {
                *sum += part;
                Some((a, *sum))
            })
            .find(|(_, upto)| share < *upto)
            .map_or(TrackAffiliation::Neutral, |(a, _)| a);
            let knots = if aircraft { 140.0 } else { 6.0 + next() * 14.0 };
            Route {
                id: format!("dense-{i}"),
                label: format!("{} {}", if aircraft { "Flight" } else { "Vessel" }, 100 + i),
                affiliation,
                kind: if aircraft {
                    TrackKind::Aircraft
                } else {
                    TrackKind::Vessel
                },
                knots,
                waypoints: vec![from, to],
                start: next(),
            }
        })
        .collect()
}

/// The areas the watch keeps: an anchorage, a closed area round the hostile contact's waters, a
/// patrol box, a survey area and the pilots' boarding ground.
fn zones() -> Vec<Zone> {
    vec![
        Zone::new(
            "anchorage",
            [(60.3, 4.72), (60.29, 4.9), (60.42, 4.95), (60.48, 4.82), (60.4, 4.7)],
        )
        .label("Anchorage")
        .tone(MapTone::Neutral),
        Zone::new(
            "closed-area",
            [(60.95, 3.7), (61.05, 4.35), (60.7, 4.7), (60.1, 4.45), (60.15, 3.95)],
        )
        .label("Closed area")
        .tone(MapTone::Hostile)
        .fill(ZoneFill::Hatched)
        .edge(ZoneEdge::Dashed),
        Zone::new("patrol-box", [(61.25, 4.75), (61.25, 5.6), (62.35, 5.6), (62.35, 4.75)])
            .label("Patrol box")
            .tone(MapTone::Friend)
            .fill(ZoneFill::None)
            .edge(ZoneEdge::Dashed),
        Zone::new("survey-area", [(61.3, 3.1), (61.3, 3.9), (62.0, 3.9), (62.0, 3.1)])
            .label("Survey area")
            .tone(MapTone::Unknown)
            .fill(ZoneFill::Hatched),
        Zone::new("boarding", ring((60.1, 4.72), 8_000.0, 48)).label("Pilot boarding"),
    ]
}

/// The coast's watched areas, each glowing in its tone: a restricted water, an exercise area, a
/// patrol box and an anchorage.
fn coast_zones() -> Vec<Zone> {
    vec![
        Zone::new(
            "restricted",
            [(5.75, -12.6), (4.95, -11.5), (5.65, -10.95), (6.45, -11.95)],
        )
        .label("Restricted water")
        .tone(MapTone::Hostile),
        Zone::new("exercise", [(3.9, -10.7), (3.9, -9.2), (4.95, -9.2), (4.95, -10.7)])
            .label("Exercise area")
            .tone(MapTone::Unknown)
            .fill(ZoneFill::Hatched),
        Zone::new("patrol", [(3.9, -13.2), (3.9, -11.7), (4.7, -11.7), (4.7, -13.2)])
            .label("Patrol box")
            .tone(MapTone::Friend)
            .edge(ZoneEdge::Dashed)
            .fill(ZoneFill::None),
        Zone::new("anchorage", ring((6.0, -10.75), 30_000.0, 48))
            .label("Anchorage")
            .tone(MapTone::Neutral),
    ]
}

/// Each story's map and layers, kept between frames.
struct Scene {
    map: MapView,
    zones: ZoneLayer,
    tracks: TrackLayer,
}

thread_local! {
    static SCENES: RefCell<HashMap<&'static str, Scene>> = RefCell::new(HashMap::new());
}

/// The watch's map in the story's own place, on the dark basemap as the web's watch stories draw
/// it, its zones and then its tracks over it.
fn watch(
    ui: &mut Ui,
    key: &'static str,
    make: impl FnOnce() -> Scene,
    tracks: &[Track],
    after: impl FnOnce(&mut Ui, &mut MapView, &eframe::egui::Response),
) {
    let width = ui.available_width();
    SCENES.with_borrow_mut(|scenes| {
        let scene = scenes.entry(key).or_insert_with(|| {
            let mut scene = make();
            scene.map.basemap = Some(Basemap::Dark);
            scene
        });
        scene.tracks.set_tracks(tracks);
        let response = scene.map.show_with(
            ui,
            vec2(width, 460.0),
            &[],
            &[],
            &mut [&mut scene.zones, &mut scene.tracks],
        );
        if let Some(bounds) = scene.tracks.take_zoom() {
            scene.map.zoom_to(bounds);
        }
        after(ui, &mut scene.map, &response);
    });
}

/// A scene on `map` with these zones and tracks.
fn scene(map: MapView, zones: ZoneLayer, tracks: TrackLayer) -> Scene {
    Scene { map, zones, tracks }
}

/// The legend of the affiliations, with how many tracks each has.
fn legend(ui: &mut Ui, tracks: &[Track], response: &eframe::egui::Response) {
    let t = MapView::worn(ui.ctx(), response);
    let names = TrackNameWords::default();
    let mut legend = MapLegend::new("Affiliation");
    for affiliation in TrackAffiliation::ALL {
        let count = tracks.iter().filter(|track| track.affiliation == affiliation).count();
        legend = legend.row(t.color(affiliation.token()), names.affiliation(affiliation), count);
    }
    legend.show(ui, response);
}

const WATCH_CAMERA: (f64, f64, f64) = (60.85, 4.6, 5.6);
const AREAS_CAMERA: (f64, f64, f64) = (61.2, 4.4, 6.3);
const APPROACH_CAMERA: (f64, f64, f64) = (60.55, 4.8, 7.5);

fn at(camera: (f64, f64, f64)) -> MapView {
    MapView::new(camera.0, camera.1, camera.2)
}

pub fn tracks(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Harbor watch: vessels and aircraft near harbor, juniper and larkspur",
    );
    let tracks = watch_at(0.0, false, &routes());
    watch(
        ui,
        "tracks",
        || scene(at(WATCH_CAMERA), ZoneLayer::new(), TrackLayer::new()),
        &tracks,
        |ui, _, response| legend(ui, &tracks, response),
    );
}

pub fn trails(_: &mut State, ui: &mut Ui) {
    section(ui, "Harbor watch: each track's trail behind it, fading into the past");
    let tracks = watch_at(0.0, true, &routes());
    watch(
        ui,
        "trails",
        || scene(at(WATCH_CAMERA), ZoneLayer::new(), TrackLayer::new()),
        &tracks,
        |ui, _, response| legend(ui, &tracks, response),
    );
}

pub fn selected(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Harbor watch: one contact picked, ringed inside its halo, with its card",
    );
    let tracks = watch_at(0.0, true, &routes());
    watch(
        ui,
        "selected",
        || {
            let mut map = at(WATCH_CAMERA);
            map.selected = Some("contact-14".into());
            scene(map, ZoneLayer::new(), TrackLayer::new())
        },
        &tracks,
        |ui, map, response| {
            legend(ui, &tracks, response);
            let names = TrackNameWords::default();
            let t = MapView::worn(ui.ctx(), response);
            let Some(track) = map
                .selected
                .as_deref()
                .and_then(|id| tracks.iter().find(|track| track.id == id))
            else {
                return;
            };
            let mut popup = MapPopup::new(track.label.clone().unwrap_or_else(|| track.id.clone()))
                .description(names.kind(track.kind))
                .row(
                    MapPopupRow::new("Affiliation", names.affiliation(track.affiliation))
                        .color(t.color(track.affiliation.token())),
                );
            if let Some(heading) = track.heading {
                popup = popup.row(MapPopupRow::new("Heading", format!("{:03.0}°", heading)));
            }
            let (lat, lon) = track.position;
            popup = popup.row(MapPopupRow::new("Position", format!("{lat:.4}° N, {lon:.4}° E")));
            popup.show(ui, map);
        },
    );
}

pub fn dense(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Harbor watch: 240 tracks on a busy day, gathered into counted clusters",
    );
    let tracks = watch_at(0.0, false, &dense_routes(240));
    watch(
        ui,
        "dense",
        || {
            let layer = TrackLayer::new().cluster(Some(TrackCluster::default())).labels(false);
            scene(at(APPROACH_CAMERA), ZoneLayer::new(), layer)
        },
        &tracks,
        |ui, _, response| legend(ui, &tracks, response),
    );
}

pub fn zoned(_: &mut State, ui: &mut Ui) {
    section(ui, "Harbor watch: the areas the watch keeps, the closed area picked");
    let tracks = watch_at(0.0, false, &routes());
    watch(
        ui,
        "zones",
        || {
            let mut map = at(AREAS_CAMERA);
            map.selected = Some("closed-area".into());
            scene(map, ZoneLayer::new().zones(zones()), TrackLayer::new().labels(false))
        },
        &tracks,
        |_, _, _| {},
    );
}

pub fn glowing_zones(_: &mut State, ui: &mut Ui) {
    section(ui, "Coast watch: watched areas, each glowing in its tone");
    let camera = (5.9, -10.4, 6.4);
    watch(
        ui,
        "glowing-zones",
        || {
            scene(
                at(camera),
                ZoneLayer::new().glow(true).zones(coast_zones()),
                TrackLayer::new(),
            )
        },
        &[],
        |_, _, _| {},
    );
}
