use egui::{CornerRadius, Frame, Margin, Response, Stroke, TextEdit, Ui, Widget};

use crate::{TextRole, tokens};

/// A labeled one-line text field: the label, the input (32 tall, `field` ground, `input` edge,
/// `ring` while focused), and help or an error under it.
#[must_use = "add it with `ui.add(...)`"]
pub struct TextField<'a> {
    label: String,
    value: &'a mut String,
    placeholder: Option<String>,
    help: Option<String>,
    error: Option<String>,
    /// Its width; when `None` the room it is given down a column, as the web's `w-full`, and 280 in a row.
    width: Option<f32>,
    /// A text area that grows with its text, at least 112 tall, rather than one line.
    multiline: bool,
}

impl<'a> TextField<'a> {
    pub fn new(label: impl Into<String>, value: &'a mut String) -> Self {
        Self {
            label: label.into(),
            value,
            placeholder: None,
            help: None,
            error: None,
            width: None,
            multiline: false,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// An error: the input's edge turns critical and the error stands in for the help.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// A width of its own, rather than the room it is given.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// A text area that grows with its text, at least 112 tall (`min-h-28`), as the web's
    /// `multiline` field.
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }
}

impl Widget for TextField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        // the room it is given down a column; in a row, 280 unless given a width
        let width = self.width.unwrap_or_else(|| {
            if ui.layout().is_horizontal() {
                280.0
            } else {
                ui.available_width()
            }
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let label = ui.label(TextRole::Label.rich(&t, &self.label).color(t.color("foreground")));
            let mut input = Input::new(self.value).invalid(self.error.is_some());
            input.width = Some(width);
            input.multiline = self.multiline;
            if let Some(placeholder) = &self.placeholder {
                input = input.placeholder(placeholder.clone());
            }
            let response = ui.add(input).labelled_by(label.id);
            match (&self.error, &self.help) {
                (Some(error), _) => {
                    ui.label(TextRole::Help.rich(&t, error).color(t.color("critical-ink")));
                }
                (None, Some(help)) => {
                    ui.label(TextRole::Help.rich(&t, help).color(t.color("muted-foreground")));
                }
                (None, None) => {}
            }
            response
        })
        .inner
    }
}

/// A one-line text input: 32 tall in the control density, the `field` ground and `input` edge, the
/// `ring` edge and a 1px ring while focused, the critical edge when `invalid`.
#[must_use = "add it with `ui.add(...)`"]
pub struct Input<'a> {
    value: &'a mut String,
    placeholder: Option<String>,
    invalid: bool,
    enabled: bool,
    /// Its width; when `None` the room it is given down a column, as the web's `w-full`, and 280 in a row.
    width: Option<f32>,
    /// A text area that grows with its text, at least 112 tall, rather than one line.
    multiline: bool,
    /// Muted words after the text at the input's end, such as a unit.
    suffix: Option<String>,
    /// Muted words before the text at the input's start, such as a currency.
    prefix: Option<String>,
    /// What a screen reader calls it, where no label beside it says.
    name: Option<String>,
    /// Shown, never typed in, on the muted ground, as a worked-out value's `readOnly` input.
    read_only: bool,
    /// The text in the code face, as a code is typed.
    mono: bool,
    /// Its figures all one width (`tabular-nums`), as numbers are typed.
    tabular: bool,
    /// Room kept at the input's end for buttons drawn over it, 4 from its edge.
    end_room: f32,
    /// Its height, inset and text, as the web's field `size`.
    size: FieldSize,
    /// Its start corners square, as a field joined to a tag before it.
    square_start: bool,
    /// As wide as the web's input at its own size, its prefix and suffix around it.
    own_width: bool,
    /// The text's own id, as the web's `id`, which a label names to focus it.
    id: Option<egui::Id>,
}

/// How big a field's frame is, as sokkel-ui's `FieldSize`: `Md` in a form, a control tall with
/// `text.sm`; `Sm` and `Xs` in a dense row such as an inspector's, `control-sm` and `control-xs`
/// tall with `text.xs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FieldSize {
    Xs,
    Sm,
    #[default]
    Md,
}

