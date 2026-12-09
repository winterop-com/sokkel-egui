//! Two, three or four numbers in one row, after sokkel-ui's `VectorField`.

use egui::{Align2, CornerRadius, Id, Rect, Response, Sense, Ui, pos2, vec2};

use super::scrub::{ScrubRange, scrub};
use super::{FieldSize, NumberField};
use crate::tokens;

/// The axes a vector has, as sokkel-ui's `VectorAxes`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VectorAxes {
    Xy,
    #[default]
    Xyz,
    Xyzw,
}

impl VectorAxes {
    /// How many numbers the vector holds.
    pub fn count(self) -> usize {
        match self {
            Self::Xy => 2,
            Self::Xyz => 3,
            Self::Xyzw => 4,
        }
    }
}

/// The words a vector field says: each axis's name, which names its number
/// (`vectorField.x` to `vectorField.w`).
#[derive(Clone, Debug)]
pub struct VectorFieldWords {
    pub x: String,
    pub y: String,
    pub z: String,
    pub w: String,
}

impl Default for VectorFieldWords {
    fn default() -> Self {
        Self {
            x: "X".into(),
            y: "Y".into(),
            z: "Z".into(),
            w: "W".into(),
        }
    }
}

/// Two, three or four numbers in one row, as an inspector writes a position, a rotation or a
/// scale, after sokkel-ui's `VectorField`: equal columns 4 apart filling the row, each axis a
/// number field drawn bare behind a 16 wide tag (28 below md) in its axis color (`axis-x` red, `axis-y` green,
/// `axis-z` blue, `axis-w` violet), its letter in `text.2xs` semibold in the code face in
/// `on-fill`. A drag sideways on a tag scrubs that axis, a `step` a pixel and a tenth of one with
/// Shift; the arrows step the focused axis, ten steps with Shift or with Page Up and Page Down. An
/// axis emptied keeps its number, and writes it again once left. Each field is named by the label
/// and its axis (`Position X`).
#[must_use = "draw it with `show`"]
pub struct VectorField<'a> {
    id: Id,
    label: String,
    value: &'a mut [f64],
    axes: VectorAxes,
    step: f64,
    precision: Option<usize>,
    size: FieldSize,
    enabled: bool,
    read_only: bool,
    words: VectorFieldWords,
}

impl<'a> VectorField<'a> {
    /// `value` holds a number for each axis; an axis past its end reads as 0 and is not written.
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut [f64]) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            axes: VectorAxes::Xyz,
            step: 0.1,
            precision: None,
            size: FieldSize::Md,
            enabled: true,
            read_only: false,
            words: VectorFieldWords::default(),
        }
    }

    /// Two, three or four axes: three by default.
    pub fn axes(mut self, axes: VectorAxes) -> Self {
        self.axes = axes;
        self
    }

    /// How far an arrow key moves an axis, and a drag on its tag a pixel: 0.1 by default.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// How many decimals each number is written with; as typed when not given.
    pub fn precision(mut self, decimals: usize) -> Self {
        self.precision = Some(decimals);
        self
    }

    /// The fields' height and text: `Md` in a form, `Sm` and `Xs` in a dense row such as a
    /// property row's.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Off, as the web's `disabled`: the fields disabled, the tags faded and no longer scrubbing.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The numbers read and copied, never changed; the tags do not scrub.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn words(mut self, words: VectorFieldWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the vector; the response says whether any axis changed.
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let count = self.axes.count();
        let gap = 4.0;
        // below md the axes wrap so each has room for its number, behind a tag wide enough for a
        // finger: two side by side, three one under another, four two by two
        let phone = super::is_phone(ui.ctx());
        let tag = if phone { 28.0 } else { 16.0 };
        let columns = match (phone, self.axes) {
            (false, _) => count,
            (true, VectorAxes::Xyz) => 1,
            (true, _) => 2,
        };
        let lines = count.div_ceil(columns);
        let width = ui.available_width();
        let column = ((width - gap * (columns - 1) as f32) / columns as f32).max(tag + 24.0);
        let height = self.size.height(ui.ctx(), &t);
        let (rect, mut group) = ui.allocate_exact_size(
            vec2(
                column * columns as f32 + gap * (columns - 1) as f32,
                height * lines as f32 + gap * (lines - 1) as f32,
            ),
            Sense::hover(),
        );
        group.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, self.enabled, &self.label));
        let names = [&self.words.x, &self.words.y, &self.words.z, &self.words.w];
        let grounds = ["axis-x", "axis-y", "axis-z", "axis-w"];
        let scrubs = self.enabled && !self.read_only && ui.is_enabled();
        let range = ScrubRange::new(self.step);
        let precision = self.precision;
        let mut changed = false;
        for at in 0..count {
            let left = rect.left() + (at % columns) as f32 * (column + gap);
            let top = rect.top() + (at / columns) as f32 * (height + gap);
            let tag_rect = Rect::from_min_size(pos2(left, top), vec2(tag, height));
            let field_rect = Rect::from_min_max(pos2(tag_rect.right(), top), pos2(left + column, top + height));
            let mut number = self.value.get(at).copied().unwrap_or(0.0);
            let before = number;
            // the tag scrubs its axis before the field writes it
            let handle = ui.interact(
                tag_rect,
                self.id.with(("tag", at)),
                if scrubs {
                    Sense::click_and_drag()
                } else {
                    Sense::hover()
                },
            );
            if scrubs && let Some(next) = scrub(ui, &handle, Some(number), range).value {
                number = next;
            }
            let mut field = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(field_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            let mut field_number = NumberField::new(
                self.id.with(("axis", at)),
                format!("{} {}", self.label, names[at]),
                &mut number,
            )
            .bare(true)
            .size(self.size)
            .step(self.step)
            .enabled(self.enabled)
            .read_only(self.read_only)
            .square_start(true)
            .keep_emptied(true)
            .focus_from_row(at == 0)
            .width(field_rect.width());
            if let Some(places) = precision {
                field_number = field_number.format(move |v| format!("{v:.places$}"));
            }
            field.add(field_number);
            // the tag, over the field's start edge, which it stands against
            let painter = ui.painter();
            let corners = t.radius("control");
            let ground = t.color(grounds[at]);
            let faded = if self.enabled {
                1.0
            } else {
                t.number("disabled-opacity").unwrap_or(super::DISABLED)
            };
            painter.rect_filled(
                tag_rect.with_max_x(tag_rect.right() + 1.0),
                CornerRadius {
                    ne: 0,
                    se: 0,
                    ..corners
                },
                ground.gamma_multiply(faded),
            );
            let tiny = t.text("2xs");
            let semibold = t.weight(crate::Weight::Semibold);
            let face = crate::mono_font(ui.ctx(), crate::mono_size(&t, tiny.size), semibold);
            painter.text(
                tag_rect.center(),
                Align2::CENTER_CENTER,
                names[at],
                face,
                t.color("on-fill").gamma_multiply(faded),
            );
            if number != before {
                if let Some(slot) = self.value.get_mut(at) {
                    *slot = number;
                }
                changed = true;
            }
        }
        if changed {
            group.mark_changed();
        }
        group
    }
}
