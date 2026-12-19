use egui::{CornerRadius, Frame, Margin, Response, Stroke, TextEdit, Ui, Widget};

use super::{FieldIssue, FieldOutput, FieldWords, RequiredMark};
use crate::tokens;

/// A labeled text field, after sokkel-ui's `TextField`: [`Field`](super::Field)'s label, hint,
/// description, help, fallback, required mark and issues round an [`Input`] (a control tall, the
/// `field` ground and `input` edge, the `ring` edge and a 1px ring while focused). An error or
/// issues edge the input in the worst tone with the issue mark at its end, the help kept; `busy`
/// holds the text with a spinner at the end; `reason` shuts it and says why.
#[must_use = "add it with `ui.add(...)`, or `show` it"]
pub struct TextField<'a> {
    label: String,
    value: &'a mut String,
    placeholder: Option<String>,
    help: Option<String>,
    fallback: Option<String>,
    description: Option<String>,
    hint: Option<String>,
    key_hint: bool,
    note: Option<String>,
    note_ui: Option<super::section::Tools<'static>>,
    required: bool,
    required_mark: RequiredMark,
    error: Option<String>,
    issues: Vec<FieldIssue>,
    issue_open: Option<bool>,
    below: bool,
    /// Its width; when `None` the room it is given, as the web's `w-full`.
    width: Option<f32>,
    /// A text area that grows with its text, at least 112 tall, rather than one line.
    multiline: bool,
    rows: Option<usize>,
    max_rows: Option<usize>,
    mono: bool,
    mono_label: bool,
    numeric: bool,
    read_only: bool,
    busy: bool,
    enabled: bool,
    reason: Option<String>,
    words: Option<FieldWords>,
}

/// What a text field answers: the input's response, the issue mark's state and the issue action
/// pressed.
pub type TextFieldResponse = FieldOutput<Response>;

impl<'a> TextField<'a> {
    pub fn new(label: impl Into<String>, value: &'a mut String) -> Self {
        Self {
            label: label.into(),
            value,
            placeholder: None,
            help: None,
            fallback: None,
            description: None,
            hint: None,
            key_hint: false,
            note: None,
            note_ui: None,
            required: false,
            required_mark: RequiredMark::Star,
            error: None,
            issues: Vec::new(),
            issue_open: None,
            below: false,
            width: None,
            multiline: false,
            rows: None,
            max_rows: None,
            mono: false,
            mono_label: false,
            numeric: false,
            read_only: false,
            busy: false,
            enabled: true,
            reason: None,
            words: None,
        }
    }

    /// An example in the empty control; never instead of a label.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// A sentence under the control: what a right answer looks like.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// What applies when the field is left empty: a line under the help.
    pub fn fallback(mut self, fallback: impl Into<String>) -> Self {
        self.fallback = Some(fallback.into());
        self
    }

    /// A sentence between the label and the control: what the question asks.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A short note beside the label: a unit, a format, a default.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// The hint is a setting's key: drawn in the code face, never translated.
    pub fn key_hint(mut self, key: bool) -> Self {
        self.key_hint = key;
        self
    }

    /// Words beside the label after the hint, in the help's type and the muted ink, as the web's
    /// `note` given words.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// A part beside the label after the hint, as the web's `note` given a node: a badge, a link
    /// to the docs ([`super::Field::note_ui`]).
    pub fn note_ui(mut self, note: impl FnOnce(&mut Ui) + 'static) -> Self {
        self.note_ui = Some(Box::new(note));
        self
    }

