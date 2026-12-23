//! Small parts a page's toolbar holds: the toolbar itself, a quick add, a switch with its label, and
//! the due date's text, after sokkel-ui's `Toolbar`, `QuickAdd`, `SwitchField` and `DueText`.

use egui::{Align, Frame, Layout, Margin, Rect, Response, Sense, Stroke, TextEdit, Ui, Widget, pos2, vec2};

use crate::{Day, Icon, Switch, TextRole, icons, tokens};

/// A row of a page's tools: `start` from the start, `end` laid out from the end, a control tall.
pub fn toolbar(ui: &mut Ui, start: impl FnOnce(&mut Ui), end: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    let height = t.density("control");
    // narrower than 28rem, as the web's `@md/toolbar`: the start across the whole row, and the end
    // on a row of its own under it, 8 down, at its end
    if ui.available_width() < 448.0 {
        let gap = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), height),
            Layout::left_to_right(Align::Center).with_main_justify(true),
            start,
        );
        // the page's own gap after the toolbar
        ui.spacing_mut().item_spacing.y = gap;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), height),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                end(ui);
            },
        );
        return;
    }
    // as tall as the start stood the frame before (a segmented control wrapped onto two lines in
    // the search slot), so the end stands centered on it, as the web's `items-center` row
    let id = ui.scope_id().with("toolbar-start");
    let tall = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(height).max(height);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), tall),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let stood = ui.scope(|ui| start(ui)).response.rect.height();
            if (stood.max(height) - tall).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(id, stood.max(height)));
                ui.ctx().request_discard("the toolbar's start changed its height");
            }
            ui.with_layout(Layout::right_to_left(Align::Center), end);
        },
    );
}

/// The toolbar's search slot, as the web's `Toolbar` `search`: 256 wide from `@md/toolbar` and
/// the whole row below it, whatever it holds: a search field, or a segmented control that wraps
/// onto more lines in it.
pub fn toolbar_search(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    let width = if ui.layout().main_justify {
        ui.available_width()
    } else {
        256.0_f32.min(ui.available_width())
    };
    // as tall as the toolbar's row, which takes the height of what stood here the frame before
    let height = ui.available_height().max(t.density("control"));
    ui.allocate_ui_with_layout(vec2(width, height), Layout::left_to_right(Align::Center), add);
}

/// Why what is typed is refused, or none to take it.
pub type Refuse<'a> = Box<dyn Fn(&str) -> Option<String> + 'a>;

/// A field that adds what is typed into it on Enter, a plus at its start: the quickest way to add a
/// row. Returns the text added this frame, trimmed, and empties itself.
pub struct QuickAdd<'a> {
    text: &'a mut String,
    placeholder: String,
    width: f32,
    id: egui::Id,
    validate: Option<Refuse<'a>>,
}

impl<'a> QuickAdd<'a> {
    pub fn new(id: impl egui::AsIdSalt, text: &'a mut String) -> Self {
        Self {
            text,
            placeholder: "Add".into(),
            width: 256.0,
            id: egui::Id::unique(id),
            validate: None,
        }
    }

    /// Refuses what is typed with why, as the web's `validate`: the field keeps the words, its edge
    /// turns critical and a mark at its end says why while it is pointed at; typing clears it.
    pub fn validate(mut self, validate: impl Fn(&str) -> Option<String> + 'a) -> Self {
        self.validate = Some(Box::new(validate));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The id of its text field, to move the focus to it from elsewhere (a command).
    pub fn field_id(id: impl egui::AsIdSalt) -> egui::Id {
        egui::Id::unique(id).with("field")
    }

    pub fn show(self, ui: &mut Ui) -> Option<String> {
        let t = tokens(ui.ctx());
        // across the row it is given where that row asks it to fill (a narrow toolbar)
        let width = if ui.layout().main_justify {
            ui.available_width()
        } else {
            self.width
        };
        let (rect, _) = ui.allocate_exact_size(vec2(width, t.density("control")), Sense::hover());
        let response = icon_field(
            ui,
            rect,
            self.text,
            Icon::Plus,
            &self.placeholder,
            Self::field_id(self.id),
        );
        let error_id = self.id.with("refused");
        if response.changed() {
            ui.data_mut(|d| d.remove::<String>(error_id));
        }
        let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let added = self.text.trim().to_owned();
        let mut out = None;
        if entered && !added.is_empty() {
            response.request_focus();
            match self.validate.as_ref().and_then(|v| v(&added)) {
                Some(refusal) => {
                    ui.data_mut(|d| d.insert_temp(error_id, refusal));
                }
                None => {
                    ui.data_mut(|d| d.remove::<String>(error_id));
                    self.text.clear();
                    out = Some(added);
                }
            }
        }
        if let Some(refusal) = ui.data(|d| d.get_temp::<String>(error_id)) {
            // the critical edge, and the mark at the end that says why
            ui.painter().rect_stroke(
                rect,
                t.radius("control"),
                Stroke::new(1.0, t.color("critical")),
                egui::StrokeKind::Inside,
            );
            let mark = Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), vec2(20.0, 20.0));
            let hit = ui.interact(mark, self.id.with("mark"), Sense::hover());
            icons::paint(
                ui.painter(),
                mark.center(),
                Icon::CircleAlert,
                16.0,
                t.color("critical-ink"),
            );
            hit.on_hover_text(refusal);
        }
        out
    }
}

/// A one-line field with a glyph at its start, filling `rect`: the field's ground and edge, the
/// ring while focused, the text after the glyph.
fn icon_field(ui: &mut Ui, rect: Rect, text: &mut String, icon: Icon, placeholder: &str, id: egui::Id) -> Response {
    let t = tokens(ui.ctx());
    let body = TextRole::Body;
    let inner = Rect::from_min_max(
        pos2(rect.left() + 34.0, rect.top()),
        pos2(rect.right() - 10.0, rect.bottom()),
    );
    // the ground under the field, painted before the text it holds
    let ground = ui.painter().add(egui::Shape::Noop);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );
    // centered in the floor egui 0.37 sets a text edit's height to
    let edit = TextEdit::singleline(text)
        .align(egui::Align2::LEFT_CENTER)
        .id(id)
        .font(body.font(&t))
        .text_color(t.color("foreground"))
        .frame(Frame::NONE)
        .margin(Margin::ZERO)
        .desired_width(inner.width())
        .hint_text(body.rich(&t, placeholder).color(t.color("muted-foreground")));
    let response = child.add(edit).accessible_name(placeholder);
    let focused = response.has_focus();
    ui.painter().set(
        ground,
        egui::Shape::rect_filled(rect, t.radius("control"), t.color("field")),
    );
    let edge = if focused { t.color("ring") } else { t.color("input") };
    ui.painter().rect_stroke(
        rect,
        t.radius("control"),
        Stroke::new(1.0, edge),
        egui::StrokeKind::Inside,
    );
    if focused {
        ui.painter().rect_stroke(
            rect,
            t.radius("control"),
            Stroke::new(1.0, t.color("ring")),
            egui::StrokeKind::Outside,
        );
    }
    icons::paint(
        ui.painter(),
        pos2(rect.left() + 18.0, rect.center().y),
        icon,
        16.0,
        t.color("muted-foreground"),
    );
    response
}

