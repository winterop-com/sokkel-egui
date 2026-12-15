//! The map's controls from sokkel-ui-maps' `Maps/Controls`: the area drawn by a drag and by Enter,
//! adjusted by its handles' keys and cleared; a layer's toggle pressed while it is shown; a note
//! said as a status; and the place search's keys over the app's answers.

use egui::accesskit::Toggled;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Icon, SearchResult, install};
use sokkel_egui_maps::{
    AreaHandle, DrawnArea, MapArea, MapAreaResponse, MapAreaShape, MapLayerToggle, MapNote, MapPlace, MapSearch,
    MapSearchState, MapView,
};

struct Board {
    map: MapView,
    area: MapArea,
    last: MapAreaResponse,
    sites: bool,
    search: MapSearchState,
    asked: Vec<String>,
    chosen: Option<String>,
}

fn places(query: &str) -> Vec<MapPlace> {
    let place = |id: &str, title: &str, position: Option<(f64, f64)>, bounds: Option<[f64; 4]>| MapPlace {
        result: SearchResult {
            id: id.into(),
            title: title.into(),
            icon: Some(Icon::MapPin),
            ..Default::default()
        },
        position,
        bounds,
    };
    [
        place("harbor", "Harbor district", None, Some([5.08, 60.28, 5.44, 60.47])),
        place("juniper", "Juniper site", Some((60.45, 5.12)), None),
        place("larkspur", "Larkspur site", Some((60.34, 5.40)), None),
    ]
    .into_iter()
    .filter(|p| {
        p.result
            .title
            .to_lowercase()
            .split_whitespace()
            .any(|word| word.starts_with(&query.to_lowercase()))
    })
    .collect()
}

fn harness(area: MapArea) -> Harness<'static, Board> {
    let board = Board {
        map: MapView::new(60.38, 5.26, 10.0),
        area,
        last: MapAreaResponse::default(),
        sites: true,
        search: MapSearchState::default(),
        asked: Vec::new(),
        chosen: None,
    };
    let mut harness = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
        |ui, board: &mut Board| {
            install(ui.ctx(), &Default::default());
            board.map.show(ui, egui::vec2(800.0, 600.0), &[], &[]);
            let asked = MapSearch::new(&mut board.search).debounce(0.0).show(ui, &mut board.map);
            if let Some(query) = asked.ask {
                board.asked.push(query.clone());
                board.search.answer(query.clone(), places(&query));
            }
            if let Some(place) = asked.chosen {
                board.chosen = Some(place.result.id);
            }
            MapLayerToggle::new("Sites", Icon::MapPin, &mut board.sites).show(ui, &mut board.map);
            let answer = board.area.show(ui, &mut board.map);
            if answer != MapAreaResponse::default() {
                board.last = answer;
            }
            MapNote::new("Press a site to inspect it").show(ui, &mut board.map);
        },
        board,
    );
    harness.run_steps(3);
    harness
}

fn pointer(harness: &mut Harness<'static, Board>, at: Pos2, pressed: bool) {
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

#[test]
fn a_drag_while_drawing_draws_a_box_and_ends_drawing() {
    let mut harness = harness(MapArea::new());
    harness.get_by_label("Draw an area").click();
    harness.run_steps(3);
    assert!(harness.state().area.active);
    let center = harness.state().map.center();
    let (from, to) = (pos2(300.0, 250.0), pos2(500.0, 400.0));
    harness.hover_at(from);
    pointer(&mut harness, from, true);
    for step in 1..=5 {
        harness.hover_at(from + (to - from) * step as f32 / 5.0);
        harness.run();
    }
    pointer(&mut harness, to, false);
    harness.run_steps(2);
    let state = harness.state();
    assert!(!state.area.active, "drawing an area ends drawing");
    let area = state.area.area.clone().expect("an area drawn");
    assert_eq!(area.shape, MapAreaShape::Box);
    let [west, south, east, north] = area.bounds;
    let corner = state.map.unproject(from);
    assert!(
        (north - corner.0).abs() < 1e-3 && (west - corner.1).abs() < 1e-3,
        "{area:?}"
    );
    assert!(east > west && north > south);
    assert_eq!(state.map.center(), center, "the map held still under the drag");
    assert_eq!(state.last.changed, Some(Some(area)));
}

#[test]
fn enter_draws_a_circle_in_the_middle_and_escape_stops_drawing() {
    let mut harness = harness(MapArea::new().shape(MapAreaShape::Circle).default_active(true));
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().area.active, "Escape stops drawing");
    assert!(harness.state().area.area.is_none());
    harness.state_mut().area.active = true;
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    let state = harness.state();
    let area = state.area.area.clone().expect("Enter drew one");
    assert_eq!(area.shape, MapAreaShape::Circle);
    let middle = state.map.unproject(state.map.room().center());
    assert!((area.center.0 - middle.0).abs() < 1e-6 && (area.center.1 - middle.1).abs() < 1e-6);
    // a quarter of the view's shorter side, 150 of 600
    let edge = state.map.project(area.handles()[1].1);
    let reach = edge.x - state.map.room().center().x;
    assert!((reach - 150.0).abs() < 1.0, "{reach}");
    assert!(!state.area.active);
}

