//! An inspector's rows, after sokkel-ui's `PropertyGroup` and `PropertyRow`.

use egui::{Align, Id, Layout, Rect, Sense, Shape, TextWrapMode, Ui, UiBuilder, WidgetText, pos2, vec2};

use super::scrub::rows_id;
use crate::tokens;

/// One step of the spacing scale (`--spacing`, a quarter rem): a label width is counted in these.
const SPACING: f32 = 4.0;

/// The label column's width alone, outside a group: 24 steps, 96 (`PROPERTY_LABEL_WIDTH`).
pub const PROPERTY_LABEL_WIDTH: f32 = 24.0;

/// Where the groups being drawn keep their label widths, the innermost last.
fn groups_id() -> Id {
    Id::unique("sokkel-property-groups")
}

/// Property rows stacked 4 apart, as in an inspector's section, after sokkel-ui's
/// `PropertyGroup`: every row in it, nested or not, takes its label column's width, so every
/// control starts at the same line.
pub struct PropertyGroup {
    label_width: f32,
}

impl Default for PropertyGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyGroup {
    pub fn new() -> Self {
        Self {
            label_width: PROPERTY_LABEL_WIDTH,
        }
    }

    /// The label column's width for every row in it, in steps of the spacing scale: 24 (96) by
    /// default.
    pub fn label_width(mut self, steps: f32) -> Self {
        self.label_width = steps;
        self
    }

    pub fn show<R>(self, ui: &mut Ui, rows: impl FnOnce(&mut Ui) -> R) -> R {
        let width = self.label_width * SPACING;
        ui.data_mut(|d| d.get_temp_mut_or_default::<Vec<f32>>(groups_id()).push(width));
        let out = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                rows(ui)
            })
            .inner;
        ui.data_mut(|d| {
            d.get_temp_mut_or_default::<Vec<f32>>(groups_id()).pop();
        });
        out
    }
}

/// How tall a property row stands at least, as sokkel-ui's `PropertyRow` `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PropertyRowSize {
    /// An extra small control's height, `control-xs`, for a denser inspector.
    Xs,
    /// A small control's height, `control-sm`.
    #[default]
    Sm,
}

/// A compact row of an inspector, after sokkel-ui's `PropertyRow`: the property's name in
/// `text.xs` and `muted-foreground` in a label column as wide as its [`PropertyGroup`] sets (96
/// alone), on one line and cut short with an ellipsis, and its control filling the rest, 8 after
/// it, the two centered on each other. A [`NumberField`](super::NumberField) with `scrub` drawn
/// `bare` in it makes the label its scrub handle: a sideways arrow under the pointer, the label
/// underlined dotted in `faint` at 60 percent, its ink `foreground` under the pointer.
pub struct PropertyRow {
    label: String,
    size: PropertyRowSize,
    id: Option<Id>,
    target: Option<Id>,
    hint: Option<String>,
    required: bool,
    mono: bool,
}

