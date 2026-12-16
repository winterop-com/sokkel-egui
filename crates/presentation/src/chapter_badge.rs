//! Where a long picture stands among its chapters, after sokkel-ui's `ChapterBadge`.

use egui::{Color32, Id, Rect, Response, Ui, pos2, vec2};
use sokkel_egui::{Catalog, Weight, tabular_job, tokens};

use crate::kicker::{VideoOverlaySize, VideoOverlayTone};
use crate::lower_third::{LG, X3, X4, X6, overlay_inset};
use crate::stage::{Piece, SlideView, Words, ink, radius_at};

/// The chapter playing at `position`: the last one started by then, or none before the first.
/// Starts are in order.
pub fn chapter_at(starts: &[f64], position: f64) -> Option<usize> {
    starts
        .iter()
        .take_while(|start| **start <= position)
        .count()
        .checked_sub(1)
}

/// Where each segment stands against the chapter playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChapterSegment {
    Past,
    Current,
    Later,
}

/// The segments of `count` chapters with chapter `index` playing, as the web's `chapterSegments`.
pub fn chapter_segments(index: usize, count: usize) -> Vec<ChapterSegment> {
    (0..count)
        .map(|at| match at.cmp(&index) {
            std::cmp::Ordering::Less => ChapterSegment::Past,
            std::cmp::Ordering::Equal => ChapterSegment::Current,
            std::cmp::Ordering::Greater => ChapterSegment::Later,
        })
        .collect()
}

/// The words a chapter badge says.
#[derive(Clone, Debug)]
pub struct ChapterBadgeWords {
    /// What a screen reader hears for the count without a title: `Chapter {number} of {count}`.
    pub chapter_of: String,
    /// And with one: `Chapter {number} of {count}: {title}`. Both are `chapterBadge.chapterOf`.
    pub chapter_of_titled: String,
}

impl Default for ChapterBadgeWords {
    fn default() -> Self {
        Self {
            chapter_of: "Chapter {number} of {count}".into(),
            chapter_of_titled: "Chapter {number} of {count}: {title}".into(),
        }
    }
}

impl ChapterBadgeWords {
    /// The words under `chapterBadge.chapterOf` in `catalog`, its `select` on the title read as
    /// the two forms; English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        match catalog.get("chapterBadge.chapterOf") {
            Some(message) => match select_forms(message) {
                Some((plain, titled)) => Self {
                    chapter_of: plain,
                    chapter_of_titled: titled,
                },
                None => Self {
                    chapter_of: message.to_owned(),
                    chapter_of_titled: message.to_owned(),
                },
            },
            None => english,
        }
    }

    /// What a screen reader hears for chapter `number` of `count`, with its title when it has one.
    pub fn say(&self, number: usize, count: usize, title: Option<&str>) -> String {
        let (number, count) = (number.to_string(), count.to_string());
        match title {
            Some(title) => sokkel_egui::words::say(
                &self.chapter_of_titled,
                &[("number", &number), ("count", &count), ("title", title)],
            ),
            None => sokkel_egui::words::say(&self.chapter_of, &[("number", &number), ("count", &count)]),
        }
    }
}

/// The two forms of an ICU `select` on whether a title is given: `{title, select, undefined {A}
/// other {B}}` as (A, B).
fn select_forms(message: &str) -> Option<(String, String)> {
    let start = message.find(", select,")?;
    let open = message[..start].rfind('{')?;
    let form = |key: &str| {
        let at = message[open..].find(&format!("{key} {{"))? + open + key.len() + 2;
        let mut depth = 1;
        for (offset, c) in message[at..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(message[at..at + offset].to_owned());
                    }
                }
                _ => {}
            }
        }
        None
    };
    Some((form("undefined")?, form("other")?))
}

/// The badge's type, segments and padding for its size on a picture `width` wide.
struct Look {
    count: &'static str,
    title: &'static str,
    segment: (f32, f32),
    pad: (f32, f32),
    gap: f32,
}

