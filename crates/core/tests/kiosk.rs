//! The kiosk: the stage taking the room the rest leaves, the aside beside it at its width from a
//! room 768 wide and under it below that, the padding and gaps 16 or 12, the counters as many to a
//! row as fit at 144, the head's ends going onto a line of their own where they do not fit, the
//! foot along the bottom, Tab through the actions and then the stage, the aside and the foot,
//! PageUp, PageDown, Home and End scrolling the frame or the aside, and what a screen reader hears.

use egui::accesskit::Role;
use egui::{Key, Rect, Sense, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    AlertTicker, AlertTickerItem, AlertTone, AsideWidth, Button, Icon, IconButton, Input, KIOSK_STAGE_MIN, KIOSK_WIDE,
    Kiosk, Stat, StatusTile, StatusWall, WallStatus, WallTile, install, kiosk_aside_width, kiosk_gap,
};

#[test]
fn the_padding_and_gaps_are_16_from_a_room_768_wide_and_12_below() {
    assert_eq!(KIOSK_WIDE, 768.0);
    assert_eq!(kiosk_gap(768.0), 16.0);
    assert_eq!(kiosk_gap(767.0), 12.0);
    assert_eq!(kiosk_gap(390.0), 12.0);
    assert_eq!(kiosk_aside_width(AsideWidth::Sm), 256.0);
    assert_eq!(kiosk_aside_width(AsideWidth::Md), 320.0);
    assert_eq!(kiosk_aside_width(AsideWidth::Lg), 384.0);
}

/// Which pieces a test frame is drawn with.
#[derive(Clone, Copy, Default)]
struct With {
    actions: bool,
    figures: usize,
    aside: Option<AsideWidth>,
    foot: bool,
    /// A button on the stage, in the aside and in the foot, to follow Tab through them.
    buttons: bool,
    /// A text input on the stage.
    field: bool,
    /// The aside 1000 taller than its wall, so that it scrolls beside the stage.
    tall_aside: bool,
}

/// What the test app holds: where the pieces were drawn, and the response.
struct App {
    stage: Rect,
    aside: Option<Rect>,
    foot: Rect,
    clock: Rect,
    /// The top of the aside's content, which goes up as the aside scrolls down.
    aside_top: f32,
    stacked: bool,
    pressed: Option<usize>,
    text: String,
}

fn alerts() -> Vec<AlertTickerItem> {
    vec![
        AlertTickerItem::new("inventory-down", "sync-inventory failed three runs in a row")
            .tone(AlertTone::Critical)
            .when("14:21"),
        AlertTickerItem::new("export-slow", "nightly-export takes 18 min").when("14:12"),
    ]
}

fn sources() -> Vec<StatusTile> {
    [
        "Earthquakes",
        "Vessels",
        "Flights",
        "Satellites",
        "Weather warnings",
        "Tide gauges",
    ]
    .iter()
    .enumerate()
    .map(|(index, name)| {
        let status = [
            WallStatus::Up,
            WallStatus::Degraded,
            WallStatus::Down,
            WallStatus::Unknown,
        ][index % 4];
        StatusTile::new(name.to_lowercase(), *name, status).caption("Feed")
    })
    .collect()
}

