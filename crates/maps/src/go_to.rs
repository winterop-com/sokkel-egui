//! A small field over the map that flies to a position written in it, after sokkel-ui-maps'
//! `MapGoTo`.

use egui::{Key, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use sokkel_egui::{Icon, IconButton, Input, TextRole, tokens};

use crate::{MapCorner, MapView};

/// The words a go-to field says.
#[derive(Clone, Debug)]
pub struct MapGoToWords {
    /// The field's name, for a screen reader.
    pub label: String,
    pub placeholder: String,
    /// The button that goes there.
    pub go: String,
    /// Said under the field when what it holds is not a position.
    pub invalid: String,
}

impl Default for MapGoToWords {
    fn default() -> Self {
        Self {
            label: "Go to coordinates".into(),
            placeholder: "Lat, lon".into(),
            go: "Go".into(),
            invalid: "Write a position as latitude, longitude.".into(),
        }
    }
}

/// What a go-to field holds between frames: its text, and whether it was marked as no position.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapGoToState {
    pub text: String,
    /// Marked as no position by the last Enter; typing clears it.
    pub invalid: bool,
}

/// Reads a position written as latitude, longitude in decimal degrees, as `(lat, lon)`: `60.39,
/// 5.32`, `-33.9 18.4`, `60.39 N, 5.32 E` or `60.39° N; 5.32° E`. Nothing for text that is no
/// position, or a latitude past 90 or a longitude past 180. After sokkel-ui-maps'
/// `parseCoordinates`.
pub fn parse_coordinates(text: &str) -> Option<(f64, f64)> {
    let parts = split_position(text.trim());
    let [lat, lon] = parts.as_slice() else {
        return None;
    };
    let lat = read_degrees(lat, 'N', 'S')?;
    let lon = read_degrees(lon, 'E', 'W')?;
    (lat.abs() <= 90.0 && lon.abs() <= 180.0).then_some((lat, lon))
}

/// The text cut at each comma or semicolon (and the spaces round it), and at spaces before a
/// number, empty pieces dropped.
fn split_position(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let starts_number = |at: usize| match chars.get(at) {
        Some(c) if c.is_ascii_digit() => true,
        Some('-' | '+') => chars.get(at + 1).is_some_and(char::is_ascii_digit),
        _ => false,
    };
    let mut parts = vec![String::new()];
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' || c == ';' {
            let mut end = i;
            while end < chars.len() && chars[end].is_whitespace() {
                end += 1;
            }
            if end < chars.len() && (chars[end] == ',' || chars[end] == ';') {
                end += 1;
                while end < chars.len() && chars[end].is_whitespace() {
                    end += 1;
                }
                parts.push(String::new());
                i = end;
                continue;
            }
            if end > i && starts_number(end) {
                parts.push(String::new());
                i = end;
                continue;
            }
        }
        parts.last_mut().expect("one part at least").push(c);
        i += 1;
    }
    parts.retain(|part| !part.is_empty());
    parts
}

/// A number of degrees, with a degree sign and a hemisphere letter after it if any: `positive`
/// keeps it, `negative` turns it south or west.
fn read_degrees(part: &str, positive: char, negative: char) -> Option<f64> {
    let digits_end = part
        .char_indices()
        .find(|&(at, c)| !(c.is_ascii_digit() || c == '.' || (at == 0 && (c == '-' || c == '+'))))
        .map_or(part.len(), |(at, _)| at);
    let (number, rest) = part.split_at(digits_end);
    // a sign, digits, and a point followed by digits if any
    let unsigned = number.trim_start_matches(['-', '+']);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty() || (unsigned.contains('.') && fraction.is_empty()) || fraction.contains('.') {
        return None;
    }
    let value: f64 = number.parse().ok()?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('°').unwrap_or(rest).trim_start();
    let mut letters = rest.chars();
    match (letters.next(), letters.next()) {
        (None, _) => Some(value),
        (Some(letter), None) if letter.is_ascii_alphabetic() => {
            let letter = letter.to_ascii_uppercase();
            if letter == positive {
                Some(value)
            } else if letter == negative {
                Some(-value.abs())
            } else {
                None
            }
        }
        _ => None,
    }
}

type Parse<'a> = Box<dyn Fn(&str) -> Option<(f64, f64)> + 'a>;

/// A small field over the map that takes a position as latitude, longitude and flies there on
/// Enter (or its Go button), holding the camera from then on. What does not read as a position is
/// marked, the field taking its invalid edge, and said under it until the text changes. Shown each
/// frame after [`MapView::show`].
pub struct MapGoTo<'a> {
    state: &'a mut MapGoToState,
    corner: MapCorner,
    zoom: f64,
    parse: Parse<'a>,
    words: MapGoToWords,
}

impl<'a> MapGoTo<'a> {
    pub fn new(state: &'a mut MapGoToState) -> Self {
        Self {
            state,
            corner: MapCorner::TopLeft,
            zoom: 10.0,
            parse: Box::new(parse_coordinates),
            words: MapGoToWords::default(),
        }
    }

    /// The corner it stands in; the top left unless given.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    /// The zoom it flies to, unless the map is in closer already: 10 unless given.
    pub fn zoom(mut self, zoom: f64) -> Self {
        self.zoom = zoom;
        self
    }