/// A search field: a magnifier, the words searched for, and a clear button once there is text,
/// filling the width it is given.
pub struct SearchField<'a> {
    text: &'a mut String,
    placeholder: String,
    id: egui::Id,
    keys: Option<String>,
    /// Its width; the room it is given down a column, and 256 in a row such as a toolbar.
    width: Option<f32>,
    /// The clear button's name.
    words_clear: String,
    /// Its height; a control's by default.
    height: Option<f32>,
}

impl<'a> SearchField<'a> {
    pub fn new(id: impl egui::AsIdSalt, text: &'a mut String) -> Self {
        Self {
            text,
            placeholder: "Search".into(),
            id: egui::Id::unique(id),
            keys: None,
            width: None,
            words_clear: "Clear the search".into(),
            height: None,
        }
    }

    /// A height of its own, such as a small control's in a log's bar.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// The clear button's name, said to a screen reader and on hover.
    pub fn clear_word(mut self, word: impl Into<String>) -> Self {
        self.words_clear = word.into();
        self
    }

    /// A width of its own.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The key that reaches the field, drawn at its end ("/"), and pressed while nothing else has
    /// the focus, moves the focus into it.
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = Some(keys.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let height = super::finger_tall(ui.ctx(), &t, self.height.unwrap_or(t.density("control")));
        let width = self.width.unwrap_or_else(|| {
            if ui.layout().is_horizontal() && !ui.layout().horizontal_justify() {
                256.0_f32.min(ui.available_width())
            } else {
                ui.available_width()
            }
        });
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let field = self.id.with("field");
        let response = icon_field(ui, rect, self.text, Icon::Search, &self.placeholder, field);
        // the clear button once there is text: an X of 14 at the field's end, muted, the foreground
        // under the pointer
        if !self.text.is_empty() {
            let at = Rect::from_center_size(pos2(rect.right() - 10.0 - 10.0, rect.center().y), vec2(20.0, 20.0));
            let hit = ui.interact(at, self.id.with("clear"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words_clear));
            let ink = if hit.hovered() {
                t.color("foreground")
            } else {
                t.color("muted-foreground")
            };
            icons::paint(ui.painter(), at.center(), Icon::X, 14.0, ink);
            if hit.clicked() {
                self.text.clear();
                response.request_focus();
            }
        }
        if let Some(keys) = &self.keys {
            if self.text.is_empty() && !response.has_focus() {
                let mono = crate::mono_font(
                    ui.ctx(),
                    crate::mono_small_size(&t, TextRole::Help.font(&t).size),
                    400.0,
                );
                let galley = egui::WidgetText::from(egui::RichText::new(keys).font(mono.clone())).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    mono,
                );
                ui.painter().galley(
                    pos2(
                        rect.right() - 10.0 - galley.size().x,
                        rect.center().y - galley.size().y / 2.0,
                    ),
                    galley,
                    t.color("muted-foreground"),
                );
            }
            let nothing_focused = ui.memory(|m| m.focused().is_none());
            let pressed = nothing_focused
                && ui.input(|i| {
                    i.events
                        .iter()
                        .any(|e| matches!(e, egui::Event::Text(typed) if typed == keys))
                });
            if pressed {
                ui.input_mut(|i| {
                    i.events
                        .retain(|e| !matches!(e, egui::Event::Text(typed) if typed == keys))
                });
                response.request_focus();
            }
        }
        response
    }
}

/// A switch with its label before it, at least a control tall: a setting turned on and off in
/// place. In a column it takes the row across, the switch at the right edge, a long label breaking
/// within the room the switch leaves; in a row, its own width.
#[must_use = "add it with `ui.add(...)`"]
pub struct SwitchField<'a> {
    on: &'a mut bool,
    label: String,
    explain: Option<String>,
    note: Option<String>,
    reason: Option<String>,
    enabled: bool,
}