impl PropertyRow {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: PropertyRowSize::Sm,
            id: None,
            target: None,
            hint: None,
            required: false,
            mono: false,
        }
    }

    /// A star in `critical-ink` after the name, for a property that must be given, as a schema
    /// form's row marks it.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The name in the code face, as a schema form writes a property's key when it has no title.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// What the property is, in a tooltip on its name, as the web's label given a `title`.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn size(mut self, size: PropertyRowSize) -> Self {
        self.size = size;
        self
    }

    /// An id of its own, where two rows in one place share a label.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id = Some(Id::unique(salt));
        self
    }

    /// The control the label names, as the web's `htmlFor`: a press on the label focuses the
    /// widget with this id. A [`NumberField`](super::NumberField) or a
    /// [`VectorField`](super::VectorField) drawn in the row takes the press without it; without
    /// either the label is text beside a group of controls.
    pub fn label_for(mut self, id: Id) -> Self {
        self.target = Some(id);
        self
    }

    pub fn show<R>(self, ui: &mut Ui, control: impl FnOnce(&mut Ui) -> R) -> R {
        let t = tokens(ui.ctx());
        let id = ui.scope_id().with(("sokkel-property-row", self.id, &self.label));
        let label_width = ui
            .data(|d| d.get_temp::<Vec<f32>>(groups_id()))
            .and_then(|widths| widths.last().copied())
            .unwrap_or(PROPERTY_LABEL_WIDTH * SPACING);
        let least = t.density(match self.size {
            PropertyRowSize::Xs => "control-xs",
            PropertyRowSize::Sm => "control-sm",
        });
        let gap = 8.0;
        // below md a sm row stands its items at the start, its label a finger tall and its control
        // centered in a column at least a finger tall: a one-line control on the label's line, a
        // taller one with the label beside its first line
        let phone = self.size == PropertyRowSize::Sm && super::is_phone(ui.ctx());
        let finger = t.length("spacing-finger");
        let column_least = if phone { finger.max(least) } else { least };
        let room = ui.available_rect_before_wrap();
        let width = room.width();
        let label_width = label_width.min(width);
        // the row as tall as it stood last frame, to center the label on it before its control draws
        let tall: f32 = ui.data(|d| d.get_temp(id.with("tall"))).unwrap_or(least);
        // a scrubbing field in the row last frame makes the label a handle
        let scrubs: bool = ui.data_mut(|d| d.remove_temp(id.with("scrubs"))).unwrap_or(false);
        // a control in the row that takes a press on the label last frame, or the one it names
        let focusable: bool =
            self.target.is_some() || ui.data_mut(|d| d.remove_temp(id.with("focusable"))).unwrap_or(false);
        let label_rect = Rect::from_min_size(room.min, vec2(label_width, if phone { finger } else { tall }));
        let label = ui.interact(
            label_rect,
            id.with("label"),
            if scrubs {
                Sense::click_and_drag()
            } else if focusable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if label.clicked() {
            match self.target {
                Some(target) => ui.memory_mut(|m| m.request_focus(target)),
                // the control drawn in the row takes it, unless the press ended a scrub
                None => ui.data_mut(|d| {
                    d.insert_temp(id.with("focus"), true);
                }),
            }
        }
        label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.label));
        let label = match &self.hint {
            Some(hint) => label.on_hover_text(hint),
            None => label,
        };
        ui.data_mut(|d| {
            d.insert_temp(id.with("label"), label.clone());
            d.get_temp_mut_or_default::<Vec<Id>>(rows_id()).push(id);
        });
        let control_rect = Rect::from_min_size(
            pos2(room.left() + label_width + gap, room.top()),
            vec2((width - label_width - gap).max(0.0), least),
        );
        let mut column = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("control"))
                .max_rect(control_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        // a control shorter than its column stands centered in it, by its height last frame
        let control_key = id.with("control-tall");
        let control_tall: f32 = ui.data(|d| d.get_temp(control_key)).unwrap_or(least);
        let offset = ((column_least - control_tall) / 2.0).max(0.0).round();
        column.add_space(offset);
        let top = column.cursor().top();
        let out = control(&mut column);
        let drawn = (column.min_rect().bottom() - top).max(0.0);
        if drawn != control_tall {
            ui.data_mut(|d| d.insert_temp(control_key, drawn));
            ui.ctx().request_repaint();
        }
        ui.data_mut(|d| {
            d.get_temp_mut_or_default::<Vec<Id>>(rows_id()).pop();
        });
        let height = column.min_rect().height().max(column_least);
        if height != tall {
            ui.data_mut(|d| d.insert_temp(id.with("tall"), height));
            ui.ctx().request_repaint();
        }
        let row = Rect::from_min_size(room.min, vec2(width, height));
        ui.allocate_rect(row, Sense::hover());
        // the name, centered on the row, cut short with an ellipsis
        let lit = scrubs && (label.hovered() || label.dragged());
        let ink = t.color(if lit { "foreground" } else { "muted-foreground" });
        let xs = t.text("xs");
        let star = self.required.then(|| {
            ui.painter()
                .layout_no_wrap(" *".to_owned(), xs.font(), t.color("critical-ink"))
        });
        let star_width = star.as_ref().map_or(0.0, |g| g.size().x);
        let name = if self.mono {
            let font = crate::mono_font(ui.ctx(), crate::mono_small_size(&t, xs.size), 400.0);
            egui::RichText::new(&self.label).font(font)
        } else {
            xs.rich(&self.label)
        };
        let galley = WidgetText::from(name).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (label_width - star_width).max(0.0),
            xs.font(),
        );
        let middle = if phone { label_rect.center().y } else { row.center().y };
        let top = middle - galley.size().y / 2.0;
        let text = Rect::from_min_size(pos2(row.left(), top), galley.size());
        ui.painter().galley(text.min, galley, ink);
        if let Some(star) = star {
            let at = pos2(text.right(), middle - star.size().y / 2.0);
            ui.painter().galley(at, star, t.color("critical-ink"));
        }
        if scrubs {
            // underlined dotted in faint at 60 percent, 3 under the text
            let y = middle + xs.size / 2.0 + 3.0;
            ui.painter().extend(Shape::dotted_line(
                &[pos2(text.left(), y), pos2(text.right(), y)],
                t.color_at("faint", 0.6),
                2.0,
                0.5,
            ));
        }
        out
    }
}
