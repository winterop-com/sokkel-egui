//! Following a moving thing and going to a written position: the camera goes there and is held,
//! the banner's button or a drag lets a follow go, and what is no position is marked and said.

use egui::Key;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::install;
use sokkel_egui_maps::{MapFollow, MapGoTo, MapGoToState, MapView};

struct Follow {
    map: MapView,
    at: (f64, f64),
    following: bool,
    released: usize,
}

fn follow_harness() -> Harness<'static, Follow> {
    let mut harness = Harness::builder().with_size([640.0, 480.0]).build_ui_state(
        |ui, state: &mut Follow| {
            install(ui.ctx(), &Default::default());
            state.map.show(ui, egui::vec2(600.0, 400.0), &[], &[]);
            if state.following {
                let (lat, lon) = state.at;
                if MapFollow::new(lat, lon, "Patrol 7").zoom(9.0).show(ui, &mut state.map) {
                    state.following = false;
                    state.released += 1;
                }
            }
        },
        Follow {
            map: MapView::new(59.9, 10.7, 6.0),
            at: (60.40, 5.26),
            following: true,
            released: 0,
        },
    );
    // a quarter of a second a step: the first move takes half a second
    harness.run_steps(4);
    harness
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

#[test]
fn it_goes_to_the_followed_thing_and_eases_after_it() {
    let mut harness = follow_harness();
    assert!(
        near(harness.state().map.center(), (60.40, 5.26)),
        "{:?}",
        harness.state().map.center()
    );
    assert!((harness.state().map.zoom() - 9.0).abs() < 1e-6, "in to its zoom");
    assert!(
        harness.query_by_label("Following Patrol 7").is_some(),
        "the banner says what"
    );
    harness.state_mut().at = (60.41, 5.24);
    // the step is asked for on one frame, begun on the next, and a quarter of a second on by the third
    harness.run_steps(3);
    let midway = harness.state().map.center();
    assert!(
        !near(midway, (60.41, 5.24)) && !near(midway, (60.40, 5.26)),
        "on its way: {midway:?}"
    );
    harness.run_steps(3);
    assert!(near(harness.state().map.center(), (60.41, 5.24)));
    assert!((harness.state().map.zoom() - 9.0).abs() < 1e-6, "a step keeps the zoom");
}

#[test]
fn it_never_zooms_out_to_start() {
    let mut harness = Harness::builder().with_size([640.0, 480.0]).build_ui_state(
        |ui, map: &mut MapView| {
            install(ui.ctx(), &Default::default());
            map.show(ui, egui::vec2(600.0, 400.0), &[], &[]);
            MapFollow::new(60.40, 5.26, "Patrol 7").zoom(9.0).show(ui, map);
        },
        MapView::new(60.4, 5.3, 12.0),
    );
    harness.run_steps(4);
    assert!((harness.state().zoom() - 12.0).abs() < 1e-6);
}

#[test]
fn the_banner_s_button_lets_it_go() {
    let mut harness = follow_harness();
    harness.get_by_label("Stop following").click();
    harness.run_steps(2);
    assert_eq!(harness.state().released, 1);
    assert!(harness.query_by_label("Following Patrol 7").is_none());
    // the camera is held where it was
    assert!(near(harness.state().map.center(), (60.40, 5.26)));
}

#[test]
fn dragging_the_map_lets_it_go() {
    let mut harness = follow_harness();
    let middle = egui::pos2(300.0, 260.0);
    harness.drag_at(middle);
    harness.run_steps(1);
    harness.hover_at(middle + egui::vec2(40.0, 30.0));
    harness.run_steps(1);
    harness.hover_at(middle + egui::vec2(80.0, 60.0));
    harness.run_steps(1);
    harness.drop_at(middle + egui::vec2(80.0, 60.0));
    harness.run_steps(2);
    assert_eq!(harness.state().released, 1, "a drag lets it go once");
    assert!(!harness.state().following);
}

/// The map, its field, and each position it went to.
type GoTo = (MapView, MapGoToState, Vec<(f64, f64)>);

fn go_to_harness() -> Harness<'static, GoTo> {
    let mut harness = Harness::builder().with_size([640.0, 480.0]).build_ui_state(
        |ui, (map, field, went): &mut GoTo| {
            install(ui.ctx(), &Default::default());
            map.show(ui, egui::vec2(600.0, 400.0), &[], &[]);
            if let Some(at) = MapGoTo::new(field).show(ui, map) {
                went.push(at);
            }
        },
        (MapView::new(59.9, 10.7, 6.0), MapGoToState::default(), Vec::new()),
    );
    harness.run_steps(2);
    harness
}

#[test]
fn enter_flies_to_the_position_written() {
    let mut harness = go_to_harness();
    let field = harness.get_by_label("Go to coordinates");
    field.click();
    field.type_text("60.39 N, 5.32 E");
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(6);
    let (map, field, went) = harness.state();
    assert_eq!(went, &vec![(60.39, 5.32)]);
    assert!(!field.invalid);
    assert!(near(map.center(), (60.39, 5.32)), "{:?}", map.center());
    assert!((map.zoom() - 10.0).abs() < 1e-6, "in to 10");
}

#[test]
fn what_is_no_position_is_marked_until_the_text_changes() {
    let mut harness = go_to_harness();
    let field = harness.get_by_label("Go to coordinates");
    field.click();
    field.type_text("harbor");
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().1.invalid);
    assert!(harness.state().2.is_empty());
    assert!(
        harness
            .query_by_label("Write a position as latitude, longitude.")
            .is_some(),
        "said under the field"
    );
    assert!(near(harness.state().0.center(), (59.9, 10.7)), "the map stays");
    harness.get_by_label("Go to coordinates").type_text("s");
    harness.run_steps(2);
    assert!(!harness.state().1.invalid, "typing clears the mark");
    assert!(
        harness
            .query_by_label("Write a position as latitude, longitude.")
            .is_none()
    );
}

#[test]
fn the_go_button_goes_too() {
    let mut harness = go_to_harness();
    harness.state_mut().1.text = "-33.9 18.4".into();
    harness.run_steps(1);
    harness.get_by_label("Go").click();
    harness.run_steps(6);
    assert_eq!(harness.state().2, vec![(-33.9, 18.4)]);
}