fn look(size: VideoOverlaySize, width: f32) -> Look {
    let (lg, x4) = (width >= LG, width >= X4);
    match size {
        VideoOverlaySize::Sm => Look {
            count: if x4 {
                "base"
            } else if lg {
                "sm"
            } else {
                "xs"
            },
            title: if width >= X6 {
                "sm"
            } else if width >= X3 {
                "xs"
            } else {
                "2xs"
            },
            segment: (
                if x4 {
                    12.0
                } else if lg {
                    8.0
                } else {
                    6.0
                },
                4.0,
            ),
            pad: (if width >= X3 { 10.0 } else { 8.0 }, 6.0),
            gap: 4.0,
        },
        VideoOverlaySize::Md => Look {
            count: if x4 {
                "page"
            } else if lg {
                "base"
            } else {
                "sm"
            },
            title: if x4 {
                "sm"
            } else if lg {
                "xs"
            } else {
                "2xs"
            },
            segment: if x4 {
                (24.0, 6.0)
            } else if lg {
                (16.0, 4.0)
            } else {
                (8.0, 4.0)
            },
            pad: if x4 {
                (16.0, 12.0)
            } else if lg {
                (12.0, 8.0)
            } else {
                (10.0, 6.0)
            },
            gap: if x4 { 8.0 } else { 6.0 },
        },
        VideoOverlaySize::Lg => Look {
            count: if x4 {
                "stat"
            } else if lg {
                "page"
            } else {
                "base"
            },
            title: if x4 {
                "base"
            } else if lg {
                "sm"
            } else {
                "xs"
            },
            segment: if x4 {
                (32.0, 6.0)
            } else if lg {
                (24.0, 6.0)
            } else {
                (12.0, 4.0)
            },
            pad: if x4 {
                (20.0, 16.0)
            } else if lg {
                (16.0, 12.0)
            } else {
                (12.0, 8.0)
            },
            gap: 8.0,
        },
    }
}

/// Where a long picture stands among its chapters, after sokkel-ui's `ChapterBadge`: at the
/// picture's upper end corner, the chapter's number over how many there are (3 / 10, the number
/// strong and the count muted), its title letter-spaced in capitals in the tone's ink (from a
/// picture as wide as `lg`), and under them one short segment per chapter, those played light,
/// the one playing in the tone's mark and those to come dim, on the terminal ground at 80%. It
/// follows a position through the chapters it is given, or takes the chapter as an index and a
/// count; before the first chapter starts it draws nothing.
#[must_use = "show it with `.show(ui, picture, scale)`"]
pub struct ChapterBadge {
    id: Id,
    chapters: Vec<(String, f64)>,
    position: Option<f64>,
    index: Option<usize>,
    count: Option<usize>,
    title: Option<String>,
    tone: VideoOverlayTone,
    size: VideoOverlaySize,
    words: Option<ChapterBadgeWords>,
}

impl Default for ChapterBadge {
    fn default() -> Self {
        Self::new()
    }
}

impl ChapterBadge {
    pub fn new() -> Self {
        Self {
            id: Id::unique("chapter-badge"),
            chapters: Vec::new(),
            position: None,
            index: None,
            count: None,
            title: None,
            tone: VideoOverlayTone::Primary,
            size: VideoOverlaySize::Md,
            words: None,
        }
    }

    /// The chapters, each its title and the second it starts at, in order.
    pub fn chapters(mut self, chapters: impl IntoIterator<Item = (impl Into<String>, f64)>) -> Self {
        self.chapters = chapters
            .into_iter()
            .map(|(title, start)| (title.into(), start))
            .collect();
        self
    }

    /// Where it stands, in seconds: the chapter playing is the last started by then.
    pub fn position(mut self, position: f64) -> Self {
        self.position = Some(position);
        self
    }

