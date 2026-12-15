//! A field for a secret (a token, a key, a password), after sokkel-ui's `SecretField` (its spec,
//! `parts/secret-field`): masked while typed with a reveal, and sealed once a secret is set, so the
//! secret already set is never read back.

use egui::{Key, Rect, Response, Sense, Stroke, TextEdit, Ui, pos2, vec2};

use crate::{Icon, TextRole, icons, tokens};

/// The words a secret field says, beside its field's own.
#[derive(Clone, Debug)]
pub struct SecretFieldWords {
    /// The note of a sealed field set at no time given.
    pub set: String,
    /// The note of a sealed field, `{when}` when it was set, relative to now: `Set 2 days ago`.
    pub set_when: String,
    pub replace: String,
    /// Replace's name, `{label}` the field's label: `Replace API token`.
    pub replace_label: String,
    pub cancel: String,
    pub show: String,
    pub hide: String,
}

impl SecretFieldWords {
    /// The words from the catalog installed on `ctx` (`secretField.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            set: catalog.word("secretField.set", &english.set),
            set_when: catalog.word("secretField.setWhen", &english.set_when),
            replace: catalog.word("secretField.replace", &english.replace),
            replace_label: catalog.word("secretField.replaceLabel", &english.replace_label),
            cancel: catalog.word("secretField.cancel", &english.cancel),
            show: catalog.word("secretField.show", &english.show),
            hide: catalog.word("secretField.hide", &english.hide),
        }
    }
}

/// A label put mid-sentence, as the web's `midSentence`: a capitalized first word (`Password`)
/// lowercased, an acronym (`API token`) kept.
fn mid_sentence(label: &str) -> String {
    let mut chars = label.chars();
    match (chars.next(), chars.next()) {
        (Some(first), Some(second)) if first.is_ascii_uppercase() && second.is_ascii_lowercase() => {
            let mut said = first.to_ascii_lowercase().to_string();
            said.push_str(&label[first.len_utf8()..]);
            said
        }
        _ => label.to_owned(),
    }
}

impl Default for SecretFieldWords {
    fn default() -> Self {
        Self {
            set: "Set".into(),
            set_when: "Set {when}".into(),
            replace: "Replace".into(),
            replace_label: "Replace {label}".into(),
            cancel: "Cancel".into(),
            show: "Show".into(),
            hide: "Hide".into(),
        }
    }
}

/// What a secret field keeps between frames: whether a sealed field is open for a new secret,
/// whether the secret typed shows, and where the focus goes next.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    replacing: Option<bool>,
    revealed: bool,
    focus_input: bool,
    focus_replace: bool,
    /// The frame had the focus in it last frame, on the input, the reveal or Cancel.
    focused: bool,
}

/// A field for a secret: its label (with a required mark, a hint), the input masked as it is typed
/// in the code face, a reveal at its end, and help or an issue under it. Sealed (`sealed`, a secret
/// already set), it shows a key, eight dots and when it was set, and Replace opens it for a new
/// secret; Cancel or Escape seals it again, the typed secret dropped. The value is the new secret
/// typed, empty for none: a sealed secret is never read back.
#[must_use = "add it with `ui.add(...)`"]
pub struct SecretField<'a> {
    id: egui::Id,
    label: String,
    value: &'a mut String,
    sealed: bool,
    set_at: Option<String>,
    set_at_ms: Option<f64>,
    now_ms: Option<f64>,
    default_replacing: bool,
    placeholder: Option<String>,
    mono: bool,
    required: bool,
    required_mark: super::RequiredMark,
    hint: Option<String>,
    description: Option<String>,
    help: Option<String>,
    error: Option<String>,
    issues: Vec<super::FieldIssue>,
    issue_open: Option<bool>,
    below: bool,
    read_only: bool,
    enabled: bool,
    reason: Option<String>,
    bare: bool,
    focus: bool,
    words: Option<SecretFieldWords>,
    field_words: Option<super::FieldWords>,
}

