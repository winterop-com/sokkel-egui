//! A rating in stars, after sokkel-ui's `Rating`: chosen as a radio group, or shown, filled to the
//! fraction an average has.

use egui::{Color32, CornerRadius, Id, Key, Modifiers, Painter, Pos2, Rect, Response, Sense, Ui, pos2, vec2};

use super::star_button::paint_star_fill;
use crate::{Icon, icons, tokens};

/// The words a rating says, each with an English default; `{count}`, `{total}` and `{stars}` are
/// filled in.
#[derive(Clone, Debug)]
pub struct RatingWords {
    /// A star of a choice, in a rating of one star (`rating.star`, one): the plural follows the
    /// total, `1 of 1 star`.
    pub star_one: String,
    /// A star of a choice, in a rating of any other number of stars (`rating.star`, other):
    /// `1 of 5 stars`.
    pub star_other: String,
    /// A rating shown, not chosen (`rating.rated`).
    pub rated: String,
}

impl Default for RatingWords {
    fn default() -> Self {
        Self {
            star_one: "{count} of {total} star".into(),
            star_other: "{count} of {total} stars".into(),
            rated: "Rated {stars} of {total}".into(),
        }
    }
}

impl RatingWords {
    fn star(&self, count: u32, total: u32) -> String {
        // the plural follows the total, as the contract's message does: 1 of 5 stars
        let phrase = if total == 1 { &self.star_one } else { &self.star_other };
        phrase
            .replace("{count}", &count.to_string())
            .replace("{total}", &total.to_string())
    }

    fn rated(&self, stars: f32, total: u32) -> String {
        // at most one decimal, and none on a whole number
        let stars = format!("{:.1}", stars);
        let stars = stars.strip_suffix(".0").unwrap_or(&stars);
        self.rated
            .replace("{stars}", stars)
            .replace("{total}", &total.to_string())
    }
}

/// A row of stars, 2 apart, each 20 square (14 [`small`](Rating::small)). Given, a star is filled
/// and stroked in `warning`; not given, stroked in `muted-foreground` at 40 percent.
///
/// [`Rating::shown`] draws a rating to look at, each star filled to the part of it the value covers
/// (3.6 fills three and three fifths), named as one image. [`Rating::show`] makes it a choice: a
/// radio group whose stars are padded 2 and rounded by `radius-mini`; the pointer over a star
/// lights it and those before it at 70 percent, a press gives that many (or none, pressing the
/// count given), and the arrows give one more or one fewer, wrapping as a radio group's do.
pub struct Rating<'a> {
    label: &'a str,
    max: u32,
    small: bool,
    disabled: bool,
    words: RatingWords,
}

