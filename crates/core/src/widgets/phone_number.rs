//! A phone number as a value, after sokkel-ui's `PhoneNumber`: written as given after a phone
//! glyph, and a `tel:` link that calls it.

use egui::{CursorIcon, Key, OpenUrl, Response, Sense, Stroke, StrokeKind, Ui, Widget, pos2, vec2};

use crate::words::say;
use crate::{Catalog, Icon, TextRole, icons, tokens};

/// The words a phone number says.
#[derive(Clone, Debug)]
pub struct PhoneNumberWords {
    /// The link's name for a screen reader; `{phone}` the number (`phoneNumber.call`).
    pub call: String,
}

impl Default for PhoneNumberWords {
    fn default() -> Self {
        Self {
            call: "Call {phone}".into(),
        }
    }
}

impl PhoneNumberWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            call: catalog.word("phoneNumber.call", &english.call),
        }
    }
}

/// The `tel:` address of a number written for a reader, as the web's `telHref`: its leading plus,
/// its digits and the dialer's marks (`*`, `#`, `,` and `;`), the spaces, dashes, dots and
/// parentheses between them taken out: `+47 22 33 44 55` is `tel:+4722334455`.
pub fn tel_href(number: &str) -> String {
    let trimmed = number.trim();
    let plus = if trimmed.starts_with('+') { "+" } else { "" };
    let kept: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '*' | '#' | ',' | ';'))
        .collect();
    format!("tel:{plus}{kept}")
}

/// A phone number as a value, after sokkel-ui's `PhoneNumber`: written as given in tabular figures
/// on one line, after a 14 phone glyph in the muted ink 6 before it, and a link that calls it (its
/// `tel:` address unless `href` says), named "Call" and the number for a screen reader. The link is
/// in the foreground ink, underlined dotted in the muted ink 2 under the baseline; on hover it is
/// in `primary-ink` with a solid underline. On a phone its hit area is a finger tall, the line
/// keeping its height. `plain` draws it without the link, for a number that cannot be called from
/// here. The value of a description list's fact, a table's cell or a card's line.
#[must_use = "add it with `ui.add(...)`"]
pub struct PhoneNumber {
    value: String,
    href: Option<String>,
    plain: bool,
    role: TextRole,
    words: Option<PhoneNumberWords>,
}

impl PhoneNumber {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            href: None,
            plain: false,
            role: TextRole::Body,
            words: None,
        }
    }

    /// Where a press goes; the number's `tel:` address ([`tel_href`]) by default.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Drawn as text without the link, the underline or the hover.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    /// The text of what holds it, as the web's number takes its container's; the body's by default.
    pub fn role(mut self, role: TextRole) -> Self {
        self.role = role;
        self
    }

    pub fn words(mut self, words: PhoneNumberWords) -> Self {
        self.words = Some(words);
        self
    }
}

impl Widget for PhoneNumber {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .unwrap_or_else(|| PhoneNumberWords::from_catalog(&Catalog::of(ui.ctx())));
        let spec = t.text(self.role.key());
        let mut format = egui::TextFormat {
            font_id: self.role.font(&t),
            line_height: Some(spec.line_height),
            extra_letter_spacing: spec.tracking * spec.size,
            color: egui::Color32::PLACEHOLDER,
            ..Default::default()
        };
        format.coords.push("wght", spec.weight);
        let mut job = crate::tabular_job(ui.ctx(), &self.value, format);
        job.wrap.max_width = f32::INFINITY;
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let (icon, gap) = (14.0, 6.0);
        let size = vec2(icon + gap + galley.size().x, galley.size().y.max(icon));
        // a link follows on Enter alone: while Space is pressed on the focused link it senses no
        // press, so egui's Space-as-a-click neither calls the number nor reports it clicked, as
        // `Button::href` holds it off
        let spaced = !self.plain
            && ui.memory(|m| m.has_focus(ui.next_auto_id()))
            && ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter));
        let link_sense = if spaced {
            Sense::focusable_noninteractive()
        } else {
            Sense::click()
        };
        let sense = if self.plain { Sense::hover() } else { link_sense };
        let (rect, mut response) = ui.allocate_exact_size(size, sense);
        // on a phone the link takes a finger's height, the line keeping its own
        if !self.plain && crate::is_phone(ui.ctx()) {
            let finger = t.length("spacing-finger");
            if rect.height() < finger {
                let hit = rect.expand2(vec2(0.0, (finger - rect.height()) / 2.0));
                response = ui.interact(hit, response.id, link_sense);
            }
        }
        let lit = !self.plain && response.hovered();
        let ink = if lit {
            t.color("primary-ink")
        } else {
            t.color("foreground")
        };
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            icons::paint(
                painter,
                pos2(rect.left() + icon / 2.0, rect.center().y),
                Icon::Phone,
                icon,
                t.color("muted-foreground"),
            );
            let text_at = pos2(rect.left() + icon + gap, rect.center().y - galley.size().y / 2.0);
            let baseline = text_at.y
                + galley.rows.first().map_or(galley.size().y, |row| {
                    row.pos.y + row.glyphs.first().map_or(row.height(), |glyph| glyph.pos.y)
                });
            let span = text_at.x..=text_at.x + galley.size().x;
            painter.galley(text_at, galley.clone(), ink);
            if !self.plain {
                // the underline 2 under the baseline: dotted in the muted ink, solid in the link's
                // ink on hover
                let y = (baseline + 2.0).round();
                if lit {
                    painter.hline(span, y + 0.5, Stroke::new(1.0, ink));
                } else {
                    // a dot a pixel square every other pixel, as a browser draws `decoration-dotted`
                    let (from, to) = (span.start().round(), *span.end());
                    // one mesh of pixel squares: the painter's own shapes feather a square that small
                    // away
                    let mut dots = egui::Mesh::default();
                    let mut x = from;
                    while x < to {
                        dots.add_colored_rect(
                            egui::Rect::from_min_size(pos2(x, y), vec2(1.0, 1.0)),
                            t.color("muted-foreground"),
                        );
                        x += 2.0;
                    }
                    painter.add(dots);
                }
                if response.has_focus() {
                    painter.rect_stroke(
                        rect,
                        t.radius("mini"),
                        Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                        StrokeKind::Outside,
                    );
                }
            }
        }
        if self.plain {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.value));
            return response;
        }
        let name = say(&words.call, &[("phone", &self.value)]);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &name));
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let entered = response.has_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if response.clicked() || entered {
            let href = self.href.clone().unwrap_or_else(|| tel_href(&self.value));
            ui.ctx().open_url(OpenUrl::same_tab(href));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::tel_href;

    #[test]
    fn a_number_is_called_at_its_digits() {
        assert_eq!(tel_href("+47 22 33 44 55"), "tel:+4722334455");
        assert_eq!(tel_href("(555) 010-2000 ext. 12"), "tel:555010200012");
        assert_eq!(tel_href(" 22.33.44,55#1 "), "tel:223344,55#1");
    }
}