impl<'a> SecretField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut String) -> Self {
        Self {
            id: egui::Id::unique(id),
            label: label.into(),
            value,
            sealed: false,
            set_at: None,
            set_at_ms: None,
            now_ms: None,
            default_replacing: false,
            placeholder: None,
            mono: true,
            required: false,
            required_mark: super::RequiredMark::Star,
            hint: None,
            description: None,
            help: None,
            error: None,
            issues: Vec::new(),
            issue_open: None,
            below: false,
            read_only: false,
            enabled: true,
            reason: None,
            bare: false,
            focus: false,
            words: None,
            field_words: None,
        }
    }

    /// A secret is already set where the app keeps it: the field shows it as set until Replace.
    pub fn sealed(mut self, sealed: bool) -> Self {
        self.sealed = sealed;
        self
    }

    /// When the secret was set, already said relative to now (`2 days ago`), said after
    /// `words.set_when`.
    pub fn set_at(mut self, ago: impl Into<String>) -> Self {
        self.set_at = Some(ago.into());
        self
    }

    /// When the secret was set, in milliseconds since the epoch, said relative to `now` (the clock
    /// when not given) after `words.set_when`, as the web's `setAt`.
    pub fn set_at_time(mut self, at: f64) -> Self {
        self.set_at_ms = Some(at);
        self
    }

    /// The moment `set_at_time` is counted from, in milliseconds since the epoch; the clock when not
    /// given.
    pub fn now(mut self, now: f64) -> Self {
        self.now_ms = Some(now);
        self
    }

    /// A sealed field starts open for a new secret, as if Replace was pressed.
    pub fn default_replacing(mut self, replacing: bool) -> Self {
        self.default_replacing = replacing;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The secret in the code face (the default), as keys and tokens are.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// A star after the label, or the word with [`RequiredMark::Word`](super::RequiredMark).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn required_mark(mut self, mark: super::RequiredMark) -> Self {
        self.required_mark = mark;
        self
    }

    /// A sentence between the label and the control: what the secret is for.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The app's issues, each a [`FieldIssue`](super::FieldIssue) or a tone and its message: the
    /// frame wears the worst one's edge and the issue mark says them.
    pub fn issues<I: Into<super::FieldIssue>>(mut self, issues: impl IntoIterator<Item = I>) -> Self {
        self.issues = issues.into_iter().map(Into::into).collect();
        self
    }

    /// Whether the issue mark's popover is open, held from outside; `None` leaves it to the field.
    pub fn issue_open(mut self, open: Option<bool>) -> Self {
        self.issue_open = open;
        self
    }

    /// The issues said as lines under the frame rather than behind its mark.
    pub fn issues_below(mut self, below: bool) -> Self {
        self.below = below;
        self
    }

    /// Why the secret cannot be changed now: shut as disabled, yet one stop named by the label
    /// that says the reason on hover, focus and a tap.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    /// The field's own words (the required word, the issue words); from the catalog when not
    /// given.
    pub fn field_words(mut self, words: super::FieldWords) -> Self {
        self.field_words = Some(words);
        self
    }

    /// A short note beside the label: a format, a unit.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// A sentence under the input.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Why the value is refused, as one critical issue.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// No reveal, no Cancel and no Replace; an open input is focusable and selectable.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Cannot be used: faded, no buttons.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The control alone, without the label and the issue mark, for a form that draws its own; the
    /// label names the input, and an error colors its edge.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// Give the input the focus this frame, as a dialog does when it opens.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: SecretFieldWords) -> Self {
        self.words = Some(words);
        self
    }

    fn changeable(&self) -> bool {
        self.enabled && self.reason.is_none() && !self.read_only
    }

    /// Draws the field, and answers the control's response with the issue mark's state and the
    /// issue action pressed.
    pub fn show(self, ui: &mut Ui) -> super::FieldOutput<Response> {
        if self.bare {
            let inner = self.control(ui);
            return super::FieldOutput {
                inner,
                issue_open: false,
                action: None,
                shut_pressed: false,
            };
        }
        let mut field = super::Field::new(self.label.clone())
            .required(self.required)
            .required_mark(self.required_mark)
            .hint(self.hint.clone())
            .description_if(self.description.clone())
            .help_if(self.help.clone())
            .error(self.error.clone())
            .issues(self.issues.clone())
            .issue_open(self.issue_open)
            .issues_below(self.below)
            .reason(self.reason.clone());
        if let Some(words) = self.field_words.clone() {
            field = field.words(words);
        }
        field.show_full(ui, |ui| self.control(ui))
    }
}

impl egui::Widget for SecretField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).inner
    }
}

