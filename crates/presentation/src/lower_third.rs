//! A title over a picture, after sokkel-ui's `LowerThird`: a card at the picture's lower start
//! corner naming who or what is on screen.

use egui::{Color32, Id, Rect, Ui, pos2, vec2};
use sokkel_egui::{Weight, tokens};

use crate::kicker::{VideoOverlaySize, VideoOverlayTone};
use crate::stage::{Piece, SlideView, Words, eased, ink, radius_at, reveal_time};

/// A container's widths, in CSS pixels, where the overlays step up: Tailwind's `@md` to `@7xl`.
pub(crate) const MD: f32 = 448.0;
pub(crate) const LG: f32 = 512.0;
pub(crate) const XL: f32 = 576.0;
pub(crate) const X3: f32 = 768.0;
pub(crate) const X4: f32 = 896.0;
pub(crate) const X6: f32 = 1152.0;
pub(crate) const X7: f32 = 1280.0;

/// How far an overlay stands in from the picture's edges: 8, 12 from `lg`, 24 from `4xl`.
pub(crate) fn overlay_inset(width: f32) -> f32 {
    if width >= X4 {
        24.0
    } else if width >= LG {
        12.0
    } else {
        8.0
    }
}

/// Whether `seconds` falls in the span from `from` up to, not into, `to`; an end left open runs on.
pub fn in_span(seconds: f64, from: Option<f64>, to: Option<f64>) -> bool {
    seconds >= from.unwrap_or(0.0) && to.is_none_or(|to| seconds < to)
}

/// A lower third's type and padding for its size on a picture `width` wide: the kicker's and the
/// headline's steps of the type scale, the padding across and down, and the gap between them.
fn look(size: VideoOverlaySize, width: f32) -> (&'static str, &'static str, f32, f32, f32) {
    match size {
        VideoOverlaySize::Sm => {
            let kicker = if width >= X6 {
                "sm"
            } else if width >= X3 {
                "xs"
            } else {
                "2xs"
            };
            let headline = if width >= X6 {
                "page"
            } else if width >= X3 {
                "base"
            } else if width >= LG {
                "sm"
            } else {
                "xs"
            };
            let (x, y) = if width >= X3 {
                (12.0, 8.0)
            } else if width >= LG {
                (10.0, 6.0)
            } else {
                (8.0, 4.0)
            };
            (kicker, headline, x, y, 0.0)
        }
        VideoOverlaySize::Md => {
            let kicker = if width >= X4 {
                "sm"
            } else if width >= LG {
                "xs"
            } else {
                "2xs"
            };
            let headline = if width >= X7 {
                "display"
            } else if width >= X4 {
                "stat"
            } else if width >= XL {
                "page"
            } else if width >= MD {
                "base"
            } else {
                "sm"
            };
            let (x, y) = if width >= X4 {
                (20.0, 12.0)
            } else if width >= LG {
                (16.0, 8.0)
            } else {
                (10.0, 4.0)
            };
            (kicker, headline, x, y, 2.0)
        }
        VideoOverlaySize::Lg => {
            let kicker = if width >= X4 {
                "base"
            } else if width >= LG {
                "sm"
            } else {
                "xs"
            };
            let headline = if width >= X4 {
                "display"
            } else if width >= LG {
                "stat"
            } else {
                "base"
            };
            let (x, y) = if width >= X4 {
                (24.0, 16.0)
            } else if width >= LG {
                (20.0, 12.0)
            } else {
                (12.0, 6.0)
            };
            (kicker, headline, x, y, 4.0)
        }
    }
}

/// What a lower third answers with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LowerThirdResponse {
    /// Whether it shows.
    pub open: bool,
    /// It came (true) or went (false) on this frame as the position entered or left its span, when
    /// the app does not hold it open: told once each time, as the web's `onOpenChange`.
    pub changed: Option<bool>,
}

/// A title over a picture, as a documentary names who or what is on screen, after sokkel-ui's
/// `LowerThird`: a card at the picture's lower start corner, a solid bar in the tone down its
/// start edge, a small kicker letter-spaced in capitals in the tone's ink and a large bold headline
/// under it, on the terminal ground at 80%. Each size steps up the type scale as the picture grows.
/// It shows while the app holds it open, or while the position the app gives is within its span,
/// sliding in 16 from its start edge and fading over `motion-base` (at once under reduced motion),
/// and keeps above what the app holds at the picture's foot (`held`): the controls while they
/// show, two lines of captions while they are on.
#[must_use = "show it with `.show(ui, picture, scale)`"]
pub struct LowerThird {
    id: Id,
    headline: String,
    kicker: Option<String>,
    tone: VideoOverlayTone,
    size: VideoOverlaySize,
    open: Option<bool>,
    span: Option<(Option<f64>, Option<f64>, f64)>,
    held: Option<f32>,
}

impl LowerThird {
    pub fn new(headline: impl Into<String>) -> Self {
        Self {
            id: Id::unique("lower-third"),
            headline: headline.into(),
            kicker: None,
            tone: VideoOverlayTone::Primary,
            size: VideoOverlaySize::Md,
            open: None,
            span: None,
            held: None,
        }
    }

