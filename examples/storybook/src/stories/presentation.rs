//! The presentation parts, as sokkel-ui's `Presentation/*` stories show them: each slide layout
//! alone on a stage, the titles drawn over a picture, and the deck that shows a talk's slides live
//! or played to a narration. The talk is Tidevann's: how the harbor
//! project's nightly-export moved from a cron line to the scheduler.

use eframe::egui::{self, Color32, ColorImage, Rect, Sense, TextureHandle, TextureOptions, Ui, Vec2, vec2};
use sokkel_egui_charts::{BarChart, Series};
use sokkel_egui_presentation::{
    ChapterBadge, ComparisonSlide, Deck, DeckCaption, DeckCue, DeckPlayer, DeckSlide, DeckStop, DeckView, LowerThird,
    PictureSlide, QuoteSlide, Slide, SlideView, Stage, StatementSlide, StepsLater, StepsSlide, TitleSlide,
    VideoOverlaySize, VideoOverlayTone,
};

use super::{State, section};

/// The four steps nightly-export runs, in order.
pub const EXPORT_STEPS: [&str; 4] = ["Fetch", "Transform", "Validate", "Upload"];

/// Ten chapters of a short film about Tidevann's harbor; the third plays at 0:24.
pub const HARBOR_CHAPTERS: [(&str, f64); 10] = [
    ("Before the tide", 0.0),
    ("The old harbor", 8.0),
    ("The harbor at dawn", 17.0),
    ("Pier and breakwater", 27.0),
    ("The lighthouse", 36.0),
    ("Morning boats", 46.0),
    ("Noon on the quay", 55.0),
    ("The weather turns", 66.0),
    ("Low water", 76.0),
    ("Evening harbor", 86.0),
];

const PICTURE: [usize; 2] = [960, 540];

