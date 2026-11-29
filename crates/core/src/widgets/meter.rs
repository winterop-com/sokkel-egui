//! How much of something there is on a known scale, after sokkel-ui's `Meter`: a disk filled, a
//! quota used, a battery left, with a tone once it has bounds. For work under way, [`Progress`](crate::Progress).

use egui::{CornerRadius, Rect, Response, Sense, TextWrapMode, Ui, Widget, WidgetText, pos2, vec2};

use super::download_button::format_percent;
use crate::{TextRole, Weight, tokens};

/// Which end of a meter's scale is the good one, as the web's `optimum`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeterOptimum {
    /// The low end, for what fills up (a disk, a quota): a fuller bar reads worse.
    #[default]
    Low,
    /// The high end, for what should stay full (a battery).
    High,
}

/// How a meter's value stands against its bounds, as the web's `MeterTone`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterTone {
    /// No bounds.
    None,
    Good,
    Warning,
    Critical,
}

/// The tone `value` takes between `low` and `high`, the good end set by `optimum`, as the web's
/// `meterTone`: good up to the good bound, the warning tone up to the bad one, critical past it.
pub fn meter_tone(value: f32, low: Option<f32>, high: Option<f32>, optimum: MeterOptimum) -> MeterTone {
    if low.is_none() && high.is_none() {
        return MeterTone::None;
    }
    let (low, high) = (low.or(high).unwrap_or(0.0), high.or(low).unwrap_or(0.0));
    match optimum {
        MeterOptimum::Low if value <= low => MeterTone::Good,
        MeterOptimum::Low if value <= high => MeterTone::Warning,
        MeterOptimum::Low => MeterTone::Critical,
        MeterOptimum::High if value >= high => MeterTone::Good,
        MeterOptimum::High if value >= low => MeterTone::Warning,
        MeterOptimum::High => MeterTone::Critical,
    }
}

/// A meter, as sokkel-ui's `Meter` with its `MeterLabel` and `MeterValue`: the label (`text.action`)
/// and the value at the line's end on the first line, 12 apart, and under them, 6 down, the track
/// (6 tall, round, on `muted`) filled to the value over the scale. Without bounds the fill is
/// `primary`; with `low` and `high` it is `good`, `warning` or `critical`, and the value (`text.sm`,
/// tabular, in `muted-foreground`) turns `warning-ink`, or `critical-ink` at 450. The value is said
/// as a whole percent of the scale unless the app writes it.
#[must_use = "add it with `ui.add(...)`"]
pub struct Meter {
    value: f32,
    min: f32,
    max: f32,
    low: Option<f32>,
    high: Option<f32>,
    optimum: MeterOptimum,
    label: Option<String>,
    said: Option<String>,
    show_value: bool,
}

impl Meter {
    /// `value` on a scale from 0 to 100, as the web's defaults.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            low: None,
            high: None,
            optimum: MeterOptimum::Low,
            label: None,
            said: None,
            show_value: true,
        }
    }

    /// The scale's start and end, as the web's `min` and `max`.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Where the scale stops being good.
    pub fn low(mut self, low: f32) -> Self {
        self.low = Some(low);
        self
    }

    /// Where the scale turns critical.
    pub fn high(mut self, high: f32) -> Self {
        self.high = Some(high);
        self
    }

    /// Which end is good; the low end by default.
    pub fn optimum(mut self, optimum: MeterOptimum) -> Self {
        self.optimum = optimum;
        self
    }

    /// What is measured, at the line's start.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The value written by the app ("41 of 64 GB"), as the web's `format`, in place of the share.
    pub fn value_text(mut self, said: impl Into<String>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// No value at the line's end.
    pub fn no_value(mut self) -> Self {
        self.show_value = false;
        self
    }

    /// The share of the scale the value fills, from 0 to 1.
    fn share(&self) -> f32 {
        if self.value.is_finite() && self.max > self.min {
            ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

impl Widget for Meter {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let width = ui.available_width();
        let tone = meter_tone(self.value, self.low, self.high, self.optimum);
        let share = self.share();
        let said = self.said.clone().unwrap_or_else(|| format_percent(share));
        let (value_ink, value_weight) = match tone {
            MeterTone::Critical => (t.color("critical-ink"), t.weight(Weight::Medium)),
            MeterTone::Warning => (t.color("warning-ink"), t.text("sm").weight),
            _ => (t.color("muted-foreground"), t.text("sm").weight),
        };
        let value = self.show_value.then(|| {
            let sm = t.text("sm");
            let mut format = egui::TextFormat {
                font_id: TextRole::Body.font(&t),
                color: value_ink,
                line_height: Some(sm.line_height),
                ..Default::default()
            };
            format.coords.push("wght", value_weight);
            // the job is made before the fonts are taken, as making it reads them too
            let job = crate::tabular_job(ui.ctx(), &said, format);
            ui.fonts_mut(|f| f.layout_job(job))
        });
        let room = width - value.as_ref().map_or(0.0, |one| one.size().x + 12.0);
        let label = self.label.as_ref().map(|label| {
            WidgetText::from(TextRole::Action.rich(&t, label)).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                room.max(1.0),
                TextRole::Action.font(&t),
            )
        });
        let line = [
            label.as_ref().map(|one| one.size().y),
            value.as_ref().map(|one| one.size().y),
        ]
        .into_iter()
        .flatten()
        .fold(0.0, f32::max);
        let gap = if line > 0.0 { 6.0 } else { 0.0 };
        let track = 6.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, line + gap + track), Sense::hover());
        let painter = ui.painter();
        if let Some(label) = label {
            let y = rect.top() + (line - label.size().y) / 2.0;
            painter.galley(pos2(rect.left(), y), label, t.color("foreground"));
        }
        if let Some(value) = value {
            let y = rect.top() + (line - value.size().y) / 2.0;
            painter.galley(pos2(rect.right() - value.size().x, y), value, value_ink);
        }
        let bar = Rect::from_min_size(pos2(rect.left(), rect.bottom() - track), vec2(width, track));
        let round = CornerRadius::same((track / 2.0) as u8);
        painter.rect_filled(bar, round, t.color("muted"));
        if share > 0.0 {
            let fill = match tone {
                MeterTone::None => "primary",
                MeterTone::Good => "good",
                MeterTone::Warning => "warning",
                MeterTone::Critical => "critical",
            };
            let filled = Rect::from_min_size(bar.min, vec2(width * share, track));
            painter.rect_filled(filled, round, t.color(fill));
        }
        let name = self.label.clone().unwrap_or_default();
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Meter, true, &name);
            info.value = Some(f64::from(self.value));
            info.current_text_value = Some(said.clone());
            info
        });
        response
    }
}
