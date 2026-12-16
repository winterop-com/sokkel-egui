//! The key to a threshold scale, as sokkel-ui's `ThresholdLegend`: the same scale that colors a
//! stat tile, a gauge or a time series' threshold lines, written out band by band.

use egui::{Color32, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use super::stat_panel::{Threshold, format_value};
use crate::{TextRole, Tokens, Weight, tokens};

/// The words a threshold legend writes, as the web's `ThresholdWords`: `{value}`, `{from}` and
/// `{to}` are filled by the legend. English by default.
#[derive(Clone, Debug)]
pub struct ThresholdWords {
    /// The first band's range; `{value}` is where the second band starts.
    pub below: String,
    /// A middle band's range.
    pub range: String,
    /// The last band's range.
    pub at_least: String,
    pub no_data: String,
}

impl Default for ThresholdWords {
    fn default() -> Self {
        Self {
            below: "Below {value}".into(),
            range: "{from} to {to}".into(),
            at_least: "{value} and up".into(),
            no_data: "No data".into(),
        }
    }
}

impl ThresholdWords {
    /// The words from the catalog installed on `ctx` (`thresholdLegend.*`), English where it lacks
    /// one; a catalog quotes the braces the legend fills (`'{'value'}'`), read here as braces.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        let word = |id: &str, english: &str| catalog.word(id, english).replace("'{'", "{").replace("'}'", "}");
        Self {
            below: word("thresholdLegend.below", &english.below),
            range: word("thresholdLegend.range", &english.range),
            at_least: word("thresholdLegend.atLeast", &english.at_least),
            no_data: word("thresholdLegend.noData", &english.no_data),
        }
    }
}

/// Each band of a threshold scale written out, as the web's `thresholdBands`: its color token and
/// the range it covers, by `write` and `words`; a scale of one band covers no range.
pub fn threshold_bands(
    thresholds: &[Threshold],
    write: impl Fn(f64) -> String,
    words: &ThresholdWords,
) -> Vec<(&'static str, String)> {
    thresholds
        .iter()
        .enumerate()
        .map(|(index, step)| {
            let next = thresholds.get(index + 1).and_then(|s| s.value);
            let from = if index == 0 { None } else { step.value };
            let range = if thresholds.len() == 1 {
                String::new()
            } else {
                match (from, next) {
                    (None, Some(next)) => crate::words::say(&words.below, &[("value", &write(next))]),
                    (Some(from), None) => crate::words::say(&words.at_least, &[("value", &write(from))]),
                    (from, next) => crate::words::say(
                        &words.range,
                        &[
                            ("from", &write(from.unwrap_or(0.0))),
                            ("to", &write(next.unwrap_or(0.0))),
                        ],
                    ),
                }
            };
            (step.color, range)
        })
        .collect()
}

/// How a threshold legend lays its bands out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThresholdLayout {
    /// Each band a swatch, its name and the range it covers, 16 apart across and 4 down.
    #[default]
    List,
    /// The bands end to end in one strip, the values where they meet written under the joins and
    /// the bands' names under them.
    Bar,
}

/// The key to a threshold scale, as sokkel-ui's `ThresholdLegend`, in `text.xs`: a title at the
/// medium weight over it, 4 apart; as a list, each band a swatch 12 square (rounded by
/// `radius-mini`, in its color with a 1 wide ring inside in the foreground at 15%), 6 to its name
/// and 6 to the range it covers in the muted ink, bands 16 apart across and 4 down; as a bar, the
/// bands in one strip 8 tall, 1 apart, rounded at its ends by `radius-mini`, the values where they
/// meet on a row 16 tall under the joins, and the names under it. `no_data` adds the swatch for a
/// missing value, hatched in `muted`, with its words in the muted ink.
#[must_use = "draw it with `show`"]
pub struct ThresholdLegend<'a> {
    thresholds: &'a [Threshold],
    labels: Vec<String>,
    title: Option<String>,
    layout: ThresholdLayout,
    unit: String,
    decimals: Option<usize>,
    format: Option<Box<dyn Fn(f64) -> String + 'a>>,
    no_data: Option<Option<String>>,
    words: Option<ThresholdWords>,
}

impl<'a> ThresholdLegend<'a> {
    pub fn new(thresholds: &'a [Threshold]) -> Self {
        Self {
            thresholds,
            labels: Vec::new(),
            title: None,
            layout: ThresholdLayout::List,
            unit: String::new(),
            decimals: None,
            format: None,
            no_data: None,
            words: None,
        }
    }

    /// A name per band, in order, such as Behind, Close and On target.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn layout(mut self, layout: ThresholdLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Written after each value.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// How a value is written, unit and all, in place of `decimals` and `unit`.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// The swatch for a missing value, with `words.no_data`.
    pub fn no_data(mut self, on: bool) -> Self {
        self.no_data = on.then_some(None);
        self
    }