/// The harbor at dusk, drawn once into a texture as an app loads a photograph: the sky going from
/// night to the glow over the horizon, the sun low on it, the sea, the breakwater with its
/// lighthouse, and two boats.
pub fn harbor_dusk(ctx: &egui::Context) -> (egui::TextureId, Vec2) {
    let id = egui::Id::unique("story-harbor-dusk");
    let texture = ctx.data_mut(|d| d.get_temp::<TextureHandle>(id)).unwrap_or_else(|| {
        let [w, h] = PICTURE;
        let mut image = ColorImage::filled(PICTURE, Color32::BLACK);
        let horizon = h as f32 * 0.62;
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| {
            let t = t.clamp(0.0, 1.0);
            Color32::from_rgb(
                (a[0] + (b[0] - a[0]) * t) as u8,
                (a[1] + (b[1] - a[1]) * t) as u8,
                (a[2] + (b[2] - a[2]) * t) as u8,
            )
        };
        let sun = (w as f32 * 0.68, horizon - 22.0);
        for y in 0..h {
            for x in 0..w {
                let (fx, fy) = (x as f32, y as f32);
                let color = if fy < horizon {
                    let t = fy / horizon;
                    let sky = if t < 0.6 {
                        mix([22.0, 32.0, 68.0], [92.0, 72.0, 120.0], t / 0.6)
                    } else {
                        mix([92.0, 72.0, 120.0], [236.0, 146.0, 92.0], (t - 0.6) / 0.4)
                    };
                    let d = ((fx - sun.0).powi(2) + (fy - sun.1).powi(2)).sqrt();
                    if d < 26.0 {
                        Color32::from_rgb(255, 214, 150)
                    } else {
                        sky
                    }
                } else {
                    let t = (fy - horizon) / (h as f32 - horizon);
                    let glint = ((fx - sun.0).abs() < 40.0 * (1.0 - t) + 6.0) && ((fy as i32 / 3) % 3 == 0);
                    if glint {
                        Color32::from_rgb(232, 160, 104)
                    } else {
                        mix([60.0, 58.0, 96.0], [14.0, 20.0, 38.0], t)
                    }
                };
                image.pixels_mut()[y * w + x] = color;
            }
        }
        let mut fill = |x0: f32, y0: f32, x1: f32, y1: f32, color: Color32| {
            for y in y0.max(0.0) as usize..(y1 as usize).min(h) {
                for x in x0.max(0.0) as usize..(x1 as usize).min(w) {
                    image.pixels_mut()[y * w + x] = color;
                }
            }
        };
        let dark = Color32::from_rgb(12, 14, 24);
        // the breakwater running out from the start, its lighthouse at its end
        fill(0.0, horizon + 8.0, w as f32 * 0.42, horizon + 26.0, dark);
        fill(
            w as f32 * 0.38,
            horizon - 70.0,
            w as f32 * 0.38 + 22.0,
            horizon + 10.0,
            dark,
        );
        fill(
            w as f32 * 0.38 - 6.0,
            horizon - 82.0,
            w as f32 * 0.38 + 28.0,
            horizon - 70.0,
            dark,
        );
        fill(
            w as f32 * 0.38 + 4.0,
            horizon - 78.0,
            w as f32 * 0.38 + 18.0,
            horizon - 72.0,
            Color32::from_rgb(255, 230, 160),
        );
        // two boats on the water
        for (x, size) in [(w as f32 * 0.56, 1.0), (w as f32 * 0.82, 0.7)] {
            let y = horizon + 48.0 * size;
            fill(x, y, x + 70.0 * size, y + 10.0 * size, dark);
            fill(x + 30.0 * size, y - 46.0 * size, x + 33.0 * size, y, dark);
        }
        let texture = ctx.load_texture("story-harbor-dusk", image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    (texture.id(), texture.resolution_vec2())
}

/// A slide alone on a stage at the canvas's width, at `step` of `steps` when given.
fn one(ui: &mut Ui, id: &str, step: Option<(usize, usize)>, slide: impl FnOnce(&mut Ui, &SlideView)) {
    let mut stage = Stage::new(("story-stage", id));
    if let Some((step, steps)) = step {
        stage = stage.step(step, steps);
    }
    let _ = stage.show(ui, slide);
}

pub fn title(_: &mut State, ui: &mut Ui) {
    one(ui, "title", None, |ui, view| {
        TitleSlide::new("Nightly-export moves to the scheduler")
            .kicker("Harbor · Tidevann")
            .subtitle("How the harbor project's export left a cron line behind")
            .show(ui, view);
    });
}

pub fn steps(_: &mut State, ui: &mut Ui) {
    one(ui, "steps", Some((1, 4)), |ui, view| {
        StepsSlide::new(EXPORT_STEPS)
            .kicker("Nightly-export · 02:00")
            .headline("Four steps, every night")
            .show(ui, view);
    });
}

pub fn steps_hidden(_: &mut State, ui: &mut Ui) {
    one(ui, "steps-hidden", Some((1, 4)), |ui, view| {
        StepsSlide::new(EXPORT_STEPS)
            .kicker("Nightly-export · 02:00")
            .headline("Four steps, every night")
            .later(StepsLater::Hidden)
            .show(ui, view);
    });
}

pub fn many_steps(_: &mut State, ui: &mut Ui) {
    one(ui, "many-steps", Some((4, 6)), |ui, view| {
        StepsSlide::new([
            "Fetch the catalog",
            "Transform each record",
            "Validate the fields",
            "Upload the index",
            "Notify the api",
            "Swap the alias",
        ])
        .kicker("Rebuild-index")
        .headline("From a fresh copy to the search")
        .show(ui, view);
    });
}

pub fn statement(_: &mut State, ui: &mut Ui) {
    one(ui, "statement", None, |ui, view| {
        StatementSlide::new("One cron line on one host ran the whole export.")
            .kicker("The problem")
            .show(ui, view);
    });
}

pub fn figure(_: &mut State, ui: &mut Ui) {
    one(ui, "figure", None, |ui, view| {
        StatementSlide::new("of nightly runs done before six")
            .kicker("Since the move")
            .figure("99.8%")
            .detail("412 nights on the scheduler")
            .show(ui, view);
    });
}

fn the_move() -> ComparisonSlide {
    ComparisonSlide::new(
        "A cron line on one host, no retries, no log",
        "A scheduled job on the worker, retried twice, every run logged",
    )
    .kicker("The move")
    .headline("Same job, new home")
}

pub fn comparison(_: &mut State, ui: &mut Ui) {
    one(ui, "comparison", Some((1, 2)), |ui, view| the_move().show(ui, view));
}

pub fn comparison_before(_: &mut State, ui: &mut Ui) {
    one(ui, "comparison-before", Some((0, 2)), |ui, view| {
        the_move().show(ui, view)
    });
}

pub fn quote(_: &mut State, ui: &mut Ui) {
    one(ui, "quote", None, |ui, view| {
        QuoteSlide::new("We stopped watching the export. It just runs.")
            .kicker("From the harbor team")
            .name("Grace")
            .role("Harbor project")
            .show(ui, view);
    });
}

pub fn picture(_: &mut State, ui: &mut Ui) {
    let (texture, size) = harbor_dusk(ui.ctx());
    one(ui, "picture", None, |ui, view| {
        PictureSlide::new()
            .texture(texture, size)
            .alt("The harbor at dusk, a breakwater and two boats")
            .kicker("Harbor project")
            .headline("Where the export lands")
            .show(ui, view);
    });
}

pub fn free(_: &mut State, ui: &mut Ui) {
    one(ui, "free", None, |ui, view| {
        Slide::new()
            .kicker("Runs")
            .headline("Rows moved, by project")
            .body(|ui, _| {
                let height = ui.max_rect().height();
                ui.add(
                    BarChart::new(["nightly-export", "sync-inventory", "rebuild-index", "send-digest"])
                        .series(Series::new("harbor", [124.0, 310.0, 48.0, 30.0]))
                        .series(Series::new("juniper", [62.0, 120.0, 90.0, 12.0]))
                        .series(Series::new("larkspur", [20.0, 44.0, 16.0, 40.0]))
                        .stacked(true)
                        .height(height),
                );
            })
            .show(ui, view);
    });
}

/// The picture in a box `width` wide at 16:9, as a video's frame, and the box.
fn picture_box(ui: &mut Ui, width: f32) -> Rect {
    let (texture, size) = harbor_dusk(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, width * 9.0 / 16.0), Sense::hover());
    let (drawn, uv) = sokkel_egui_presentation::fit_picture(rect, size, sokkel_egui_presentation::PictureFit::Cover);
    ui.painter().image(texture, drawn, uv, Color32::WHITE);
    rect
}

const KICKER: &str = "Same project, new name";
const HEADLINE: &str = "Juniper → Larkspur · 2024";

pub fn lower_third(_: &mut State, ui: &mut Ui) {
    section(ui, "Over a picture 640 wide");
    let rect = picture_box(ui, 640.0);
    let _ = LowerThird::new(HEADLINE).kicker(KICKER).show(ui, rect, 1.0);
    section(ui, "Kept above two lines of captions held at the foot");
    let rect = picture_box(ui, 480.0);
    let _ = LowerThird::new(HEADLINE).kicker(KICKER).held(64.0).show(ui, rect, 1.0);
}

pub fn lower_third_tones(_: &mut State, ui: &mut Ui) {
    let tones = [
        (VideoOverlayTone::Primary, KICKER, HEADLINE),
        (VideoOverlayTone::Neutral, "Recorded", "The north pier, 06:40"),
        (VideoOverlayTone::Warning, "Storm warning", "Gale from the north-west"),
        (VideoOverlayTone::Critical, "Closed", "The outer breakwater"),
    ];
    for pair in tones.chunks(2) {
        ui.horizontal(|ui| {
            for (tone, kicker, headline) in pair {
                let rect = picture_box(ui, 480.0);
                let _ = LowerThird::new(*headline)
                    .id_salt(tone.key())
                    .kicker(*kicker)
                    .tone(*tone)
                    .show(ui, rect, 1.0);
            }
        });
    }
}

pub fn lower_third_sizes(_: &mut State, ui: &mut Ui) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            for size in VideoOverlaySize::ALL {
                let rect = picture_box(ui, 400.0);
                let _ = LowerThird::new(HEADLINE)
                    .id_salt(("small", format!("{size:?}")))
                    .kicker(KICKER)
                    .size(size)
                    .show(ui, rect, 1.0);
            }
        });
        ui.vertical(|ui| {
            for size in [VideoOverlaySize::Sm, VideoOverlaySize::Lg] {
                let rect = picture_box(ui, 560.0);
                let _ = LowerThird::new(HEADLINE)
                    .id_salt(("large", format!("{size:?}")))
                    .kicker(KICKER)
                    .size(size)
                    .show(ui, rect, 1.0);
            }
        });
    });
}