impl<'a> SwitchField<'a> {
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            on,
            label: label.into(),
            explain: None,
            note: None,
            reason: None,
            enabled: true,
        }
    }

    /// What turning it on does, where the label alone does not say: a help mark after the label, a
    /// button and a Tab stop named by these words, which its tooltip says on hover and on focus.
    pub fn explain(mut self, explain: impl Into<String>) -> Self {
        self.explain = Some(explain.into());
        self
    }

    /// A short word after the label in `text.xs` and `faint`, such as `default` for a setting left
    /// at its default.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Why the setting cannot be changed now: the switch disabled and the reason on a line under
    /// the label in `text.help` and `muted-foreground`, in place of the help mark, and the switch's
    /// description to a screen reader.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Whether it can be turned; off, the switch is dimmed and a press does nothing, the label
    /// keeping its ink.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for SwitchField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let enabled = self.enabled && self.reason.is_none();
        let track = vec2(t.length("spacing-switch-width"), t.length("spacing-switch-height"));
        let column = ui.layout().main_dir().is_vertical();
        // in a column the words take what the switch and the 16 before it leave
        let room = if column {
            (ui.available_width() - 16.0 - track.x).max(48.0)
        } else {
            f32::INFINITY
        };
        let wrap = if column {
            egui::TextWrapMode::Wrap
        } else {
            egui::TextWrapMode::Extend
        };
        let label = egui::WidgetText::from(TextRole::Body.rich(&t, &self.label).color(t.color("foreground")))
            .into_galley(ui, Some(wrap), room, TextRole::Body.font(&t));
        let note = self.note.as_ref().map(|note| {
            egui::WidgetText::from(super::xs_rich(&t, note).color(t.color("faint"))).into_galley(
                ui,
                Some(wrap),
                room,
                TextRole::Body.font(&t),
            )
        });
        let reason = self.reason.as_ref().map(|reason| {
            egui::WidgetText::from(TextRole::Help.rich(&t, reason).color(t.color("muted-foreground"))).into_galley(
                ui,
                Some(wrap),
                room,
                TextRole::Help.font(&t),
            )
        });
        let help = self.explain.as_ref().filter(|_| self.reason.is_none());
        // after the label's last line, 6 apart: the note, then the help mark; what does not fit
        // there wraps onto a line of its own under it
        let line = label.rows.last().map_or(label.size().y, |row| row.height());
        let last_width = label.rows.last().map_or(0.0, |row| row.rect().width());
        let mut pieces: Vec<(f32, f32, f32)> = Vec::new(); // (x, line top, width) for note and help
        let (mut x, mut top) = (last_width, label.size().y - line);
        let mut height = label.size().y;
        for width in [note.as_ref().map(|n| n.size().x), help.map(|_| 16.0)]
            .into_iter()
            .flatten()
        {
            if x > 0.0 && x + 6.0 + width > room {
                x = 0.0;
                top = height;
                height += line;
            }
            let at = if x > 0.0 { x + 6.0 } else { 0.0 };
            pieces.push((at, top, width));
            x = at + width;
        }
        let words_width = label
            .size()
            .x
            .max(pieces.iter().map(|(at, _, w)| at + w).fold(0.0, f32::max));
        let words_height = height + reason.as_ref().map_or(0.0, |r| r.size().y);
        // its size known before it is placed, so a toolbar's end can lay it out from the right; in
        // a column it is the row across, the switch at its right edge, as the web's `justify-between`
        let least = words_width + 16.0 + track.x;
        let across = if column { ui.available_width().max(least) } else { least };
        let size = vec2(across, t.density("control").max(words_height));
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (rect, hit) = ui.allocate_exact_size(size, sense);
        let words_top = rect.center().y - words_height / 2.0;
        let mut pieces = pieces.into_iter();
        ui.painter()
            .galley(pos2(rect.left(), words_top), label, t.color("foreground"));
        if let Some(note) = note {
            let (at, top, _) = pieces.next().unwrap_or_default();
            let y = words_top + top + (line - note.size().y) / 2.0;
            ui.painter().galley(pos2(rect.left() + at, y), note, t.color("faint"));
        }
        if let Some(explain) = help {
            let (at, top, _) = pieces.next().unwrap_or_default();
            let spot = Rect::from_min_size(
                pos2(rect.left() + at, words_top + top + (line - 16.0) / 2.0),
                vec2(16.0, 16.0),
            );
            let mark = ui.interact(spot, ui.scope_id().with(("switch-help", &self.label)), Sense::click());
            mark.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, explain));
            let ink = if mark.hovered() {
                t.color("muted-foreground")
            } else {
                t.color("faint")
            };
            icons::paint(ui.painter(), spot.center(), Icon::CircleQuestionMark, 14.0, ink);
            super::focus_ring(ui.painter(), &t, spot, egui::CornerRadius::same(8), &mark);
            super::tooltip(mark, explain.clone());
        }
        if let Some(reason) = reason {
            ui.painter().galley(
                pos2(rect.left(), words_top + height),
                reason,
                t.color("muted-foreground"),
            );
        }
        let place = Rect::from_min_size(pos2(rect.right() - track.x, rect.center().y - track.y / 2.0), track);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
        let mut response = child.add(Switch::new(self.on, self.label.clone()).enabled(enabled));
        if let Some(reason) = &self.reason {
            let said = reason.clone();
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(said));
        }
        if enabled && hit.clicked() && !response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        if !enabled && hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
        }
        response
    }
}

/// Where a due date falls against today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DueState {
    Overdue,
    Near,
    Later,
}

/// Where `date` falls against `now`: before today overdue, today to `near_days` ahead near.
pub fn due_state(date: Day, now: Day, near_days: i32) -> DueState {
    let days = date.0 - now.0;
    if days < 0 {
        DueState::Overdue
    } else if days <= near_days {
        DueState::Near
    } else {
        DueState::Later
    }
}

/// A due date as text: `Nov 15`, in the critical ink and medium weight when overdue, the warning ink
/// when due today, muted later; `None` without a date. A done task's date is quiet.
#[must_use = "add it with `ui.add(...)`"]
pub struct DueText {
    date: Option<Day>,
    now: Day,
    done: bool,
    icon: bool,
    none: String,
    role: TextRole,
    text: Option<String>,
    title: Option<String>,
}

impl DueText {
    pub fn new(date: Option<Day>, now: Day) -> Self {
        Self {
            date,
            now,
            done: false,
            icon: false,
            none: "None".into(),
            role: TextRole::Body,
            text: None,
            title: None,
        }
    }

    /// The date as written, over `Nov 15` (a board's card says its `due` word).
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// The tooltip over `Due Monday, November 16` (a board's card says its `dueTitle` word).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Whether the date has passed and the item is not done: said `Overdue, was due ...`.
    pub fn overdue(&self) -> bool {
        self.date
            .is_some_and(|date| !self.done && due_state(date, self.now, 0) == DueState::Overdue)
    }

    /// The text role it is set in: the body's by default, the help's on a board's card.
    pub fn role(mut self, role: TextRole) -> Self {
        self.role = role;
        self
    }

    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    /// A calendar before the date, as a board's card shows it.
    pub fn icon(mut self, icon: bool) -> Self {
        self.icon = icon;
        self
    }

    pub(crate) fn rich(&self, t: &crate::Tokens) -> (egui::RichText, egui::Color32) {
        let state = match self.date {
            Some(date) if !self.done => due_state(date, self.now, 0),
            _ => DueState::Later,
        };
        let text = match (&self.text, self.date) {
            (Some(text), Some(_)) => text.clone(),
            _ => self.date.map_or(self.none.clone(), Day::short),
        };
        let (ink, weight) = match state {
            DueState::Overdue => (t.color("critical-ink"), t.weight(crate::Weight::Medium)),
            DueState::Near => (t.color("warning-ink"), t.weight(crate::Weight::Medium)),
            DueState::Later => (t.color("muted-foreground"), 400.0),
        };
        (self.role.rich(t, text).variation("wght", weight).color(ink), ink)
    }
}

impl Widget for DueText {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let (rich, ink) = self.rich(&t);
        // a row as tall as its line, not a control's height
        let line = t.text(self.role.key()).line_height;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), line),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if self.icon {
                    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    icons::paint(ui.painter(), rect.center(), Icon::CalendarDays, 14.0, ink);
                }
                let response = ui.label(rich);
                match (self.date, &self.title) {
                    (Some(_), Some(title)) => response.on_hover_text(title.clone()),
                    (Some(date), None) => response.on_hover_text(format!(
                        "{} {}",
                        if self.overdue() { "Overdue, was due" } else { "Due" },
                        date.full()
                    )),
                    (None, _) => response,
                }
            },
        )
        .inner
    }
}

/// A form's actions at its end, after sokkel-ui's `FormBar` (`placement="end"`): a muted note at the
/// row's start, the actions at its end 8 apart, the row wrapping where they do not fit together.
pub fn form_bar<R>(ui: &mut egui::Ui, note: Option<&str>, actions: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = crate::tokens(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if let Some(note) = note {
            ui.label(crate::TextRole::Body.rich(&t, note).color(t.color("muted-foreground")));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| actions(ui))
            .inner
    })
    .inner
}