    /// The swatch for a missing value, with these words.
    pub fn no_data_label(mut self, label: impl Into<String>) -> Self {
        self.no_data = Some(Some(label.into()));
        self
    }

    pub fn words(mut self, words: ThresholdWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> egui::Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ThresholdWords::from_catalog(ui.ctx()));
        let write = |value: f64| match &self.format {
            Some(format) => format(value),
            None => format!("{}{}", format_value(value, self.decimals), self.unit),
        };
        let bands = threshold_bands(self.thresholds, write, &words);
        let missing = self
            .no_data
            .clone()
            .map(|label| label.unwrap_or_else(|| words.no_data.clone()));
        let muted = t.color("muted-foreground");
        let ink = t.color("foreground");
        // the words for a missing value in the no-data paint's ink
        let missing_ink = t
            .paint("time-series-panel.base.noData.thresholdLegend")
            .and_then(|p| p.ink)
            .unwrap_or(muted);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if let Some(title) = &self.title {
                ui.label(
                    TextRole::Help
                        .rich(&t, title)
                        .size(t.text("xs").size)
                        .line_height(Some(t.text("xs").line_height))
                        .variation("wght", t.weight(Weight::Medium))
                        .color(ink),
                );
            }
            match self.layout {
                ThresholdLayout::List => {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(16.0, 4.0);
                        for (index, (color, range)) in bands.iter().enumerate() {
                            let label = self.labels.get(index);
                            band(
                                ui,
                                &t,
                                Some(t.color(color)),
                                label.map(String::as_str),
                                range,
                                ink,
                                muted,
                            );
                        }
                        if let Some(missing) = &missing {
                            band(ui, &t, None, Some(missing), "", missing_ink, muted);
                        }
                    });
                }
                ThresholdLayout::Bar => {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let width = ui.available_width()
                            - missing
                                .as_ref()
                                .map_or(0.0, |m| 12.0 + 6.0 + xs_width(ui, &t, m) + 12.0);
                        strip(ui, &t, &bands, self.thresholds, &self.labels, width.max(0.0), &write);
                        if let Some(missing) = &missing {
                            band(ui, &t, None, Some(missing), "", missing_ink, muted);
                        }
                    });
                }
            }
        })
        .response
    }
}

/// `text` in `text.xs`, laid out on one line.
fn xs_galley(ui: &Ui, t: &Tokens, text: &str) -> std::sync::Arc<egui::Galley> {
    let spec = t.text("xs");
    let rich = egui::RichText::new(text)
        .font(egui::FontId::proportional(spec.size))
        .line_height(Some(spec.line_height))
        .variation("wght", spec.weight);
    egui::WidgetText::from(rich).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::FontId::proportional(spec.size),
    )
}

/// `text` in `text.xs` with its figures at one width.
fn xs_figures(ui: &Ui, t: &Tokens, text: &str, color: Color32) -> std::sync::Arc<egui::Galley> {
    let spec = t.text("xs");
    let mut format = egui::TextFormat::simple(egui::FontId::proportional(spec.size), color);
    format.line_height = Some(spec.line_height);
    ui.painter().layout_job(crate::tabular_job(ui.ctx(), text, format))
}

fn xs_width(ui: &Ui, t: &Tokens, text: &str) -> f32 {
    xs_galley(ui, t, text).size().x
}

/// A band's swatch, 12 square and rounded by `radius-mini`, in its color with a 1 wide ring inside
/// in the foreground at 15%; none for a missing value, hatched in `muted` at 135 degrees.
fn swatch(ui: &Ui, t: &Tokens, rect: Rect, color: Option<Color32>) {
    let painter = ui.painter();
    let radius = t.radius("mini");
    match color {
        Some(color) => {
            painter.rect_filled(rect, radius, color);
        }
        None => {
            // stripes 2 of muted and 2 clear, running down to the left
            let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            let muted = t.color("muted");
            let mut at = rect.left() - rect.height();
            while at < rect.right() + rect.height() {
                clipped.line_segment(
                    [pos2(at, rect.top()), pos2(at + rect.height(), rect.bottom())],
                    Stroke::new(2.0 * std::f32::consts::FRAC_1_SQRT_2, muted),
                );
                at += 4.0 * std::f32::consts::SQRT_2;
            }
        }
    }
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, t.color_at("foreground", 0.15)),
        StrokeKind::Inside,
    );
}