    /// What tells this lower third from another over the same picture.
    pub fn id_salt(mut self, salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Id::unique(salt);
        self
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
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

    /// Whether it shows, held by the app.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Shown while `position`, in seconds of what it is drawn over, is from `from` up to, not
    /// into, `to`; either end left open runs on.
    pub fn span(mut self, from: Option<f64>, to: Option<f64>, position: f64) -> Self {
        self.span = Some((from, to, position));
        self
    }

    /// What the app holds at the picture's foot, in the picture's own pixels (on a stage, the
    /// canvas's), which the card keeps above.
    pub fn held(mut self, held: f32) -> Self {
        self.held = Some(held);
        self
    }

    /// The lower third on a slide: over the stage's canvas, above what the stage holds at its foot.
    pub fn show_on(self, ui: &mut Ui, view: &SlideView) -> LowerThirdResponse {
        let held = self.held.unwrap_or(view.held);
        self.held(held).show(ui, view.canvas.rect, view.canvas.scale)
    }

    /// The lower third over `picture`, drawn `scale` times its own size (1 over a video, the
    /// canvas's scale on a stage); its sizes step with the picture's width over the scale.
    pub fn show(self, ui: &mut Ui, picture: Rect, scale: f32) -> LowerThirdResponse {
        let t = tokens(ui.ctx());
        let id = ui.scope_id().with(self.id);
        let shown = self
            .open
            .unwrap_or_else(|| self.span.is_none_or(|(from, to, position)| in_span(position, from, to)));
        let told: Option<bool> = ui.data(|d| d.get_temp(id.with("told")));
        let changed = (self.open.is_none() && told.is_some_and(|told| told != shown)).then_some(shown);
        if told != Some(shown) {
            ui.data_mut(|d| d.insert_temp(id.with("told"), shown));
        }
        let response = LowerThirdResponse { open: shown, changed };
        let amount = eased(ui, id.with("shown"), shown, reveal_time(ui, &t));
        if amount <= 0.0 || scale <= 0.0 {
            return response;
        }
        let width = picture.width() / scale;
        let (kicker_step, headline_step, pad_x, pad_y, gap) = look(self.size, width);
        let inset = overlay_inset(width);
        let bar = if width >= X4 { 6.0 } else { 4.0 };
        let most = if width >= LG {
            (width * 0.75).min(width - 2.0 * inset)
        } else {
            width - 2.0 * inset
        };
        let inner = ((most - bar - 2.0 * pad_x) * scale).max(1.0);
        let kicker = self.kicker.as_ref().map(|kicker| {
            Words::scale(&t, kicker_step, self.tone.ink(&t, "lower-third"))
                .weight(t.weight(Weight::Semibold))
                .tracking(t.text("eyebrow").tracking)
                .upper()
                .lay(ui, kicker, scale, inner)
        });
        let headline = Words::scale(
            &t,
            headline_step,
            ink(&t, "lower-third.base.rest.headline", Piece::Ink, "terminal-foreground"),
        )
        .weight(t.weight(Weight::Bold))
        .balance()
        .lay(ui, &self.headline, scale, inner);
        let words_width = kicker.as_ref().map_or(0.0, |k| k.size().x).max(headline.size().x);
        let words_height = kicker.as_ref().map_or(0.0, |k| k.size().y + gap * scale) + headline.size().y;
        let size = vec2(
            (bar + 2.0 * pad_x) * scale + words_width,
            2.0 * pad_y * scale + words_height,
        );
        let held = self.held.unwrap_or(0.0);
        let slide = 16.0 * (1.0 - amount);
        let card = Rect::from_min_size(
            pos2(
                picture.left() + (inset - slide) * scale,
                picture.bottom() - (held + inset) * scale - size.y,
            ),
            size,
        );
        let mut painter = ui.painter_at(picture);
        painter.multiply_opacity(amount);
        let radius = radius_at(&t, "surface", scale);
        let container = format!("lower-third.{}.rest.container", self.tone.key());
        painter.add(t.shadow("elevation-pop").as_shape(card, radius));
        painter.rect_filled(card, radius, ink(&t, &container, Piece::Ground, "terminal"));
        let mark = self.tone.mark(&t, "lower-third");
        painter.rect_filled(
            Rect::from_min_size(card.min, vec2(bar * scale, card.height())),
            egui::CornerRadius {
                nw: radius.nw,
                sw: radius.sw,
                ne: 0,
                se: 0,
            },
            mark,
        );
        let left = card.left() + (bar + pad_x) * scale;
        let mut y = card.top() + pad_y * scale;
        let mut said = String::new();
        if let (Some(galley), Some(words)) = (kicker, &self.kicker) {
            let height = galley.size().y;
            painter.galley(pos2(left, y), galley, Color32::PLACEHOLDER);
            y += height + gap * scale;
            said.push_str(words);
            said.push_str(". ");
        }
        painter.galley(pos2(left, y), headline, Color32::PLACEHOLDER);
        said.push_str(&self.headline);
        if shown {
            let response = ui.interact(card, id.with("card"), egui::Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        }
        response
    }
}