/// A label over any control, after sokkel-ui's `Field`: the label, a quiet hint beside it (such as
/// "on call" for the person a choice defaults to), and the control 6 under them.
pub fn field<R>(ui: &mut egui::Ui, label: &str, hint: Option<&str>, control: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = crate::tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        // the label and its hint as one line of words, 6 apart, so the line is as tall as its words
        let mut job = egui::text::LayoutJob::default();
        crate::TextRole::Label
            .rich(&t, label)
            .color(t.color("foreground"))
            .append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
        if let Some(hint) = hint {
            job.append("", 6.0, egui::TextFormat::default());
            crate::TextRole::Help
                .rich(&t, hint)
                .color(t.color("muted-foreground"))
                .append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
        }
        ui.label(job);
        control(ui)
    })
    .inner
}

/// A form's actions in a band at the foot of its page, after sokkel-ui's `FormBar` with
/// `placement="foot"`: the shell's foot strip tall less its rule, on the `sidebar` ground under a
/// `border-strong` rule, a muted note at its start and the actions at its end, 8 apart, inset as
/// the page is. [`form_bar`] is the plain row closing a short form.
pub struct FormBar {
    note: Option<String>,
}

impl FormBar {
    pub fn new() -> Self {
        Self { note: None }
    }

    /// Muted words at the start, such as whether anything is unsaved.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The band's height: the shell's foot strip less its rule.
    pub fn height(ctx: &egui::Context) -> f32 {
        crate::tokens(ctx).length("spacing-shell-foot") - 1.0
    }

    /// Draws the band across the room; `actions` are laid out from its end.
    pub fn show<R>(self, ui: &mut egui::Ui, actions: impl FnOnce(&mut egui::Ui) -> R) -> R {
        self.show_with(ui, |_| {}, actions)
    }

    /// Draws the band with `start` before the note, kept apart from the verbs at the end, as the
    /// web's `start`: a form's Clear and Fill.
    pub fn show_with<R>(
        self,
        ui: &mut egui::Ui,
        start: impl FnOnce(&mut egui::Ui),
        actions: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let t = crate::tokens(ui.ctx());
        let height = Self::height(ui.ctx());
        let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::hover());
        ui.painter().rect_filled(band, 0.0, t.color("sidebar"));
        ui.painter().hline(
            band.x_range(),
            band.top() + 0.5,
            egui::Stroke::new(1.0, t.color("border-strong")),
        );
        let inset = t.density("page-inset-wide");
        let row = band.shrink2(vec2(inset, 0.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(Layout::right_to_left(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 8.0;
        let out = actions(&mut child);
        let mut lead = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(Layout::left_to_right(Align::Center)),
        );
        lead.spacing_mut().item_spacing.x = 8.0;
        start(&mut lead);
        let started = lead.min_rect();
        let note_left = if started.width() > 0.0 {
            started.right() + 8.0
        } else {
            row.left()
        };
        if let Some(note) = &self.note {
            let room = (child.min_rect().left() - note_left - 8.0).max(1.0);
            let galley = egui::WidgetText::from(crate::TextRole::Body.rich(&t, note)).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                room,
                crate::TextRole::Body.font(&t),
            );
            ui.painter().galley(
                egui::pos2(note_left, row.center().y - galley.size().y / 2.0),
                galley,
                t.color("muted-foreground"),
            );
        }
        out
    }
}

impl Default for FormBar {
    fn default() -> Self {
        Self::new()
    }
}

/// The words a save bar says.
#[derive(Clone, Debug)]
pub struct SaveBarWords {
    /// How many edits are unsaved, `{count}` standing for the count: one and more.
    pub unsaved_one: String,
    pub unsaved_other: String,
    pub discard: String,
    pub save: String,
    pub saving: String,
}

impl Default for SaveBarWords {
    fn default() -> Self {
        Self {
            unsaved_one: "1 unsaved change".into(),
            unsaved_other: "{count} unsaved changes".into(),
            discard: "Discard".into(),
            save: "Save".into(),
            saving: "Saving".into(),
        }
    }
}

/// What a save bar was asked this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveBarResponse {
    pub save: bool,
    pub discard: bool,
}

/// The bar at the foot of a page while its edits are not yet saved, after sokkel-ui's `SaveBar`:
/// a [`FormBar`] with a dot in the warning color and how many edits there are at its start,
/// Discard and Save at its end, both held while a save is on its way. With no edits it draws
/// nothing.
pub struct SaveBar {
    count: usize,
    busy: bool,
    words: SaveBarWords,
}

impl SaveBar {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            busy: false,
            words: SaveBarWords::default(),
        }
    }

    /// A save is on its way: Save says Saving, and neither button takes a press.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn words(mut self, words: SaveBarWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> SaveBarResponse {
        let mut out = SaveBarResponse::default();
        if self.count == 0 {
            return out;
        }
        let t = crate::tokens(ui.ctx());
        let said = if self.count == 1 {
            self.words.unsaved_one.clone()
        } else {
            self.words.unsaved_other.replace("{count}", &self.count.to_string())
        };
        FormBar::new().show_with(
            ui,
            |ui| {
                let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, t.color("warning"));
                ui.label(crate::TextRole::Body.rich(&t, &said).color(t.color("foreground")));
            },
            |ui| {
                let save = super::Button::new(if self.busy {
                    &self.words.saving
                } else {
                    &self.words.save
                })
                .size(super::ButtonSize::Sm)
                .enabled(!self.busy);
                out.save = ui.add(save).clicked();
                let discard = super::Button::new(&self.words.discard)
                    .size(super::ButtonSize::Sm)
                    .variant(super::ButtonVariant::Ghost)
                    .enabled(!self.busy);
                out.discard = ui.add(discard).clicked();
            },
        );
        out
    }
}

/// One thing a field says is wrong with its value, as the web's `Issue`: its tone, its message,
/// what to do when the message alone does not say it, and the actions that put it right. A tuple of
/// a tone and the message is an issue with neither.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldIssue {
    pub tone: super::IssueTone,
    pub text: String,
    /// What to do, said quiet under the message.
    pub detail: Option<String>,
    /// The actions' words: a press on one is answered by [`FieldOutput::action`].
    pub actions: Vec<String>,
}

impl FieldIssue {
    pub fn new(tone: super::IssueTone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
            detail: None,
            actions: Vec::new(),
        }
    }

    pub fn critical(text: impl Into<String>) -> Self {
        Self::new(super::IssueTone::Critical, text)
    }

    pub fn warning(text: impl Into<String>) -> Self {
        Self::new(super::IssueTone::Warning, text)
    }

    /// What to do, when the message alone does not say it.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// An action that puts it right, by its words.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.actions.push(label.into());
        self
    }
}