/// One band of the list: its swatch, its name and its range, 6 apart.
fn band(
    ui: &mut Ui,
    t: &Tokens,
    color: Option<Color32>,
    label: Option<&str>,
    range: &str,
    ink: Color32,
    muted: Color32,
) {
    let line = t.text("xs").line_height;
    let name = label.map(|l| xs_galley(ui, t, l));
    let span = (!range.is_empty()).then(|| xs_figures(ui, t, range, muted));
    let wide = 12.0 + name.as_ref().map_or(0.0, |g| 6.0 + g.size().x) + span.as_ref().map_or(0.0, |g| 6.0 + g.size().x);
    let (rect, _) = ui.allocate_exact_size(vec2(wide, line), Sense::hover());
    let middle = rect.center().y;
    swatch(
        ui,
        t,
        Rect::from_min_size(pos2(rect.left(), middle - 6.0), vec2(12.0, 12.0)),
        color,
    );
    let mut x = rect.left() + 12.0;
    if let Some(name) = name {
        x += 6.0;
        let width = name.size().x;
        ui.painter().galley(pos2(x, middle - name.size().y / 2.0), name, ink);
        x += width;
    }
    if let Some(span) = span {
        x += 6.0;
        ui.painter().galley(pos2(x, middle - span.size().y / 2.0), span, muted);
    }
}

/// The bands end to end in one strip 8 tall, 1 apart, rounded at its ends; the values where they
/// meet on a row 16 tall under the joins; the names (or ranges) under that, each centered under
/// its band and cut short to it.
fn strip(
    ui: &mut Ui,
    t: &Tokens,
    bands: &[(&'static str, String)],
    thresholds: &[Threshold],
    labels: &[String],
    width: f32,
    write: &dyn Fn(f64) -> String,
) {
    let line = t.text("xs").line_height;
    let tall = 8.0 + 2.0 + 16.0 + if labels.is_empty() { 0.0 } else { 2.0 + line };
    let (rect, _) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
    let count = bands.len().max(1);
    let each = (rect.width() - (count - 1) as f32) / count as f32;
    let painter = ui.painter();
    let radius = t.radius("mini");
    let muted = t.color("muted-foreground");
    for (index, (color, _)) in bands.iter().enumerate() {
        let left = rect.left() + index as f32 * (each + 1.0);
        let piece = Rect::from_min_size(pos2(left, rect.top()), vec2(each, 8.0));
        let corner = egui::CornerRadius {
            nw: if index == 0 { radius.nw } else { 0 },
            sw: if index == 0 { radius.sw } else { 0 },
            ne: if index + 1 == count { radius.ne } else { 0 },
            se: if index + 1 == count { radius.se } else { 0 },
        };
        painter.rect_filled(piece, corner, t.color(color));
    }
    for (index, step) in thresholds.iter().enumerate().skip(1) {
        let Some(value) = step.value else { continue };
        let x = rect.left() + rect.width() * index as f32 / count as f32;
        let galley = xs_figures(ui, t, &write(value), muted);
        painter.galley(
            pos2(
                x - galley.size().x / 2.0,
                rect.top() + 10.0 + (16.0 - galley.size().y) / 2.0,
            ),
            galley,
            muted,
        );
    }
    if !labels.is_empty() {
        let top = rect.top() + 8.0 + 2.0 + 16.0 + 2.0;
        for (index, (_, range)) in bands.iter().enumerate() {
            let text = labels.get(index).unwrap_or(range);
            let left = rect.left() + index as f32 * (each + 1.0);
            let place = Rect::from_min_size(pos2(left, top), vec2(each, line));
            let mut job = egui::text::LayoutJob::simple_singleline(
                text.clone(),
                egui::FontId::proportional(t.text("xs").size),
                t.color("foreground"),
            );
            job.wrap = egui::text::TextWrapping::truncate_at_width(each);
            let galley = painter.layout_job(job);
            painter.add(Shape::galley(
                place.center() - galley.size() / 2.0,
                galley,
                t.color("foreground"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_band_says_the_range_it_covers() {
        let scale = [
            Threshold::base("critical"),
            Threshold::from(90.0, "warning"),
            Threshold::from(95.0, "good"),
        ];
        let words = ThresholdWords::default();
        let bands = threshold_bands(&scale, |v| format!("{v}%"), &words);
        assert_eq!(
            bands,
            [
                ("critical", "Below 90%".to_owned()),
                ("warning", "90% to 95%".to_owned()),
                ("good", "95% and up".to_owned()),
            ]
        );
        assert_eq!(threshold_bands(&scale[..1], |v| v.to_string(), &words)[0].1, "");
    }

    #[test]
    fn a_catalogs_quoted_braces_are_the_ones_the_legend_fills() {
        let ctx = egui::Context::default();
        crate::Catalog::from_json(r#"{"thresholdLegend.below": "Under '{'value'}'"}"#)
            .expect("a catalog")
            .install(&ctx);
        let words = ThresholdWords::from_catalog(&ctx);
        assert_eq!(words.below, "Under {value}");
        assert_eq!(words.at_least, "{value} and up");
    }
}
