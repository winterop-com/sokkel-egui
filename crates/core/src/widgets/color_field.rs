//! A color typed or picked, after sokkel-ui's `ColorField` and its `ColorPicker`.

use egui::{
    Color32, ColorImage, CornerRadius, Id, Key, Margin, Modifiers, Order, Rect, Sense, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Ui, epaint::RectShape, pos2, vec2,
};

use super::{FieldSize, Input};
use crate::{Icon, IssueTone, icons, tokens};

/// A color as hue (0 to 360), saturation and value (each 0 to 1), the space a picker moves through.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

/// The color in `text` as `#rrggbb` in lower case, or `None` when it is not one: `#rgb`, `#rrggbb`
/// (the `#` optional) and `rgb(r, g, b)` read, as the web's `readColor`.
pub fn read_color(text: &str) -> Option<String> {
    let typed = text.trim().to_lowercase();
    let hex = typed.strip_prefix('#').unwrap_or(&typed);
    if (hex.len() == 3 || hex.len() == 6) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let full: String = if hex.len() == 3 {
            hex.chars().flat_map(|c| [c, c]).collect()
        } else {
            hex.to_owned()
        };
        return Some(format!("#{full}"));
    }
    let inner = typed.strip_prefix("rgb(")?.strip_suffix(')')?;
    let channels: Vec<u32> = inner
        .split([',', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            (part.len() <= 3 && part.chars().all(|c| c.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
        })
        .collect::<Option<Vec<u32>>>()?;
    match channels[..] {
        [r, g, b] if r <= 255 && g <= 255 && b <= 255 => Some(format!("#{r:02x}{g:02x}{b:02x}")),
        _ => None,
    }
}

/// The color in `text` with its alpha, as `#rrggbbaa` in lower case, or `None` when it is not one,
/// as the web's `readColor` with `alpha`: besides what [`read_color`] reads, `#rgba`, `#rrggbbaa`,
/// `rgba(r, g, b, a)` and `rgb(r g b / a)` (the alpha a fraction or a percent); a color written
/// without an alpha is opaque.
pub fn read_color_alpha(text: &str) -> Option<String> {
    let typed = text.trim().to_lowercase();
    let hex = typed.strip_prefix('#').unwrap_or(&typed);
    if matches!(hex.len(), 3 | 4 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let full: String = if hex.len() <= 4 {
            hex.chars().flat_map(|c| [c, c]).collect()
        } else {
            hex.to_owned()
        };
        let opaque = if full.len() == 6 { "ff" } else { "" };
        return Some(format!("#{full}{opaque}"));
    }
    let (name, rest) = typed.split_once('(')?;
    if name != "rgb" && name != "rgba" {
        return None;
    }
    let inner = rest.strip_suffix(')')?.trim();
    let (channels, opacity): (Vec<&str>, Option<&str>) = if inner.contains(',') {
        let mut parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        let opacity = (parts.len() == 4).then(|| parts.pop()).flatten();
        (parts, opacity)
    } else {
        let mut halves = inner.split('/');
        let channels = halves.next()?.split_whitespace().collect();
        let opacity = halves.next().map(str::trim);
        if halves.next().is_some() {
            return None;
        }
        (channels, opacity)
    };
    let channels = channels
        .iter()
        .map(|part| {
            (part.len() <= 3 && !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
                .filter(|v| *v <= 255)
        })
        .collect::<Option<Vec<u32>>>()?;
    let [r, g, b] = channels[..] else { return None };
    let alpha = match opacity {
        None => 1.0,
        Some(text) => read_opacity(text)?,
    };
    Some(with_alpha(&format!("#{r:02x}{g:02x}{b:02x}"), alpha))
}

/// An alpha written as a fraction (`0.4`) or a percent (`40%`), within 0 and 1.
fn read_opacity(text: &str) -> Option<f32> {
    let value = match text.strip_suffix('%') {
        Some(percent) => percent.parse::<f32>().ok()? / 100.0,
        None if text.chars().all(|c| c.is_ascii_digit() || c == '.') => text.parse::<f32>().ok()?,
        None => return None,
    };
    (0.0..=1.0).contains(&value).then_some(value)
}

/// A `#rrggbbaa` color's alpha, 0 to 1; 1 for a color written without one.
pub fn alpha_of(hex: &str) -> f32 {
    if hex.len() == 9 {
        f32::from(u8::from_str_radix(&hex[7..9], 16).unwrap_or(255)) / 255.0
    } else {
        1.0
    }
}

/// A color with its alpha set: `#rrggbbaa` from a `#rrggbb` or `#rrggbbaa` one.
pub fn with_alpha(hex: &str, alpha: f32) -> String {
    format!("{}{:02x}", &hex[..7], (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// A `#rrggbb` or `#rrggbbaa` color as egui paints it.
fn color_of(hex: &str) -> Color32 {
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or(0);
    let alpha = if hex.len() == 9 { channel(7) } else { 255 };
    Color32::from_rgba_unmultiplied(channel(1), channel(3), channel(5), alpha)
}

/// A checkerboard of 4 squares in `border-strong` and `background` under a color that may be clear.
fn paint_checker(painter: &egui::Painter, t: &crate::Tokens, rect: Rect) {
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    painter.rect_filled(rect, 0.0, t.color("background"));
    let dark = t.color("border-strong");
    let side = 4.0;
    let (columns, rows) = (
        (rect.width() / side).ceil() as i32,
        (rect.height() / side).ceil() as i32,
    );
    for row in 0..rows {
        for column in 0..columns {
            if (row + column) % 2 == 0 {
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(rect.left() + column as f32 * side, rect.top() + row as f32 * side),
                        vec2(side, side),
                    ),
                    0.0,
                    dark,
                );
            }
        }
    }
}

/// A `#rrggbb` color in hue, saturation and value.
pub fn to_hsv(hex: &str) -> Hsv {
    let color = color_of(hex);
    let (r, g, b) = (
        f32::from(color.r()) / 255.0,
        f32::from(color.g()) / 255.0,
        f32::from(color.b()) / 255.0,
    );
    let max = r.max(g).max(b);
    let range = max - r.min(g).min(b);
    let mut h = 0.0;
    if range > 0.0 {
        h = if max == r {
            ((g - b) / range) % 6.0
        } else if max == g {
            (b - r) / range + 2.0
        } else {
            (r - g) / range + 4.0
        };
    }
    Hsv {
        h: (h * 60.0 + 360.0) % 360.0,
        s: if max == 0.0 { 0.0 } else { range / max },
        v: max,
    }
}

/// A hue, saturation and value as `#rrggbb`.
pub fn from_hsv(hsv: Hsv) -> String {
    let at = |n: f32| {
        let k = (n + hsv.h / 60.0) % 6.0;
        ((hsv.v - hsv.v * hsv.s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    format!("#{:02x}{:02x}{:02x}", at(5.0), at(3.0), at(1.0))
}

/// A color a field offers to pick with one press, with its name.
#[derive(Clone, Debug)]
pub struct ColorSwatch {
    pub value: String,
    pub name: String,
}

impl ColorSwatch {
    pub fn new(value: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            name: name.into(),
        }
    }
}

/// The words a color field says, each with an English default.
#[derive(Clone, Debug)]
pub struct ColorFieldWords {
    /// Said when what is typed is not a color (`colorField.unreadable`).
    pub unreadable: String,
    /// How a color is written (`colorField.example`).
    pub example: String,
    /// The button that opens the picker (`colorField.pick`).
    pub pick: String,
    /// The button that empties the field (`colorField.clear`).
    pub clear: String,
    /// The area of saturation across and brightness up (`colorPicker.area`).
    pub area: String,
    /// Where the area stands, `{saturation}` and `{brightness}` in whole percents
    /// (`colorPicker.areaValue`).
    pub area_value: String,
    /// The hue strip (`colorPicker.hue`).
    pub hue: String,
    /// The swatches (`colorPicker.swatches`).
    pub swatches: String,
    /// The alpha strip, and the field's alpha percent (`colorPicker.alpha`).
    pub alpha: String,
}

impl Default for ColorFieldWords {
    fn default() -> Self {
        Self {
            unreadable: "Enter a color".into(),
            example: "Write six hex digits after #, or rgb(r, g, b).".into(),
            pick: "Choose a color".into(),
            clear: "Clear".into(),
            area: "Saturation and brightness".into(),
            area_value: "Saturation {saturation}%, brightness {brightness}%".into(),
            hue: "Hue".into(),
            swatches: "Swatches".into(),
            alpha: "Alpha".into(),
        }
    }
}

/// What the field keeps between frames: the text typed, whether it read, the picker's state.
#[derive(Clone, Default)]
struct Held {
    text: String,
    from: Option<String>,
    unreadable: bool,
    open: bool,
    /// The hue and saturation kept while the color is gray or black, which carry none.
    kept: Hsv,
    picker: Option<Rect>,
    /// The alpha percent as typed, while its box has the focus.
    percent: Option<String>,
}

/// A color field, as sokkel-ui's `ColorField`: a field as the other typed fields draw it, its
/// placeholder `#rrggbb`, that reads six or three hex digits after `#` or `rgb(r, g, b)` and keeps
/// the value as `#rrggbb`; text that does not read keeps the value and says so once the field is
/// left. At the frame's end a swatch of the color (16 square, `radius-mini`, ringed in
/// `foreground` at 20 percent) opens a picker under the frame, as do Alt and the down arrow: an area
/// of saturation across and brightness up (144 tall), a hue strip (12 tall) and the swatches in a
/// grid of eight. An optional field empties with a clear button.
pub struct ColorField<'a> {
    id: Id,
    label: String,
    value: &'a mut Option<String>,
    swatches: &'a [ColorSwatch],
    required: bool,
    hint: Option<String>,
    help: Option<String>,
    default_open: bool,
    alpha: bool,
    size: FieldSize,
    bare: bool,
    words: ColorFieldWords,
}

impl<'a> ColorField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut Option<String>) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            swatches: &[],
            required: false,
            hint: None,
            help: None,
            default_open: false,
            alpha: false,
            size: FieldSize::Md,
            bare: false,
            words: ColorFieldWords::default(),
        }
    }

    /// The color carries its alpha as `#rrggbbaa`, as the web's `alpha`: the input writes the hex
    /// alone with the alpha percent beside it, a color typed with an alpha sets both and one typed
    /// without keeps the alpha it had, the swatch shows the color over a checkerboard, and the
    /// picker gains the alpha strip.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.alpha = alpha;
        self
    }

    /// The input alone, its label naming it to a screen reader only, as the web's `bare`: for a
    /// row that says what it is, such as a property row.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// The frame's height and text: `Md` in a form, `Sm` and `Xs` in a dense row such as a
    /// property row's.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Colors to pick with one press, each with its name.
    pub fn swatches(mut self, swatches: &'a [ColorSwatch]) -> Self {
        self.swatches = swatches;
        self
    }

    /// A required field has no clear button.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn words(mut self, words: ColorFieldWords) -> Self {
        self.words = words;
        self
    }

    /// Whether the picker is open when the field is first drawn, as the web's `defaultOpen`.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Draws the field; true when the color changed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let t = tokens(ui.ctx());
        let mut held: Held = ui.data(|d| d.get_temp(self.id)).unwrap_or_else(|| Held {
            open: self.default_open,
            ..Held::default()
        });
        // a value set elsewhere shows as written
        let alpha = self.alpha;
        let write = move |color: &str| if alpha { color[..7].to_owned() } else { color.to_owned() };
        if held.from != *self.value {
            held.text = self.value.as_deref().map(write).unwrap_or_default();
            held.from = self.value.clone();
            held.unreadable = false;
        }
        let before = self.value.clone();
        let mut field = super::Field::new(&self.label)
            .required(self.required)
            .hint(self.hint.clone())
            .help_if(self.help.clone());
        if held.unreadable {
            field = field.issues([(
                IssueTone::Critical,
                format!("{} {}", self.words.unreadable, self.words.example),
            )]);
        }
        let input_id = self.id.with("input");
        let bare = self.bare;
        let mut control = |ui: &mut Ui, held: &mut Held| {
            let typed = held.text.clone();
            let height = self.size.height(ui.ctx(), &t);
            let side = 28.0_f32.min(height - 4.0);
            // the alpha box's room: 6 in, three figures, the percent sign, 2 out
            let percent_width = if self.alpha {
                let figures =
                    ui.painter()
                        .layout_no_wrap("100%".into(), self.size.text(&t).font(), t.color("foreground"));
                6.0 + figures.size().x + 4.0
            } else {
                0.0
            };
            let clears = !self.required && self.value.is_some();
            let end_room = if self.alpha {
                side + percent_width + if clears { side } else { 0.0 }
            } else {
                0.0
            };
            let kept = self.value.as_deref().map_or(1.0, alpha_of);
            let shown = ui.push_id(input_id, |ui| {
                ui.add(
                    Input::new(&mut held.text)
                        .name(&self.label)
                        .placeholder("#rrggbb")
                        .size(self.size)
                        .end_room(end_room)
                        .invalid(held.unreadable),
                )
            });
            // the input's own response, and the frame around it
            let (response, outer) = (shown.inner, shown.response.rect);
            if response.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowDown)) {
                held.open = true;
            }
            if held.text != typed || response.lost_focus() {
                let empty = held.text.trim().is_empty();
                // with alpha, a color typed without one keeps the alpha it had
                let read = if self.alpha {
                    match read_color(&held.text) {
                        Some(color) => Some(with_alpha(&color, kept)),
                        None => read_color_alpha(&held.text),
                    }
                } else {
                    read_color(&held.text)
                };
                match read {
                    Some(color) => {
                        *self.value = Some(color.clone());
                        held.from = Some(color.clone());
                        held.unreadable = false;
                        if response.lost_focus() {
                            held.text = write(&color);
                        }
                    }
                    None if empty && !self.required => {
                        *self.value = None;
                        held.from = None;
                        held.unreadable = false;
                    }
                    // the issue is said once the field is left
                    None => held.unreadable = response.lost_focus() || held.unreadable,
                }
            }
            let rect = outer;
            // at the frame's end: the clear button (an optional field holding a color), then the swatch
            let swatch_button =
                Rect::from_center_size(pos2(rect.right() - 4.0 - side / 2.0, rect.center().y), vec2(side, side));
            if clears {
                let clear = swatch_button.translate(vec2(-side, 0.0));
                let hit = ui.interact(clear, self.id.with("clear"), Sense::click());
                hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.clear));
                if hit.hovered() {
                    ui.painter().rect_filled(clear, t.radius("md"), t.color("hover"));
                }
                icons::paint(ui.painter(), clear.center(), Icon::X, 14.0, t.color("muted-foreground"));
                super::focus_ring(ui.painter(), &t, clear, t.radius("md"), &hit);
                if hit.clicked() {
                    *self.value = None;
                    held.text.clear();
                    held.from = None;
                    held.unreadable = false;
                }
            }
            if self.alpha {
                let end = swatch_button.left() - if clears { side } else { 0.0 };
                let place = Rect::from_min_max(pos2(end - percent_width, rect.top()), pos2(end, rect.bottom()));
                if let Some(next) = self.percent(ui, &t, place, held) {
                    *self.value = Some(next.clone());
                    held.from = Some(next);
                }
            }
            let hit = ui.interact(swatch_button, self.id.with("pick"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, held.open, &self.words.pick));
            if hit.hovered() {
                ui.painter()
                    .rect_filled(swatch_button, t.radius("md"), t.color("hover"));
            }
            let square = Rect::from_center_size(swatch_button.center(), vec2(16.0, 16.0));
            let mini = CornerRadius::same(t.length("radius-mini").round() as u8);
            if self.alpha {
                paint_checker(ui.painter(), &t, square);
            }
            if let Some(color) = self.value.as_deref() {
                ui.painter().rect_filled(square, mini, color_of(color));
            }
            ui.painter().rect_stroke(
                square,
                mini,
                Stroke::new(1.0, t.color_at("foreground", 0.2)),
                StrokeKind::Inside,
            );
            super::focus_ring(ui.painter(), &t, swatch_button, t.radius("md"), &hit);
            if hit.clicked() {
                held.open = !held.open;
            }
            rect
        };
        let frame = if bare {
            control(ui, &mut held)
        } else {
            field.show(ui, |ui| control(ui, &mut held))
        };

        if held.open {
            let shown = self.picker(ui, frame, &mut held);
            if let Some(color) = shown {
                *self.value = Some(color.clone());
                held.text = write(&color);
                held.from = Some(color);
                held.unreadable = false;
            }
            // Escape, or a press away from the field and the picker, closes it
            let away = ui.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|at| !frame.contains(at) && !held.picker.is_some_and(|p| p.contains(at)))
            });
            if away || ui.input(|i| i.key_pressed(Key::Escape)) {
                held.open = false;
            }
        }
        ui.data_mut(|d| d.insert_temp(self.id, held));
        *self.value != before
    }

    /// The picker under the frame: the area, the hue strip and the swatches; the color picked.
    fn picker(&self, ui: &Ui, frame: Rect, held: &mut Held) -> Option<String> {
        let t = tokens(ui.ctx());
        let current = self
            .value
            .clone()
            .unwrap_or_else(|| if self.alpha { "#000000ff" } else { "#000000" }.into());
        let read = to_hsv(&current);
        let mut alpha = alpha_of(&current);
        let alpha_before = alpha;
        // the hue (and, on black, the saturation) kept while the color carries none of its own
        let mut shown = if from_hsv(held.kept) == current[..7] {
            held.kept
        } else if read.v == 0.0 {
            Hsv {
                h: held.kept.h,
                s: held.kept.s,
                v: 0.0,
            }
        } else if read.s == 0.0 {
            Hsv { h: held.kept.h, ..read }
        } else {
            read
        };
        let before = shown;
        let area = egui::Area::new(self.id.with("picker"))
            .order(Order::Foreground)
            .fixed_pos(pos2(frame.left(), frame.bottom() + 4.0))
            .show(ui.ctx(), |ui| {
                super::popup_frame(&t).inner_margin(Margin::same(12)).show(ui, |ui| {
                    ui.set_width(224.0);
                    ui.spacing_mut().item_spacing.y = 12.0;
                    self.area(ui, &t, &mut shown);
                    self.hue(ui, &t, &mut shown);
                    if self.alpha {
                        self.alpha_strip(ui, &t, shown, &mut alpha);
                    }
                    if !self.swatches.is_empty() {
                        self.swatch_grid(ui, &t, &current, &mut shown);
                    }
                });
            });
        held.picker = Some(area.response.rect);
        if shown != before || alpha != alpha_before {
            held.kept = shown;
            let next = if self.alpha {
                with_alpha(&from_hsv(shown), alpha)
            } else {
                from_hsv(shown)
            };
            return (Some(&next) != self.value.as_ref()).then_some(next);
        }
        None
    }

    /// The area of saturation across and brightness up, its mark moved by the pointer and the arrows.
    fn area(&self, ui: &mut Ui, t: &crate::Tokens, shown: &mut Hsv) {
        let (rect, response) = ui.allocate_exact_size(vec2(224.0, 144.0), Sense::click_and_drag());
        let texture = area_texture(ui.ctx(), shown.h);
        ui.painter().add(
            RectShape::filled(rect, t.radius("control"), Color32::WHITE)
                .with_texture(texture.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))),
        );
        if let Some(at) = response.interact_pointer_pos()
            && (response.dragged() || response.clicked() || response.drag_started())
        {
            shown.s = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            shown.v = (1.0 - (at.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
            response.request_focus();
        }
        if response.has_focus() {
            let (s, v) = ui.input_mut(|i| {
                let mut moves = (0.0, 0.0);
                // Shift first: a plain arrow's binding takes the shifted key too
                for (modifiers, step) in [(Modifiers::SHIFT, 0.1), (Modifiers::NONE, 0.01)] {
                    if i.consume_key(modifiers, Key::ArrowLeft) {
                        moves.0 -= step;
                    }
                    if i.consume_key(modifiers, Key::ArrowRight) {
                        moves.0 += step;
                    }
                    if i.consume_key(modifiers, Key::ArrowUp) {
                        moves.1 += step;
                    }
                    if i.consume_key(modifiers, Key::ArrowDown) {
                        moves.1 -= step;
                    }
                }
                moves
            });
            shown.s = (shown.s + s).clamp(0.0, 1.0);
            shown.v = (shown.v + v).clamp(0.0, 1.0);
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
            ui.painter().rect_stroke(
                rect,
                t.radius("control"),
                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                StrokeKind::Outside,
            );
        }
        let said = self
            .words
            .area_value
            .replace("{saturation}", &((shown.s * 100.0).round() as i32).to_string())
            .replace("{brightness}", &((shown.v * 100.0).round() as i32).to_string());
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, &self.words.area);
            info.value = Some(f64::from((shown.s * 100.0).round()));
            info.current_text_value = Some(said.clone());
            info
        });
        let mark = pos2(
            rect.left() + shown.s * rect.width(),
            rect.top() + (1.0 - shown.v) * rect.height(),
        );
        paint_dot(ui, t, mark, 14.0, color_of(&from_hsv(*shown)));
    }

    /// The hue strip and its thumb, moved by the pointer and the arrows.
    fn hue(&self, ui: &mut Ui, t: &crate::Tokens, shown: &mut Hsv) {
        let (control, response) = ui.allocate_exact_size(vec2(224.0, 16.0), Sense::click_and_drag());
        let strip = Rect::from_center_size(control.center(), vec2(control.width(), 12.0));
        ui.painter().add(
            RectShape::filled(strip, CornerRadius::same(6), Color32::WHITE).with_texture(
                hue_texture(ui.ctx()).id(),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            ),
        );
        // the thumb stays inside the strip's ends, as `thumbAlignment="edge"`
        let (start, end) = (control.left() + 8.0, control.right() - 8.0);
        if let Some(at) = response.interact_pointer_pos()
            && (response.dragged() || response.clicked() || response.drag_started())
        {
            shown.h = ((at.x - start) / (end - start)).clamp(0.0, 1.0) * 359.0;
            response.request_focus();
        }
        if response.has_focus() {
            let by = ui.input_mut(|i| {
                let mut by = 0.0;
                for (modifiers, step) in [(Modifiers::SHIFT, 10.0), (Modifiers::NONE, 1.0)] {
                    if i.consume_key(modifiers, Key::ArrowLeft) || i.consume_key(modifiers, Key::ArrowDown) {
                        by -= step;
                    }
                    if i.consume_key(modifiers, Key::ArrowRight) || i.consume_key(modifiers, Key::ArrowUp) {
                        by += step;
                    }
                }
                by
            });
            shown.h = (shown.h + by).clamp(0.0, 359.0);
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
        }
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, &self.words.hue);
            info.value = Some(f64::from(shown.h.round()));
            info
        });
        let at = pos2(start + shown.h / 359.0 * (end - start), control.center().y);
        let pure = color_of(&from_hsv(Hsv {
            h: shown.h,
            s: 1.0,
            v: 1.0,
        }));
        paint_dot(ui, t, at, 16.0, pure);
        if response.has_focus() {
            ui.painter().circle_stroke(
                at,
                8.0 + t.length("focus-ring-width") / 2.0,
                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
            );
        }
    }

    /// The alpha strip, 12 tall: the color from clear to opaque over a checkerboard, its thumb moved
    /// by the pointer and the arrows a percent at a time, ten with Shift.
    fn alpha_strip(&self, ui: &mut Ui, t: &crate::Tokens, shown: Hsv, alpha: &mut f32) {
        let (control, response) = ui.allocate_exact_size(vec2(224.0, 16.0), Sense::click_and_drag());
        let strip = Rect::from_center_size(control.center(), vec2(control.width(), 12.0));
        paint_checker(ui.painter(), t, strip);
        let opaque = color_of(&from_hsv(shown));
        let clear = Color32::from_rgba_unmultiplied(opaque.r(), opaque.g(), opaque.b(), 0);
        let mut mesh = egui::Mesh::default();
        for (at, color) in [
            (strip.left_top(), clear),
            (strip.right_top(), opaque),
            (strip.right_bottom(), opaque),
            (strip.left_bottom(), clear),
        ] {
            mesh.colored_vertex(at, color);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(mesh);
        let (start, end) = (control.left() + 8.0, control.right() - 8.0);
        if let Some(at) = response.interact_pointer_pos()
            && (response.dragged() || response.clicked() || response.drag_started())
        {
            *alpha = (((at.x - start) / (end - start)).clamp(0.0, 1.0) * 100.0).round() / 100.0;
            response.request_focus();
        }
        if response.has_focus() {
            let by = ui.input_mut(|i| {
                let mut by = 0.0;
                for (modifiers, step) in [(Modifiers::SHIFT, 10.0), (Modifiers::NONE, 1.0)] {
                    if i.consume_key(modifiers, Key::ArrowLeft) || i.consume_key(modifiers, Key::ArrowDown) {
                        by -= step;
                    }
                    if i.consume_key(modifiers, Key::ArrowRight) || i.consume_key(modifiers, Key::ArrowUp) {
                        by += step;
                    }
                }
                by
            });
            *alpha = ((*alpha * 100.0).round() + by).clamp(0.0, 100.0) / 100.0;
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
        }
        let percent = (*alpha * 100.0).round();
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, &self.words.alpha);
            info.value = Some(f64::from(percent));
            info.current_text_value = Some(format!("{percent}%"));
            info
        });
        let at = pos2(start + *alpha * (end - start), control.center().y);
        paint_dot(ui, t, at, 16.0, color_of(&with_alpha(&from_hsv(shown), *alpha)));
        if response.has_focus() {
            ui.painter().circle_stroke(
                at,
                8.0 + t.length("focus-ring-width") / 2.0,
                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
            );
        }
    }

    /// The alpha as a whole percent typed beside the hex, after a rule in `input`: the arrows step
    /// it by one, ten with Shift; what is not a percent from 0 to 100 is written back once left.
    /// The color with its new alpha, when it changed.
    fn percent(&self, ui: &mut Ui, t: &crate::Tokens, place: Rect, held: &mut Held) -> Option<String> {
        // with no color the box stands empty and takes nothing
        let color = self.value.clone();
        let spec = self.size.text(t);
        let shown = color
            .as_deref()
            .map(|color| ((alpha_of(color) * 100.0).round() as i32).to_string())
            .unwrap_or_default();
        let mut text = held.percent.clone().unwrap_or_else(|| shown.clone());
        ui.painter().vline(
            place.left(),
            (place.top() + 1.0)..=(place.bottom() - 1.0),
            Stroke::new(1.0, t.color("input")),
        );
        let sign = ui
            .painter()
            .layout_no_wrap("%".into(), spec.font(), t.color("muted-foreground"));
        let sign_at = pos2(
            place.right() - 2.0 - sign.size().x,
            place.center().y - sign.size().y / 2.0,
        );
        let figures = Rect::from_min_max(
            pos2(place.left() + 6.0, place.top() + 1.0),
            pos2(sign_at.x, place.bottom() - 1.0),
        );
        ui.painter().galley(sign_at, sign, t.color("muted-foreground"));
        // one line of the figures, centered on the frame, not egui's least height for a control
        let response = ui
            .scope_builder(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_center_size(
                        figures.center(),
                        vec2(figures.width(), spec.line_height),
                    ))
                    .layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)),
                |ui| {
                    ui.spacing_mut().interact_size.y = 0.0;
                    ui.add(
                        egui::TextEdit::singleline(&mut text)
                            .font(spec.font())
                            .text_color(t.color("foreground"))
                            .frame(egui::Frame::NONE)
                            .margin(Margin::ZERO)
                            .align(egui::Align2::RIGHT_CENTER)
                            .desired_width(figures.width())
                            .interactive(color.is_some()),
                    )
                },
            )
            .inner;
        let response = response.accessible_name(&self.words.alpha);
        let mut next = None;
        if response.has_focus() {
            let steps = ui.input_mut(|i| {
                let mut steps = 0;
                for (modifiers, by) in [(Modifiers::SHIFT, 10), (Modifiers::NONE, 1)] {
                    if i.consume_key(modifiers, Key::ArrowUp) {
                        steps += by;
                    }
                    if i.consume_key(modifiers, Key::ArrowDown) {
                        steps -= by;
                    }
                }
                steps
            });
            if steps != 0 {
                let at: i32 = text.trim().parse().unwrap_or_else(|_| shown.parse().unwrap_or(100));
                text = (at + steps).clamp(0, 100).to_string();
            }
        }
        let typed = text
            .trim()
            .trim_end_matches('%')
            .parse::<f32>()
            .ok()
            .filter(|p| (0.0..=100.0).contains(p));
        if let Some(percent) = typed
            && let Some(color) = &color
            && text != shown
        {
            let color = with_alpha(color, percent / 100.0);
            if Some(&color) != self.value.as_ref() {
                next = Some(color);
            }
        }
        held.percent = response.has_focus().then_some(text);
        next
    }

    /// The swatches in a grid of eight, 6 apart; the one that is the value ringed.
    fn swatch_grid(&self, ui: &mut Ui, t: &crate::Tokens, current: &str, shown: &mut Hsv) {
        let side = (224.0 - 7.0 * 6.0) / 8.0;
        let rows = self.swatches.len().div_ceil(8);
        let (rect, group) = ui.allocate_exact_size(
            vec2(224.0, rows as f32 * side + (rows.saturating_sub(1)) as f32 * 6.0),
            Sense::hover(),
        );
        group.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &self.words.swatches));
        for (index, swatch) in self.swatches.iter().enumerate() {
            let (row, column) = (index / 8, index % 8);
            let square = Rect::from_min_size(
                pos2(
                    rect.left() + column as f32 * (side + 6.0),
                    rect.top() + row as f32 * (side + 6.0),
                ),
                vec2(side, side),
            );
            let Some(color) = read_color(&swatch.value) else {
                continue;
            };
            let chosen = self.value.is_some() && color == current[..7];
            let hit = ui.interact(square, self.id.with(("swatch", index)), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, &swatch.name));
            let radius = t.radius("control");
            ui.painter().rect_filled(square, radius, color_of(&color));
            ui.painter().rect_stroke(
                square,
                radius,
                Stroke::new(1.0, t.color_at("foreground", 0.15)),
                StrokeKind::Inside,
            );
            if chosen {
                // ringed 2 in foreground, 2 off on the popover's ground
                ui.painter().rect_stroke(
                    square.expand(2.0),
                    CornerRadius::from(radius.nw.saturating_add(2)),
                    Stroke::new(2.0, t.color("popover")),
                    StrokeKind::Inside,
                );
                ui.painter().rect_stroke(
                    square.expand(2.0),
                    CornerRadius::from(radius.nw.saturating_add(2)),
                    Stroke::new(2.0, t.color("foreground")),
                    StrokeKind::Outside,
                );
            }
            if hit.has_focus() {
                ui.painter().rect_stroke(
                    square,
                    radius,
                    Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                    StrokeKind::Inside,
                );
            }
            let hit = super::tooltip(hit, swatch.name.clone());
            if hit.clicked() {
                *shown = to_hsv(&color);
            }
        }
    }
}