    /// Reads what is written as `(lat, lon)` in place of [`parse_coordinates`], or nothing when it
    /// is no position: an app that also takes grid references passes a reader that tries both,
    /// with words that say so.
    pub fn parse(mut self, parse: impl Fn(&str) -> Option<(f64, f64)> + 'a) -> Self {
        self.parse = Box::new(parse);
        self
    }

    pub fn words(mut self, words: MapGoToWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the field in its corner, after the map has been drawn this frame: the position it
    /// went to, as `(lat, lon)`, on the frame it goes.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> Option<(f64, f64)> {
        if map.dark_ground() {
            let theme = tokens(ui.ctx()).theme.clone();
            return sokkel_egui::scope(ui, &theme, Some(true), |ui| self.draw(ui, map));
        }
        self.draw(ui, map)
    }

    fn draw(self, ui: &mut Ui, map: &mut MapView) -> Option<(f64, f64)> {
        let t = tokens(ui.ctx());
        let pad = 4.0;
        let gap = 4.0;
        let control = t.density("control");
        let width = 224.0_f32.min(map.corner_width());
        // the issue under the field, wrapping within the card's padding and its own
        let issue = self.state.invalid.then(|| {
            let text = TextRole::Help
                .rich(&t, &self.words.invalid)
                .color(t.color("critical-ink"));
            egui::WidgetText::from(text).into_galley(
                ui,
                Some(egui::TextWrapMode::Wrap),
                width - pad * 2.0 - pad * 2.0,
                TextRole::Help.font(&t),
            )
        });
        let issue_height = issue.as_ref().map_or(0.0, |galley| pad + galley.size().y);
        let height = pad + control + issue_height + pad;
        let place = map.corner_place(self.corner, vec2(width, height));
        let mut layered = ui.new_child(UiBuilder::new().layer_id(map.layer()).max_rect(map.room()));
        let ui = &mut layered;
        let corners = t.radius("surface");
        let painter = ui.painter().clone();
        painter.add(t.shadow("elevation-surface").as_shape(place, corners));
        painter.rect_filled(place, corners, t.color_at("card", 0.95));
        painter.rect_stroke(
            place,
            corners,
            Stroke::new(1.0, t.color_at("foreground", 0.10)),
            StrokeKind::Outside,
        );
        // the card takes the pointer, so pressing it does not press or drag the map under it
        let _ = ui.interact(place, ui.scope_id().with("map-go-to"), Sense::click());

        // the field and the Go button beside it, 4 apart
        let row = egui::Rect::from_min_size(place.min + vec2(pad, pad), vec2(width - pad * 2.0, control));
        let mut row_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(row)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        row_ui.spacing_mut().item_spacing.x = gap;
        let button = IconButton::new(Icon::CornerDownLeft, &self.words.go);
        let button_side = t.density("control-sm");
        let before = self.state.text.clone();
        let field = row_ui.add(
            Input::new(&mut self.state.text)
                .name(&self.words.label)
                .placeholder(&self.words.placeholder)
                .invalid(self.state.invalid)
                .tabular(true)
                .width(row.width() - gap - button_side),
        );
        let went_by_button = row_ui.add(button).clicked();
        if self.state.text != before {
            self.state.invalid = false;
        }
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if entered {
            // the field keeps the keyboard, as a form's field does on submit
            field.request_focus();
        }

        // a label, so a screen reader says it too
        if let Some(galley) = issue {
            let at = egui::Rect::from_min_size(pos2(place.left() + pad + pad, row.bottom() + pad), galley.size());
            ui.put(at, egui::Label::new(galley));
        }

        if !(entered || went_by_button) {
            return None;
        }
        let Some((lat, lon)) = (self.parse)(&self.state.text) else {
            self.state.invalid = true;
            return None;
        };
        self.state.invalid = false;
        let zoom = map.zoom().max(self.zoom);
        map.fly_to(lat, lon, Some(zoom), 0.9);
        Some((lat, lon))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_the_web_s_positions() {
        assert_eq!(parse_coordinates("60.39, 5.32"), Some((60.39, 5.32)));
        assert_eq!(parse_coordinates("-33.9 18.4"), Some((-33.9, 18.4)));
        assert_eq!(parse_coordinates("60.39 N, 5.32 E"), Some((60.39, 5.32)));
        assert_eq!(parse_coordinates("60.39° N; 5.32° E"), Some((60.39, 5.32)));
        assert_eq!(parse_coordinates("33.9 S 18.4 W"), Some((-33.9, -18.4)));
        assert_eq!(parse_coordinates("  +60 ,  -5  "), Some((60.0, -5.0)));
        assert_eq!(parse_coordinates("60.39n,5.32e"), Some((60.39, 5.32)));
    }

    #[test]
    fn what_is_no_position_reads_as_nothing() {
        for text in [
            "",
            "60.39",
            "91, 5",
            "60, 181",
            "60.39 E, 5.32 N",
            "60.39 X, 5",
            "60., 5",
            ".5, 5",
            "1.2.3, 5",
            "60, 5, 7",
            "harbor",
            "60 NN, 5",
        ] {
            assert_eq!(parse_coordinates(text), None, "{text:?}");
        }
    }
}
