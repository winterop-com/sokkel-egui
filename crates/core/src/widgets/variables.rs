//! A dashboard's variables, after sokkel-ui's `VariablesBar`: each a chip of its label and its
//! choice, in a bar that wraps, with the app's controls at its end.

use egui::{Galley, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetText, pos2, vec2};
use std::sync::Arc;

use crate::{Select, Switch, TextRole, Tokens, tokens};

/// The chip's height: `control-sm`, and at least a finger on a phone, its select then as tall.
fn chip_height(ui: &Ui, t: &Tokens) -> f32 {
    super::finger_tall(ui.ctx(), t, t.density("control-sm"))
}

/// The label's words, in `text.xs` at medium weight.
fn label_galley(ui: &Ui, t: &Tokens, label: &str) -> Arc<Galley> {
    WidgetText::from(
        TextRole::Help
            .rich(t, label)
            .variation("wght", t.weight(crate::Weight::Medium)),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Help.font(t),
    )
}

/// The room a select's choice takes: the choice shown, 8 before it and the chevron's 30 after
/// (the room the select leaves it), never under 96, as the web's trigger sizes itself to its value.
fn choice_width(ui: &Ui, t: &Tokens, chosen: usize, options: &[String]) -> f32 {
    let shown = options.get(chosen).map_or(0.0, |o| {
        ui.painter()
            .layout_no_wrap(o.clone(), TextRole::Help.font(t), t.color("foreground"))
            .size()
            .x
    });
    (8.0 + shown + 30.0).max(96.0)
}

/// The switch's size, small.
fn switch_size(t: &Tokens) -> egui::Vec2 {
    vec2(
        t.length("spacing-switch-width-sm"),
        t.length("spacing-switch-height-sm"),
    )
}

/// Paints a chip's ground and its label on the secondary ground with its rule, answering where
/// its control goes.
fn chip_label(ui: &Ui, t: &Tokens, rect: Rect, name: Arc<Galley>) -> Rect {
    let radius = t.radius("control");
    let painter = ui.painter();
    painter.rect_filled(rect, radius, t.color("field"));
    let label_rect = Rect::from_min_size(rect.min, vec2(8.0 + name.size().x + 8.0, rect.height()));
    painter.rect_filled(
        label_rect,
        egui::CornerRadius { ne: 0, se: 0, ..radius },
        t.color("secondary"),
    );
    painter.vline(
        label_rect.right() + 0.5,
        rect.y_range(),
        Stroke::new(1.0, t.color("border")),
    );
    painter.galley(
        pos2(label_rect.left() + 8.0, rect.center().y - name.size().y / 2.0),
        name,
        t.color("muted-foreground"),
    );
    Rect::from_min_max(pos2(label_rect.right() + 1.0, rect.top()), rect.max)
}

fn chip_edge(ui: &Ui, t: &Tokens, rect: Rect) {
    ui.painter().rect_stroke(
        rect,
        t.radius("control"),
        Stroke::new(1.0, t.color("border")),
        StrokeKind::Inside,
    );
}

fn select_at(ui: &mut Ui, rect: Rect, label: &str, chosen: &mut usize, options: &[String]) -> Response {
    let t = tokens(ui.ctx());
    let place = chip_label(ui, &t, rect, label_galley(ui, &t, label));
    let response = ui.put(
        place,
        Select::new(chosen, options.iter().cloned(), label)
            .small(true)
            .bare(true)
            .width(place.width()),
    );
    chip_edge(ui, &t, rect);
    response
}

fn toggle_at(ui: &mut Ui, rect: Rect, label: &str, on: &mut bool) -> Response {
    let t = tokens(ui.ctx());
    let place = chip_label(ui, &t, rect, label_galley(ui, &t, label));
    let switch = switch_size(&t);
    let at = Rect::from_center_size(pos2(place.left() + 8.0 + switch.x / 2.0, rect.center().y), switch);
    let response = ui.put(at, Switch::new(on, label).small(true));
    chip_edge(ui, &t, rect);
    response
}

/// One variable as a chip, as sokkel-ui's `VariablesBar` draws a select: `control-sm` tall (at
/// least a finger on a phone) in the field's ground and the border, its label on the secondary
/// ground with a rule after it, then the choice shown, at least 96 wide. The select's response
/// says when the choice changed. [`VariablesBar`] lays a row of them out.
pub fn variable_select(ui: &mut Ui, label: &str, chosen: &mut usize, options: &[String]) -> Response {
    let t = tokens(ui.ctx());
    let width = Variable::select(label, chosen, options).width(ui, &t);
    let (rect, _) = ui.allocate_exact_size(vec2(width, chip_height(ui, &t)), Sense::hover());
    select_at(ui, rect, label, chosen, options)
}

/// One toggle as a chip, as sokkel-ui's `VariablesBar` draws a toggle: the label on the secondary
/// ground with a rule after it, then a small switch 8 in from either side. The switch's response
/// says when it changed.
pub fn variable_toggle(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    let t = tokens(ui.ctx());
    let width = Variable::toggle(label, on).width(ui, &t);
    let (rect, _) = ui.allocate_exact_size(vec2(width, chip_height(ui, &t)), Sense::hover());
    toggle_at(ui, rect, label, on)
}

/// A dashboard variable, as the web's `Variable`: a dropdown of choices, or a toggle.
pub enum Variable<'a> {
    Select {
        label: String,
        chosen: &'a mut usize,
        options: &'a [String],
    },
    Toggle {
        label: String,
        on: &'a mut bool,
    },
}