fn kiosk(size: [f32; 2], with: With) -> Harness<'static, App> {
    let alerts = alerts();
    let sources = sources();
    let mut harness = Harness::builder().with_size(size).build_ui_state(
        move |ui, app: &mut App| {
            install(ui.ctx(), &Default::default());
            let rect = ui.ctx().content_rect();
            let mut foot = Rect::NOTHING;
            let mut aside_top = f32::NAN;
            let mut kiosk = Kiosk::new("kiosk", "Tidevann operations")
                .label("Operations wall")
                .clock("14:30:00");
            if with.actions {
                kiosk = kiosk.actions(|ui| {
                    ui.add(IconButton::new(Icon::Maximize2, "Full screen"));
                    ui.add(IconButton::new(Icon::X, "Leave the wall"));
                });
            }
            if with.figures > 0 {
                kiosk = kiosk.figures(
                    (0..with.figures).map(|index| Stat::new(format!("Counter {index}"), index).selectable(true)),
                );
            }
            if let Some(width) = with.aside {
                let sources = &sources;
                let aside_top = &mut aside_top;
                kiosk = kiosk.aside_width(width).aside(move |ui| {
                    *aside_top = ui.max_rect().top();
                    if with.buttons {
                        ui.add(Button::new("In the aside"));
                    }
                    StatusWall::new("sources", "Sources", sources)
                        .tile(WallTile::Sm)
                        .show(ui);
                    if with.tall_aside {
                        ui.add_space(1000.0);
                    }
                });
            }
            if with.foot {
                let alerts = &alerts;
                let foot = &mut foot;
                kiosk = kiosk.foot(move |ui| {
                    if with.buttons {
                        ui.add(Button::new("In the foot"));
                    }
                    *foot = AlertTicker::new("alerts", "Alerts", alerts)
                        .paused(true)
                        .show(ui)
                        .response
                        .rect;
                });
            }
            let text = &mut app.text;
            let shown = kiosk.show(ui, rect, |ui| {
                let t = sokkel_egui::tokens(ui.ctx());
                ui.painter().rect_filled(ui.max_rect(), 0.0, t.color("panel-ground"));
                ui.allocate_rect(ui.max_rect(), Sense::hover());
                if with.buttons {
                    ui.add(Button::new("On the stage"));
                }
                if with.field {
                    ui.add(Input::new(text).name("Filter"));
                }
            });
            app.stage = shown.stage;
            app.aside = shown.aside;
            app.aside_top = aside_top;
            app.stacked = shown.stacked;
            app.foot = foot;
            if shown.figure.is_some() {
                app.pressed = shown.figure;
            }
        },
        App {
            stage: Rect::NOTHING,
            aside: None,
            foot: Rect::NOTHING,
            clock: Rect::NOTHING,
            aside_top: f32::NAN,
            stacked: false,
            pressed: None,
            text: "harbor".to_owned(),
        },
    );
    harness.run_steps(4);
    let clock = harness.get_by_role_and_label(Role::Label, "14:30:00").rect();
    harness.state_mut().clock = clock;
    harness
}

#[test]
fn the_stage_takes_the_room_the_head_leaves_16_in() {
    let harness = kiosk([1000.0, 700.0], With::default());
    let app = harness.state();
    assert!(!app.stacked);
    assert_eq!(app.stage.left(), 16.0, "padded 16 from a room 768 wide");
    assert_eq!(app.stage.right(), 1000.0 - 16.0);
    assert!((app.stage.bottom() - (700.0 - 16.0)).abs() < 0.5, "down to the padding");
    assert!(
        (app.stage.top() - app.clock.bottom() - 16.0).abs() < 1.0,
        "16 under the head"
    );
}

#[test]
fn the_aside_stands_beside_the_stage_at_its_width_and_the_foot_along_the_bottom() {
    let harness = kiosk(
        [1000.0, 700.0],
        With {
            actions: true,
            figures: 6,
            aside: Some(AsideWidth::Lg),
            foot: true,
            ..Default::default()
        },
    );
    let app = harness.state();
    let aside = app.aside.expect("an aside");
    assert_eq!(aside.width(), 384.0);
    assert_eq!(aside.right(), 1000.0 - 16.0, "at the stage's end");
    assert!(
        (aside.left() - app.stage.right() - 16.0).abs() < 0.5,
        "16 from the stage"
    );
    assert_eq!(aside.top(), app.stage.top());
    assert_eq!(aside.height(), app.stage.height(), "as tall as the stage");
    assert!(app.foot.height() > 0.0);
    assert!(
        (app.foot.bottom() - (700.0 - 16.0)).abs() < 0.5,
        "the foot along the bottom"
    );
    assert!((app.foot.top() - app.stage.bottom() - 16.0).abs() < 0.5);
    // six counters of at least 144 and 12 apart fit in a row 968 wide
    let first = harness.get_by_label_contains("Counter 0").rect();
    let last = harness.get_by_label_contains("Counter 5").rect();
    assert_eq!(first.top(), last.top(), "one row");
    assert_eq!(first.left(), 16.0);
    assert!((last.right() - (1000.0 - 16.0)).abs() < 0.5, "filled to its ends");
}

