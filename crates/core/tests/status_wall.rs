//! The status wall: as many columns as fit at the tile's narrowest, at most `columns`, the tiles
//! given sharing the row with `fill`, the tiles of a row as tall as
//! the tallest and 12 apart, the series spanning its box, Tab reaching each tile that is a control
//! with Enter and Space pressing a button and Enter alone a link, the words, and what a screen
//! reader hears.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    StatusTile, StatusWall, StatusWallWords, WallStatus, WallTile, install, status_wall_columns, wall_columns,
    wall_series_points,
};

/// 2026-11-20T14:30:00Z.
const NOW: i64 = 1_795_185_000_000;

#[test]
fn as_many_columns_fit_as_the_narrowest_tile_allows() {
    assert_eq!(wall_columns(1000.0, 224.0), 4, "4 of 224 and 3 gaps of 12 fit in 1000");
    assert_eq!(wall_columns(931.0, 224.0), 3, "932 is the least for 4");
    assert_eq!(wall_columns(932.0, 224.0), 4);
    assert_eq!(wall_columns(332.0, 160.0), 2);
    assert_eq!(
        wall_columns(120.0, 288.0),
        1,
        "one column in a room narrower than a tile"
    );
}

#[test]
fn columns_caps_a_row_and_fill_lets_the_tiles_given_share_it() {
    // 4 fit at 224 in 1000; three tiles leave a place empty unless they fill the row
    assert_eq!(status_wall_columns(1000.0, 224.0, false, None, 3), 4);
    assert_eq!(status_wall_columns(1000.0, 224.0, true, None, 3), 3);
    assert_eq!(
        status_wall_columns(1000.0, 224.0, true, None, 9),
        4,
        "fill takes no more than fit"
    );
    // at most 3 to a row, each its share; fewer where the room is narrow
    assert_eq!(status_wall_columns(1000.0, 224.0, false, Some(3), 9), 3);
    assert_eq!(status_wall_columns(1000.0, 160.0, false, Some(2), 9), 2);
    assert_eq!(
        status_wall_columns(1000.0, 224.0, false, Some(6), 9),
        4,
        "6 of 224 do not fit 1000"
    );
    assert_eq!(status_wall_columns(400.0, 224.0, false, Some(3), 9), 1);
    // with both, two tiles in a row of at most three share it
    assert_eq!(status_wall_columns(1000.0, 224.0, true, Some(3), 2), 2);
}

#[test]
fn the_series_spans_its_box_one_in_from_top_and_foot() {
    let points = wall_series_points(&[10.0, 30.0, 20.0], 100.0, 32.0);
    assert_eq!(points.len(), 3);
    assert_eq!(points[0].x, 0.0);
    assert_eq!(points[2].x, 100.0, "spaced evenly across the whole width");
    assert_eq!(points[0].y, 31.0, "the lowest 1 above the foot");
    assert_eq!(points[1].y, 1.0, "the highest 1 below the top");
    assert_eq!(points[2].y, 16.0);
    let level = wall_series_points(&[5.0, 5.0], 100.0, 32.0);
    assert!(
        level.iter().all(|p| p.y == 16.0),
        "equal values a level line through the middle"
    );
    let one = wall_series_points(&[7.0], 100.0, 32.0);
    assert_eq!(one.len(), 2, "one value a level line across");
    assert_eq!((one[0].x, one[1].x, one[0].y), (0.0, 100.0, 16.0));
    assert!(wall_series_points(&[], 100.0, 32.0).is_empty());
}

fn tiles(selectable: bool) -> Vec<StatusTile> {
    let tile = |id: &str, name: &str, status: WallStatus| {
        StatusTile::new(id, name, status)
            .caption("Feed")
            .selectable(selectable)
            .selected(id == "flights")
    };
    vec![
        tile("earthquakes", "Earthquakes", WallStatus::Up)
            .value("182")
            .unit("ms")
            .detail("14 events in the last hour")
            .series(vec![190.0, 176.0, 204.0])
            .series_label("Earthquakes: latency over the last hour")
            .updated_at(Some(NOW - 2000))
            .now(NOW),
        tile("flights", "Flights", WallStatus::Degraded)
            .value("1,240")
            .unit("ms"),
        tile("weather", "Weather warnings", WallStatus::Down),
        tile("tides", "Tide gauges", WallStatus::Unknown).updated_at(None),
    ]
}

/// What the test app holds: the tiles' rects and the ids pressed.
#[derive(Default)]
struct App {
    rects: Vec<egui::Rect>,
    pressed: Vec<String>,
}