    /// The chapter playing, from 0, in place of finding it from the chapters.
    pub fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// How many chapters there are: as many as `chapters` holds by default.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// The title of the chapter playing: its title in `chapters` by default.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn tone(mut self, tone: VideoOverlayTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: VideoOverlaySize) -> Self {
        self.size = size;
        self
    }

    pub fn words(mut self, words: ChapterBadgeWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The badge on a slide: over the stage's canvas.
    pub fn show_on(self, ui: &mut Ui, view: &SlideView) -> Option<Response> {
        self.show(ui, view.canvas.rect, view.canvas.scale)
    }

    /// The badge over `picture`, drawn `scale` times its own size (1 over a video, the canvas's
    /// scale on a stage); nothing before the first chapter starts or with no chapter at the index.
    pub fn show(self, ui: &mut Ui, picture: Rect, scale: f32) -> Option<Response> {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ChapterBadgeWords::from_catalog(&Catalog::of(ui.ctx())));
        let at = match (self.index, self.position) {
            (Some(index), _) => Some(index),
            (None, Some(position)) => {
                let starts: Vec<f64> = self.chapters.iter().map(|(_, start)| *start).collect();
                chapter_at(&starts, position)
            }
            (None, None) => None,
        }?;
        let total = self.count.unwrap_or(self.chapters.len());
        if at >= total || scale <= 0.0 {
            return None;
        }
        let title = self
            .title
            .clone()
            .or_else(|| self.chapters.get(at).map(|(title, _)| title.clone()))
            .filter(|title| !title.is_empty());
        let width = picture.width() / scale;
        let look = look(self.size, width);
        let inset = overlay_inset(width);
        let most = if width >= LG {
            (width / 2.0).min(width - 2.0 * inset)
        } else {
            width - 2.0 * inset
        };
        let inner = ((most - 2.0 * look.pad.0) * scale).max(1.0);
        // the count: the number strong, a slash and the count muted, in tabular figures
        let count_spec = t.text(look.count);
        let mut format = egui::TextFormat {
            font_id: egui::FontId::proportional(count_spec.size * scale),
            line_height: Some(count_spec.line_height * scale),
            color: ink(&t, "chapter-badge.base.rest.count", Piece::Ink, "terminal-foreground"),
            ..Default::default()
        };
        format.coords.push("wght", t.weight(Weight::Bold));
        let mut job = tabular_job(ui.ctx(), &(at + 1).to_string(), format.clone());
        let mut muted = format;
        muted.color = t.color("terminal-muted");
        muted.coords = Default::default();
        muted.coords.push("wght", 400.0);
        let rest = tabular_job(ui.ctx(), &format!(" / {total}"), muted);
        for section in rest.sections {
            let text = &rest.text[section.byte_range.start.0..section.byte_range.end.0];
            job.append(text, section.leading_space, section.format);
        }
        job.wrap.max_width = f32::INFINITY;
        let count = ui.fonts_mut(|f| f.layout_job(job));
        let between = if width >= X4 { 12.0 } else { 8.0 } * scale;
        let shown_title = title.as_ref().filter(|_| width >= LG).map(|title| {
            Words::scale(&t, look.title, self.tone.ink(&t, "chapter-badge"))
                .weight(t.weight(Weight::Semibold))
                .tracking(t.text("eyebrow").tracking)
                .upper()
                .one_row()
                .lay(ui, title, scale, (inner - count.size().x - between).max(1.0))
        });
        let line_width = count.size().x + shown_title.as_ref().map_or(0.0, |title| between + title.size().x);
        let line_height = count.size().y.max(shown_title.as_ref().map_or(0.0, |g| g.size().y));
        // the segments: one per chapter, narrowing together where the badge is narrower, never under 2
        let segment_gap = if width >= LG { 4.0 } else { 2.0 } * scale;
        let gaps = segment_gap * total.saturating_sub(1) as f32;
        let wanted = look.segment.0 * scale;
        let room = inner.max(line_width);
        let segment = if total == 0 {
            0.0
        } else {
            wanted.min(((room - gaps) / total as f32).max(2.0 * scale))
        };
        let segments_width = segment * total as f32 + gaps;
        let content = vec2(
            line_width.max(segments_width),
            line_height + look.gap * scale + look.segment.1 * scale,
        );
        let size = content + vec2(2.0 * look.pad.0, 2.0 * look.pad.1) * scale;
        let card = Rect::from_min_size(
            pos2(picture.right() - inset * scale - size.x, picture.top() + inset * scale),
            size,
        );
        let painter = ui.painter_at(picture);
        let radius = radius_at(&t, "surface", scale);
        let container = format!("chapter-badge.{}.rest.container", self.tone.key());
        painter.add(t.shadow("elevation-pop").as_shape(card, radius));
        painter.rect_filled(card, radius, ink(&t, &container, Piece::Ground, "terminal"));
        let left = card.left() + look.pad.0 * scale;
        let top = card.top() + look.pad.1 * scale;
        // on one baseline: the count and the title, each laid at its own size
        let baseline = |galley: &egui::Galley| {
            galley
                .rows
                .first()
                .and_then(|row| row.glyphs.first().map(|glyph| row.pos.y + glyph.pos.y))
                .unwrap_or(0.0)
        };
        let base = baseline(&count).max(shown_title.as_ref().map_or(0.0, |g| baseline(g)));
        let count_width = count.size().x;
        painter.galley(
            pos2(left, top + base - baseline(&count)),
            count.clone(),
            Color32::PLACEHOLDER,
        );
        if let Some(galley) = shown_title {
            let y = top + base - baseline(&galley);
            painter.galley(pos2(left + count_width + between, y), galley, Color32::PLACEHOLDER);
        }
        let mark = self.tone.mark(&t, "chapter-badge");
        let later = ink(&t, "chapter-badge.base.rest.segments", Piece::Ground, "terminal-muted");
        let played = t.color("terminal-foreground");
        let segment_radius = radius_at(&t, "mini", scale);
        let y = top + line_height + look.gap * scale;
        for (place, state) in chapter_segments(at, total).into_iter().enumerate() {
            let x = left + place as f32 * (segment + segment_gap);
            let rect = Rect::from_min_size(pos2(x, y), vec2(segment, look.segment.1 * scale));
            let color = match state {
                ChapterSegment::Past => played,
                ChapterSegment::Current => mark,
                ChapterSegment::Later => later,
            };
            painter.rect_filled(rect, segment_radius, color);
        }
        let said = words.say(at + 1, total, title.as_deref());
        let response = ui.interact(card, ui.scope_id().with(self.id), egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        Some(response)
    }
}
