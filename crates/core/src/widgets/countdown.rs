//! The time left before a deadline, after sokkel-ui's `Countdown`.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use egui::{Response, Sense, Shape, Stroke, Ui, pos2, vec2};

use crate::words::say;
use crate::{Catalog, Weight, tokens};

/// The words a countdown says.
#[derive(Clone, Debug)]
pub struct CountdownWords {
    /// The time left as a screen reader hears the bar's value; `{remaining}` the time
    /// (`countdown.left`).
    pub left: String,
    /// In place of the time once the end has passed (`countdown.ended`).
    pub ended: String,
}

impl Default for CountdownWords {
    fn default() -> Self {
        Self {
            left: "{remaining} left".into(),
            ended: "Time is up".into(),
        }
    }
}

impl CountdownWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            left: catalog.word("countdown.left", &english.left),
            ended: catalog.word("countdown.ended", &english.ended),
        }
    }
}

/// How a countdown is drawn, as the web's `shape`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CountdownShape {
    /// A line under the label and the time.
    #[default]
    Bar,
    /// A small ring before them.
    Ring,
}

/// Whole seconds as a clock writes a span, as the web's `countdownText`: `0:42`, `9:05`, `1:02:03`.
pub fn countdown_text(seconds: u64) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}")
    } else {
        format!("{minutes}:{rest:02}")
    }
}

/// Where a countdown stands at `now`, as the web's `countdownAt`: the whole seconds left, rounded
/// up, and the share of its span still left, 0 to 1. Moments in milliseconds.
pub fn countdown_at(start: f64, end: f64, now: f64) -> (u64, f32) {
    let left = (end - now).max(0.0);
    let span = end - start;
    let share = if span > 0.0 {
        (left / span).min(1.0)
    } else if left > 0.0 {
        1.0
    } else {
        0.0
    };
    ((left / 1000.0).ceil() as u64, share as f32)
}

/// The moment now, in milliseconds since the epoch, as a countdown keeping its own time reads it.
pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// What a countdown answers with.
pub struct CountdownResponse {
    pub response: Response,
    /// The time ran out on this frame, or had run out when it was first drawn: told once for each
    /// end, as the web's `onExpire`.
    pub expired: bool,
}

/// How often a countdown keeping its own time reads the clock, for a bar that empties smoothly.
const TICK: Duration = Duration::from_millis(250);

/// The time left before a deadline, after sokkel-ui's `Countdown`: a bar (or a small ring) that
/// empties by itself from `start` to `end`, and the time left as a clock writes it (whole seconds
/// rounded up) in tabular figures, in the critical tone for its last `critical` seconds (10 unless
/// given) and quiet once the time is up, when it says so and answers `expired` once. Moments are
/// milliseconds since the epoch. The app gives the two moments and keeps no clock of its own; the
/// countdown reads the time a few times a second until the end, or is drawn at `now` and moves only
/// as `now` does, as a story or a test holds it still.
#[must_use = "show it with `.show(ui)`"]
pub struct Countdown {
    id: egui::Id,
    start: f64,
    end: f64,
    now: Option<f64>,
    critical: u64,
    label: Option<String>,
    shape: CountdownShape,
    words: Option<CountdownWords>,
}

impl Countdown {
    pub fn new(id: impl egui::AsIdSalt, start: f64, end: f64) -> Self {
        Self {
            id: egui::Id::unique(id),
            start,
            end,
            now: None,
            critical: 10,
            label: None,
            shape: CountdownShape::Bar,
            words: None,
        }
    }

    /// The moment to draw it at, in milliseconds since the epoch; it keeps time itself without one.
    pub fn now(mut self, now: f64) -> Self {
        self.now = Some(now);
        self
    }

    /// The seconds before the end from which it is in the critical tone; 10 unless given.
    pub fn critical(mut self, seconds: u64) -> Self {
        self.critical = seconds;
        self
    }

