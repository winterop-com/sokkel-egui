//! A rail entry that is a press, not a place: chosen, it lands its id and changes no route, drawn
//! pressed while the app says so, in the expanded and the collapsed rail; the palette's place
//! command for it is found as a press.

use egui::accesskit::Role;
use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, Icon, Rail, RailEntry, RailGroup, install, place_commands, press_of};

#[derive(Default)]
struct Ribbon {
    place: String,
    starred: bool,
    collapsed: bool,
    pressed: Vec<String>,
}

fn groups(starred: bool) -> Vec<RailGroup> {
    vec![
        RailGroup::new(None, [RailEntry::new("runs", "Runs", Icon::Play)]),
        RailGroup::new(
            Some("Columns"),
            [RailEntry::new("starred", "Starred", Icon::Star).press(starred)],
        ),
    ]
}

fn rail(collapsed: bool) -> Harness<'static, Ribbon> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(240.0, 240.0)).build_ui_state(
        move |ui, ribbon: &mut Ribbon| {
            install(ui.ctx(), &appearance);
            let groups = groups(ribbon.starred);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(Rail::width(ribbon.collapsed), 240.0));
            let mut pressed = None;
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(
                    Rail::new("Tidevann", &groups, &mut ribbon.place)
                        .collapsed(ribbon.collapsed)
                        .presses(&mut pressed),
                );
            });
            if let Some(id) = pressed {
                // the app keeps the pressed state, as the web's onSelect does
                ribbon.starred = !ribbon.starred;
                ribbon.pressed.push(id);
            }
        },
        Ribbon {
            place: "runs".into(),
            collapsed,
            ..Default::default()
        },
    );
    harness.run_steps(3);
    harness
}

fn pressed(harness: &Harness<'_, Ribbon>) -> bool {
    harness
        .get_by_role_and_label(Role::Button, "Starred")
        .accesskit_node()
        .toggled()
        == Some(egui::accesskit::Toggled::True)
}

#[test]
fn a_press_lands_its_id_and_changes_no_route() {
    let mut harness = rail(false);
    assert!(!pressed(&harness));
    harness.get_by_role_and_label(Role::Button, "Starred").click();
    harness.run_steps(2);
    assert_eq!(harness.state().pressed, ["starred"]);
    assert_eq!(harness.state().place, "runs");
    assert!(pressed(&harness));
    // pressed: the place's face, a wash with its bar, while the route's place keeps its own
    harness.snapshot("rail_press_expanded");
}

#[test]
fn a_collapsed_rail_presses_as_the_expanded_one() {
    let mut harness = rail(true);
    harness.get_by_role_and_label(Role::Button, "Starred").click();
    harness.run_steps(2);
    assert_eq!(harness.state().pressed, ["starred"]);
    assert_eq!(harness.state().place, "runs");
    assert!(pressed(&harness));
    harness.snapshot("rail_press_collapsed");
}

#[test]
fn the_palette_runs_a_press_entry_where_a_place_would_be_followed() {
    let groups = groups(false);
    let group = place_commands(&groups, "Go to").expect("places");
    assert_eq!(group.items.len(), 2);
    assert!(press_of(&groups, "place-runs").is_none());
    assert_eq!(
        press_of(&groups, "place-starred").map(|e| e.id.as_str()),
        Some("starred")
    );
    assert!(press_of(&groups, "theme-amber").is_none());
}