impl From<(super::IssueTone, String)> for FieldIssue {
    fn from((tone, text): (super::IssueTone, String)) -> Self {
        Self::new(tone, text)
    }
}

impl From<(super::IssueTone, &str)> for FieldIssue {
    fn from((tone, text): (super::IssueTone, &str)) -> Self {
        Self::new(tone, text)
    }
}

impl From<(super::IssueTone, &String)> for FieldIssue {
    fn from((tone, text): (super::IssueTone, &String)) -> Self {
        Self::new(tone, text.clone())
    }
}

/// How a required field is marked, as the web's `requiredMark`: a star after the label, said as
/// the word to a screen reader, or the word itself after the label and outside it, so the control
/// is named by the label alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RequiredMark {
    #[default]
    Star,
    Word,
}

/// What a field answers besides its control's own answer.
#[derive(Debug)]
pub struct FieldOutput<R> {
    /// What the control answered.
    pub inner: R,
    /// Whether the issue mark's popover is open after this frame, for an app holding it with
    /// [`Field::issue_open`].
    pub issue_open: bool,
    /// The issue action pressed this frame: the issue's place among those given (an `error` first)
    /// and the action's.
    pub action: Option<(usize, usize)>,
    /// The field is shut by a reason and its stop was pressed or tapped.
    pub shut_pressed: bool,
}

/// What a field tells the control it holds while it draws it: the worst issue's tone, for the
/// control to wear its edge and ring, and the room its end keeps for the issue mark and the busy
/// spinner. An [`Input`] takes it; another control leaves it, and the field edges it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FieldControl {
    pub tone: Option<super::IssueTone>,
    /// The room at the control's end past the 8 a button there keeps from the edge: 28 for the
    /// mark or the spinner (the web's `pr-9`), 56 for both (`pr-16`).
    pub room: f32,
    /// The label's id, for the control to be named by it.
    pub label: Option<egui::Id>,
}

/// What the field round the control being drawn tells it, read without taking it.
pub(crate) fn peek_field_control(ctx: &egui::Context) -> Option<FieldControl> {
    ctx.data(|d| d.get_temp::<FieldControl>(field_control_id()))
}

fn field_control_id() -> egui::Id {
    egui::Id::unique("sokkel-field-control")
}

/// What the field around the control being drawn tells it, taken once, so a control drawn inside
/// it (an input in a picker) is not told again.
pub(crate) fn take_field_control(ctx: &egui::Context) -> Option<FieldControl> {
    ctx.data_mut(|d| d.remove_temp::<FieldControl>(field_control_id()))
}

/// The heights of the four parts of the fields in one row of a fields grid: the label line, the
/// description, the control and the help, so the fields beside each other line up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FieldRow {
    pub parts: [f32; 4],
}

/// Where the fields of the row being drawn read their parts' heights, and report their own.
pub(crate) fn field_row_id() -> egui::Id {
    egui::Id::unique("sokkel-field-row")
}

/// A label over a control, after sokkel-ui's `Field`: the label with a required mark, a hint and a
/// note beside it, a description under it, the control, and help and the fallback under that. An
/// error or issues edge the control in the worst tone and put the issue mark at its end, which
/// opens what is wrong, or say them as lines under it (`issues_below`). `busy` turns a spinner at
/// the control's end; `reason` shuts the field and says why. In a fields grid
/// (`Columns::fields`) the four parts line up with the fields beside it.
pub struct Field {
    label: String,
    description: Option<String>,
    help: Option<String>,
    fallback: Option<String>,
    hint: Option<String>,
    key_hint: bool,
    note: Option<String>,
    mono: bool,
    required: bool,
    required_mark: RequiredMark,
    error: Option<String>,
    issues: Vec<FieldIssue>,
    issue_open: Option<bool>,
    busy: bool,
    reason: Option<String>,
    words: Option<FieldWords>,
    help_ui: Option<super::section::Tools<'static>>,
    note_ui: Option<super::section::Tools<'static>>,
    /// Where the label, a scrub handle, leaves its response for the control drawn under it.
    handle: Option<egui::Id>,
    /// The error's action, its words and the value it puts in, and where a press on it is left.
    fix: Option<(String, serde_json::Value, egui::Id)>,
    /// The issues said as lines under the control rather than behind its mark.
    below: bool,
}

/// The words a field says: the required word, and what its issue mark says before each issue, for
/// a screen reader (`field.required`, `issue.issueCritical`, `issue.issueWarning`).
#[derive(Clone, Debug)]
pub struct FieldWords {
    pub critical: String,
    pub warning: String,
    /// Said by the star to a screen reader, or drawn after the label with [`RequiredMark::Word`].
    pub required: String,
}

impl Default for FieldWords {
    fn default() -> Self {
        Self {
            critical: "Error: ".into(),
            warning: "Warning: ".into(),
            required: "required".into(),
        }
    }
}

impl FieldWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            critical: catalog.word("issue.issueCritical", &english.critical),
            warning: catalog.word("issue.issueWarning", &english.warning),
            required: catalog.word("field.required", &english.required),
        }
    }
}