impl FieldSize {
    /// The frame's height at the density, a finger tall on a phone at `Md` and `Sm`.
    pub fn height(self, ctx: &egui::Context, t: &crate::Tokens) -> f32 {
        match self {
            Self::Md => super::finger_tall(ctx, t, t.density("control")),
            Self::Sm => super::finger_tall(ctx, t, t.density("control-sm")),
            Self::Xs => t.density("control-xs"),
        }
    }

    /// The inset at the frame's sides: 10, 8 and 6.
    pub fn pad_x(self) -> f32 {
        match self {
            Self::Md => 10.0,
            Self::Sm => 8.0,
            Self::Xs => 6.0,
        }
    }

    /// The text: `text.sm` (the body's) at `Md`, `text.xs` below it.
    pub fn text(self, t: &crate::Tokens) -> crate::TextSpec {
        match self {
            Self::Md => t.text("body"),
            Self::Sm | Self::Xs => t.text("xs"),
        }
    }
}

impl<'a> Input<'a> {
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            placeholder: None,
            invalid: false,
            read_only: false,
            enabled: true,
            width: None,
            multiline: false,
            suffix: None,
            prefix: None,
            name: None,
            mono: false,
            tabular: false,
            end_room: 0.0,
            size: FieldSize::Md,
            square_start: false,
            own_width: false,
            id: None,
        }
    }

    /// The id the text takes the focus by, as the web's `id`: a label given it, such as a
    /// [`PropertyRow`](super::PropertyRow)'s `label_for`, focuses the input on a press.
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Its height, inset and text, as the web's field `size`: `Md` by default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Its start corners square, for a field a tag stands before, as a vector field's axis.
    pub fn square_start(mut self, square: bool) -> Self {
        self.square_start = square;
        self
    }

    /// Room kept at the input's end, `room` wide and 4 from its edge, for buttons the caller draws
    /// over it, such as a number field's stepper: the edge's padding is then 4 (`pr-1`) and the
    /// unit, if any, stands 4 before the buttons.
    pub fn end_room(mut self, room: f32) -> Self {
        self.end_room = room.max(0.0);
        self
    }

    /// The text in the code face, as a code is typed (`mono`).
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Its figures all one width, as the web's `tabular-nums`: for numbers such as coordinates.
    pub fn tabular(mut self, tabular: bool) -> Self {
        self.tabular = tabular;
        self
    }

    /// What a screen reader calls the input, where no label beside it says, as the web's
    /// `aria-label`; its placeholder when not given.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Muted words at the input's end, after the text, such as its unit: `ms`, `%`.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        let suffix = suffix.into();
        self.suffix = (!suffix.is_empty()).then_some(suffix);
        self
    }

    /// Muted words at the input's start, before the text and never selected, such as a currency:
    /// `$`.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        let prefix = prefix.into();
        self.prefix = (!prefix.is_empty()).then_some(prefix);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Shown and never typed in, on the muted ground, in the full ink: a value worked out.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A width of its own, rather than the room it is given.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// As wide as the web's input laid at its own size, where nothing stretches it (a setting's
    /// control): the room of the browser's 20 characters for the text, with the frame's padding
    /// and edge, and its prefix and suffix each 4 from the text, as the web's frame grows around
    /// them. A `width` given wins.
    pub fn own_width(mut self, own: bool) -> Self {
        self.own_width = own;
        self
    }

    /// A text area that grows with its text, at least 112 tall (`min-h-28`), as the web's
    /// `multiline` field.
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }
}

/// The room a browser gives an input's text at its own size, 20 characters of the face's average
/// width (Plex Sans: 0.536 of its size), so 150 at `text-sm`.
fn own_text_room(size: f32) -> f32 {
    (20.0 * 0.536 * size).round()
}