impl SecretField<'_> {
    fn control(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| SecretFieldWords::from_catalog(ui.ctx()));
        // the field round it says its worst tone and the room its mark keeps; bare, its own issues
        let told = super::fields::take_field_control(ui.ctx());
        let tone = match told {
            Some(told) => told.tone,
            None => {
                let critical = self.error.is_some() || self.issues.iter().any(|i| i.tone == super::IssueTone::Critical);
                if critical {
                    Some(super::IssueTone::Critical)
                } else {
                    self.issues.first().map(|_| super::IssueTone::Warning)
                }
            }
        };
        let mark_room = told.map_or(0.0, |told| told.room);
        let enabled = self.enabled && self.reason.is_none() && ui.is_enabled();
        let held_id = self.id.with("held");
        let mut held: Held = ui.data(|d| d.get_temp(held_id)).unwrap_or_default();
        let replacing = held.replacing.unwrap_or(self.default_replacing);
        let sealed = self.sealed && !replacing;
        let width = ui.available_width();
        let height = super::finger_tall(ui.ctx(), &t, t.density("control"));
        let (frame, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let radius = t.radius("control");
        let painter = ui.painter().clone();
        let ground_slot = painter.add(egui::Shape::Noop);
        let side = t.density("control-xs");
        let mut end = frame.right() - 4.0;
        let response;
        if sealed {
            // the key, eight dots, when it was set, and Replace at the end
            let mut replace = None;
            let note = match (&self.set_at, self.set_at_ms) {
                (Some(when), _) => words.set_when.replace("{when}", when),
                (None, Some(at)) => {
                    let now = self.now_ms.unwrap_or_else(|| {
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_or(0.0, |d| d.as_millis() as f64)
                    });
                    words.set_when.replace("{when}", &super::relative_time(at - now))
                }
                (None, None) => words.set.clone(),
            };
            if self.changeable() {
                let button = super::Button::new(&words.replace)
                    .variant(super::ButtonVariant::Ghost)
                    .size(super::ButtonSize::Xs);
                let name = if self.label.is_empty() {
                    words.replace.clone()
                } else {
                    words.replace_label.replace("{label}", &mid_sentence(&self.label))
                };
                let place = Rect::from_min_max(pos2(frame.left(), frame.top()), pos2(end, frame.bottom()));
                let hit = ui
                    .scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(place)
                            .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        |ui| ui.add(button),
                    )
                    .inner;
                let said = note.clone();
                hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
                ui.ctx()
                    .accesskit_node_builder(hit.id, |node| node.set_description(said));
                end = hit.rect.left() - 4.0;
                if held.focus_replace {
                    hit.request_focus();
                    held.focus_replace = false;
                }
                if hit.clicked() {
                    held.replacing = Some(true);
                    held.focus_input = true;
                    self.value.clear();
                }
                replace = Some(hit);
            }
            let ink = t.color("muted-foreground");
            let mut x = frame.left() + 10.0;
            icons::paint(&painter, pos2(x + 7.0, frame.center().y), Icon::KeyRound, 14.0, ink);
            x += 14.0 + 4.0;
            let dots_font = crate::mono_font(ui.ctx(), crate::mono_size(&t, t.text("sm").size), 400.0);
            let dots = painter.layout_no_wrap("\u{2022}".repeat(8), dots_font, ink);
            // widely tracked: each dot a quarter of the size apart
            let step = dots.size().x / 8.0 + 2.0;
            for i in 0..8 {
                painter.circle_filled(pos2(x + step * i as f32 + step / 2.0, frame.center().y), 2.0, ink);
            }
            x += step * 8.0 + 8.0;
            let galley = egui::WidgetText::from(TextRole::Help.rich(&t, note)).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                (end - x).max(1.0),
                TextRole::Help.font(&t),
            );
            painter.galley(pos2(x, frame.center().y - galley.size().y / 2.0), galley, ink);
            let ground = t.color_at("muted", 0.4);
            painter.set(
                ground_slot,
                egui::Shape::rect_filled(frame, radius, super::dim(ground, enabled)),
            );
            let edge = match tone {
                Some(tone) => t.color_at(super::schema_form::mark::tone_key(tone), 0.8),
                None => t.color("input"),
            };
            painter.rect_stroke(frame, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            response = replace.unwrap_or_else(|| ui.interact(frame, self.id.with("sealed"), Sense::hover()));
        } else {
            // a press anywhere in the open frame but a button focuses the input: made first, so
            // the input and the buttons over it take their own presses
            let press = ui.interact(frame, self.id.with("frame"), Sense::CLICK);
            // the buttons' places at the end, 4 apart: Cancel, then the reveal before it, both
            // before the room the field keeps for its issue mark
            end -= (mark_room - 4.0).max(0.0);
            let cancel_place = (self.sealed && self.changeable()).then(|| {
                let galley = egui::WidgetText::from(TextRole::Badge.rich(&t, &words.cancel)).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Badge.font(&t),
                );
                let w = (galley.size().x + 16.0).ceil();
                let place = Rect::from_min_size(pos2(end - w, frame.center().y - side / 2.0), vec2(w, side));
                end = place.left() - 4.0;
                place
            });
            let reveal_place = self.changeable().then(|| {
                let place = Rect::from_min_size(pos2(end - side, frame.center().y - side / 2.0), vec2(side, side));
                end = place.left() - 4.0;
                place
            });
            let input_id = self.id.with("input");
            let before = self.value.clone();
            let font = if self.mono {
                crate::mono_font(ui.ctx(), crate::mono_size(&t, t.text("body").size), 400.0)
            } else {
                TextRole::Body.font(&t)
            };
            let font_for_height = font.clone();
            let mut edit = TextEdit::singleline(self.value)
                .id(input_id)
                .password(!held.revealed)
                .font(font)
                .text_color(super::dim(t.color("foreground"), enabled))
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .desired_width((end - frame.left() - 10.0).max(1.0));
            if let Some(placeholder) = &self.placeholder {
                edit = edit.hint_text(
                    egui::RichText::new(placeholder)
                        .font(font_for_height.clone())
                        .color(t.color("muted-foreground")),
                );
            }
            // one line of the text, centered in the frame
            let line = ui.fonts_mut(|f| f.row_height(&font_for_height));
            let place = Rect::from_min_max(
                pos2(frame.left() + 10.0, frame.center().y - line / 2.0),
                pos2(end, frame.center().y + line / 2.0),
            );
            let mut inner = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(place)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            inner.spacing_mut().interact_size.y = 0.0;
            let field = inner.add_enabled(enabled, edit);
            if self.read_only && *self.value != before {
                // read only: shown and selectable, never changed
                *self.value = before;
            }
            let field = field.accessible_name(&self.label);
            if self.focus || held.focus_input || (enabled && press.clicked()) {
                field.request_focus();
                held.focus_input = false;
            }
            // Escape in a sealed field open for a new secret seals it again
            if self.sealed
                && self.changeable()
                && (field.has_focus() || field.lost_focus())
                && ui.input(|i| i.key_pressed(Key::Escape))
            {
                seal(&mut held, self.value);
            }
            let mut focused = field.has_focus();
            response = field;
            // the reveal: an eye, or a crossed eye while the secret shows, after the input in the
            // tab order
            if let Some(place) = reveal_place {
                let hit = ui.interact(place, self.id.with("reveal"), Sense::click());
                let (icon, word) = if held.revealed {
                    (Icon::EyeOff, &words.hide)
                } else {
                    (Icon::Eye, &words.show)
                };
                hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, held.revealed, word));
                if hit.hovered() {
                    painter.rect_filled(place, t.radius("sm"), t.color("hover"));
                }
                icons::paint(
                    &painter,
                    place.center(),
                    icon,
                    14.0,
                    t.color(if hit.hovered() {
                        "foreground"
                    } else {
                        "muted-foreground"
                    }),
                );
                super::focus_ring_inset(&painter, &t, place, t.radius("sm"), &hit);
                focused |= hit.has_focus();
                let hit = hit.on_hover_text(word.clone());
                if hit.clicked() {
                    held.revealed = !held.revealed;
                }
            }
            // Cancel, while a sealed field is open for a new secret, after the reveal
            if let Some(place) = cancel_place {
                let hit = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
                        ui.add(
                            super::Button::new(&words.cancel)
                                .variant(super::ButtonVariant::Ghost)
                                .size(super::ButtonSize::Xs),
                        )
                    })
                    .inner;
                focused |= hit.has_focus();
                if hit.clicked() {
                    seal(&mut held, self.value);
                }
            }
            held.focused = focused;
            // the frame in its state: the field's ground and edge, the ring edge with focus in it
            let state = match (tone, focused) {
                (Some(super::IssueTone::Critical), true) => "invalid+focus",
                (Some(super::IssueTone::Critical), false) => "invalid",
                (Some(super::IssueTone::Warning), true) => "warning+focus",
                (Some(super::IssueTone::Warning), false) => "warning",
                (None, true) => "focus",
                (None, false) => "rest",
            };
            let paint = t.paint(&format!("text-field.base.{state}.control")).unwrap_or_default();
            let ground = if enabled {
                paint.ground.unwrap_or_else(|| t.color("field"))
            } else {
                t.color_at("input", 0.5)
            };
            painter.set(ground_slot, egui::Shape::rect_filled(frame, radius, ground));
            // the edge keeps the issue's tone with focus in it, as the web's frame
            let edge = match tone {
                Some(tone) => t.color_at(super::schema_form::mark::tone_key(tone), 0.8),
                None => paint.edge.unwrap_or_else(|| t.color("input")),
            };
            painter.rect_stroke(frame, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            if focused {
                let ring = match tone {
                    Some(super::IssueTone::Critical) => paint
                        .ring
                        .map(|(color, width)| Stroke::new(width, color))
                        .unwrap_or_else(|| Stroke::new(3.0, t.color_at("critical", 0.2))),
                    Some(super::IssueTone::Warning) => Stroke::new(1.0, t.color_at("warning", 0.25)),
                    None => Stroke::new(1.0, t.color("ring")),
                };
                painter.rect_stroke(frame, radius, ring, egui::StrokeKind::Outside);
            }
            if !enabled && press.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
            }
        }
        ui.data_mut(|d| d.insert_temp(held_id, held));
        response
    }
}

/// Seal a field open for a new secret again: the typed secret dropped and masked, the focus on
/// Replace.
fn seal(held: &mut Held, value: &mut String) {
    held.replacing = Some(false);
    held.revealed = false;
    held.focus_replace = true;
    value.clear();
}