impl Field {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            help: None,
            fallback: None,
            hint: None,
            key_hint: false,
            note: None,
            mono: false,
            required: false,
            required_mark: RequiredMark::Star,
            error: None,
            issues: Vec::new(),
            issue_open: None,
            busy: false,
            reason: None,
            words: None,
            help_ui: None,
            note_ui: None,
            handle: None,
            fix: None,
            below: false,
        }
    }

    /// The issues said as lines under the control, as the web's `issuePlacement="below"`: each a
    /// line in its tone's ink after its 14 mark, 4 apart, before the help, said after "Error: " or
    /// "Warning: " to a screen reader, its detail quiet after it and its actions as links. The
    /// control wears the issue's edge itself, and no mark stands at its end.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.below = below;
        self
    }

    /// The label as a scrub handle, as the web's `scrub`: it senses presses and drags, and leaves
    /// its response at `id` in the context's data for the control drawn under it to read.
    pub(crate) fn label_handle(mut self, id: egui::Id) -> Self {
        self.handle = Some(id);
        self
    }

    /// An action on the error that puts a value in, such as a number field's bound: the error is
    /// said in the issue mark with the action under it, and a press on it leaves the value at `key`
    /// in the context's data for the control to take.
    pub(crate) fn error_fix(mut self, fix: Option<(String, serde_json::Value)>, key: egui::Id) -> Self {
        self.fix = fix.map(|(label, value)| (label, value, key));
        self
    }

    /// What is wrong with the value, each in its tone, as the web's `issues`: the control edged in
    /// the worst tone and the issue mark at its end, which opens the list. An `error` is listed
    /// first, as a critical issue. Each is a [`FieldIssue`], or a tone and its message.
    pub fn issues<I: Into<FieldIssue>>(mut self, issues: impl IntoIterator<Item = I>) -> Self {
        self.issues = issues.into_iter().map(Into::into).collect();
        self
    }

    /// Whether the issue mark's popover is open, held by the app, as the web's `issueOpen`, so a
    /// form's issue count can open it; [`FieldOutput::issue_open`] says what a press made it.
    /// `None` leaves the field to hold it.
    pub fn issue_open(mut self, open: Option<bool>) -> Self {
        self.issue_open = open;
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: FieldWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Help drawn by the caller under the control, in the help's type and ink, such as a reason
    /// with its formula.
    pub fn help_ui(mut self, help: impl FnOnce(&mut egui::Ui) + 'static) -> Self {
        self.help_ui = Some(Box::new(help));
        self
    }

    /// A sentence under the label saying what the control sets.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn description_if(mut self, description: Option<impl Into<String>>) -> Self {
        self.description = description.map(Into::into);
        self
    }

    /// Small words under the control, such as what the chosen value means.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn help_if(mut self, help: Option<impl Into<String>>) -> Self {
        self.help = help.map(Into::into);
        self
    }

    /// What applies when the field is left empty, as "Default is 3 retries": a line under the help
    /// in its type and ink, as the web's `fallback`.
    pub fn fallback(mut self, fallback: Option<impl Into<String>>) -> Self {
        self.fallback = fallback.map(Into::into);
        self
    }

    /// A short word after the label in the help's type and the muted ink, such as a unit.
    pub fn hint(mut self, hint: Option<impl Into<String>>) -> Self {
        self.hint = hint.map(Into::into);
        self
    }

    /// The hint is the setting's key, as a document or a command line writes it: drawn in the code
    /// face and never translated, as the web's `keyHint`.
    pub fn key_hint(mut self, key: bool) -> Self {
        self.key_hint = key;
        self
    }

    /// Words beside the label after the hint, in the help's type and the muted ink, as the web's
    /// `note` (a badge's or a docs link's words).
    pub fn note(mut self, note: Option<impl Into<String>>) -> Self {
        self.note = note.map(Into::into);
        self
    }

    /// A part beside the label after the hint and the note's words, as the web's `note` given a
    /// node: a badge, a link to the docs. Drawn by the caller 8 after the label, the row wrapping
    /// where it has no room; text in it takes the help's type and the muted ink unless it paints
    /// its own.
    pub fn note_ui(mut self, note: impl FnOnce(&mut egui::Ui) + 'static) -> Self {
        self.note_ui = Some(Box::new(note));
        self
    }

    /// The label names a key, so it is drawn in the code face, as the web's `mono`.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// A star after the label in the critical ink.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// How `required` is marked: the star, or the word after the label.
    pub fn required_mark(mut self, mark: RequiredMark) -> Self {
        self.required_mark = mark;
        self
    }

    /// What is wrong with the value, as one critical issue: the control edged in the critical ink
    /// and the issue mark at its end.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// The app is working on the value, such as saving it: a spinner at the control's end, before
    /// the issue mark if one shows, as the web's `busy`.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Why the value cannot be changed now, as the web's `reason`: the control is drawn shut, and
    /// the field stays one stop named by its label that says the reason in a tooltip on hover, on
    /// focus and on a tap; the reason is its description to a screen reader.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    pub fn show<R>(self, ui: &mut egui::Ui, control: impl FnOnce(&mut egui::Ui) -> R) -> R {
        self.show_full(ui, control).inner
    }

    /// Draws the field as [`show`](Self::show) does, and answers the issue mark's state and the
    /// issue action pressed besides the control's answer.
    pub fn show_full<R>(mut self, ui: &mut egui::Ui, control: impl FnOnce(&mut egui::Ui) -> R) -> FieldOutput<R> {
        let t = crate::tokens(ui.ctx());
        let words = self.words.take().unwrap_or_else(|| FieldWords::from_catalog(ui.ctx()));
        let row: Option<(egui::Id, FieldRow)> = ui.data(|d| d.get_temp(field_row_id()));
        let lined = row.is_some();
        let (row_id, wanted) = row.unwrap_or((egui::Id::NULL, FieldRow::default()));
        let mut had = [0.0_f32; 4];
        let mut issue_open = false;
        let mut action = None;
        let mut shut_pressed = false;
        let fixing = self.error.is_some() && self.fix.is_some();
        // every issue, the error first, as the mark and the lines say them
        let issues: Vec<FieldIssue> = self
            .error
            .iter()
            .map(|text| FieldIssue::critical(text.clone()))
            .chain(self.issues.iter().cloned())
            .collect();
        let tone = if issues.iter().any(|i| i.tone == super::IssueTone::Critical) {
            Some(super::IssueTone::Critical)
        } else {
            issues.first().map(|_| super::IssueTone::Warning)
        };
        let marked = tone.is_some() && !self.below;
        let below = tone.is_some() && self.below;
        let shut = self.reason.is_some();
        let out = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = if lined { 0.0 } else { 6.0 };
                let top = ui.cursor().top();
                // the label line as one text: the label, the star, then 8 apart the required word,
                // the hint and the note, on its baseline
                let mut line = egui::text::LayoutJob::default();
                let style = ui.style().clone();
                let label_face = self
                    .mono
                    .then(|| crate::mono_font(ui.ctx(), crate::TextRole::Label.font(&t).size, 500.0));
                let mut label = crate::TextRole::Label
                    .rich(&t, &self.label)
                    .color(t.color("foreground"));
                if let Some(face) = &label_face {
                    label = label.font(face.clone());
                }
                label.append_to(&mut line, &style, egui::FontSelection::Default, egui::Align::BOTTOM);
                if self.required && self.required_mark == RequiredMark::Star {
                    crate::TextRole::Label
                        .rich(&t, " *")
                        .color(t.color("critical-ink"))
                        .append_to(&mut line, &style, egui::FontSelection::Default, egui::Align::BOTTOM);
                }
                let mut after = |words: &str, mono: bool| {
                    // 8 of room before it, as the web's `gap-x-2`
                    crate::TextRole::Help.rich(&t, "\u{2002}\u{2009}").append_to(
                        &mut line,
                        &style,
                        egui::FontSelection::Default,
                        egui::Align::BOTTOM,
                    );
                    let mut text = crate::TextRole::Help.rich(&t, words).color(t.color("muted-foreground"));
                    if mono {
                        text = text.font(crate::mono_font(ui.ctx(), crate::TextRole::Help.font(&t).size, 400.0));
                    }
                    text.append_to(&mut line, &style, egui::FontSelection::Default, egui::Align::BOTTOM);
                };
                if self.required && self.required_mark == RequiredMark::Word {
                    after(&words.required, false);
                }
                if let Some(hint) = &self.hint {
                    after(hint, self.key_hint);
                }
                if let Some(note) = &self.note {
                    after(note, false);
                }
                let note_ui = self.note_ui.take();
                let label = match self.handle {
                    Some(id) => {
                        let label = ui.add(
                            egui::Label::new(line)
                                .selectable(false)
                                .sense(egui::Sense::click_and_drag()),
                        );
                        ui.data_mut(|d| d.insert_temp(id, label.clone()));
                        label
                    }
                    None => {
                        let label = ui.add(egui::Label::new(line).wrap());
                        if self.required && self.required_mark == RequiredMark::Star {
                            // the star said as the word, as the web's screen reader text
                            let said = format!("{} {}", self.label, words.required);
                            label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
                        }
                        label
                    }
                };
                let label_id = label.id;
                if let Some(note) = note_ui {
                    // a part 8 after the label on its line, centered on it, or on a line of its
                    // own under it where it has no room (its width the frame before); in the
                    // help's type and the muted ink unless it paints its own
                    let width_id = label.id.with("note-width");
                    let wanted: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or(0.0);
                    let right = ui.max_rect().right();
                    let beside = label.rect.right() + 8.0 + wanted <= right;
                    let row = if beside {
                        egui::Rect::from_min_max(
                            egui::pos2(label.rect.right() + 8.0, label.rect.top()),
                            egui::pos2(right, label.rect.bottom()),
                        )
                    } else {
                        let top = ui.cursor().top() - ui.spacing().item_spacing.y + 2.0;
                        egui::Rect::from_min_max(
                            egui::pos2(ui.max_rect().left(), top),
                            egui::pos2(right, top + label.rect.height()),
                        )
                    };
                    let mut part = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(row)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    part.style_mut().override_font_id = Some(crate::TextRole::Help.font(&t));
                    part.visuals_mut().override_text_color = Some(t.color("muted-foreground"));
                    note(&mut part);
                    let used = part.min_rect();
                    ui.data_mut(|d| d.insert_temp(width_id, used.width()));
                    ui.advance_cursor_after_rect(egui::Rect::from_min_max(
                        egui::pos2(label.rect.left(), label.rect.top().min(used.top())),
                        egui::pos2(
                            label.rect.right().max(used.right()),
                            label.rect.bottom().max(used.bottom()),
                        ),
                    ));
                }
                had[0] = ui.cursor().top() - top;
                if lined && wanted.parts[0] > had[0] {
                    ui.add_space(wanted.parts[0] - had[0]);
                }
                let top = ui.cursor().top();
                if let Some(description) = &self.description {
                    // 4 under the label, as the web's description sits
                    ui.add_space(if lined { 6.0 } else { -2.0 });
                    ui.add(
                        egui::Label::new(
                            crate::TextRole::Body
                                .rich(&t, description)
                                .color(t.color("muted-foreground")),
                        )
                        .wrap(),
                    );
                }
                had[1] = ui.cursor().top() - top;
                if lined && wanted.parts[1] > had[1] {
                    ui.add_space(wanted.parts[1] - had[1]);
                }
                let top = ui.cursor().top();
                if lined {
                    ui.add_space(6.0);
                }
                // what the control is told: the worst tone, and the room for the mark and spinner
                let told = FieldControl {
                    tone,
                    room: match (marked, self.busy) {
                        (true, true) => 56.0,
                        (true, false) | (false, true) => 28.0,
                        (false, false) => 0.0,
                    },
                    label: Some(label_id),
                };
                let before: Option<FieldControl> = ui.data(|d| d.get_temp(field_control_id()));
                ui.data_mut(|d| d.insert_temp(field_control_id(), told));
                let inner = ui.scope(|ui| {
                    if shut {
                        ui.disable();
                    }
                    let inner = control(ui);
                    // the control took what it was told unless it is still there
                    let taken = ui.data(|d| d.get_temp::<FieldControl>(field_control_id())).is_none();
                    let rect = ui.min_rect();
                    let end = ui.max_rect().right();
                    // a control across the field's width (an input, an editor) wears the edge; the
                    // mark and the spinner stand at the field's end either way
                    if let Some(tone) = tone
                        && !taken
                        && rect.right() >= end - 1.0
                    {
                        super::schema_form::mark::paint_edge(ui, &t, rect, tone);
                    }
                    let side = t.density("control-sm");
                    // centered on the control's height, as the web's `inset-y-0 my-auto`
                    let spot = egui::Rect::from_center_size(
                        egui::pos2(end - 4.0 - side / 2.0, rect.center().y),
                        egui::vec2(side, side),
                    );
                    if self.busy {
                        let at = if marked {
                            spot.translate(egui::vec2(-side, 0.0))
                        } else {
                            spot
                        };
                        super::spinner(ui, ui.painter(), at.center(), 5.25, t.color("muted-foreground"));
                    }
                    if marked {
                        use super::schema_form::mark::{MarkWords, Shown, issue_mark};
                        let shown: Vec<Shown> = issues
                            .iter()
                            .enumerate()
                            .map(|(at, issue)| Shown {
                                tone: issue.tone,
                                text: issue.text.clone(),
                                detail: issue.detail.clone(),
                                // the error, listed first, carries the action
                                fix: (at == 0 && fixing)
                                    .then(|| self.fix.as_ref().map(|(_, value, _)| value.clone()))
                                    .flatten(),
                                actions: issue.actions.clone(),
                            })
                            .collect();
                        let id = ui.scope_id().with(("issues", &self.label));
                        let open = self
                            .issue_open
                            .unwrap_or_else(|| ui.data(|d| d.get_temp(id)).unwrap_or(false));
                        let fix_words = self.fix.as_ref().map(|(label, _, _)| label.clone()).unwrap_or_default();
                        let use_fix = move |_: &serde_json::Value| fix_words.clone();
                        let mark_words = MarkWords {
                            critical: &words.critical,
                            warning: &words.warning,
                            use_fix: &use_fix,
                        };
                        let out = issue_mark(ui, id, spot, &shown, open, &mark_words);
                        if let (Some(value), Some((_, _, key))) = (out.fix, &self.fix) {
                            ui.data_mut(|d| d.insert_temp(*key, value));
                        }
                        action = out.action;
                        let now = if out.toggled { !open } else { open && !out.closed };
                        if now != open {
                            ui.data_mut(|d| d.insert_temp(id, now));
                        }
                        issue_open = now;
                    }
                    inner
                });
                match before {
                    Some(before) => {
                        ui.data_mut(|d| d.insert_temp(field_control_id(), before));
                    }
                    None => {
                        ui.data_mut(|d| d.remove_temp::<FieldControl>(field_control_id()));
                    }
                }
                if let Some(reason) = &self.reason {
                    shut_pressed = shut_stop(ui, &t, inner.response.rect, &self.label, reason);
                }
                had[2] = ui.cursor().top() - top;
                if lined && wanted.parts[2] > had[2] {
                    ui.add_space(wanted.parts[2] - had[2]);
                }
                let top = ui.cursor().top();
                if below || self.help.is_some() || self.fallback.is_some() {
                    if lined {
                        ui.add_space(6.0);
                    }
                    ui.vertical(|ui| {
                        // the help, the fallback and the lines 2 apart, as the web's `gap-0.5`
                        ui.spacing_mut().item_spacing.y = 2.0;
                        if below {
                            // the error's fix, as an action under its line
                            let mut lines = issues.clone();
                            if fixing && let (Some(first), Some((label, _, _))) = (lines.first_mut(), &self.fix) {
                                first.actions.insert(0, label.clone());
                            }
                            action = issue_lines(ui, &t, &lines, &words);
                            if fixing && let (Some((0, at)), Some((_, value, key))) = (action, &self.fix) {
                                if at == 0 {
                                    ui.data_mut(|d| d.insert_temp(*key, value.clone()));
                                    action = None;
                                } else {
                                    action = Some((0, at - 1));
                                }
                            }
                        }
                        for text in [&self.help, &self.fallback].into_iter().flatten() {
                            ui.add(
                                egui::Label::new(
                                    crate::TextRole::Help.rich(&t, text).color(t.color("muted-foreground")),
                                )
                                .wrap(),
                            );
                        }
                    });
                }
                if let Some(help) = self.help_ui.take() {
                    if lined {
                        ui.add_space(6.0);
                    }
                    help(ui);
                }
                had[3] = ui.cursor().top() - top;
                if lined && wanted.parts[3] > had[3] {
                    ui.add_space(wanted.parts[3] - had[3]);
                }
                inner.inner
            })
            .inner;
        if lined {
            // what this field took of each part, for the next frame to line the row up to
            let key = row_id.with("measured");
            ui.data_mut(|d| {
                let mut seen: FieldRow = d.get_temp(key).unwrap_or_default();
                for (part, height) in had.iter().enumerate() {
                    seen.parts[part] = seen.parts[part].max(*height);
                }
                d.insert_temp(key, seen);
            });
        }
        FieldOutput {
            inner: out,
            issue_open,
            action,
            shut_pressed,
        }
    }
}

