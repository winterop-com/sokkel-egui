//! The latest alerts in one strip, one at a time, after sokkel-ui's `AlertTicker`.

use egui::{
    Color32, Id, Rect, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, WidgetText, pos2, vec2,
};

use crate::{Icon, Tokens, tokens};

/// How loud an alert is: something broke, something to watch, something recovered, news, or
/// background.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertTone {
    Critical,
    Warning,
    Good,
    #[default]
    Info,
    Quiet,
}

impl AlertTone {
    /// The tone's state in the contract's paints (`alert-ticker.base.<key>.dot`): info is `rest`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::Warning => "warning",
            Self::Good => "good",
            Self::Info => "rest",
            Self::Quiet => "quiet",
        }
    }
}

/// One alert of a ticker.
#[derive(Clone, Debug)]
pub struct AlertTickerItem {
    pub id: String,
    /// What happened, on one line; cut with an ellipsis where the strip is too narrow.
    pub text: String,
    /// `Info` by default.
    pub tone: AlertTone,
    /// When it happened, drawn quietly after the text: `14:28`.
    pub when: Option<String>,
    /// Drawn after the dot, before the text, 16 across.
    pub icon: Option<Icon>,
}

impl AlertTickerItem {
    pub fn new(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            tone: AlertTone::Info,
            when: None,
            icon: None,
        }
    }

    pub fn tone(mut self, tone: AlertTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn when(mut self, when: impl Into<String>) -> Self {
        self.when = Some(when.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// The words an alert ticker says, each with an English default; `{index}` and `{count}` are
/// filled in.
#[derive(Clone, Debug)]
pub struct AlertTickerWords {
    /// Said where there are no alerts.
    pub empty: String,
    /// Which alert is shown, at the strip's end: its place, counted from one, and how many there are.
    pub position: String,
}

impl Default for AlertTickerWords {
    fn default() -> Self {
        Self {
            empty: "No alerts".into(),
            position: "{index} of {count}".into(),
        }
    }
}

/// The item a ticker of `count` items shows at an index: the index itself, the last item when it
/// is past the end, none when there are no items.
pub fn alert_ticker_shown(index: usize, count: usize) -> Option<usize> {
    (count > 0).then(|| index.min(count - 1))
}

/// The item after the one shown, the first again after the last.
pub fn alert_ticker_next(index: usize, count: usize) -> Option<usize> {
    alert_ticker_shown(index, count).map(|shown| (shown + 1) % count)
}

/// What a ticker did in a frame.
pub struct AlertTickerResponse {
    /// The whole strip.
    pub response: Response,
    /// The alert shown, counted from zero; none with no alerts.
    pub shown: Option<usize>,
    /// The next alert's index when the ticker moved on this frame, as the web's `onIndexChange`.
    pub moved: Option<usize>,
    /// The shown alert's id when it was pressed (with `selectable`), as the web's `onSelect`.
    pub selected: Option<String>,
}

/// What a ticker keeps between frames.
#[derive(Clone, Debug)]
struct Kept {
    /// The alert it shows on its own, when the app holds no index.
    own: usize,
    /// When the alert shown began its interval, in egui's seconds.
    since: f64,
    /// The alert drawn last frame, once a frame has drawn one: `None` before the first frame.
    last: Option<Option<String>>,
    /// When the alert shown began to slide in.
    moved_at: Option<f64>,
}

/// The latest alerts in one strip, one row tall, one at a time, after sokkel-ui's `AlertTicker`: a
/// dot in the alert's tone (breathing with the live pulse for a critical one, hollow for a quiet
/// one), its icon, its words cut with an ellipsis, when it happened, and its place among the
/// alerts at the end. It moves to the next alert every `interval`, the new one sliding in from 8
/// below and fading in over `motion-base` eased by `motion-ease`, and starts over after the last.
/// With motion off, or left to a system that asks for less, it still moves on every interval, the
/// new alert swapped in place without the slide. It holds still only while `paused`, while the pointer is over it or focus is in it, with
/// one alert or none, and with an interval of 0 or less.
///
/// The strip is 40 tall on `card` with a `border-strong` edge, rounded by `radius-surface`, padded
/// 12 at its sides, its pieces 12 apart. A screen reader meets it as a region named by `label`.
/// With `selectable` the alert shown is a button as tall as the strip: Tab reaches it, Enter and
/// Space press it, and the response says its id.
pub struct AlertTicker<'a> {
    id: Id,
    label: String,
    items: &'a [AlertTickerItem],
    interval: f32,
    paused: bool,
    index: Option<&'a mut usize>,
    default_index: usize,
    selectable: bool,
    words: AlertTickerWords,
}

impl<'a> AlertTicker<'a> {
    /// A ticker keyed by `id` over `items`, the latest first, named `label` for a screen reader.
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, items: &'a [AlertTickerItem]) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            items,
            interval: 5000.0,
            paused: false,
            index: None,
            default_index: 0,
            selectable: false,
            words: AlertTickerWords::default(),
        }
    }

    /// How long each alert is shown, in milliseconds; 5000 by default, 0 or less never moves.
    pub fn interval(mut self, ms: f32) -> Self {
        self.interval = ms;
        self
    }

    /// Holds the alert shown, as a wall that is being read wants.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// The alert shown, held by the app, counted from zero: the ticker writes the next index into
    /// it each time it moves on.
    pub fn index(mut self, index: &'a mut usize) -> Self {
        self.index = Some(index);
        self
    }

    /// The alert shown first, counted from zero, when the app holds no index.
    pub fn default_index(mut self, index: usize) -> Self {
        self.default_index = index;
        self
    }

    /// Makes the alert shown a button; the response's `selected` says its id once pressed.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn words(mut self, words: AlertTickerWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> AlertTickerResponse {
        let t = tokens(ui.ctx());
        let now = ui.input(|i| i.time);
        let still_motion = super::sign_in_art::still(ui);
        let count = self.items.len();
        let mut kept = ui.data(|d| d.get_temp::<Kept>(self.id)).unwrap_or(Kept {
            own: self.default_index,
            since: now,
            last: None,
            moved_at: None,
        });
        let index = self.index.as_deref().copied().unwrap_or(kept.own);
        let shown = alert_ticker_shown(index, count);
        let item = shown.map(|shown| &self.items[shown]);
        let id_now = item.map(|item| item.id.clone());
        match &kept.last {
            // the first alert shown stands still; each one after it slides in
            None => kept.since = now,
            Some(last) if *last != id_now => {
                kept.since = now;
                kept.moved_at = Some(now);
            }
            Some(_) => {}
        }
        kept.last = Some(id_now);

        let paint = |key: &str| t.paint(&format!("alert-ticker.base.{key}"));
        let container = paint("rest.container").unwrap_or_default();
        let ground = container.ground.unwrap_or_else(|| t.color("card"));
        let edge = container.edge.unwrap_or_else(|| t.color("border-strong"));
        let ink = container.ink.unwrap_or_else(|| t.color("card-foreground"));
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
        let hovered = ui.rect_contains_pointer(rect);
        let radius = t.radius("surface");
        let painter = ui.painter_at(rect);
        painter.rect(rect, radius, ground, Stroke::new(1.0, edge), StrokeKind::Inside);

        let mut selected = None;
        let mut focused = false;
        let mut region = ui.new_child(UiBuilder::new().id_salt(self.id).max_rect(rect));
        ui.ctx().accesskit_node_builder(region.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::Region);
            node.set_label(self.label.clone());
            node.set_bounds(egui::accesskit::Rect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });
        {
            let ui = &mut region;
            let inner = rect.shrink2(vec2(12.0, 1.0));
            let mut end = inner.right();
            // the position at the strip's end, then when it happened, each never cut
            if let (Some(shown), true) = (shown, count > 1) {
                let said = self
                    .words
                    .position
                    .replace("{index}", &super::table::thousands(shown + 1))
                    .replace("{count}", &super::table::thousands(count));
                let ink = paint("rest.position")
                    .and_then(|p| p.ink)
                    .unwrap_or_else(|| t.color("faint"));
                end = trailing(ui, &t, &said, ink, end, inner) - 12.0;
            }
            if let Some(when) = item.and_then(|item| item.when.as_deref()) {
                let ink = paint("rest.when")
                    .and_then(|p| p.ink)
                    .unwrap_or_else(|| t.color("muted-foreground"));
                end = trailing(ui, &t, when, ink, end, inner) - 12.0;
            }
            let place = Rect::from_min_max(inner.min, pos2(end.max(inner.left()), inner.max.y));
            let sm = t.text("sm");
            let rich = |text: &str| {
                egui::RichText::new(text)
                    .size(sm.size)
                    .line_height(Some(sm.line_height))
                    .extra_letter_spacing(sm.tracking * sm.size)
                    .variation("wght", sm.weight)
            };
            match item {
                None => {
                    let ink = paint("rest.empty")
                        .and_then(|p| p.ink)
                        .unwrap_or_else(|| t.color("muted-foreground"));
                    let galley = WidgetText::from(rich(&self.words.empty)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        place.width().max(1.0),
                        egui::FontId::proportional(sm.size),
                    );
                    let at = pos2(place.left(), place.center().y - galley.size().y / 2.0);
                    let said = ui.interact(
                        Rect::from_min_size(at, galley.size()),
                        self.id.with("empty"),
                        Sense::hover(),
                    );
                    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.words.empty));
                    ui.painter().galley(at, galley, ink);
                }
                Some(item) => {
                    // the slide: up from 8 below, fading in from nothing
                    let seconds = if still_motion {
                        0.0
                    } else {
                        t.duration("motion-base").unwrap_or(200.0) as f64 / 1000.0
                    };
                    let progress = kept.moved_at.map_or(1.0, |at| {
                        if seconds > 0.0 {
                            ((now - at) / seconds).min(1.0)
                        } else {
                            1.0
                        }
                    }) as f32;
                    if progress < 1.0 {
                        ui.ctx().request_repaint();
                    } else {
                        kept.moved_at = None;
                    }
                    let [x1, y1, x2, y2] = t.easing("motion-ease").unwrap_or([0.0, 0.0, 0.2, 1.0]);
                    let eased = super::sign_in_art::css_ease(x1, y1, x2, y2, progress);
                    let lift = 8.0 * (1.0 - eased);
                    let fade = eased;

                    let hit = self.selectable.then(|| {
                        let hit = ui.interact(place, self.id.with("item"), Sense::click());
                        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &item.text));
                        hit
                    });
                    let item_hovered = hit.as_ref().is_some_and(Response::hovered);
                    let text_ink = if item_hovered {
                        paint("hover.item")
                            .and_then(|p| p.ink)
                            .unwrap_or_else(|| t.color("foreground"))
                    } else {
                        ink
                    };
                    let painter = ui.painter_at(rect.shrink(1.0));
                    let mid = place.center().y + lift;
                    let mut x = place.left();
                    // the dot, 8 across in the tone; quiet is hollow; critical breathes
                    let dot = paint(&format!("{}.dot", item.tone.key())).unwrap_or_default();
                    let center = pos2(x + 4.0, mid);
                    if item.tone == AlertTone::Quiet {
                        let edge = dot.edge.unwrap_or_else(|| t.color("faint"));
                        painter.rect_stroke(
                            Rect::from_center_size(center, vec2(8.0, 8.0)),
                            4.0,
                            Stroke::new(1.0, edge.gamma_multiply(fade)),
                            StrokeKind::Inside,
                        );
                    } else {
                        let mark = dot.mark.unwrap_or_else(|| t.color("info"));
                        let breath = if item.tone == AlertTone::Critical {
                            super::freshness::live_pulse(ui)
                        } else {
                            1.0
                        };
                        painter.circle_filled(center, 4.0, mark.gamma_multiply(fade * breath));
                    }
                    x += 8.0 + 8.0;
                    if let Some(icon) = item.icon {
                        crate::icons::paint(&painter, pos2(x + 8.0, mid), icon, 16.0, text_ink.gamma_multiply(fade));
                        x += 16.0 + 8.0;
                    }
                    let galley = WidgetText::from(rich(&item.text)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        (place.right() - x).max(1.0),
                        egui::FontId::proportional(sm.size),
                    );
                    if hit.is_none() {
                        let said = ui.interact(place, self.id.with("text"), Sense::hover());
                        said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &item.text));
                    }
                    painter.galley(
                        pos2(x, mid - galley.size().y / 2.0),
                        galley,
                        text_ink.gamma_multiply(fade),
                    );
                    if let Some(hit) = hit {
                        focused = hit.has_focus();
                        if focused {
                            let (color, width) = paint("focus.item")
                                .and_then(|p| p.ring)
                                .unwrap_or_else(|| (t.color("ring"), t.length("focus-ring-width")));
                            ui.painter().rect_stroke(
                                Rect::from_x_y_ranges(place.x_range(), rect.shrink(1.0).y_range()),
                                t.radius("chip"),
                                Stroke::new(width, color),
                                StrokeKind::Inside,
                            );
                        }
                        if hit.clicked() {
                            selected = Some(item.id.clone());
                        }
                    }
                }
            }
        }

        // the timer: a full interval from the moment the alert shows or the ticker stops holding
        let held = self.paused || hovered || focused || count < 2 || self.interval <= 0.0 || shown.is_none();
        let mut moved = None;
        if held {
            kept.since = now;
        } else {
            let interval = self.interval as f64 / 1000.0;
            let left = kept.since + interval - now;
            if left <= 0.0 {
                let next = alert_ticker_next(index, count);
                if let Some(next) = next {
                    kept.own = next;
                    if let Some(index) = self.index {
                        *index = next;
                    }
                    kept.since = now;
                    moved = Some(next);
                    ui.ctx().request_repaint();
                }
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        ui.data_mut(|d| d.insert_temp(self.id, kept));
        AlertTickerResponse {
            response,
            shown,
            moved,
            selected,
        }
    }
}

/// A small quiet text (`text.xs`, tabular figures) ending at `end`, centered in `inner`, never
/// cut; where it starts.
fn trailing(ui: &mut Ui, t: &Tokens, text: &str, ink: Color32, end: f32, inner: Rect) -> f32 {
    let xs = t.text("xs");
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(xs.size),
        color: ink,
        line_height: Some(xs.line_height),
        ..Default::default()
    };
    format.coords.push("wght", xs.weight);
    let job = crate::tabular_job(ui.ctx(), text, format);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let at = pos2(end - galley.size().x, inner.center().y - galley.size().y / 2.0);
    let said = ui.interact(
        Rect::from_min_size(at, galley.size()),
        ui.unique_id().with(("alert-ticker-trailing", text)),
        Sense::hover(),
    );
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    ui.painter().galley(at, galley, Color32::PLACEHOLDER);
    at.x
}