#[test]
fn a_room_narrower_than_768_stacks_the_aside_under_the_stage_12_in() {
    let harness = kiosk(
        [390.0, 700.0],
        With {
            actions: true,
            figures: 6,
            aside: Some(AsideWidth::Lg),
            foot: true,
            ..Default::default()
        },
    );
    let app = harness.state();
    assert!(app.stacked);
    assert_eq!(app.stage.left(), 12.0, "padded 12");
    assert_eq!(app.stage.width(), 390.0 - 24.0);
    assert!(app.stage.height() >= KIOSK_STAGE_MIN, "never under 288 tall");
    let aside = app.aside.expect("an aside");
    assert_eq!(aside.width(), app.stage.width(), "as wide as the stage");
    assert!(
        (aside.top() - app.stage.bottom() - 12.0).abs() < 0.5,
        "12 under the stage"
    );
    // counters two to a row: 366 holds two of 144 and a gap of 12, not three
    let first = harness.get_by_label_contains("Counter 0").rect();
    let second = harness.get_by_label_contains("Counter 1").rect();
    let third = harness.get_by_label_contains("Counter 2").rect();
    assert_eq!(first.top(), second.top());
    assert!(third.top() > first.bottom(), "the third on the next row");
    assert!((second.left() - first.right() - 12.0).abs() < 0.5, "12 apart");
}

#[test]
fn a_short_room_keeps_the_stage_288_tall_and_scrolls_down() {
    let mut harness = kiosk(
        [390.0, 500.0],
        With {
            figures: 6,
            aside: Some(AsideWidth::Md),
            foot: true,
            ..Default::default()
        },
    );
    assert!(harness.state().stage.height() >= KIOSK_STAGE_MIN - 0.5);
    // the foot stays in sight, held 12 above the room's bottom with the rest scrolling behind it
    let before = harness.state().foot;
    assert!(
        (before.bottom() - (500.0 - 12.0)).abs() < 1.0,
        "the foot held at the room's bottom: {before:?}"
    );
    assert!(
        harness.state().stage.bottom() > before.top(),
        "the stage runs on behind the foot"
    );
    harness.snapshot("kiosk_narrow_foot_held");
    harness.hover_at(pos2(195.0, 250.0));
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -5000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(4);
    let after = harness.state().foot;
    assert!(
        (after.bottom() - (500.0 - 12.0)).abs() < 1.0,
        "scrolled to its end the foot stands 12 above the bottom: {after:?}"
    );
    assert_eq!(after.left(), before.left(), "never sideways");
    harness.snapshot("kiosk_narrow_scrolled");
}

#[test]
fn the_heads_ends_go_onto_a_line_of_their_own_where_they_do_not_fit() {
    let wide = kiosk(
        [520.0, 700.0],
        With {
            actions: true,
            ..Default::default()
        },
    );
    let heading = wide.get_by_role_and_label(Role::Heading, "Tidevann operations").rect();
    let clock = wide.state().clock;
    assert!(clock.top() < heading.bottom(), "one line where it all fits");
    assert!((clock.right() - (520.0 - 12.0)).abs() < 0.5, "the clock at the end");
    let leave = wide.get_by_role_and_label(Role::Button, "Leave the wall").rect();
    assert!(
        leave.right() <= clock.left() - 11.5,
        "the actions before the clock, 12 apart"
    );
    let narrow = kiosk(
        [200.0, 700.0],
        With {
            actions: true,
            ..Default::default()
        },
    );
    let heading = narrow
        .get_by_role_and_label(Role::Heading, "Tidevann operations")
        .rect();
    let clock = narrow.state().clock;
    let leave = narrow.get_by_role_and_label(Role::Button, "Leave the wall").rect();
    assert!(clock.top() > heading.bottom(), "the clock on a line of its own");
    assert!(
        (clock.top() - leave.bottom() - 4.0).abs() < 0.5,
        "4 under the first line, as tall as its tallest piece"
    );
    assert_eq!(clock.left(), 12.0, "from the start of its line");
    assert!(
        leave.top() < heading.bottom() && (leave.right() - (200.0 - 12.0)).abs() < 0.5,
        "the actions still fit at the first line's end, the title given the room between"
    );
    let full = narrow.get_by_role_and_label(Role::Button, "Full screen").rect();
    assert!(heading.right() <= full.left() - 11.5, "the title cut 12 before them");
}