pub fn chapter_badge(_: &mut State, ui: &mut Ui) {
    section(ui, "Following a position through ten chapters, at 0:24");
    let rect = picture_box(ui, 640.0);
    let _ = ChapterBadge::new()
        .chapters(HARBOR_CHAPTERS)
        .position(24.0)
        .show(ui, rect, 1.0);
    section(ui, "Given as an index and a count with its title, beside a lower third");
    let rect = picture_box(ui, 480.0);
    let _ = ChapterBadge::new()
        .index(6)
        .count(10)
        .title("Noon on the quay")
        .tone(VideoOverlayTone::Warning)
        .show(ui, rect, 1.0);
    let _ = LowerThird::new("Margaret").kicker("Harbor master").show(ui, rect, 1.0);
}

pub fn chapter_badge_sizes(_: &mut State, ui: &mut Ui) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            for size in VideoOverlaySize::ALL {
                let rect = picture_box(ui, 400.0);
                let _ = ChapterBadge::new()
                    .chapters(HARBOR_CHAPTERS)
                    .position(24.0)
                    .size(size)
                    .show(ui, rect, 1.0);
            }
        });
        ui.vertical(|ui| {
            let rect = picture_box(ui, 560.0);
            let _ = ChapterBadge::new()
                .chapters(HARBOR_CHAPTERS)
                .position(24.0)
                .size(VideoOverlaySize::Lg)
                .show(ui, rect, 1.0);
            section(ui, "Thirty chapters: the segments shorten to fit");
            let rect = picture_box(ui, 560.0);
            let _ = ChapterBadge::new()
                .index(11)
                .count(30)
                .title("Spring tide at the harbor wall")
                .show(ui, rect, 1.0);
        });
    });
}

