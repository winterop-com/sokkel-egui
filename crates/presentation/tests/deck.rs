//! The deck: its stops, cues, captions and keys as the web's `Deck.shared.ts` has them; a deck
//! driven by its keys and buttons, telling the app each stop; a timed deck asking for a seek; the
//! presenter's view stacked on a narrow deck; and the deck player keeping the narration's clock.

use egui::{Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Scheme, install};
use sokkel_egui_presentation::{
    Deck, DeckCaption, DeckCue, DeckKeyAction, DeckPlayer, DeckSlide, DeckStop, DeckView, StatementSlide, StepsSlide,
    TitleSlide, caption_at, clamp_stop, cue_at, cue_seek, deck_key_action, deck_stops, move_stop, stop_index,
};

fn slides() -> Vec<DeckSlide> {
    vec![
        DeckSlide::new()
            .title("Nightly-export moves")
            .notes("Open with the failed night."),
        DeckSlide::new().title("Steps").steps(4),
        DeckSlide::new().title("End"),
    ]
}

fn draw(ui: &mut egui::Ui, view: &sokkel_egui_presentation::SlideView, index: usize) {
    match index {
        0 => TitleSlide::new("Nightly-export moves").show(ui, view),
        1 => StepsSlide::new(["Fetch", "Transform", "Validate", "Upload"]).show(ui, view),
        _ => StatementSlide::new("It just runs").show(ui, view),
    }
}

#[test]
fn the_stops_walk_every_step_of_every_slide() {
    let slides = slides();
    assert_eq!(deck_stops(&slides).len(), 6);
    let at = DeckStop::new(1, 3);
    assert_eq!(stop_index(&slides, at), 4);
    assert_eq!(move_stop(&slides, at, 1), DeckStop::new(2, 0));
    assert_eq!(move_stop(&slides, DeckStop::new(2, 0), -1), DeckStop::new(1, 3));
    assert_eq!(move_stop(&slides, DeckStop::new(0, 0), -1), DeckStop::new(0, 0));
    assert_eq!(move_stop(&slides, DeckStop::new(0, 0), 99), DeckStop::new(2, 0));
    assert_eq!(clamp_stop(&slides, 7, 9), DeckStop::new(2, 0));
    assert_eq!(clamp_stop(&slides, 1, 9), DeckStop::new(1, 3));
}

#[test]
fn the_cue_in_force_sets_the_stop_and_a_seek_lands_on_a_cue() {
    let cues = [
        DeckCue::new(0.0, 0, 0),
        DeckCue::new(6.0, 1, 0),
        DeckCue::new(9.0, 1, 1),
    ];
    assert_eq!(cue_at(&cues, 7.0), Some(1));
    assert_eq!(cue_at(&[DeckCue::new(2.0, 0, 0)], 1.0), None);
    assert_eq!(cue_seek(&cues, 7.0, 1), Some(9.0));
    assert_eq!(cue_seek(&cues, 7.0, -1), Some(0.0));
    assert_eq!(cue_seek(&cues, 9.5, 1), Some(9.0));
    assert_eq!(cue_seek(&[], 1.0, 1), None);
    let captions = [DeckCaption::new(0.0, 5.5, "One"), DeckCaption::new(6.0, 8.0, "Two")];
    assert_eq!(caption_at(&captions, 5.7), None);
    assert_eq!(caption_at(&captions, 6.0).map(|c| c.text.as_str()), Some("Two"));
}

#[test]
fn the_keys_are_the_webs() {
    let none = Modifiers::NONE;
    assert_eq!(deck_key_action(Key::ArrowRight, none), Some(DeckKeyAction::Next));
    assert_eq!(deck_key_action(Key::PageUp, none), Some(DeckKeyAction::Previous));
    assert_eq!(
        deck_key_action(Key::Space, Modifiers::SHIFT),
        Some(DeckKeyAction::Previous)
    );
    assert_eq!(deck_key_action(Key::End, none), Some(DeckKeyAction::Last));
    assert_eq!(deck_key_action(Key::P, none), Some(DeckKeyAction::Presenter));
    assert_eq!(deck_key_action(Key::ArrowRight, Modifiers::CTRL), None);
    assert_eq!(deck_key_action(Key::K, none), None);
}

/// What a live deck told the app.
#[derive(Default)]
struct Live {
    stop: DeckStop,
    view: DeckView,
    slides: Vec<usize>,
    fullscreen: Option<bool>,
}