#[test]
fn tab_goes_through_the_actions_then_the_stage_the_aside_and_the_foot() {
    let mut harness = kiosk(
        [1000.0, 700.0],
        With {
            actions: true,
            aside: Some(AsideWidth::Md),
            foot: true,
            buttons: true,
            ..Default::default()
        },
    );
    for label in [
        "Full screen",
        "Leave the wall",
        "On the stage",
        "In the aside",
        "In the foot",
    ] {
        harness.key_press(Key::Tab);
        harness.run_steps(1);
        assert!(
            harness
                .get_by_role_and_label(Role::Button, label)
                .accesskit_node()
                .is_focused(),
            "{label} next"
        );
    }
}

#[test]
fn a_counter_pressed_comes_back_by_its_place() {
    let mut harness = kiosk(
        [1000.0, 700.0],
        With {
            figures: 3,
            ..Default::default()
        },
    );
    harness.get_by_label_contains("Counter 2").click();
    harness.run_steps(2);
    assert_eq!(harness.state().pressed, Some(2));
}

#[test]
fn a_screen_reader_hears_the_region_the_title_and_the_time() {
    let harness = kiosk([1000.0, 700.0], With::default());
    harness.get_by_role_and_label(Role::Region, "Operations wall");
    harness.get_by_role_and_label(Role::Heading, "Tidevann operations");
    harness.get_by_role_and_label(Role::Label, "14:30:00");
}

fn press(harness: &mut Harness<'static, App>, key: Key) {
    harness.key_press(key);
    harness.run_steps(4);
}

#[test]
fn page_down_and_end_scroll_the_frame_while_nothing_is_focused() {
    let mut harness = kiosk(
        [390.0, 500.0],
        With {
            figures: 6,
            aside: Some(AsideWidth::Md),
            foot: true,
            ..Default::default()
        },
    );
    let top = harness.state().stage.top();
    let foot = harness.state().foot;
    press(&mut harness, Key::PageDown);
    let paged = harness.state().stage.top();
    assert!(
        (top - paged - 500.0).abs() < 1.0,
        "a page down is the room's height: {top} to {paged}"
    );
    press(&mut harness, Key::End);
    let after = harness.state().foot;
    assert!(
        (after.bottom() - (500.0 - 12.0)).abs() < 1.0,
        "at its end the foot stands 12 above the bottom: {after:?}"
    );
    assert_eq!(after.left(), foot.left(), "never sideways");
    // the foot is held in sight, so the stage says how far the frame moved
    let end = harness.state().stage.top();
    press(&mut harness, Key::PageUp);
    assert!((harness.state().stage.top() - end - 500.0).abs() < 1.0, "a page up");
    assert_eq!(
        harness.state().foot.bottom(),
        after.bottom(),
        "the foot held where it was"
    );
    press(&mut harness, Key::Home);
    assert_eq!(harness.state().stage.top(), top, "back at its top");
}

#[test]
fn the_keys_scroll_the_aside_while_the_focus_is_in_it() {
    let mut harness = kiosk(
        [1000.0, 500.0],
        With {
            figures: 6,
            aside: Some(AsideWidth::Md),
            foot: true,
            buttons: true,
            tall_aside: true,
            ..Default::default()
        },
    );
    let stage = harness.state().stage.top();
    let aside = harness.state().aside_top;
    // with the focus on the stage the frame scrolls, the aside staying where it is
    harness.get_by_role_and_label(Role::Button, "On the stage").focus();
    harness.run_steps(2);
    press(&mut harness, Key::PageDown);
    let scrolled = harness.state().stage.top();
    assert!(scrolled < stage, "the frame scrolled: {stage} to {scrolled}");
    assert!(
        (harness.state().aside_top - (aside - (stage - scrolled))).abs() < 0.5,
        "the aside moved with the frame alone"
    );
    press(&mut harness, Key::Home);
    assert_eq!(harness.state().stage.top(), stage);

    harness.get_by_role_and_label(Role::Button, "In the aside").focus();
    harness.run_steps(2);
    let room = harness.state().aside.expect("an aside").height();
    press(&mut harness, Key::PageDown);
    assert_eq!(harness.state().stage.top(), stage, "the frame stays");
    let paged = harness.state().aside_top;
    assert!(
        (aside - paged - room).abs() < 1.0,
        "the aside a page down, its room's height: {aside} to {paged}"
    );
    press(&mut harness, Key::End);
    assert!(harness.state().aside_top < paged, "to its end");
    assert_eq!(harness.state().stage.top(), stage, "the frame stays");
    press(&mut harness, Key::Home);
    assert_eq!(harness.state().aside_top, aside, "back at its top");
}

