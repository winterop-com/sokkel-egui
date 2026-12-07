//! The paging keys a control acts on are its own: Page Up, Page Down, Home and End are taken out of
//! the frame's input by the focused control that answers them, so a container that scrolls on the
//! keys left over does not act on them as well. A control without focus, or one that does not act
//! on the key, leaves it in the queue, and so does a text field.

use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, AudioScrubber, ClipTimeline, ClipTrackKind, Day, Icon, MediaSlider, Rail, RailEntry, RailGroup, SignIn,
    Slider, SliderField, TimelineClip, TimelineTrack, UptimeBar, UptimeDay, install,
};

/// The key pressed this frame and whether it was still in the queue after the control drew.
#[derive(Default)]
struct Probe {
    key: Option<(Modifiers, Key)>,
    left: bool,
}

/// How the control is given focus before the key is pressed.
#[derive(Clone, Copy)]
enum Focus {
    /// Not at all: the control must leave the key.
    None,
    /// The widget a screen reader calls this.
    Label(&'static str),
    /// A press on the widget a screen reader calls this.
    Click(&'static str),
    /// Tab, to the first focusable widget.
    Tab,
    /// A press on the text field a screen reader calls this.
    Field(&'static str),
}

type Draw = Box<dyn FnMut(&mut Ui)>;

fn harness(size: egui::Vec2, mut draw: Draw) -> Harness<'static, Probe> {
    let appearance = Appearance::default();
    Harness::builder().with_size(size).build_ui_state(
        move |ui, probe: &mut Probe| {
            install(ui.ctx(), &appearance);
            draw(ui);
            if let Some((_, key)) = probe.key {
                probe.left |= ui.input(|i| i.key_pressed(key));
            }
        },
        Probe::default(),
    )
}

/// Presses `key` with `modifiers` once the control has its focus, and tells whether the key was
/// left in the queue after the control drew.
fn left_after(size: egui::Vec2, draw: impl Fn() -> Draw, focus: Focus, modifiers: Modifiers, key: Key) -> bool {
    let mut harness = harness(size, draw());
    harness.run_steps(3);
    match focus {
        Focus::None => {}
        Focus::Label(label) => harness.get_by_label(label).focus(),
        Focus::Click(label) => harness.get_by_label(label).click(),
        Focus::Tab => harness.key_press(Key::Tab),
        Focus::Field(label) => harness.get_by_role_and_label(Role::TextInput, label).click(),
    }
    harness.run_steps(3);
    harness.state_mut().key = Some((modifiers, key));
    harness.state_mut().left = false;
    harness.key_press_modifiers(modifiers, key);
    harness.run_steps(1);
    harness.state().left
}

fn slider() -> Draw {
    let mut value = 50.0;
    Box::new(move |ui| {
        ui.add(Slider::new(&mut value, 0.0, 100.0, "Amount"));
    })
}

fn slider_field() -> Draw {
    let mut value = 50.0;
    Box::new(move |ui| {
        ui.add(SliderField::new("Retries", &mut value, 100.0));
    })
}

fn media_slider() -> Draw {
    Box::new(|ui| {
        MediaSlider::new("level", 50.0, 100.0, "Level").show(ui);
    })
}

fn scrubber() -> Draw {
    let peaks = vec![0.5_f32; 64];
    Box::new(move |ui| {
        AudioScrubber::new("seek", &peaks, 30.0, 60.0).show(ui);
    })
}

fn uptime() -> Draw {
    let days: Vec<UptimeDay> = (1..=20)
        .map(|d| UptimeDay::new(Day::from_ymd(2026, 3, d), Some(99.9)))
        .collect();
    Box::new(move |ui| {
        UptimeBar::new("uptime", &days).show(ui);
    })
}

fn sign_in() -> Draw {
    Box::new(|ui| {
        SignIn::new("Tidevann").resizable(true).show(ui);
    })
}

fn rail() -> Draw {
    let groups = vec![RailGroup::new(None, [RailEntry::new("runs", "Runs", Icon::Play)])];
    let mut active = "runs".to_owned();
    Box::new(move |ui| {
        let width = Rail::width_in(ui.ctx(), false);
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 320.0));
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.add(Rail::new("Tidevann", &groups, &mut active));
        });
    })
}

fn timeline() -> Draw {
    let tracks = vec![TimelineTrack::new("V1", "Picture", ClipTrackKind::Video)];
    let clips = vec![TimelineClip::new("harbor-v1", "V1", 0.0, 8.0, "Harbor at dawn")];
    Box::new(move |ui| {
        ClipTimeline::new("timeline", &tracks, &clips, 30.0, 4.0).show(ui);
    })
}

#[test]
fn a_focused_control_takes_the_paging_keys_it_acts_on() {
    let small = vec2(320.0, 160.0);
    let wide = vec2(1280.0, 800.0);
    let rail_size = vec2(480.0, 320.0);
    let timeline_size = vec2(800.0, 240.0);
    let none = Modifiers::NONE;
    const PAGING: &[Key] = &[Key::PageUp, Key::PageDown, Key::Home, Key::End];
    const ENDS: &[Key] = &[Key::Home, Key::End];
    type Case = (&'static str, egui::Vec2, fn() -> Draw, Focus, &'static [Key]);
    let cases: [Case; 8] = [
        ("slider", small, slider, Focus::Label("Amount"), PAGING),
        ("slider field", small, slider_field, Focus::Label("Retries"), PAGING),
        ("media slider", small, media_slider, Focus::Label("Level"), PAGING),
        ("audio scrubber", small, scrubber, Focus::Label("Seek"), PAGING),
        ("uptime bar", small, uptime, Focus::Tab, ENDS),
        ("sign-in seam", wide, sign_in, Focus::Label("Brand pane width"), ENDS),
        (
            "rail edge",
            rail_size,
            rail,
            Focus::Label("Resize the navigation"),
            ENDS,
        ),
        (
            "clip timeline",
            timeline_size,
            timeline,
            Focus::Click("Harbor at dawn, 00:00:00:00 to 00:00:08:00"),
            ENDS,
        ),
    ];
    for (name, size, draw, focus, keys) in cases {
        for &key in keys {
            assert!(
                !left_after(size, draw, focus, none, key),
                "{name} should take {key:?} while focused"
            );
            assert!(
                left_after(size, draw, Focus::None, none, key),
                "{name} should leave {key:?} without focus"
            );
        }
    }
}

#[test]
fn a_key_the_control_does_not_act_on_stays_in_the_queue() {
    let size = vec2(320.0, 160.0);
    // the uptime bar steps by day: Page Up and Page Down are a container's
    assert!(left_after(size, uptime, Focus::Tab, Modifiers::NONE, Key::PageDown));
    // the clip timeline leaves Home and End with Alt or Command, which it does not act on
    let timeline_size = vec2(800.0, 240.0);
    let clip = Focus::Click("Harbor at dawn, 00:00:00:00 to 00:00:08:00");
    assert!(left_after(timeline_size, timeline, clip, Modifiers::COMMAND, Key::Home));
    assert!(left_after(timeline_size, timeline, clip, Modifiers::ALT, Key::End));
}

#[test]
fn a_text_field_leaves_home_and_end() {
    // egui's TextEdit moves its cursor on Home and End without taking them; the seam beside the
    // sign-in form does not take them from a focused field either
    let size = vec2(1280.0, 800.0);
    for key in [Key::Home, Key::End, Key::PageUp, Key::PageDown] {
        assert!(
            left_after(size, sign_in, Focus::Field("Username"), Modifiers::NONE, key),
            "a focused text field should leave {key:?}"
        );
    }
}
