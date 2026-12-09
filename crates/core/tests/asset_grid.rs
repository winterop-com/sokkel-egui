//! An asset grid chooses a tile alone, Cmd one more and Shift the run; the arrows move by a tile
//! and a row, Enter opens, and the view switch lays the assets out as a list.

use egui::{Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, AssetGrid, AssetGridState, AssetItem, AssetView, FileKind, install};

struct Assets {
    items: Vec<AssetItem>,
    state: AssetGridState,
    opened: Option<String>,
}

fn assets() -> Harness<'static, Assets> {
    let items = vec![
        AssetItem::new("planks", "Planks", FileKind::Material),
        AssetItem::new("water", "Water", FileKind::Material),
        AssetItem::new("foghorn", "foghorn", FileKind::Audio),
        AssetItem::new("beam", "beam.lua", FileKind::Script),
        AssetItem::new("skiff", "Skiff", FileKind::Prefab),
        AssetItem::new("dusk", "Dusk", FileKind::Sky),
    ];
    // 300 wide at 88 a tile: three to a row
    let mut harness = Harness::builder().with_size([300.0, 480.0]).build_ui_state(
        |ui, assets: &mut Assets| {
            install(ui.ctx(), &Appearance::default());
            let answer = AssetGrid::new("assets", &assets.items, "Harbor", &mut assets.state)
                .switchable(true)
                .show(ui);
            if answer.opened.is_some() {
                assets.opened = answer.opened;
            }
        },
        Assets {
            items,
            state: AssetGridState::default(),
            opened: None,
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn a_press_chooses_alone_cmd_adds_and_shift_takes_the_run() {
    let mut harness = assets();
    harness.get_by_label("Water").click();
    harness.run_steps(2);
    assert_eq!(harness.state().state.selected, ["water"]);
    harness.get_by_label("Skiff").click_modifiers(Modifiers::COMMAND);
    harness.run_steps(2);
    assert_eq!(harness.state().state.selected, ["water", "skiff"]);
    harness.get_by_label("foghorn").click();
    harness.run_steps(2);
    harness.get_by_label("Planks").click_modifiers(Modifiers::SHIFT);
    harness.run_steps(2);
    assert_eq!(harness.state().state.selected, ["planks", "water", "foghorn"]);
}

#[test]
fn the_arrows_move_shift_extends_and_enter_opens() {
    let mut harness = assets();
    harness.get_by_label("Planks").click();
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    harness.run_steps(2);
    // a row down from the first of three is the fourth, the run all four
    assert_eq!(harness.state().state.selected, ["planks", "water", "foghorn", "beam"]);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().opened.as_deref(), Some("skiff"));
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(2);
    assert_eq!(harness.state().state.selected.len(), 6);
}

#[test]
fn the_switch_lays_them_out_as_a_list() {
    let mut harness = assets();
    harness.get_by_label("List").click();
    harness.run_steps(3);
    assert_eq!(harness.state().state.view, AssetView::List);
    assert!(
        harness.query_by_label("Planks, Material").is_some(),
        "a row says its name and its kind"
    );
}
