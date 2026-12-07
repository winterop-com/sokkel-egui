use eframe::egui::{Ui, vec2};
use sokkel_egui_maps::{MapCorner, MapFollow, MapGoTo, Marker, Route};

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
