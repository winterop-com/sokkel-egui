//! A call bar offers only the controls given, says what a press asks for, moves controls into
//! more as its room narrows, opens one menu at a time and binds its keys.

use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{
    CallBar, CallBarItem, CallBarMenu, CallBarResponse, CallBarShortcuts, CallDevice, CallDeviceList, install,
};

fn microphones() -> Vec<CallDeviceList> {
    vec![CallDeviceList {
        id: "microphones".into(),
        label: "Microphone".into(),
        devices: vec![
            CallDevice::new("mic-built-in", "Built-in microphone"),
            CallDevice::new("mic-desk", "Desk microphone (USB)"),
        ],
        selected: Some("mic-built-in".into()),
    }]
}

/// The state a story's bar holds, and what it was asked last.
#[derive(Default)]
struct Held {
    menu: Option<CallBarMenu>,
    asked: Vec<CallBarResponse>,
}

fn bar(width: f32, shortcuts: bool) -> Harness<'static, Held> {
    Harness::builder().with_size([width, 500.0]).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            ui.add_space(300.0);
            let lists = microphones();
            let more = [CallBarItem::new("captions", "Captions").checked(false)];
            let mut menu = held.menu;
            let mut bar = CallBar::new("bar")
                .microphone(false)
                .microphones(&lists)
                .camera(true)
                .share(false)
                .react(true)
                .hand(false)
                .more(&more)
                .leave(true)
                .open_menu(&mut menu);
            if shortcuts {
                bar = bar.shortcuts(CallBarShortcuts::default());
            }
            let asked = bar.show(ui);
            held.menu = menu;
            if asked != CallBarResponse::default()
                && asked
                    != (CallBarResponse {
                        open_menu: menu,
                        ..Default::default()
                    })
            {
                held.asked.push(asked);
            }
        },
        Held::default(),
    )
}

#[test]
fn every_control_is_named_and_a_press_says_what_it_asks() {
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    for label in [
        "Mute",
        "Microphone settings",
        "Turn on camera",
        "Share screen",
        "Reactions",
        "Raise hand",
        "More options",
        "Leave",
    ] {
        assert!(harness.query_by_label(label).is_some(), "no {label}");
    }
    // with no camera lists, the camera has no chevron
    assert!(harness.query_by_label("Camera settings").is_none());
    harness.get_by_label("Mute").click();
    harness.run();
    harness.get_by_label("Turn on camera").click();
    harness.run();
    harness.get_by_label("Leave").click();
    harness.run();
    let asked = &harness.state().asked;
    assert!(asked.iter().any(|a| a.muted == Some(true)));
    assert!(asked.iter().any(|a| a.camera_off == Some(false)));
    assert!(asked.iter().any(|a| a.leave));
}

#[test]
fn a_bar_offers_only_what_it_is_given() {
    let harness = Harness::builder().with_size([900.0, 200.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        let _ = CallBar::new("bar").microphone(true).show(ui);
    });
    assert!(harness.query_by_label("Unmute").is_some());
    for label in [
        "Leave",
        "More options",
        "Reactions",
        "Turn off camera",
        "Microphone settings",
    ] {
        assert!(harness.query_by_label(label).is_none(), "{label} offered");
    }
}

#[test]
fn the_room_moves_controls_into_more() {
    let mut harness = bar(500.0, false);
    harness.run_steps(2);
    assert!(harness.query_by_label("Share screen").is_none());
    assert!(harness.query_by_label("Raise hand").is_none());
    assert!(harness.query_by_label("Microphone settings").is_some());
    harness.get_by_label("More options").click();
    harness.run_steps(2);
    assert_eq!(harness.state().menu, Some(CallBarMenu::More));
    assert!(harness.query_by_label("Share screen").is_some());
    harness.get_by_label("Raise hand").click();
    harness.run_steps(2);
    assert!(harness.state().asked.iter().any(|a| a.hand_raised == Some(true)));

    let mut harness = bar(380.0, false);
    harness.run_steps(2);
    assert!(harness.query_by_label("Microphone settings").is_none());
    harness.get_by_label("More options").click();
    harness.run_steps(2);
    assert!(
        harness.query_by_label("Microphone").is_some(),
        "the device lists as a submenu"
    );
}

#[test]
fn a_devices_menu_checks_the_one_in_use_and_hears_a_choice() {
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    harness.get_by_label("Microphone settings").click();
    harness.run_steps(2);
    assert_eq!(harness.state().menu, Some(CallBarMenu::Microphone));
    let built_in = harness.get_by_role_and_label(Role::MenuItemCheckBox, "Built-in microphone");
    assert_eq!(
        built_in.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    harness.get_by_label("Desk microphone (USB)").click();
    harness.run_steps(2);
    assert!(
        harness
            .state()
            .asked
            .iter()
            .any(|a| a.device == Some(("microphones".into(), "mic-desk".into())))
    );
    // one menu at a time: the reactions close the devices
    harness.get_by_label("Reactions").click();
    harness.run_steps(3);
    assert_eq!(harness.state().menu, Some(CallBarMenu::Reactions));
    assert!(harness.query_by_label("Desk microphone (USB)").is_none());
    assert!(harness.query_by_label("thumbs up").is_some());
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().menu, None);
}

