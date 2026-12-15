//! A swatch picker is a radio group: Tab reaches the chosen tile, the arrows move and choose,
//! wrapping, a press chooses, and shut it takes neither.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{SwatchOption, SwatchPicker, install};

struct Board {
    chosen: Option<String>,
    enabled: bool,
}

fn harness(chosen: Option<&str>, enabled: bool) -> Harness<'static, Board> {
    let mut harness = Harness::builder().with_size([480.0, 240.0]).build_ui_state(
        |ui, board: &mut Board| {
            install(ui.ctx(), &Default::default());
            let options: Vec<SwatchOption> = ["Dusk", "Clear", "Night"]
                .into_iter()
                .map(|name| {
                    SwatchOption::painted(name.to_lowercase(), name, |painter, rect, t| {
                        painter.rect_filled(rect, 0.0, t.color("muted"));
                    })
                })
                .collect();
            let _ = SwatchPicker::new("sky", &mut board.chosen, &options)
                .label("Sky")
                .enabled(board.enabled)
                .show(ui);
        },
        Board {
            chosen: chosen.map(str::to_owned),
            enabled,
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn tab_reaches_the_chosen_tile_and_the_arrows_choose_wrapping() {
    let mut harness = harness(Some("night"), true);
    assert!(harness.query_by_role_and_label(Role::RadioGroup, "Sky").is_some());
    let night = harness.get_by_role_and_label(Role::RadioButton, "Night");
    assert_eq!(night.accesskit_node().toggled(), Some(Toggled::True));
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(
        harness.get_by_label("Night").is_focused(),
        "Tab enters at the chosen tile"
    );
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(
        harness.state().chosen.as_deref(),
        Some("dusk"),
        "past the last it wraps"
    );
    assert!(harness.get_by_label("Dusk").is_focused());
    harness.key_press(Key::ArrowUp);
    harness.run_steps(2);
    assert_eq!(harness.state().chosen.as_deref(), Some("night"));
    harness.get_by_label("Clear").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen.as_deref(), Some("clear"));
}

#[test]
fn shut_it_takes_no_press() {
    let mut harness = harness(Some("dusk"), false);
    harness.get_by_label("Clear").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen.as_deref(), Some("dusk"));
}