/// The talk's slides: what the deck knows of each, its steps, notes and title.
pub fn talk() -> Vec<DeckSlide> {
    vec![
        DeckSlide::new()
            .title("Nightly-export moves to the scheduler")
            .notes("Open with the night it failed twice and Ada ran it by hand before the morning."),
        DeckSlide::new()
            .title("The problem")
            .notes("Nobody had touched the host in two years. Nothing told us when a run failed."),
        DeckSlide::new()
            .title("Before and after")
            .steps(2)
            .notes("Show the before first. The after comes in on the next press."),
        DeckSlide::new()
            .title("Four steps, every night")
            .steps(EXPORT_STEPS.len())
            .notes("One press per step. Validate is the one that used to fail silently."),
        DeckSlide::new()
            .title("Where the export lands")
            .steps(2)
            .notes("The archive sits with the harbor team; they read it first thing."),
        DeckSlide::new()
            .title("On time")
            .notes("One late night, during the worker upgrade in May."),
        DeckSlide::new()
            .title("Every run, by state")
            .notes("Failed runs now show up here, not in an inbox."),
        DeckSlide::new().title("We stopped watching the export"),
    ]
}

/// Draws the talk's slide `index` on the stage.
pub fn draw_talk(ui: &mut Ui, view: &SlideView, index: usize) {
    match index {
        0 => TitleSlide::new("Nightly-export moves to the scheduler")
            .kicker("Harbor · Tidevann")
            .subtitle("How the harbor project's export left a cron line behind")
            .show(ui, view),
        1 => StatementSlide::new("One cron line on one host ran the whole export.")
            .kicker("The problem")
            .show(ui, view),
        2 => the_move().show(ui, view),
        3 => StepsSlide::new(EXPORT_STEPS)
            .kicker("Nightly-export · 02:00")
            .headline("Four steps, every night")
            .show(ui, view),
        4 => {
            let (texture, size) = harbor_dusk(ui.ctx());
            PictureSlide::new()
                .texture(texture, size)
                .alt("The harbor at dusk, a breakwater and two boats")
                .kicker("Harbor project")
                .headline("Where the export lands")
                .show(ui, view);
        }
        5 => StatementSlide::new("of nightly runs done before six")
            .kicker("Since the move")
            .figure("99.8%")
            .detail("412 nights on the scheduler")
            .show(ui, view),
        6 => Slide::new()
            .kicker("Runs")
            .headline("Every run, by state")
            .body(|ui, _| {
                let height = ui.max_rect().height();
                ui.add(
                    BarChart::new(["nightly-export", "sync-inventory", "rebuild-index", "send-digest"])
                        .series(Series::new("succeeded", [124.0, 310.0, 48.0, 30.0]))
                        .series(Series::new("failed", [6.0, 22.0, 9.0, 1.0]))
                        .series(Series::new("cancelled", [2.0, 8.0, 3.0, 0.0]))
                        .stacked(true)
                        .height(height),
                );
            })
            .show(ui, view),
        _ => QuoteSlide::new("We stopped watching the export. It just runs.")
            .name("Grace")
            .role("Harbor project")
            .show(ui, view),
    }
}