    /// Marks the field required, with a star after the label or the word (`required_mark`).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn required_mark(mut self, mark: RequiredMark) -> Self {
        self.required_mark = mark;
        self
    }

    /// One critical issue: the value is refused. The input wears the critical edge and the issue
    /// mark stands at its end; the help stays.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Several issues, each a [`FieldIssue`] or a tone and its message: a warning is allowed, a
    /// critical one refuses the value.
    pub fn issues<I: Into<FieldIssue>>(mut self, issues: impl IntoIterator<Item = I>) -> Self {
        self.issues = issues.into_iter().map(Into::into).collect();
        self
    }

    /// Whether the issue mark's popover is open, held from outside; `None` leaves it to the field.
    pub fn issue_open(mut self, open: Option<bool>) -> Self {
        self.issue_open = open;
        self
    }

    /// The issues said as lines under the input rather than behind its mark.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.below = below;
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

    /// A text area's least height in lines with `max_rows` (4 when not given).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// The most lines a text area grows to with its text; past them it scrolls.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows);
        self
    }

    /// The value in the code face, for keys and addresses.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// The label in the code face too.
    pub fn mono_label(mut self, mono: bool) -> Self {
        self.mono_label = mono;
        self
    }

    /// Figures that line up (tabular).
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// Shows the value, focusable and selectable, but it cannot be changed.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// The app is working on the value: the text held read only with a spinner at the input's end,
    /// the focus kept.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Cannot be used now: faded and out of the tab order.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Why it cannot be used now: shut as disabled, yet one stop named by its label that says the
    /// reason on hover, focus and a tap.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: FieldWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Draws the field, and answers the input's response with the issue mark's state and the issue
    /// action pressed.
    pub fn show(mut self, ui: &mut Ui) -> TextFieldResponse {
        // the room it is given down a column; in a row, where egui gives a part what is left of the
        // row rather than a share of it, 280 unless given a width
        let width = self.width.or_else(|| ui.layout().is_horizontal().then_some(280.0));
        let mut field = super::Field::new(&self.label)
            .description_if(self.description.clone())
            .help_if(self.help.clone())
            .fallback(self.fallback.clone())
            .hint(self.hint.clone())
            .key_hint(self.key_hint)
            .note(self.note.clone())
            .required(self.required)
            .required_mark(self.required_mark)
            .error(self.error.clone())
            .issues(self.issues.clone())
            .issue_open(self.issue_open)
            .issues_below(self.below)
            .busy(self.busy)
            .reason(self.reason.clone())
            .mono(self.mono_label);
        if let Some(words) = self.words.clone() {
            field = field.words(words);
        }
        if let Some(note) = self.note_ui.take() {
            field = field.note_ui(note);
        }
        let label = self.label.clone();
        let placeholder = self.placeholder;
        let (multiline, rows, max_rows) = (self.multiline, self.rows, self.max_rows);
        let (mono, numeric, held, enabled) = (
            self.mono,
            self.numeric,
            self.read_only || self.busy,
            self.enabled && self.reason.is_none(),
        );
        let value = self.value;
        let draw = move |ui: &mut Ui| {
            field.show_full(ui, move |ui| {
                let width = width.unwrap_or_else(|| ui.available_width());
                let mut input = Input::new(value)
                    .width(width)
                    .multiline(multiline)
                    .rows(rows)
                    .max_rows(max_rows)
                    .mono(mono)
                    .tabular(numeric)
                    .held(held)
                    .enabled(enabled);
                if let Some(placeholder) = placeholder {
                    input = input.placeholder(placeholder);
                }
                // named by the field's label, as the web's `htmlFor`
                match super::fields::peek_field_control(ui.ctx()).and_then(|told| told.label) {
                    Some(label) => ui.add(input).labelled_by(label),
                    None => ui.add(input.name(label)),
                }
            })
        };
        match width {
            // a width of its own holds the whole field, so its issue mark stands at the input's end
            Some(width) => {
                ui.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_max_width(width);
                    draw(ui)
                })
                .inner
            }
            None => draw(ui),
        }
    }
}