impl<'a> Variable<'a> {
    /// A dropdown variable: `chosen` indexes `options`, as a [`Select`] holds it.
    pub fn select(label: impl Into<String>, chosen: &'a mut usize, options: &'a [String]) -> Self {
        Self::Select {
            label: label.into(),
            chosen,
            options,
        }
    }

    /// A toggle variable.
    pub fn toggle(label: impl Into<String>, on: &'a mut bool) -> Self {
        Self::Toggle {
            label: label.into(),
            on,
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::Select { label, .. } | Self::Toggle { label, .. } => label,
        }
    }

    /// The chip's width: the label 8 across, its rule, then the select or the switch 8 in.
    fn width(&self, ui: &Ui, t: &Tokens) -> f32 {
        let label = 8.0 + label_galley(ui, t, self.label()).size().x + 8.0 + 1.0;
        label
            + match self {
                Self::Select { chosen, options, .. } => choice_width(ui, t, **chosen, options),
                Self::Toggle { .. } => 8.0 + switch_size(t).x + 8.0,
            }
    }

    fn show_at(self, ui: &mut Ui, rect: Rect) -> Response {
        match self {
            Self::Select { label, chosen, options } => select_at(ui, rect, &label, chosen, options),
            Self::Toggle { label, on } => toggle_at(ui, rect, &label, on),
        }
    }
}

/// What a variables bar answered this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VariablesBarResponse {
    /// The variable whose choice or switch changed this frame, by its place in the bar.
    pub changed: Option<usize>,
}

type BarEnd<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// The bar across a dashboard's top, as sokkel-ui's `VariablesBar`: its variables as labeled
/// chips (see [`variable_select`] and [`variable_toggle`]) 6 apart, wrapping onto more lines where
/// the bar is narrow, and at the end of its last line the app's controls (the range picker and the
/// refresh), 6 apart, pushed to the end however short the line; where they do not fit after the
/// last chip they take a line of their own, still at its end.
#[must_use = "draw it with `show`"]
pub struct VariablesBar<'a> {
    id: Id,
    variables: Vec<Variable<'a>>,
    end: Option<BarEnd<'a>>,
}

impl<'a> VariablesBar<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(("sokkel-variables-bar", id_salt)),
            variables: Vec::new(),
            end: None,
        }
    }

    /// The next variable along the bar.
    pub fn variable(mut self, variable: Variable<'a>) -> Self {
        self.variables.push(variable);
        self
    }

    /// The controls at the bar's end, laid left to right 6 apart.
    pub fn end(mut self, end: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.end = Some(Box::new(end));
        self
    }

    pub fn show(self, ui: &mut Ui) -> VariablesBarResponse {
        let t = tokens(ui.ctx());
        let gap = 6.0;
        let height = chip_height(ui, &t);
        let left = ui.cursor().left();
        let top = ui.cursor().top();
        let width = ui.available_width();
        let right = left + width;
        // the chips' places, line by line
        let widths: Vec<f32> = self.variables.iter().map(|v| v.width(ui, &t)).collect();
        let mut places = Vec::with_capacity(widths.len());
        let (mut x, mut y) = (left, top);
        for w in &widths {
            if x > left && x + w > right {
                x = left;
                y += height + gap;
            }
            places.push(Rect::from_min_size(pos2(x, y), vec2(*w, height)));
            x += w + gap;
        }
        // the end's size as it was last drawn on one line, to place it at the end of the last
        // line; wider than the bar, it wraps among itself across the bar's width
        let key = self.id.with("end-size");
        let held: Option<egui::Vec2> = self
            .end
            .is_some()
            .then(|| ui.data(|d| d.get_temp(key)).unwrap_or_default());
        let fits = held.is_some_and(|held| !places.is_empty() && x + held.x <= right);
        // the last line as tall as the end where it stands on it, the chips centered on it
        let last = if fits {
            held.map_or(height, |held| held.y.max(height))
        } else {
            height
        };
        let drop = (last - height) / 2.0;
        let mut response = VariablesBarResponse::default();
        for (i, (variable, rect)) in self.variables.into_iter().zip(places.iter()).enumerate() {
            let rect = if rect.top() == y {
                rect.translate(vec2(0.0, drop))
            } else {
                *rect
            };
            if variable.show_at(ui, rect).changed() {
                response.changed = Some(i);
            }
        }
        let mut bottom = if places.is_empty() { top } else { y + last };
        if let (Some(end), Some(held)) = (self.end, held) {
            let wraps = held.x > width;
            let line_top = if places.is_empty() || fits { y } else { bottom + gap };
            let line = held.y.max(height);
            let start = if wraps { left } else { (right - held.x).max(left) };
            let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(wraps);
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(self.id.with("end"))
                    .max_rect(Rect::from_min_max(pos2(start, line_top), pos2(right, line_top + line)))
                    .layout(layout),
            );
            child.spacing_mut().item_spacing = vec2(gap, gap);
            end(&mut child);
            let drawn = child.min_rect().size();
            if !wraps && (drawn - held).length() > 0.5 {
                ui.data_mut(|d| d.insert_temp(key, drawn));
                ui.ctx().request_discard("a variables bar's end changed size");
            }
            bottom = bottom.max(line_top + drawn.y.max(height));
        }
        ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(right, bottom)), Sense::hover());
        response
    }
}