/// A shut field's stop over its control, as the web's `field-shut`: one stop named by the label,
/// the pointer not allowed over it, the reason in a tooltip on hover, on focus and on a tap, and
/// as its description; the focus ring round the control while it has the keyboard. True when it
/// was pressed.
pub(crate) fn shut_stop(ui: &mut Ui, t: &crate::Tokens, rect: Rect, label: &str, reason: &str) -> bool {
    let id = ui.scope_id().with(("field-shut", label));
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, false, label));
    let reason_said = reason.to_owned();
    ui.ctx()
        .accesskit_node_builder(id, |node| node.set_description(reason_said));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
    }
    if response.clicked() {
        response.request_focus();
    }
    super::focus_ring(ui.painter(), t, rect, t.radius("control"), &response);
    let pressed = response.clicked();
    super::tooltip(response, reason.to_owned());
    pressed
}

/// A field's issues said under its control, as the web's `IssueLines`: each a line in its tone's
/// ink after its 14 mark (2 down, 6 before the words) in the help's text, its detail quiet after
/// it and its actions as underlined links, 4 apart, said after the tone's word to a screen reader.
/// The action pressed, by the issue's place and its own.
fn issue_lines(ui: &mut Ui, t: &crate::Tokens, issues: &[FieldIssue], words: &FieldWords) -> Option<(usize, usize)> {
    let mut pressed = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for (place, issue) in issues.iter().enumerate() {
            let (ink, icon, word) = match issue.tone {
                super::IssueTone::Critical => (t.color("critical-ink"), crate::Icon::CircleAlert, &words.critical),
                super::IssueTone::Warning => (t.color("warning-ink"), crate::Icon::TriangleAlert, &words.warning),
            };
            let room = ui.available_width() - 14.0 - 6.0;
            let start = ui.cursor().min;
            let line = ui.scope_builder(
                egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                    egui::pos2(start.x + 20.0, start.y),
                    egui::vec2(room.max(1.0), f32::INFINITY),
                )),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let mut job = egui::text::LayoutJob::default();
                    let style = ui.style().clone();
                    crate::TextRole::Help.rich(t, &issue.text).color(ink).append_to(
                        &mut job,
                        &style,
                        egui::FontSelection::Default,
                        egui::Align::TOP,
                    );
                    if let Some(detail) = &issue.detail {
                        crate::TextRole::Help
                            .rich(t, format!(" {detail}"))
                            .color(t.color("muted-foreground"))
                            .append_to(&mut job, &style, egui::FontSelection::Default, egui::Align::TOP);
                    }
                    let line = ui.add(egui::Label::new(job).wrap());
                    if !issue.actions.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            for (at, label) in issue.actions.iter().enumerate() {
                                if super::schema_form::mark::fix_link(ui, t, label).clicked() {
                                    pressed = Some((place, at));
                                }
                            }
                        });
                    }
                    line
                },
            );
            let said = match &issue.detail {
                Some(detail) => format!("{word}{}. {detail}", issue.text),
                None => format!("{word}{}", issue.text),
            };
            line.inner
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
            crate::icons::paint(
                ui.painter(),
                egui::pos2(start.x + 7.0, start.y + 2.0 + 7.0),
                icon,
                14.0,
                ink,
            );
            ui.allocate_rect(
                egui::Rect::from_min_max(
                    start,
                    egui::pos2(start.x + 20.0 + room.max(1.0), line.response.rect.bottom()),
                ),
                egui::Sense::hover(),
            );
        }
    });
    pressed
}

/// A [`toolbar`] as a strip across the top of a pane, as the web's `Toolbar` with
/// `variant="pane"`: `panel-pad` across, 8 over and under, a rule under it.
pub fn pane_toolbar(ui: &mut Ui, start: impl FnOnce(&mut Ui), end: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    let pad = t.density("panel-pad") as i8;
    let strip = Frame::new()
        .inner_margin(Margin::symmetric(pad, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            toolbar(ui, start, end);
        })
        .response
        .rect;
    ui.painter().hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, t.color("border")),
    );
}