fn wall(width: f32, tiles: Vec<StatusTile>) -> Harness<'static, App> {
    let mut harness = Harness::builder().with_size([width, 900.0]).build_ui_state(
        move |ui, app: &mut App| {
            install(ui.ctx(), &Default::default());
            let shown = StatusWall::new("wall", "Sources", &tiles).show(ui);
            app.rects = shown.tiles.iter().map(|tile| tile.rect).collect();
            app.pressed.extend(shown.pressed);
        },
        App::default(),
    );
    harness.run_steps(2);
    harness
}

#[test]
fn a_row_holds_as_many_as_fit_each_as_tall_as_the_tallest_and_12_apart() {
    // 3 tiles of 224 fit in 720 less the frame's margins, not 4
    let harness = wall(760.0, tiles(false));
    let rects = &harness.state().rects;
    assert_eq!(rects.len(), 4);
    let (a, b, c, d) = (rects[0], rects[1], rects[2], rects[3]);
    assert_eq!(a.top(), b.top());
    assert_eq!(b.top(), c.top());
    assert!(d.top() > a.bottom(), "the fourth wraps onto a row of its own");
    assert!((d.top() - a.bottom() - 12.0).abs() < 0.01, "rows 12 apart");
    assert!((b.left() - a.right() - 12.0).abs() < 0.01, "tiles 12 apart");
    assert!((a.width() - b.width()).abs() < 0.01, "columns of equal width");
    assert!(a.width() >= 224.0);
    assert_eq!(a.height(), b.height(), "as tall as the tallest of the row");
    assert_eq!(b.height(), c.height());
    assert!(d.height() < a.height(), "a row of short tiles is shorter");
    assert_eq!(d.left(), a.left());
}

#[test]
fn tab_reaches_each_button_in_order_and_enter_and_space_press_it() {
    let mut harness = wall(1000.0, tiles(true));
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    let first = harness.get_by_role_and_label(Role::Button, "Earthquakes Up");
    assert!(first.accesskit_node().is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Flights Degraded")
            .accesskit_node()
            .is_focused(),
        "the wall's order"
    );
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert_eq!(harness.state().pressed, vec!["flights", "flights"]);
}

#[test]
fn a_link_follows_on_enter_alone() {
    let links = vec![StatusTile::new("api", "api", WallStatus::Up).href("https://status.example.org/api")];
    let mut harness = wall(600.0, links);
    let link = harness.get_by_role_and_label(Role::Link, "api Up");
    assert!(link.rect().width() > 200.0, "the whole tile is the link");
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert!(harness.state().pressed.is_empty(), "Space does not follow a link");
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state().pressed, vec!["api"]);
}

#[test]
fn a_screen_reader_meets_a_named_group_its_buttons_and_the_series_it_is_told_of() {
    let harness = wall(1000.0, tiles(true));
    assert!(harness.query_by_role_and_label(Role::Group, "Sources").is_some());
    let picked = harness.get_by_role_and_label(Role::Button, "Flights Degraded");
    assert_eq!(
        picked.accesskit_node().toggled(),
        Some(Toggled::True),
        "the picked tile says it is pressed"
    );
    let other = harness.get_by_role_and_label(Role::Button, "Weather warnings Down");
    assert_eq!(other.accesskit_node().toggled(), Some(Toggled::False));
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Tide gauges Unknown")
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Image, "Earthquakes: latency over the last hour")
            .is_some(),
        "a series with its label is an image"
    );
    // a tile that is no control says its freshness on its own
    let quiet = wall(1000.0, tiles(false));
    assert!(quiet.query_by_role(Role::Button).is_none());
    assert!(quiet.query_by_label("Live").is_some());
    assert!(quiet.query_by_label("No data").is_some(), "never heard from");
}

#[test]
fn the_words_are_the_apps_to_give() {
    let norsk = StatusWallWords {
        up: "Oppe".into(),
        degraded: "Treg".into(),
        down: "Nede".into(),
        unknown: "Ukjent".into(),
    };
    assert_eq!(StatusWallWords::default().of(WallStatus::Degraded), "Degraded");
    let tiles = vec![
        StatusTile::new("api", "api", WallStatus::Down)
            .selectable(true)
            .words(norsk),
    ];
    let harness = wall(600.0, tiles);
    assert!(harness.query_by_role_and_label(Role::Button, "api Nede").is_some());
}

#[test]
fn a_tile_alone_takes_the_rooms_width_and_its_own_height() {
    let mut harness = Harness::builder().with_size([400.0, 400.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(StatusTile::new("api", "api", WallStatus::Up).selectable(true));
        // the wall's tile sizes
        assert_eq!(
            (WallTile::Sm.width(), WallTile::Md.width(), WallTile::Lg.width()),
            (160.0, 224.0, 288.0)
        );
    });
    harness.run_steps(2);
    let tile = harness.get_by_role_and_label(Role::Button, "api Up").rect();
    assert!(tile.width() > 360.0);
    // 1 + 12, the name's 20, 8, the status's 20, 12 + 1
    assert_eq!(tile.height(), 74.0);
}