#[test]
fn a_focused_handle_moves_by_the_arrows_and_delete_clears_the_area() {
    let start = DrawnArea::boxed((60.30, 5.10), (60.45, 5.40));
    let mut harness = harness(MapArea::new().default_area(Some(start.clone())));
    for name in [
        "Northwest corner",
        "Northeast corner",
        "Southeast corner",
        "Southwest corner",
        "Move the area",
    ] {
        assert!(harness.query_by_label(name).is_some(), "{name}");
    }
    harness.get_by_label("Northeast corner").focus();
    harness.run_steps(2);
    let before = harness.state().map.project((60.45, 5.40));
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowUp);
    harness.run_steps(2);
    let state = harness.state();
    let area = state.area.area.clone().expect("still drawn");
    let corner = state.map.project((area.bounds[3], area.bounds[2]));
    assert!(
        (corner.x - before.x - 4.0).abs() < 0.5,
        "4 to the right: {corner:?} {before:?}"
    );
    assert!(
        (before.y - corner.y - 24.0).abs() < 0.5,
        "24 up with Shift: {corner:?} {before:?}"
    );
    assert_eq!(area.bounds[0], start.bounds[0], "the west edge stays");
    harness.key_press(Key::Delete);
    harness.run_steps(2);
    assert!(harness.state().area.area.is_none());
    assert_eq!(harness.state().last.changed, Some(None));
    assert!(harness.query_by_label("Move the area").is_none());
}

#[test]
fn a_circle_has_its_center_and_its_radius_handles() {
    let harness = harness(MapArea::new().default_area(Some(DrawnArea::circle((60.38, 5.26), 5_000.0))));
    assert!(harness.query_by_label("Move the area").is_some());
    assert!(harness.query_by_label("Radius").is_some());
    assert!(harness.query_by_label("Northwest corner").is_none());
    let handles = harness.state().area.area.as_ref().unwrap().handles();
    assert_eq!(handles[1].0, AreaHandle::Radius);
}

#[test]
fn the_layer_toggle_is_pressed_while_its_layer_is_shown() {
    let mut harness = harness(MapArea::new());
    let toggle = harness.get_by_label("Sites");
    assert_eq!(toggle.accesskit_node().toggled(), Some(Toggled::True));
    toggle.click();
    harness.run_steps(2);
    assert!(!harness.state().sites);
    assert_eq!(
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, "Sites")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
}

#[test]
fn the_note_is_a_status() {
    let harness = harness(MapArea::new());
    let note = harness.get_by_label("Press a site to inspect it");
    assert_eq!(note.accesskit_node().role(), egui::accesskit::Role::Status);
}

#[test]
fn the_search_asks_the_app_and_flies_to_the_place_chosen() {
    let mut harness = harness(MapArea::new());
    harness.get_by_label("Search places").click();
    harness.run();
    harness.get_by_label("Search places").type_text("j");
    harness.run_steps(3);
    assert!(harness.state().asked.is_empty(), "one character is too short to ask");
    harness.get_by_label("Search places").type_text("u");
    harness.run_steps(3);
    assert_eq!(harness.state().asked, vec!["ju".to_owned()]);
    harness.run_steps(3);
    assert!(harness.query_by_label("Juniper site").is_some(), "the place is listed");
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    let state = harness.state();
    assert_eq!(state.chosen.as_deref(), Some("juniper"));
    assert_eq!(state.search.query, "Juniper site", "the field keeps the place's title");
    // the camera on its way there, and there once the flight is over
    harness.step();
    for _ in 0..60 {
        harness.step();
    }
    let (lat, lon) = harness.state().map.center();
    assert!((lat - 60.45).abs() < 1e-3 && (lon - 5.12).abs() < 1e-3, "{lat} {lon}");
}

#[test]
fn escape_closes_the_places_then_clears_the_field() {
    let mut harness = harness(MapArea::new());
    harness.get_by_label("Search places").click();
    harness.run();
    harness.get_by_label("Search places").type_text("site");
    harness.run_steps(3);
    assert!(harness.query_by_label("Juniper site").is_some());
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(harness.query_by_label("Juniper site").is_none(), "the list closes");
    assert_eq!(harness.state().search.query, "site");
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().search.query, "", "a second Escape clears it");
}
