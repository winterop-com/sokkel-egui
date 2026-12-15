//! The presentation add-on: the stage's canvas and its scale, the steps' and the chapters' states,
//! a picture fitted to a slide, the chapter badge's words from a catalog, a lower third telling the
//! app once as it comes and goes, every paint the parts read, and a steps slide on a phone's stage.

use egui::{Rect, pos2, vec2};
use egui_kittest::Harness;
use sokkel_egui::{Appearance, Catalog, Scheme, Tokens, install, themes};
use sokkel_egui_presentation::{
    CANVAS_HEIGHT, CANVAS_WIDTH, ChapterBadgeWords, LowerThird, PAINTS_READ, PictureFit, SlideCanvas, SlideView, Stage,
    StepState, StepsSlide, chapter_at, chapter_segments, fit_picture, in_span, step_states,
};

#[test]
fn the_canvas_is_scaled_to_fit_and_centered() {
    let canvas = SlideCanvas::fit(Rect::from_min_size(pos2(10.0, 20.0), vec2(512.0, 400.0)));
    assert_eq!(canvas.scale, 0.5);
    assert_eq!(canvas.rect.size(), vec2(CANVAS_WIDTH / 2.0, CANVAS_HEIGHT / 2.0));
    assert_eq!(canvas.rect.center(), pos2(266.0, 220.0));
    assert_eq!(canvas.frame().left(), canvas.rect.left() + 24.0);
    // a box wider than 16:9 letterboxes the slide at its height
    let wide = SlideCanvas::fit(Rect::from_min_size(pos2(0.0, 0.0), vec2(2000.0, 288.0)));
    assert_eq!(wide.scale, 0.5);
}

#[test]
fn the_steps_are_done_current_or_later() {
    use StepState::{Current, Done, Later};
    assert_eq!(step_states(4, Some(1)), [Done, Current, Later, Later]);
    assert_eq!(step_states(3, None), [Done, Done, Done]);
    let view = SlideView::new(SlideCanvas::fit(Rect::from_min_size(
        pos2(0.0, 0.0),
        vec2(1024.0, 576.0),
    )));
    assert!(view.second_step_shown());
    let first = SlideView {
        step: Some(0),
        steps: 2,
        ..view
    };
    assert!(!first.second_step_shown());
    assert!(SlideView { step: Some(1), ..first }.second_step_shown());
    assert!(SlideView { steps: 1, ..first }.second_step_shown());
}

#[test]
fn the_chapter_playing_is_the_last_started() {
    let starts = [0.0, 8.0, 17.0, 27.0];
    assert_eq!(chapter_at(&starts, 24.0), Some(2));
    assert_eq!(chapter_at(&starts, 8.0), Some(1));
    assert_eq!(chapter_at(&[10.0], 4.0), None);
    use sokkel_egui_presentation::ChapterSegment::{Current, Later, Past};
    assert_eq!(chapter_segments(1, 3), [Past, Current, Later]);
}

#[test]
fn a_span_runs_up_to_not_into_its_end() {
    assert!(in_span(20.0, Some(20.0), Some(30.0)));
    assert!(!in_span(30.0, Some(20.0), Some(30.0)));
    assert!(in_span(99.0, Some(20.0), None));
    assert!(!in_span(19.9, Some(20.0), None));
}

#[test]
fn a_picture_covers_the_slide_or_fits_inside_it() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(160.0, 90.0));
    // a square picture covering a 16:9 slide keeps its middle 9/16 down
    let (rect, uv) = fit_picture(room, vec2(100.0, 100.0), PictureFit::Cover);
    assert_eq!(rect, room);
    assert!((uv.top() - 0.21875).abs() < 1e-5 && (uv.bottom() - 0.78125).abs() < 1e-5);
    assert_eq!((uv.left(), uv.right()), (0.0, 1.0));
    let (rect, uv) = fit_picture(room, vec2(100.0, 100.0), PictureFit::Contain);
    assert_eq!(rect, Rect::from_center_size(room.center(), vec2(90.0, 90.0)));
    assert_eq!(uv, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
}

#[test]
fn the_chapter_badge_says_its_words_from_the_catalog() {
    let english = ChapterBadgeWords::default();
    assert_eq!(english.say(3, 10, None), "Chapter 3 of 10");
    assert_eq!(
        english.say(3, 10, Some("The harbor at dawn")),
        "Chapter 3 of 10: The harbor at dawn"
    );
    let catalog = Catalog::new([(
        "chapterBadge.chapterOf",
        "{title, select, undefined {Kapittel {number} av {count}} other {Kapittel {number} av {count}: {title}}}",
    )]);
    let norwegian = ChapterBadgeWords::from_catalog(&catalog);
    assert_eq!(norwegian.say(2, 4, None), "Kapittel 2 av 4");
    assert_eq!(norwegian.say(2, 4, Some("Havna")), "Kapittel 2 av 4: Havna");
}

#[test]
fn a_lower_third_tells_once_as_it_comes_and_goes() {
    let told = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut position = 18.0;
    let heard = told.clone();
    let mut harness = Harness::builder().with_size([480.0, 270.0]).build_ui_state(
        move |ui, position: &mut f64| {
            install(ui.ctx(), &Appearance::default());
            let rect = ui.max_rect();
            let response = LowerThird::new("Margaret")
                .kicker("Harbor master")
                .span(Some(20.0), Some(30.0), *position)
                .show(ui, rect, 1.0);
            if let Some(open) = response.changed {
                heard.borrow_mut().push(open);
            }
        },
        position,
    );
    harness.run_steps(2);
    for at in [20.0, 24.0, 30.0, 31.0] {
        position = at;
        *harness.state_mut() = position;
        harness.run_steps(2);
    }
    assert_eq!(*told.borrow(), [true, false]);
}

#[test]
fn every_paint_the_parts_read_is_in_every_theme_and_scheme() {
    let mut missing = Vec::new();
    for theme in themes() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let tokens = Tokens::resolve(
                &Appearance {
                    theme: theme.name.clone(),
                    scheme,
                    ..Default::default()
                },
                false,
            );
            for key in PAINTS_READ {
                if tokens.paint(key).is_none() {
                    missing.push(format!("{} {scheme:?} {key}", theme.name));
                }
            }
        }
    }
    assert!(missing.is_empty(), "paints the tokens lack:\n{}", missing.join("\n"));
}

/// A steps slide on a phone's stage, 360 wide: the same slide as on a wall, at a third of its size.
#[test]
fn a_steps_slide_on_a_phone() {
    let mut harness = Harness::builder()
        .with_size([360.0 + 32.0, 203.0 + 32.0])
        .build_ui(|ui| {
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
                    let _ = Stage::new("phone").step(2, 4).show(ui, |ui, view| {
                        StepsSlide::new(["Fetch", "Transform", "Validate", "Upload"])
                            .kicker("Nightly-export · 02:00")
                            .headline("Four steps, every night")
                            .show(ui, view);
                    });
                });
        });
    harness.run_steps(3);
    harness.snapshot("steps_slide_phone");
}