#[test]
fn the_keys_mute_and_turn_the_camera_on() {
    let mut harness = bar(900.0, true);
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::D);
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    harness.run();
    let asked = &harness.state().asked;
    assert!(asked.iter().any(|a| a.muted == Some(true)));
    assert!(asked.iter().any(|a| a.camera_off == Some(false)));

    // unbound, the keys do nothing
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::D);
    harness.run();
    assert!(harness.state().asked.is_empty());
}

#[test]
fn the_arrows_move_between_the_controls_and_stop_at_the_ends() {
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(harness.get_by_role_and_label(Role::Button, "Mute").is_focused());
    harness.key_press(egui::Key::ArrowLeft);
    harness.run();
    assert!(
        harness.get_by_role_and_label(Role::Button, "Mute").is_focused(),
        "stops at the first"
    );
    harness.key_press(egui::Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Microphone settings")
            .is_focused()
    );
}

#[test]
fn bound_keys_are_listed_for_the_shortcuts_dialog_and_said_to_a_screen_reader() {
    let mut harness = bar(900.0, true);
    harness.run_steps(2);
    let offered = sokkel_egui::offered_bindings(&harness.ctx);
    let mic = offered
        .iter()
        .find(|b| b.id == "call-microphone")
        .expect("the microphone's key");
    assert_eq!(mic.label.as_deref(), Some("Mute or unmute"));
    assert_eq!(mic.group.as_deref(), Some("Call"));
    assert!(mic.command && mic.key == "d");
    assert!(offered.iter().any(|b| b.id == "call-camera"));
    let said = harness
        .get_by_label("Mute")
        .accesskit_node()
        .data()
        .keyboard_shortcut()
        .map(str::to_owned);
    assert!(
        matches!(said.as_deref(), Some("Meta+D" | "Control+D")),
        "aria-keyshortcuts: {said:?}"
    );

    // unbound, nothing is listed
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    assert!(sokkel_egui::offered_bindings(&harness.ctx).is_empty());
}

#[test]
fn controls_wrap_only_where_the_narrow_room_cannot_hold_them() {
    let row_tops = |width: f32| {
        let mut harness = bar(width, false);
        harness.run_steps(2);
        let mut tops: Vec<i64> = ["Mute", "Turn on camera", "Leave"]
            .iter()
            .map(|label| harness.get_by_label(label).rect().min.y.round() as i64)
            .collect();
        tops.dedup();
        tops.len()
    };
    assert_eq!(row_tops(380.0), 1, "one row while the room holds it");
    assert_eq!(row_tops(200.0), 2, "two rows where it cannot");
}

/// Whether a focus ring is drawn round the reaction named `label`: a circle in `ring` on its center.
fn ringed(harness: &Harness<'static, Held>, label: &str) -> bool {
    let ring = sokkel_egui::tokens(&harness.ctx).color("ring");
    let center = harness.get_by_label(label).rect().center();
    harness.output().shapes.iter().any(|clipped| match &clipped.shape {
        egui::Shape::Circle(circle) => {
            circle.stroke.color == ring
                && (circle.center.x - center.x).abs() < 1.0
                && (circle.center.y - center.y).abs() < 1.0
        }
        _ => false,
    })
}

#[test]
fn the_tray_focuses_its_first_reaction_however_it_is_opened() {
    // by the pointer: the focus on the first reaction, no ring drawn
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    harness.get_by_label("Reactions").click();
    harness.run_steps(3);
    assert_eq!(harness.state().menu, Some(CallBarMenu::Reactions));
    assert!(harness.get_by_label("thumbs up").is_focused());
    assert!(!ringed(&harness, "thumbs up"), "no ring after a press");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().menu, None);
    assert!(harness.get_by_role_and_label(Role::Button, "Reactions").is_focused());

    // from the keys: the focus on the first reaction, its ring drawn
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "Reactions").focus();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
    assert_eq!(harness.state().menu, Some(CallBarMenu::Reactions));
    assert!(harness.get_by_label("thumbs up").is_focused());
    assert!(ringed(&harness, "thumbs up"), "a ring after a key");

    // by a screen reader's action
    let mut harness = bar(900.0, false);
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "Reactions")
        .click_accesskit();
    harness.run_steps(3);
    assert!(harness.get_by_label("thumbs up").is_focused());
}