impl Widget for TextField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).inner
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
    /// Shown, focusable and selectable, never changed, on its own ground: the web's `readOnly`.
    held: bool,
    /// A text area's height in lines, and the most lines it grows to before it scrolls.
    rows: Option<usize>,
    max_rows: Option<usize>,
    /// The edge in the warning's tone, as a field with a warning draws it.
    warning: bool,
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
            held: false,
            rows: None,
            max_rows: None,
            warning: false,
        }
    }

    /// Shown, focusable and selectable, but never changed, on the field's own ground, as the web's
    /// `readOnly` input: the value can be read and copied. A busy field holds its text so.
    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// A text area's height in lines, as the web's `rows`: its lines and 18 (padding and edge).
    pub fn rows(mut self, rows: Option<usize>) -> Self {
        self.rows = rows;
        self
    }

    /// The most lines a text area grows to before it scrolls, as the web's `maxRows`.
    pub fn max_rows(mut self, rows: Option<usize>) -> Self {
        self.max_rows = rows;
        self
    }

    /// The edge in the warning's tone, at 80 percent, and the warning's edge with a 1px `warning/25`
    /// ring while focused, as a field with a warning edges its control.
    pub fn warning(mut self, warning: bool) -> Self {
        self.warning = warning;
        self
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
    fn ui(mut self, ui: &mut Ui) -> Response {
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
        // what the field round it says: its worst issue's tone, and the room its end keeps for the
        // issue mark and the spinner (a control with buttons of its own keeps its own room)
        if let Some(told) = super::fields::take_field_control(ui.ctx()) {
            match told.tone {
                Some(super::IssueTone::Critical) => self.invalid = true,
                Some(super::IssueTone::Warning) => self.warning = !self.invalid,
                None => {}
            }
            if self.end_room == 0.0 && told.room > 0.0 {
                self.end_room = told.room;
            }
        }
        let held_copy = self.held.then(|| self.value.clone());
        let mut held_text: &str = held_copy.as_deref().unwrap_or("");
        let buffer: &mut dyn egui::TextBuffer = if self.held { &mut held_text } else { self.value };
        let edit = if self.multiline {
            TextEdit::multiline(buffer).desired_rows(self.rows.unwrap_or(1).max(1))
        } else {
            TextEdit::singleline(buffer)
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
            .desired_width((width - 2.0 * pad - room - lead).max(1.0))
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
        // a field turned off, by itself or by the Ui it stands in, on the disabled ground
        let ground = match (self.enabled && ui.is_enabled(), t.dark) {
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
        // the lines a text area is held between with `max_rows`, as the web's `linesTall`
        let line = ui.fonts_mut(|f| f.row_height(&body.font()));
        let lines = self.max_rows.map(|most| {
            let most = most.max(1);
            let least = self.rows.unwrap_or(4).clamp(1, most);
            (least as f32 * line, most as f32 * line)
        });
        if self.multiline {
            // at least 112 tall with its edge, as the web's `min-h-28`, growing with its text; with
            // `max_rows`, between its rows and its most lines and 18 (padding and edge)
            let least = lines.map_or(112.0 - 16.0 - 2.0, |(least, _)| least);
            prepared.content_ui.set_min_height(least);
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
        let mut response = match lines {
            Some((least, most)) if self.multiline => {
                egui::ScrollArea::vertical()
                    .min_scrolled_height(least)
                    .max_height(most)
                    .auto_shrink([false, true])
                    .show(&mut prepared.content_ui, |ui| ui.add_enabled(self.enabled, edit))
                    .inner
            }
            _ => prepared.content_ui.add_enabled(self.enabled, edit),
        };
        if let Some(name) = self.name.as_ref().or(self.placeholder.as_ref()) {
            response = response.accessible_name(name);
        }
        let focused = response.has_focus();
        // the control's edge in its state, as sokkel-design paints it
        let warning = self.warning && !self.invalid;
        let state = match (self.invalid, warning, focused) {
            (true, _, true) => "invalid+focus",
            (true, _, false) => "invalid",
            (false, true, true) => "warning+focus",
            (false, true, false) => "warning",
            (false, false, true) => "focus",
            (false, false, false) => "rest",
        };
        let edge = t
            .paint(&format!("text-field.base.{state}.control"))
            .and_then(|p| p.edge)
            .unwrap_or_else(|| match (self.invalid, warning, focused) {
                (true, _, true) => t.color("critical"),
                (true, _, false) => t.color_at("critical", 0.8),
                (false, true, true) => t.color("warning"),
                (false, true, false) => t.color_at("warning", 0.8),
                (false, false, true) => t.color("ring"),
                (false, false, false) => t.color("input"),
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
            } else if warning {
                Stroke::new(1.0, t.color_at("warning", 0.25))
            } else {
                Stroke::new(1.0, t.color("ring"))
            };
            ui.painter()
                .rect_stroke(outer.rect, corners, ring, egui::StrokeKind::Outside);
        }
        response
    }
}