impl Widget for Input<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let body = self.size.text(&t);
        let pad = self.size.pad_x();
        let ink = if self.enabled {
            t.color("foreground")
        } else {
            t.color_at("foreground", 0.5)
        };
        // the room it is given down a column; in a row, where the room is everything after it,
        // 280 unless given a width
        let width = self.width.unwrap_or_else(|| {
            if self.own_width {
                let muted = |words: &Option<String>| {
                    words.as_ref().map_or(0.0, |words| {
                        let galley = egui::WidgetText::from(body.rich(words)).into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            body.font(),
                        );
                        galley.size().x + 4.0
                    })
                };
                (2.0 + 2.0 * pad + own_text_room(body.font().size) + muted(&self.prefix) + muted(&self.suffix)).ceil()
            } else if ui.layout().is_horizontal() {
                280.0
            } else {
                ui.available_width()
            }
        });
        if ui.layout().horizontal_placement() != egui::Align::Min {
            // laid from the end (a row from the right, a centered column), the field takes its
            // width there and lays its own content from the start: otherwise its text would stand
            // at the end, and the room kept for a unit would be added past it, widening the frame
            let tall = if self.multiline {
                0.0
            } else {
                self.size.height(ui.ctx(), &t)
            };
            let mut input = self;
            input.width = Some(width);
            return ui
                .allocate_ui_with_layout(
                    egui::vec2(width, tall),
                    egui::Layout::left_to_right(egui::Align::Min),
                    |ui| ui.add(input),
                )
                .inner;
        }
        let edit = if self.multiline {
            TextEdit::multiline(self.value).desired_rows(1)
        } else {
            TextEdit::singleline(self.value)
        };
        let edit = match self.id {
            Some(id) => edit.id(id),
            None => edit,
        };
        let suffix = self.suffix.as_ref().map(|words| {
            egui::WidgetText::from(body.rich(words)).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                body.font(),
            )
        });
        // the buttons' room past the padding the text keeps from the edge: 4 to them, 4 between
        let buttons = if self.end_room > 0.0 {
            self.end_room + 4.0 + 4.0 - pad
        } else {
            0.0
        };
        let prefix = self.prefix.as_ref().map(|words| {
            egui::WidgetText::from(body.rich(words)).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                body.font(),
            )
        });
        // the prefix and the frame's gap after it (4, 2 at xs) at the start
        let gap = if self.size == FieldSize::Xs { 2.0 } else { 4.0 };
        let lead = prefix.as_ref().map_or(0.0, |g| (g.size().x + gap).ceil());
        let room = suffix.as_ref().map_or(0.0, |g| g.size().x + 8.0) + buttons;
        let face = if self.mono {
            // a field's code face takes the text's own size: the web's input takes no mono share
            crate::mono_font(ui.ctx(), body.font().size, 400.0)
        } else {
            body.font()
        };
        let figures = egui::TextFormat::simple(face.clone(), ink);
        let mut tabular = move |ui: &Ui, text: &dyn egui::TextBuffer, wrap: f32| {
            let mut job = crate::tabular_job(ui.ctx(), text.as_str(), figures.clone());
            job.wrap.max_width = wrap;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let mut edit = edit
            .font(face.clone())
            .text_color(ink)
            .frame(Frame::NONE)
            .desired_width(width - 2.0 * pad - room - lead)
            .interactive(!self.read_only)
            .margin(Margin::symmetric(0, 0));
        if self.tabular {
            edit = edit.layouter(&mut tabular);
        }
        if let Some(placeholder) = &self.placeholder {
            // in the text's own face, as the web's placeholder takes the input's font: never a
            // line height of its own, which would stand the field taller than its text
            edit = edit.hint_text(
                egui::RichText::new(placeholder)
                    .font(face.clone())
                    .color(t.color("muted-foreground")),
            );
        }
        let height = self.size.height(ui.ctx(), &t);
        let corners = if self.square_start {
            let r = t.radius("control");
            CornerRadius { nw: 0, sw: 0, ..r }
        } else {
            t.radius("control")
        };
        let ground = match (self.enabled, t.dark) {
            _ if self.read_only => t.color("muted"),
            (true, _) => t.color("field"),
            (false, false) => t.color_at("input", 0.5),
            (false, true) => t.color_at("input", 0.8),
        };
        // the edge's width is set before the content is laid out, so the frame takes the room it
        // is given; its color follows focus once the content has drawn
        let frame = Frame::new()
            .fill(ground)
            .stroke(Stroke::new(1.0, t.color("input")))
            .corner_radius(corners)
            .inner_margin(if self.multiline {
                Margin::symmetric(10, 8)
            } else {
                // what is left of the control's height, less its edge, around one line of the text
                let y = ((height - 2.0 - ui.fonts_mut(|f| f.row_height(&body.font()))) / 2.0)
                    .floor()
                    .max(0.0) as i8;
                Margin {
                    left: (pad + lead).min(127.0) as i8,
                    right: pad as i8,
                    top: y,
                    bottom: y,
                }
            });
        let mut prepared = frame.begin(ui);
        if self.multiline {
            // at least 112 tall with its edge, as the web's `min-h-28`, growing with its text
            prepared.content_ui.set_min_height(112.0 - 16.0 - 2.0);
        }
        // egui inks a text edit's hint in the weak text color, whatever color the hint is given:
        // the web's input writes its placeholder in `muted-foreground`
        prepared.content_ui.visuals_mut().weak_text_color = Some(t.color("muted-foreground"));
        // the line alone sets the field's height, not egui's least height for something to press,
        // nor the height of a row it stands in
        prepared.content_ui.spacing_mut().interact_size.y = 0.0;
        if !self.multiline {
            // the content as tall as leaves the control its height exactly, edge and all
            let margin = ((height - 2.0 - ui.fonts_mut(|f| f.row_height(&body.font()))) / 2.0)
                .floor()
                .max(0.0);
            let inside = (height - 2.0 - 2.0 * margin).max(0.0);
            prepared.content_ui.set_min_height(inside);
            prepared.content_ui.set_max_height(inside);
        }
        if room > 0.0 || lead > 0.0 {
            // the unit's room at the end, the frame as wide as without it: its padding and its
            // edge. Set before the text is laid, from the content's start: set after it, the room
            // would be counted from past the text, and the frame would grow by the text's width
            prepared.content_ui.set_min_width(width - 2.0 * pad - lead - 2.0);
        }
        let mut response = prepared.content_ui.add_enabled(self.enabled, edit);
        if let Some(name) = self.name.as_ref().or(self.placeholder.as_ref()) {
            response = response.accessible_name(name);
        }
        let focused = response.has_focus();
        // the control's edge in its state, as sokkel-design paints it
        let state = match (self.invalid, focused) {
            (true, true) => "invalid+focus",
            (true, false) => "invalid",
            (false, true) => "focus",
            (false, false) => "rest",
        };
        let edge = t
            .paint(&format!("text-field.base.{state}.control"))
            .and_then(|p| p.edge)
            .unwrap_or_else(|| match (self.invalid, focused) {
                (true, true) => t.color("critical"),
                (true, false) => t.color_at("critical", 0.8),
                (false, true) => t.color("ring"),
                (false, false) => t.color("input"),
            });
        prepared.frame.stroke = Stroke::new(1.0, edge);
        let outer = prepared.end(ui);
        if let Some(prefix) = prefix {
            let at = egui::pos2(outer.rect.left() + pad, outer.rect.center().y - prefix.size().y / 2.0);
            ui.painter().galley(at, prefix, t.color("muted-foreground"));
        }
        if let Some(suffix) = suffix {
            let at = egui::pos2(
                outer.rect.right() - pad - buttons - suffix.size().x,
                outer.rect.center().y - suffix.size().y / 2.0,
            );
            ui.painter().galley(at, suffix, t.color("muted-foreground"));
        }
        if focused {
            // the 1px ring outside the edge, or the 3px critical one an invalid input wears
            let ring = if self.invalid {
                Stroke::new(3.0, t.color_at("critical", if t.dark { 0.4 } else { 0.2 }))
            } else {
                Stroke::new(1.0, t.color("ring"))
            };
            ui.painter()
                .rect_stroke(outer.rect, corners, ring, egui::StrokeKind::Outside);
        }
        response
    }
}