/// A round mark `size` across in `color`, edged 2 in `background` and ringed 1 in `foreground` at
/// 40 percent, as the area's mark and the hue's thumb.
fn paint_dot(ui: &Ui, t: &crate::Tokens, at: egui::Pos2, size: f32, color: Color32) {
    let radius = size / 2.0;
    ui.painter()
        .circle_filled(at, radius + 1.0, t.color_at("foreground", 0.4));
    ui.painter().circle_filled(at, radius, t.color("background"));
    ui.painter().circle_filled(at, radius - 2.0, color);
}

/// The area's picture for a hue: across, saturation from white; up, brightness from black.
fn area_texture(ctx: &egui::Context, hue: f32) -> TextureHandle {
    let key = Id::unique("sokkel-color-area");
    let hue_key = (hue * 10.0).round() as i32;
    if let Some((at, texture)) = ctx.data(|d| d.get_temp::<(i32, TextureHandle)>(key))
        && at == hue_key
    {
        return texture;
    }
    let (width, height) = (64, 64);
    let mut image = ColorImage::filled([width, height], Color32::BLACK);
    for y in 0..height {
        for x in 0..width {
            let hsv = Hsv {
                h: hue,
                s: x as f32 / (width - 1) as f32,
                v: 1.0 - y as f32 / (height - 1) as f32,
            };
            image.pixels_mut()[y * width + x] = color_of(&from_hsv(hsv));
        }
    }
    let texture = ctx.load_texture("sokkel-color-area", image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(key, (hue_key, texture.clone())));
    texture
}

