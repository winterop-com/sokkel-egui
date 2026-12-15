//! The presentation parts, as sokkel-ui's `Presentation/*` stories show them: each slide layout
//! alone on a stage, and the titles drawn over a picture. The talk is Tidevann's: how the harbor
//! project's nightly-export moved from a cron line to the scheduler.

use eframe::egui::{self, Color32, ColorImage, Rect, Sense, TextureHandle, TextureOptions, Ui, Vec2, vec2};
use sokkel_egui_charts::{BarChart, Series};
use sokkel_egui_presentation::{
    ChapterBadge, ComparisonSlide, LowerThird, PictureSlide, QuoteSlide, Slide, SlideView, Stage, StatementSlide,
    StepsLater, StepsSlide, TitleSlide, VideoOverlaySize, VideoOverlayTone,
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
