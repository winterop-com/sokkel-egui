//! Following a detection in a player: the view comes in around it and the banner names it, the
//! view holds where it was last seen while the finder has lost it, the banner's button lets it go,
//! and the region and the view's rect stay inside the picture.

use egui::accesskit::Role;
use egui::{Event, PointerButton, Rect, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, Detection, DetectionOverlay, DetectionSample, PictureRegion, TrackAffiliation, VideoFollow,
    VideoPlayer, follow_region, install, tokens, view_rect,
};

fn walker() -> Detection {
    // crossing from the right, hidden behind something from 4.75 to 5.75 seconds
    let samples = (0..=40)
        .map(|step| f64::from(step) * 0.25)
        .filter(|t| !(*t > 4.6 && *t < 5.9))
        .map(|t| DetectionSample::new(t, (560.0 - 30.0 * t as f32) / 640.0, 0.475, 0.0375, 0.225).confidence(0.9))
        .collect();
    Detection::new("p-23", samples)
        .label("person")
        .affiliation(TrackAffiliation::Unknown)
}

#[derive(Default)]
struct Watch {
    time: f64,
    following: bool,
}

fn watch(time: f64) -> Harness<'static, Watch> {
    let appearance = Appearance::default();
    let walker = walker();
    let detections = vec![walker.clone()];
    let mut harness = Harness::builder().with_size([528.0, 318.0]).build_ui_state(
        move |ui, watch: &mut Watch| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.set_width(480.0);
                let follow = VideoFollow::new("follow", &walker).time(watch.time);
                let view = if watch.following { follow.view(ui.ctx()) } else { None };
                let overlay = DetectionOverlay::new("overlay", &detections).time(watch.time);
                let mut released = false;
                let mut player = VideoPlayer::new("player")
                    .picture(move |painter, rect| {
                        let t = tokens(painter.ctx());
                        painter.rect_filled(rect, 0.0, t.color("terminal-faint"));
                        // a lamp post every eighth of the street, to see the view move
                        for post in 0..8 {
                            let x = rect.left() + rect.width() * (post as f32 + 0.5) / 8.0;
                            painter.rect_filled(
                                Rect::from_min_max(
                                    pos2(x, rect.top() + rect.height() * 0.3),
                                    pos2(x + 2.0, rect.bottom()),
                                ),
                                0.0,
                                t.color("terminal-muted"),
                            );
                        }
                        overlay.paint(painter, rect);
                    })
                    .title("Street")
                    .position(watch.time, 12.0)
                    .playing(true)
                    .view(view);
                if watch.following {
                    player = player.overlay(|ui| released = follow.show(ui));
                }
                let _ = player.show(ui);
                if released {
                    watch.following = false;
                }
            });
        },
        Watch { time, following: true },
    );
    harness.run_steps(30);
    harness
}

#[test]
fn the_view_comes_in_around_it_and_the_banner_names_it() {
    let mut harness = watch(4.0);
    assert!(harness.query_by_label("Following person p-23").is_some());
    harness.snapshot("video_follow_following");
}

#[test]
fn lost_it_holds_where_it_was_last_seen() {
    let mut harness = watch(4.0);
    harness.state_mut().time = 5.25;
    harness.run_steps(30);
    assert!(harness.query_by_label("Lost person p-23").is_some());
    harness.snapshot("video_follow_lost");
}

#[test]
fn the_button_lets_it_go() {
    let mut harness = watch(4.0);
    harness.get_by_role_and_label(Role::Button, "Stop following").click();
    harness.run_steps(30);
    assert!(!harness.state().following);
    assert!(harness.query_by_label("Following person p-23").is_none());
    harness.snapshot("video_follow_released");
}

#[test]
fn the_region_stays_inside_and_never_closer_than_a_fifth() {
    let small = sokkel_egui::detections::DetectionBox {
        x: 0.95,
        y: 0.0,
        w: 0.02,
        h: 0.03,
        confidence: None,
    };
    let region = follow_region(&small, 3.0);
    assert_eq!((region.w, region.h), (0.2, 0.2));
    assert!((region.x - 0.8).abs() < 1e-6);
    assert_eq!(region.y, 0.0);

    // the view fills the room with the region and leaves no edge bare
    let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 270.0));
    let drawn = view_rect(
        room,
        room,
        PictureRegion {
            x: 0.8,
            y: 0.0,
            w: 0.2,
            h: 0.2,
        },
    );
    assert!((drawn.width() - 2400.0).abs() < 1e-3, "{drawn:?}");
    assert!((drawn.right() - 480.0).abs() < 1e-3 && drawn.top() == 0.0, "{drawn:?}");
    // the whole picture as a region is the picture itself
    let whole = view_rect(
        room,
        room,
        PictureRegion {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        },
    );
    assert_eq!(whole, room);
}

#[derive(Default)]
struct Picking {
    selected: Option<String>,
    playing: bool,
}

/// The app's layer on the picture: a press on a box picks it, and one elsewhere on the picture
/// still plays or pauses.
#[test]
fn a_box_on_the_players_layer_takes_its_press() {
    let appearance = Appearance::default();
    let detections = vec![walker()];
    let mut harness = Harness::builder().with_size([528.0, 318.0]).build_ui_state(
        move |ui, state: &mut Picking| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.set_width(480.0);
                let selected = state.selected.clone();
                let mut picked = None;
                let shown = VideoPlayer::new("player")
                    .title("Street")
                    .position(4.0, 12.0)
                    .playing(state.playing)
                    .started(true)
                    .layer(|ui, picture| {
                        picked = DetectionOverlay::new("overlay", &detections)
                            .time(4.0)
                            .selectable(true)
                            .selected(selected.as_deref())
                            .show(ui, picture)
                            .select;
                    })
                    .show(ui);
                if let Some(picked) = picked {
                    state.selected = picked;
                }
                if let Some(playing) = shown.playing {
                    state.playing = playing;
                }
            });
        },
        Picking::default(),
    );
    harness.run_steps(2);
    harness.get_by_label("person p-23").click();
    harness.run_steps(2);
    assert_eq!(harness.state().selected.as_deref(), Some("p-23"));
    assert!(!harness.state().playing, "the box's press is not the picture's");
    let street = harness.get_by_role_and_label(Role::Button, "Street").rect();
    let beside = pos2(street.left() + 40.0, street.top() + 40.0);
    harness.event(Event::PointerMoved(beside));
    harness.step();
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: beside,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        harness.step();
    }
    harness.run_steps(2);
    assert!(harness.state().playing, "a press beside the boxes plays");
    assert_eq!(harness.state().selected.as_deref(), Some("p-23"));
}