/// The hue strip's picture: the hues around the circle.
fn hue_texture(ctx: &egui::Context) -> TextureHandle {
    let key = Id::unique("sokkel-color-hue");
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(key)) {
        return texture;
    }
    let width = 360;
    let mut image = ColorImage::filled([width, 1], Color32::BLACK);
    for (x, pixel) in image.pixels_mut().iter_mut().enumerate() {
        *pixel = color_of(&from_hsv(Hsv {
            h: x as f32,
            s: 1.0,
            v: 1.0,
        }));
    }
    let texture = ctx.load_texture("sokkel-color-hue", image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(key, texture.clone()));
    texture
}

#[cfg(test)]
mod tests {
    use super::{Hsv, from_hsv, read_color, to_hsv};

    #[test]
    fn colors_are_read_as_the_web_reads_them() {
        assert_eq!(read_color("#1A8"), Some("#11aa88".into()));
        assert_eq!(read_color("006aa0"), Some("#006aa0".into()));
        assert_eq!(read_color("rgb(0, 106, 160)"), Some("#006aa0".into()));
        assert_eq!(read_color("rgb(0 106 160)"), Some("#006aa0".into()));
        assert_eq!(read_color("rgb(256, 0, 0)"), None);
        assert_eq!(read_color("teal"), None);
        assert_eq!(read_color("#12345"), None);
    }

