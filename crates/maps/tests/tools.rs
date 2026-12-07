//! The map's tools: the compass among its buttons, the pointer's position with a scale bar, and the
//! ruler that measures between two presses.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Scheme, install};
use sokkel_egui_maps::{CoordinateFormat, Hemispheres, format_coordinates};
use sokkel_egui_maps::{MapCompass, MapCoordinates, MapRuler, MapRulerResponse, MapView, Marker};

const HARBOR: (f64, f64) = (60.4, 5.27);
const CONTACT: (f64, f64) = (60.78, 4.26);

struct Board {
    map: MapView,
    ruler: MapRuler,
    said: Vec<MapRulerResponse>,
}

fn harness(scheme: Scheme, ruler: MapRuler) -> Harness<'static, Board> {
    let appearance = Appearance {
        scheme,
        ..Default::default()
    };
    let mut harness = Harness::builder().with_size([840.0, 420.0]).build_ui_state(
        move |ui, board: &mut Board| {
            install(ui.ctx(), &appearance);
            ui.add_space(10.0);
            let markers = [
                Marker::new(HARBOR.0, HARBOR.1, "").id("harbor"),
                Marker::new(CONTACT.0, CONTACT.1, "").id("contact").series(3),
            ];
            board.map.show(ui, egui::vec2(800.0, 380.0), &markers, &[]);
            let said = board.ruler.show(ui, &mut board.map);
            if said != MapRulerResponse::default() {
                board.said.push(said);
            }
            MapCompass::new().show(ui, &mut board.map);
            MapCoordinates::new().show(ui, &mut board.map);
        },
        Board {
            map: MapView::new(60.58, 4.8, 8.0),
            ruler,
            said: Vec::new(),
        },
    );
    harness.run_steps(3);
    harness
}

fn press(harness: &mut Harness<'static, Board>, at: Pos2) {
    harness.hover_at(at);
    harness.run_steps(2);
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
    harness.run_steps(2);
}

#[test]
fn the_compass_stands_under_the_maps_own_buttons_and_says_the_bearing() {
    let harness = harness(Scheme::Light, MapRuler::new());
    let compass = harness.get_by_label("Reset to north (bearing 000°)").rect();
    let ruler = harness.get_by_label("Measure a distance").rect();
    let basemap = harness.get_by_label("Basemap").rect();
    assert!(
        ruler.top() >= basemap.bottom() + 8.0 - 0.5,
        "{ruler:?} under {basemap:?}"
    );
    assert!(
        compass.top() >= ruler.bottom() + 8.0 - 0.5,
        "{compass:?} under {ruler:?}"
    );
    assert!(
        (compass.right() - basemap.right()).abs() <= 2.0,
        "under the map's own, 12 in"
    );
    assert_eq!(compass.width(), 28.0, "control-sm square");
}

#[test]
fn the_coordinates_say_where_the_pointer_is_and_offscreen_off_the_map() {
    let mut harness = harness(Scheme::Light, MapRuler::new());
    assert!(harness.query_by_label("Cursor position").is_some());
    assert!(harness.query_by_label("Offscreen").is_some(), "no pointer yet");
    let room = harness.state().map.room();
    harness.hover_at(room.center());
    harness.run_steps(2);
    let at = harness.state().map.pointer().expect("over the map");
    let written = format_coordinates(at, CoordinateFormat::Decimal, &Hemispheres::default());
    assert!(written.ends_with("° E") && written.contains("° N, "), "{written}");
    assert!(harness.query_by_label(&written).is_some(), "says {written}");
    harness.hover_at(pos2(5.0, 415.0));
    harness.run_steps(2);
    assert!(harness.query_by_label("Offscreen").is_some(), "off the map again");
}

#[test]
fn the_ruler_measures_between_two_presses_and_escape_clears_then_turns_it_off() {
    let mut harness = harness(Scheme::Light, MapRuler::new());
    harness.get_by_label("Measure a distance").click();
    harness.run_steps(2);
    assert!(harness.state().ruler.active);
    let from = harness.state().map.project(HARBOR);
    let to = harness.state().map.project(CONTACT);
    press(&mut harness, from);
    assert!(harness.state().ruler.from.is_some());
    assert_eq!(
        harness.state().map.selected,
        None,
        "a press measures rather than chooses"
    );
    // the line follows the pointer until the second press
    harness.hover_at(pos2(300.0, 200.0));
    harness.run_steps(2);
    assert!(harness.state().ruler.measurement(&harness.state().map).is_some());
    press(&mut harness, to);
    let measured = harness
        .state()
        .ruler
        .measurement(&harness.state().map)
        .expect("measured");
    assert!((measured.meters - 69_500.0).abs() < 1_000.0, "{}", measured.meters);
    let finished = harness.state().said.iter().rev().find_map(|said| said.measured);
    assert!(matches!(finished, Some(Some(_))), "{:?}", harness.state().said);
    let chip = sokkel_egui_maps::geodesy::format_distance(measured.meters, Default::default());
    assert!(harness.query_by_label_contains(&chip).is_some(), "the chip says {chip}");
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(
        harness.state().ruler.from.is_none() && harness.state().ruler.active,
        "cleared, still on"
    );
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().ruler.active, "nothing measured: turned off");
    assert!(!harness.state().map.full);
}

#[test]
fn off_the_ruler_a_press_chooses_again() {
    let mut harness = harness(Scheme::Light, MapRuler::new());
    let at = harness.state().map.project(HARBOR);
    press(&mut harness, at);
    assert_eq!(harness.state().map.selected.as_deref(), Some("harbor"));
}

fn measuring(scheme: Scheme) -> Harness<'static, Board> {
    let mut harness = harness(
        scheme,
        MapRuler::new().default_active(true).default_points(HARBOR, CONTACT),
    );
    harness.hover_at(pos2(420.0, 300.0));
    harness.run_steps(3);
    harness
}

#[test]
fn the_tools_in_the_light_scheme() {
    let mut harness = measuring(Scheme::Light);
    harness.snapshot("map_tools_light");
}

#[test]
fn the_tools_in_the_dark_scheme() {
    let mut harness = measuring(Scheme::Dark);
    harness.snapshot("map_tools_dark");
}