impl<'a> Rating<'a> {
    /// `label` says what the stars rate: the group's name.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            max: 5,
            small: false,
            disabled: false,
            words: RatingWords::default(),
        }
    }

    /// How many stars there are; 5 by default.
    pub fn max(mut self, max: u32) -> Self {
        self.max = max.max(1);
        self
    }

    /// Stars 14 square, as the web's `size="sm"`.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Turns the choice off: drawn at the disabled opacity, taking no press.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn words(mut self, words: RatingWords) -> Self {
        self.words = words;
        self
    }

    fn side(&self) -> f32 {
        if self.small { 14.0 } else { 20.0 }
    }

    /// The rating shown, `value` stars of [`max`](Rating::max), a fraction filling its star in part.
    pub fn shown(self, ui: &mut Ui, value: f32) -> Response {
        let t = tokens(ui.ctx());
        let side = self.side();
        let lit = if value.is_finite() {
            value.clamp(0.0, self.max as f32)
        } else {
            0.0
        };
        let width = side * self.max as f32 + 2.0 * (self.max - 1) as f32;
        let (rect, response) = ui.allocate_exact_size(vec2(width, side), Sense::hover());
        let painter = ui.painter();
        for index in 0..self.max {
            let star = Rect::from_min_size(
                pos2(rect.left() + index as f32 * (side + 2.0), rect.top()),
                vec2(side, side),
            );
            paint_star(painter, &t, star.center(), side, None);
            let part = (lit - index as f32).clamp(0.0, 1.0);
            if part > 0.0 {
                let clip = Rect::from_min_max(star.min, pos2(star.left() + side * part, star.bottom()));
                paint_star(&painter.with_clip_rect(clip), &t, star.center(), side, Some(1.0));
            }
        }
        let said = self.words.rated(lit, self.max);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &said));
        response
    }

    /// The rating as a choice of `value` stars (0 for none); true when another count was given.
    pub fn show(self, ui: &mut Ui, value: &mut u32) -> bool {
        let t = tokens(ui.ctx());
        let side = self.side();
        let total = self.max;
        let group = ui.make_persistent_id(("rating", self.label));
        let ids: Vec<Id> = (0..total).map(|i| group.with(i)).collect();
        let before = *value;
        *value = (*value).min(total);
        let focused = ids.iter().position(|id| ui.memory(|m| m.has_focus(*id)));
        if let Some(at) = focused
            && !self.disabled
        {
            let (more, fewer, space) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowRight) || i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowLeft) || i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.key_pressed(Key::Space),
                )
            });
            let count = total as usize;
            let to = if more {
                Some((at + 1) % count)
            } else if fewer {
                Some((at + count - 1) % count)
            } else if space {
                Some(at)
            } else {
                None
            };
            if let Some(to) = to {
                *value = to as u32 + 1;
                ui.memory_mut(|m| m.request_focus(ids[to]));
            }
        }
        // the one Tab stop: the stars given, or the first
        let stop = value.saturating_sub(1) as usize;
        let pad = 2.0;
        let cell = side + 2.0 * pad;
        let width = cell * total as f32 + 2.0 * (total - 1) as f32;
        let response = ui
            .scope(|ui| {
                if self.disabled {
                    ui.multiply_opacity(t.number("disabled-opacity").unwrap_or(super::DISABLED));
                }
                let (rect, _) = ui.allocate_exact_size(vec2(width, cell), Sense::hover());
                let cells: Vec<Rect> = (0..total)
                    .map(|i| {
                        Rect::from_min_size(
                            pos2(rect.left() + i as f32 * (cell + 2.0), rect.top()),
                            vec2(cell, cell),
                        )
                    })
                    .collect();
                let sense = |index: usize| {
                    if self.disabled {
                        Sense::hover()
                    } else if index == stop {
                        Sense::click()
                    } else {
                        Sense::CLICK
                    }
                };
                let hits: Vec<Response> = cells
                    .iter()
                    .enumerate()
                    .map(|(index, cell)| ui.interact(*cell, ids[index], sense(index)))
                    .collect();
                // the star under the pointer lights those up to it
                let hover = hits.iter().position(Response::hovered).filter(|_| !self.disabled);
                for (index, hit) in hits.iter().enumerate() {
                    let count = index as u32 + 1;
                    let label = self.words.star(count, total);
                    hit.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::RadioButton, !self.disabled, *value == count, &label)
                    });
                    if hit.has_focus() {
                        ui.memory_mut(|m| {
                            m.set_focus_lock_filter(
                                ids[index],
                                egui::EventFilter {
                                    horizontal_arrows: true,
                                    vertical_arrows: true,
                                    ..Default::default()
                                },
                            )
                        });
                    }
                    if hit.clicked() && !ui.input(|i| i.key_pressed(Key::Enter)) {
                        // pressing the count given takes the rating back to none
                        *value = if *value == count { 0 } else { count };
                        ui.memory_mut(|m| m.request_focus(ids[index]));
                    }
                }
                let painter = ui.painter();
                for (index, cell) in cells.iter().enumerate() {
                    let fill = match hover {
                        Some(over) if index <= over => Some(0.7),
                        Some(_) => None,
                        None if (index as u32) < *value => Some(1.0),
                        None => None,
                    };
                    paint_star(painter, &t, cell.center(), side, fill);
                    if hits[index].has_focus() {
                        // `ring/50` at the focus ring's width, around the padded star
                        let corners = CornerRadius::same(t.length("radius-mini").round() as u8);
                        painter.rect_stroke(
                            *cell,
                            corners,
                            egui::Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                            egui::StrokeKind::Outside,
                        );
                    }
                }
            })
            .response;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::RadioGroup, !self.disabled, self.label));
        *value != before
    }
}

/// One star at `center`, `side` square: filled at `fill` (its share of `warning`'s alpha) and
/// stroked in `warning`, or with no fill, stroked in `muted-foreground` at 40 percent.
fn paint_star(painter: &Painter, t: &crate::Tokens, center: Pos2, side: f32, fill: Option<f32>) {
    match fill {
        Some(alpha) => {
            let ink: Color32 = t.color_at("warning", alpha);
            paint_star_fill(painter, center, side, ink);
            icons::paint(painter, center, Icon::Star, side, ink);
        }
        None => icons::paint(painter, center, Icon::Star, side, t.color_at("muted-foreground", 0.4)),
    }
}