    /// What it counts down to, before the time: "Offer ends", "Code works for".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn shape(mut self, shape: CountdownShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn words(mut self, words: CountdownWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> CountdownResponse {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| CountdownWords::from_catalog(&Catalog::of(ui.ctx())));
        let now = match self.now {
            Some(now) => now,
            None => {
                let now = now_ms();
                // its own clock runs until the end, then stops
                if now < self.end {
                    ui.ctx().request_repaint_after(TICK);
                }
                now
            }
        };
        let (seconds, share) = countdown_at(self.start, self.end, now);
        let over = seconds == 0;
        let urgent = !over && seconds <= self.critical;
        // told once for each end: when it runs out, or at once when it had already
        let told_id = self.id.with("told");
        let told: Option<u64> = ui.data(|d| d.get_temp(told_id));
        let expired = over && told != Some(self.end.to_bits());
        if expired {
            ui.data_mut(|d| d.insert_temp(told_id, self.end.to_bits()));
        }
        let time = if over {
            words.ended.clone()
        } else {
            countdown_text(seconds)
        };
        let said = if over {
            words.ended.clone()
        } else {
            say(&words.left, &[("remaining", &time)])
        };
        let ink = t.color(if over {
            "muted-foreground"
        } else if urgent {
            "critical-ink"
        } else {
            "foreground"
        });
        let fill = t.color(if urgent { "critical" } else { "primary" });
        let sm = t.text("sm");
        // the time: text.sm at 500 in tabular figures, on one line
        let mut format = egui::TextFormat {
            font_id: sm.font(),
            line_height: Some(sm.line_height),
            extra_letter_spacing: sm.tracking * sm.size,
            color: ink,
            ..Default::default()
        };
        format.coords.push("wght", t.weight(Weight::Medium));
        let mut job = crate::tabular_job(ui.ctx(), &time, format);
        job.wrap.max_width = f32::INFINITY;
        let time_galley = ui.fonts_mut(|f| f.layout_job(job));
        // the label: text.sm in the muted ink, cut to one line
        let label_galley = self.label.as_ref().map(|label| {
            let room = (ui.available_width()
                - time_galley.size().x
                - match self.shape {
                    CountdownShape::Bar => 12.0,
                    CountdownShape::Ring => 16.0 + 8.0 + 8.0,
                })
            .max(0.0);
            let mut job = egui::text::LayoutJob::default();
            sm.rich(label).color(t.color("muted-foreground")).append_to(
                &mut job,
                ui.style(),
                egui::FontSelection::Default,
                egui::Align::Center,
            );
            job.wrap = egui::text::TextWrapping::truncate_at_width(room);
            ui.fonts_mut(|f| f.layout_job(job))
        });
        let line = sm.line_height;
        let response = match self.shape {
            CountdownShape::Bar => {
                let width = ui.available_width();
                let (rect, response) = ui.allocate_exact_size(vec2(width, line + 6.0 + 4.0), Sense::hover());
                let painter = ui.painter();
                if let Some(label) = &label_galley {
                    painter.galley(
                        pos2(rect.left(), rect.top() + (line - label.size().y) / 2.0),
                        label.clone(),
                        t.color("muted-foreground"),
                    );
                }
                painter.galley(
                    pos2(
                        rect.right() - time_galley.size().x,
                        rect.top() + (line - time_galley.size().y) / 2.0,
                    ),
                    time_galley.clone(),
                    ink,
                );
                let track = egui::Rect::from_min_size(pos2(rect.left(), rect.top() + line + 6.0), vec2(width, 4.0));
                painter.rect_filled(track, 2.0, t.color("muted"));
                if share > 0.0 {
                    let filled = egui::Rect::from_min_size(track.min, vec2(width * share, 4.0));
                    painter.rect_filled(filled, 2.0, fill);
                }
                response
            }
            CountdownShape::Ring => {
                let label_width = label_galley.as_ref().map_or(0.0, |g| g.size().x + 8.0);
                let size = vec2(16.0 + 8.0 + label_width + time_galley.size().x, line.max(16.0));
                let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter();
                let center = pos2(rect.left() + 8.0, rect.center().y);
                painter.circle_stroke(center, 6.0, Stroke::new(2.0, t.color("muted")));
                if share > 0.0 {
                    // the stroke from the top going round, rounded at its ends
                    let steps = (64.0 * share).ceil().max(2.0) as usize;
                    let points: Vec<_> = (0..=steps)
                        .map(|i| {
                            let a =
                                -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * share * i as f32 / steps as f32;
                            center + 6.0 * vec2(a.cos(), a.sin())
                        })
                        .collect();
                    for end in [points[0], points[points.len() - 1]] {
                        painter.circle_filled(end, 1.0, fill);
                    }
                    painter.add(Shape::line(points, Stroke::new(2.0, fill)));
                }
                let mut x = rect.left() + 16.0 + 8.0;
                if let Some(label) = &label_galley {
                    painter.galley(
                        pos2(x, rect.center().y - label.size().y / 2.0),
                        label.clone(),
                        t.color("muted-foreground"),
                    );
                    x += label.size().x + 8.0;
                }
                painter.galley(
                    pos2(x, rect.center().y - time_galley.size().y / 2.0),
                    time_galley.clone(),
                    ink,
                );
                response
            }
        };
        // a progress bar for a screen reader, 0 to 100, its value text the time left
        let label = self.label.clone().unwrap_or_default();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, &label));
        let value = (f64::from(share) * 100.0).round();
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(100.0);
            node.set_numeric_value(value);
            node.set_value(said.clone());
        });
        CountdownResponse { response, expired }
    }
}

#[cfg(test)]
mod tests {
    use super::{countdown_at, countdown_text};

    #[test]
    fn the_time_left_is_written_as_a_clock_writes_it() {
        assert_eq!(countdown_text(42), "0:42");
        assert_eq!(countdown_text(545), "9:05");
        assert_eq!(countdown_text(3723), "1:02:03");
        assert_eq!(countdown_at(0.0, 60_000.0, 17_500.0), (43, 42_500.0 / 60_000.0));
        assert_eq!(countdown_at(0.0, 60_000.0, 70_000.0), (0, 0.0));
        assert_eq!(countdown_at(10.0, 10.0, 0.0), (1, 1.0));
    }
}