/// The talk's three chapters, by the slide each starts at.
const TALK_CHAPTERS: [(&str, usize); 3] = [("The problem", 0), ("The move", 2), ("Since the move", 5)];

/// The chapter a slide falls in, from 0.
fn chapter_of_slide(slide: usize) -> usize {
    TALK_CHAPTERS
        .iter()
        .rposition(|(_, first)| *first <= slide)
        .unwrap_or(0)
}

/// The talk as an explainer: the moment of the narration each slide and step shows at, over 64 seconds.
pub fn talk_cues(share: f64) -> Vec<DeckCue> {
    [
        (0.0, 0, 0),
        (6.0, 1, 0),
        (12.0, 2, 0),
        (17.0, 2, 1),
        (22.0, 3, 0),
        (25.0, 3, 1),
        (28.0, 3, 2),
        (31.0, 3, 3),
        (35.0, 4, 0),
        (38.0, 4, 1),
        (44.0, 5, 0),
        (50.0, 6, 0),
        (57.0, 7, 0),
    ]
    .into_iter()
    .map(|(start, slide, step)| DeckCue::new(start * share, slide, step))
    .collect()
}

/// The narration's captions, in step with the cues.
pub fn talk_captions(share: f64) -> Vec<DeckCaption> {
    [
        (0.0, 5.5, "This is how the harbor project's nightly export moved."),
        (6.0, 11.5, "For two years, one cron line on one host ran all of it."),
        (12.0, 16.5, "So we gave the same job a new home."),
        (17.0, 21.5, "On the worker it retries twice, and every run is logged."),
        (22.0, 24.5, "Every night at two, it fetches,"),
        (25.0, 27.5, "transforms,"),
        (28.0, 30.5, "validates,"),
        (31.0, 34.5, "and uploads."),
        (35.0, 43.5, "The files land in the harbor's archive by morning."),
        (44.0, 49.5, "Since the move, almost every run is done before six."),
        (50.0, 56.5, "Failed runs now show up here, not in an inbox."),
        (57.0, 64.0, "As Grace put it: we stopped watching the export."),
    ]
    .into_iter()
    .map(|(start, end, text)| DeckCaption::new(start * share, end * share, text))
    .collect()
}