#[test]
fn a_focused_text_input_keeps_home_and_end() {
    let mut harness = kiosk(
        [390.0, 500.0],
        With {
            figures: 6,
            aside: Some(AsideWidth::Md),
            foot: true,
            field: true,
            ..Default::default()
        },
    );
    let top = harness.state().stage.top();
    harness.get_by_label("Filter").focus();
    harness.run_steps(2);
    press(&mut harness, Key::End);
    press(&mut harness, Key::Home);
    assert_eq!(
        harness.state().stage.top(),
        top,
        "Home and End move the caret, not the frame"
    );
    harness.get_by_label("Filter").type_text("!");
    harness.run_steps(2);
    assert_eq!(harness.state().text, "!harbor", "Home put the caret at the start");
    press(&mut harness, Key::PageDown);
    assert!(
        harness.state().stage.top() < top,
        "a text input leaves PageDown to the frame"
    );
}

#[test]
fn the_keys_scroll_the_aside_while_the_frame_fits() {
    let mut harness = kiosk(
        [1000.0, 700.0],
        With {
            aside: Some(AsideWidth::Md),
            tall_aside: true,
            ..Default::default()
        },
    );
    let stage = harness.state().stage;
    let aside = harness.state().aside_top;
    press(&mut harness, Key::PageDown);
    assert_eq!(harness.state().stage, stage, "the frame fits and stays");
    let paged = harness.state().aside_top;
    assert!(
        (aside - paged - stage.height()).abs() < 1.0,
        "the aside a page down: {aside} to {paged}"
    );
    press(&mut harness, Key::End);
    let end = harness.state().aside_top;
    press(&mut harness, Key::PageDown);
    assert_eq!(harness.state().aside_top, end, "never past its end");
    press(&mut harness, Key::Home);
    assert_eq!(harness.state().aside_top, aside);
}

#[test]
fn the_room_scale_is_the_screens_share_never_under_the_pages_own() {
    use sokkel_egui::kiosk_room_scale;
    assert_eq!(kiosk_room_scale(1920.0, 1080.0), 1.25, "a root of 20 at 1920 by 1080");
    assert_eq!(kiosk_room_scale(3840.0, 2160.0), 2.5, "40 at 3840 by 2160");
    assert_eq!(kiosk_room_scale(3840.0, 1080.0), 1.25, "the smaller of the two shares");
    assert_eq!(kiosk_room_scale(1280.0, 800.0), 1.0, "never under the page's own size");
}

/// What the room test holds: whether the kiosk is drawn this frame.
struct Room {
    shown: bool,
}

/// A kiosk with the room scale zooms the window to the screen while it is drawn, and the page's
/// own zoom comes back once it is not.
#[test]
fn a_room_scaled_kiosk_zooms_the_window_while_it_is_drawn() {
    let mut harness = Harness::builder().with_size([1920.0, 1080.0]).build_ui_state(
        |ui, room: &mut Room| {
            install(ui.ctx(), &Default::default());
            if room.shown {
                let rect = ui.ctx().content_rect();
                let _ = Kiosk::new("kiosk", "Tidevann operations")
                    .clock("14:30:00")
                    .scale(sokkel_egui::KioskScale::Room)
                    .show(ui, rect, |_| {});
            }
        },
        Room { shown: false },
    );
    // the harness sends its window in unzoomed points on its first two frames, as no backend does
    // once zoomed; the kiosk comes after them
    harness.run_steps(2);
    harness.state_mut().shown = true;
    harness.run_steps(4);
    assert_eq!(harness.ctx.zoom_factor(), 1.25);
    // the window is as wide as before in pixels, 1536 by 864 in the zoomed points
    let window = harness.ctx.content_rect().size();
    assert!(
        (window.x - 1536.0).abs() < 0.5 && (window.y - 864.0).abs() < 0.5,
        "{window:?}"
    );
    harness.run_steps(4);
    assert_eq!(harness.ctx.zoom_factor(), 1.25, "it holds, not growing on its own zoom");
    harness.state_mut().shown = false;
    harness.run_steps(4);
    assert_eq!(
        harness.ctx.zoom_factor(),
        1.0,
        "the page's own zoom once the kiosk is gone"
    );
}
