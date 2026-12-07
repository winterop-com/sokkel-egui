//! The track and zone layers over a map: what they draw in the light and the dark scheme, and how a
//! press on a track or a zone selects it as the map's selection.

use egui_kittest::Harness;
use sokkel_egui::{Appearance, Scheme, TrackAffiliation, TrackKind, install};
use sokkel_egui_maps::{MapTone, MapView, Track, TrackLayer, Zone, ZoneEdge, ZoneFill, ZoneLayer};

/// A small watch west of a coast: four tracks, one hostile with a trail, and three zones, one
/// with a hole.
fn tracks() -> Vec<Track> {
    vec![
        Track::new("patrol-7", (60.9, 4.3), TrackAffiliation::Friend, TrackKind::Vessel)
            .heading(20.0)
            .label("Patrol 7")
            .trail([(60.5, 4.2), (60.6, 4.22), (60.7, 4.25), (60.8, 4.28)]),
        Track::new("contact-14", (60.55, 3.7), TrackAffiliation::Hostile, TrackKind::Vessel)
            .heading(250.0)
            .label("Contact 14")
            .trail([(60.7, 4.3), (60.65, 4.1), (60.6, 3.9)]),
        Track::new(
            "flight-312",
            (61.2, 5.0),
            TrackAffiliation::Neutral,
            TrackKind::Aircraft,
        )
        .heading(10.0)
        .label("Flight 312"),
        Track::new(
            "radar-harbor",
            (60.4, 5.27),
            TrackAffiliation::Friend,
            TrackKind::Sensor,
        )
        .label("Harbor radar"),
        Track::new("new-33", (61.5, 4.6), TrackAffiliation::Pending, TrackKind::Satellite)
            .heading(90.0)
            .label("New 33"),
    ]
}

fn zones() -> Vec<Zone> {
    vec![
        Zone::polygons(
            "anchorage",
            vec![vec![
                vec![(60.2, 4.5), (60.2, 5.0), (60.5, 5.0), (60.5, 4.5)],
                vec![(60.28, 4.65), (60.28, 4.85), (60.42, 4.85), (60.42, 4.65)],
            ]],
        )
        .label("Anchorage")
        .tone(MapTone::Neutral),
        Zone::new("closed-area", [(60.3, 3.4), (60.3, 3.9), (60.8, 4.0), (60.85, 3.5)])
            .label("Closed area")
            .tone(MapTone::Hostile)
            .fill(ZoneFill::Hatched)
            .edge(ZoneEdge::Dashed),
        Zone::new("patrol-box", [(60.9, 4.8), (60.9, 5.4), (61.4, 5.4), (61.4, 4.8)])
            .label("Patrol box")
            .tone(MapTone::Friend)
            .fill(ZoneFill::None)
            .edge(ZoneEdge::Dashed),
    ]
}

struct Scene {
    map: MapView,
    tracks: TrackLayer,
    zones: ZoneLayer,
}

fn harness(scheme: Scheme, selected: Option<&str>) -> Harness<'static, Scene> {
    let mut map = MapView::new(60.8, 4.4, 7.0);
    map.bare = true;
    map.selected = selected.map(str::to_owned);
    let scene = Scene {
        map,
        tracks: TrackLayer::new(),
        zones: ZoneLayer::new().glow(true).zones(zones()),
    };
    let mut harness = Harness::builder().with_size([640.0, 420.0]).build_ui_state(
        move |ui, scene: &mut Scene| {
            install(
                ui.ctx(),
                &Appearance {
                    scheme,
                    ..Default::default()
                },
            );
            scene.tracks.set_tracks(tracks());
            scene.map.show_with(
                ui,
                egui::vec2(620.0, 400.0),
                &[],
                &[],
                &mut [&mut scene.zones, &mut scene.tracks],
            );
        },
        scene,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn tracks_and_zones_in_the_light_scheme() {
    let mut harness = harness(Scheme::Light, Some("contact-14"));
    harness.snapshot("track_zone_layers_light");
}

#[test]
fn tracks_and_zones_in_the_dark_scheme() {
    let mut harness = harness(Scheme::Dark, Some("closed-area"));
    harness.snapshot("track_zone_layers_dark");
}

#[test]
fn a_press_on_a_track_selects_it_and_a_press_on_a_zone_the_zone() {
    let mut harness = harness(Scheme::Light, None);
    let track = harness.state().map.point_of("flight-312").expect("the flight is drawn");
    harness.hover_at(track);
    harness.run_steps(2);
    harness.event(egui::Event::PointerButton {
        pos: track,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    });
    harness.event(egui::Event::PointerButton {
        pos: track,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    });
    harness.run_steps(2);
    assert_eq!(harness.state().map.selected.as_deref(), Some("flight-312"));

    // the patrol box is drawn with no inside, and its inside still answers
    let room = harness.state().map.room();
    let inside = harness.state().map.point_of("patrol-box").expect("the box's label") + egui::vec2(0.0, 30.0);
    assert!(room.contains(inside));
    harness.hover_at(inside);
    harness.run_steps(2);
    harness.event(egui::Event::PointerButton {
        pos: inside,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    });
    harness.event(egui::Event::PointerButton {
        pos: inside,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    });
    harness.run_steps(2);
    assert_eq!(harness.state().map.selected.as_deref(), Some("patrol-box"));
}

#[test]
fn a_selection_from_outside_stays_while_its_track_is_drawn() {
    let mut harness = harness(Scheme::Light, Some("new-33"));
    harness.run_steps(3);
    assert_eq!(harness.state().map.selected.as_deref(), Some("new-33"));
}