/// The explainer's chapters as a chapter badge reads them, each starting at its first slide's cue.
fn timed_chapters() -> Vec<(&'static str, f64)> {
    let cues = talk_cues(1.0);
    TALK_CHAPTERS
        .iter()
        .map(|(title, slide)| {
            let start = cues.iter().find(|cue| cue.slide == *slide).map_or(0.0, |cue| cue.start);
            (*title, start)
        })
        .collect()
}

pub fn deck(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    let _ = Deck::new("story-deck", &slides).show(ui, draw_talk);
}

pub fn deck_steps(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    let _ = Deck::new("story-deck-steps", &slides)
        .default_stop(DeckStop::new(3, 2))
        .show(ui, draw_talk);
}

pub fn deck_chapters(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    let _ = Deck::new("story-deck-chapters", &slides)
        .default_stop(DeckStop::new(3, 1))
        .show(ui, |ui, view, index| {
            draw_talk(ui, view, index);
            let chapter = chapter_of_slide(index);
            let _ = ChapterBadge::new()
                .index(chapter)
                .count(TALK_CHAPTERS.len())
                .title(TALK_CHAPTERS[chapter].0)
                .show_on(ui, view);
        });
}

pub fn deck_presenter(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    let _ = Deck::new("story-deck-presenter", &slides)
        .default_stop(DeckStop::new(2, 0))
        .default_view(DeckView::Presenter)
        .elapsed(754.0)
        .show(ui, draw_talk);
}

/// The presenter's view in a window of its own: the deck here shows the slide alone while the
/// window shows the presenter's view; where egui opens no second window, the deck shows it.
pub fn deck_presenter_window(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    let _ = Deck::new("story-deck-presenter-window", &slides)
        .default_stop(DeckStop::new(2, 0))
        .default_view(DeckView::Presenter)
        .presenter_window(true)
        .elapsed(754.0)
        .show(ui, draw_talk);
}

/// The explainer at `position` of the narration, the chapter badge following the same position.
fn explainer(ui: &mut Ui, id: &str, position: f64) {
    let slides = talk();
    let cues = talk_cues(1.0);
    let captions = talk_captions(1.0);
    let chapters = timed_chapters();
    let _ = Deck::new(("story-explainer", id), &slides)
        .timed(&cues, position)
        .captions(&captions, sokkel_egui::captions::CAPTION_STYLE)
        .show(ui, |ui, view, index| {
            draw_talk(ui, view, index);
            let _ = ChapterBadge::new()
                .chapters(chapters.iter().copied())
                .position(position)
                .show_on(ui, view);
        });
}

pub fn deck_explainer(_: &mut State, ui: &mut Ui) {
    explainer(ui, "explainer", 29.0);
}

pub fn deck_lower_third(_: &mut State, ui: &mut Ui) {
    explainer(ui, "lower-third", 39.0);
}

pub fn deck_narrated(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    let cues = talk_cues(8.0 / 64.0);
    let captions = talk_captions(8.0 / 64.0);
    let levels = sokkel_egui::static_levels(96, 7);
    let id = egui::Id::unique("story-narrated");
    let (mut position, mut playing) = ui.data(|d| d.get_temp::<(f64, bool)>(id)).unwrap_or((2.9, false));
    let deck = Deck::new("story-deck-narrated", &slides).captions(&captions, sokkel_egui::captions::CAPTION_STYLE);
    let _ = DeckPlayer::new(deck, &cues, &mut position, &mut playing)
        .duration(8.0)
        .waveform(&levels)
        .show(ui, draw_talk);
    ui.data_mut(|d| d.insert_temp(id, (position, playing)));
}

pub fn deck_filled(_: &mut State, ui: &mut Ui) {
    let slides = talk();
    ui.allocate_ui(vec2(ui.available_width(), 560.0), |ui| {
        let _ = Deck::new("story-deck-filled", &slides)
            .default_stop(DeckStop::new(5, 0))
            .fill(true)
            .show(ui, draw_talk);
    });
}