    #[test]
    fn colors_with_alpha_are_read_as_the_web_reads_them() {
        use super::{alpha_of, read_color_alpha, with_alpha};
        assert_eq!(read_color_alpha("#1a8"), Some("#11aa88ff".into()));
        assert_eq!(read_color_alpha("#1a88"), Some("#11aa8888".into()));
        assert_eq!(read_color_alpha("#006aa066"), Some("#006aa066".into()));
        assert_eq!(read_color_alpha("rgba(0, 106, 160, 0.4)"), Some("#006aa066".into()));
        assert_eq!(read_color_alpha("rgb(0 106 160 / 40%)"), Some("#006aa066".into()));
        assert_eq!(read_color_alpha("rgb(0 106 160 / 2)"), None);
        assert_eq!(with_alpha("#006aa0", 0.4), "#006aa066");
        assert!((alpha_of("#006aa066") - 0.4).abs() < 0.01);
        assert_eq!(alpha_of("#006aa0"), 1.0);
    }

    #[test]
    fn hsv_goes_there_and_back() {
        for hex in ["#006aa0", "#c92f33", "#ffffff", "#000000", "#7f7f7f"] {
            assert_eq!(from_hsv(to_hsv(hex)), hex);
        }
        assert_eq!(
            from_hsv(Hsv {
                h: 120.0,
                s: 1.0,
                v: 1.0
            }),
            "#00ff00"
        );
    }
}