#[test]
fn a_live_deck_moves_at_its_keys_and_buttons() {
    let slides = slides();
    let mut harness = Harness::builder().with_size([640.0, 420.0]).build_ui_state(
        move |ui, live: &mut Live| {
            install(ui.ctx(), &Appearance::default());
            let mut stop = live.stop;
            let mut view = live.view;
            let response = Deck::new("live", &slides)
                .stop(&mut stop)
                .view(&mut view)
                .show(ui, draw);
            live.stop = stop;
            live.view = view;
            if let Some(slide) = response.slide_changed {
                live.slides.push(slide);
            }
            if response.fullscreen.is_some() {
                live.fullscreen = response.fullscreen;
            }
        },
        Live::default(),
    );
    harness.run_steps(2);
    harness
        .get_by_role_and_label(egui::accesskit::Role::Group, "Slide 1 of 3: Nightly-export moves")
        .click();
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(harness.state().stop, DeckStop::new(1, 0));
    harness.key_press(Key::Space);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().stop, DeckStop::new(1, 2));
    harness.key_press(Key::End);
    harness.run_steps(2);
    assert_eq!(harness.state().stop, DeckStop::new(2, 0));
    harness.get_by_label("Previous").click();
    harness.run_steps(2);
    assert_eq!(harness.state().stop, DeckStop::new(1, 3));
    assert_eq!(harness.state().slides, [1, 2, 1]);
    harness.key_press(Key::Home);
    harness.key_press(Key::F);
    harness.run_steps(2);
    assert_eq!(harness.state().stop, DeckStop::new(0, 0));
    assert_eq!(harness.state().fullscreen, Some(true));
    harness.get_by_label("Presenter view").click();
    harness.run_steps(2);
    assert_eq!(harness.state().view, DeckView::Presenter);
}

#[test]
fn a_timed_deck_follows_its_cues_and_asks_for_a_seek() {
    let slides = slides();
    let cues = vec![
        DeckCue::new(0.0, 0, 0),
        DeckCue::new(6.0, 1, 0),
        DeckCue::new(9.0, 1, 2),
    ];
    let mut harness = Harness::builder().with_size([640.0, 420.0]).build_ui_state(
        move |ui, state: &mut (f64, Vec<f64>, DeckStop)| {
            install(ui.ctx(), &Appearance::default());
            let response = Deck::new("timed", &slides).timed(&cues, state.0).show(ui, draw);
            state.2 = response.stop;
            if let Some(seconds) = response.seek {
                state.1.push(seconds);
            }
        },
        (7.0, Vec::new(), DeckStop::default()),
    );
    harness.run_steps(2);
    assert_eq!(harness.state().2, DeckStop::new(1, 0));
    harness.get_by_label("Next").click();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(egui::accesskit::Role::Group, "Slide 2 of 3: Steps. Step 1 of 4")
        .click();
    harness.run_steps(1);
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(harness.state().1, [9.0, 0.0]);
    // the deck moves only as the position does
    assert_eq!(harness.state().2, DeckStop::new(1, 0));
    harness.state_mut().0 = 9.5;
    harness.run_steps(2);
    assert_eq!(harness.state().2, DeckStop::new(1, 2));
}

#[test]
fn the_deck_player_keeps_the_narrations_clock() {
    let slides = slides();
    let cues = vec![DeckCue::new(0.0, 0, 0), DeckCue::new(1.0, 1, 0)];
    let mut harness = Harness::builder().with_size([640.0, 480.0]).build_ui_state(
        move |ui, state: &mut (f64, bool, Vec<bool>)| {
            install(ui.ctx(), &Appearance::default());
            let deck = Deck::new("narrated", &slides);
            let (mut position, mut playing) = (state.0, state.1);
            let response = DeckPlayer::new(deck, &cues, &mut position, &mut playing)
                .duration(2.0)
                .show(ui, draw);
            state.0 = position;
            state.1 = playing;
            if let Some(on) = response.playing {
                state.2.push(on);
            }
        },
        (0.0, false, Vec::new()),
    );
    harness.run_steps(2);
    harness.get_by_label("Play").click();
    harness.run_steps(2);
    assert_eq!(harness.state().2, [true]);
    // a second and more of frames at the harness's step: past the first cue
    for _ in 0..90 {
        harness.step();
    }
    assert!(harness.state().0 > 1.0, "the clock ran to {}", harness.state().0);
    for _ in 0..120 {
        harness.step();
    }
    assert_eq!(harness.state().0, 2.0);
    assert!(!harness.state().1);
    assert_eq!(harness.state().2, [true, false]);
}

/// The presenter's view on a deck too narrow for the aside beside it: stacked under the stage.
#[test]
fn the_presenter_view_on_a_narrow_deck() {
    let slides = slides();
    let mut harness = Harness::builder().with_size([480.0, 820.0]).build_ui(move |ui| {
        install(
            ui.ctx(),
            &Appearance {
                scheme: Scheme::Light,
                ..Appearance::default()
            },
        );
        egui::Frame::new()
            .fill(sokkel_egui::tokens(ui.ctx()).color("background"))
            .inner_margin(16)
            .show(ui, |ui| {
                let _ = Deck::new("narrow", &slides)
                    .default_stop(DeckStop::new(1, 1))
                    .default_view(DeckView::Presenter)
                    .elapsed(754.0)
                    .show(ui, draw);
            });
    });
    harness.run_steps(3);
    harness.snapshot("deck_presenter_narrow");
}
