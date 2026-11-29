//! Several short values typed into one field, each a chip, after sokkel-ui's `TagsField`.

use egui::{
    Frame, Id, Key, Margin, Modifiers, Order, Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2,
};

use super::fields::{Field, FieldWords};
use crate::{Chip, ChipWords, IssueTone, TextRole, tokens};

/// How many suggestions the list shows at most.
const SHOWN: usize = 6;

/// The words a tags field says, each with an English default; `{tag}` and `{count}` are filled in.
#[derive(Clone, Debug)]
pub struct TagsFieldWords {
    /// A tag's remove button (`tagsField.remove`).
    pub remove: String,
    /// Said when a tag typed is in already (`tagsField.duplicate`).
    pub duplicate: String,
    /// Said when the field holds as many tags as it takes, one (`tagsField.full`, one).
    pub full_one: String,
    /// The same, for any other count (`tagsField.full`, other).
    pub full_other: String,
    /// The list of suggestions under the input (`tagsField.suggestions`).
    pub suggestions: String,
    pub field: FieldWords,
}

impl Default for TagsFieldWords {
    fn default() -> Self {
        Self {
            remove: "Remove {tag}".into(),
            duplicate: "{tag} is in already".into(),
            full_one: "Up to 1 tag".into(),
            full_other: "Up to {count} tags".into(),
            suggestions: "Suggestions".into(),
            field: FieldWords::default(),
        }
    }
}

impl TagsFieldWords {
    fn full(&self, count: usize) -> String {
        let phrase = if count == 1 { &self.full_one } else { &self.full_other };
        phrase.replace("{count}", &count.to_string())
    }
}

/// What the field keeps between frames: the text typed, why the last tag was refused, the
/// suggestion marked, and where its frame and its list stood.
#[derive(Clone, Default)]
struct Typing {
    text: String,
    refused: Option<String>,
    marked: Option<usize>,
    frame: Option<Rect>,
    list: Option<Rect>,
}

/// A tags field, as sokkel-ui's `TagsField`: a [`Field`] around a frame (on `field`, edged in
/// `input`, at least the control's height, padded 6 across and 4 down) that wraps its tags, each a
/// chip with its remove button, then the input (24 tall, at `text.sm`) taking the rest of the line,
/// never narrower than 96. Enter or a comma adds what is typed, Backspace in an empty input takes
/// the last tag off, and the suggestions that hold the text and are not in already are listed under
/// the frame, up to six, the arrows marking one for Enter to take and Escape clearing the text. A
/// tag in already, or one past [`max`](TagsField::max), is refused and the field says why.
pub struct TagsField<'a> {
    label: String,
    suggestions: &'a [&'a str],
    max: Option<usize>,
    normalize: Option<&'a dyn Fn(&str) -> String>,
    placeholder: Option<String>,
    hint: Option<String>,
    help: Option<String>,
    disabled: bool,
    words: TagsFieldWords,
}

impl<'a> TagsField<'a> {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            suggestions: &[],
            max: None,
            normalize: None,
            placeholder: None,
            hint: None,
            help: None,
            disabled: false,
            words: TagsFieldWords::default(),
        }
    }

    /// Tags offered under the input as it is typed in.
    pub fn suggestions(mut self, suggestions: &'a [&'a str]) -> Self {
        self.suggestions = suggestions;
        self
    }

    /// The most tags it takes.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Turns what is typed into a tag, such as to lower its case; the text trimmed by default.
    pub fn normalize(mut self, normalize: &'a dyn Fn(&str) -> String) -> Self {
        self.normalize = Some(normalize);
        self
    }

    /// Words in the empty input while there are no tags.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// A short word after the label, as the field's.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Small words under the frame, as the field's.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Turns it off: no input and no remove buttons.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn words(mut self, words: TagsFieldWords) -> Self {
        self.words = words;
        self
    }

    fn normal(&self, text: &str) -> String {
        match self.normalize {
            Some(normalize) => normalize(text),
            None => text.trim().to_owned(),
        }
    }

    /// The input's id, as a test or a caller focuses it.
    pub fn input_id(label: &str) -> Id {
        Id::unique(("sokkel-tags-field", label)).with("input")
    }

    /// Draws the field over `tags`; true when a tag was added or taken off.
    pub fn show(self, ui: &mut Ui, tags: &mut Vec<String>) -> bool {
        let t = tokens(ui.ctx());
        let id = Id::unique(("sokkel-tags-field", self.label.as_str()));
        let input_id = Self::input_id(&self.label);
        let mut typing: Typing = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let before = tags.clone();

        // adds a tag from what was typed, or says why not
        let add = |raw: &str, tags: &mut Vec<String>, typing: &mut Typing| {
            let tag = self.normal(raw);
            if tag.is_empty() {
                return;
            }
            let full = self.max.is_some_and(|max| tags.len() >= max);
            if tags.contains(&tag) {
                typing.refused = Some(self.words.duplicate.replace("{tag}", &tag));
            } else if full {
                typing.refused = Some(self.words.full(self.max.unwrap_or(0)));
            } else {
                tags.push(tag);
                typing.refused = None;
            }
            typing.text.clear();
            typing.marked = None;
        };
        let offered = |text: &str, tags: &[String]| -> Vec<&'a str> {
            let typed = self.normal(text).to_lowercase();
            if typed.is_empty() {
                return Vec::new();
            }
            self.suggestions
                .iter()
                .copied()
                .filter(|one| one.to_lowercase().contains(&typed) && !tags.iter().any(|tag| tag == one))
                .take(SHOWN)
                .collect()
        };

        // the keys the input hears before its text edit does
        let focused = ui.memory(|m| m.has_focus(input_id));
        if focused && !self.disabled {
            let open = offered(&typing.text, tags);
            let (down, up, enter, escape, back) = ui.input_mut(|i| {
                let open = !open.is_empty();
                let down = open && i.consume_key(Modifiers::NONE, Key::ArrowDown);
                let up = open && i.consume_key(Modifiers::NONE, Key::ArrowUp);
                let enter = i.consume_key(Modifiers::NONE, Key::Enter);
                let escape = open && i.consume_key(Modifiers::NONE, Key::Escape);
                // Backspace in an empty input takes the last tag off, its key kept from the edit
                let back = typing.text.is_empty() && i.consume_key(Modifiers::NONE, Key::Backspace);
                (down, up, enter, escape, back)
            });
            let count = open.len();
            if down && count > 0 {
                typing.marked = Some(typing.marked.map_or(0, |at| (at + 1) % count));
            }
            if up && count > 0 {
                typing.marked = Some(match typing.marked {
                    None | Some(0) => count - 1,
                    Some(at) => at - 1,
                });
            }
            if enter {
                match typing.marked.and_then(|at| open.get(at)) {
                    Some(one) => add(one, tags, &mut typing),
                    None if !typing.text.trim().is_empty() => {
                        let text = typing.text.clone();
                        add(&text, tags, &mut typing);
                    }
                    None => {}
                }
            }
            if escape {
                typing.text.clear();
                typing.marked = None;
            }
            if back && !tags.is_empty() {
                tags.pop();
                typing.refused = None;
            }
        }

        let refused = typing.refused.clone();
        let mut field = Field::new(&self.label)
            .hint(self.hint.clone())
            .words(self.words.field.clone());
        if let Some(help) = &self.help {
            field = field.help(help);
        }
        if let Some(said) = &refused {
            field = field.issues([(IssueTone::Critical, said.clone())]);
        }
        let mut removed: Option<usize> = None;
        let mut input: Option<Response> = None;
        let frame_rect = field.show(ui, |ui| {
            if self.disabled {
                ui.multiply_opacity(t.number("disabled-opacity").unwrap_or(super::DISABLED));
            }
            // a press on the frame's own ground, between its tags, focuses the input
            if let Some(rect) = typing.frame
                && !self.disabled
                && ui.interact(rect, id.with("frame"), Sense::click()).clicked()
            {
                ui.memory_mut(|m| m.request_focus(input_id));
            }
            let height = super::finger_tall(ui.ctx(), &t, t.density("control"));
            let frame = Frame::new()
                .fill(t.color("field"))
                .stroke(Stroke::new(1.0, t.color("input")))
                .corner_radius(t.radius("control"))
                .inner_margin(Margin::symmetric(6, 4));
            let mut prepared = frame.begin(ui);
            let content = &mut prepared.content_ui;
            content.set_min_height(height - 2.0 - 8.0);
            content.set_width(ui.available_width() - 2.0 - 12.0);
            content.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for (index, tag) in tags.iter().enumerate() {
                    let words = ChipWords {
                        remove: self.words.remove.replace("{tag}", tag),
                        ..ChipWords::default()
                    };
                    if Chip::new(tag).removable(!self.disabled).words(words).show(ui).removed {
                        removed = Some(index);
                    }
                }
                // the rest of the line, or a line of its own when less than 96 is left
                if ui.available_size_before_wrap().x < 96.0 {
                    ui.end_row();
                }
                let font = TextRole::Body.font(&t);
                let mut edit = TextEdit::singleline(&mut typing.text)
                    .id(input_id)
                    .font(font)
                    .text_color(t.color("foreground"))
                    .frame(Frame::NONE)
                    .margin(Margin::symmetric(4, 0))
                    .min_size(vec2(0.0, 24.0))
                    .align(egui::Align2::LEFT_CENTER)
                    .desired_width((ui.available_size_before_wrap().x - 8.0).max(96.0 - 8.0).floor() - 1.0);
                if tags.is_empty()
                    && let Some(placeholder) = &self.placeholder
                {
                    edit = edit.hint_text(TextRole::Body.rich(&t, placeholder).color(t.color("muted-foreground")));
                }
                let response = ui.add_enabled(!self.disabled, edit).accessible_name(&self.label);
                input = Some(response);
            });
            let has_focus = input.as_ref().is_some_and(Response::has_focus);
            let edge = match (&refused, has_focus) {
                (_, true) => t.color("ring"),
                (Some(_), false) => t.color_at("critical", 0.8),
                (None, false) => t.color("input"),
            };
            prepared.frame.stroke = Stroke::new(1.0, edge);
            let outer = prepared.end(ui);
            if has_focus {
                ui.painter().rect_stroke(
                    outer.rect,
                    t.radius("control"),
                    Stroke::new(1.0, t.color("ring")),
                    StrokeKind::Outside,
                );
            }
            outer.rect
        });
        typing.frame = Some(frame_rect);

        if let Some(index) = removed {
            tags.remove(index);
            typing.refused = None;
            ui.memory_mut(|m| m.request_focus(input_id));
        }
        if let Some(input) = &input {
            if input.changed() {
                typing.refused = None;
                typing.marked = None;
                // a comma adds what came before it, the rest kept typed
                if typing.text.contains(',') {
                    let text = std::mem::take(&mut typing.text);
                    let mut parts: Vec<&str> = text.split(',').collect();
                    let rest = parts.pop().unwrap_or_default().to_owned();
                    for part in parts {
                        add(part, tags, &mut typing);
                    }
                    typing.text = rest;
                }
            }
            // leaving the input adds what is typed, unless the press was on a suggestion
            let on_list = typing
                .list
                .zip(ui.ctx().pointer_latest_pos())
                .is_some_and(|(list, at)| list.contains(at));
            if input.lost_focus() && !on_list && !typing.text.trim().is_empty() {
                let text = typing.text.clone();
                add(&text, tags, &mut typing);
            }
        }

        // the suggestions, 4 under the frame and as wide
        let open = offered(&typing.text, tags);
        typing.list = None;
        let shown = !open.is_empty() && !self.disabled && ui.memory(|m| m.has_focus(input_id));
        if shown {
            let mut taken: Option<&str> = None;
            let area = egui::Area::new(id.with("suggestions"))
                .order(Order::Foreground)
                .fixed_pos(pos2(frame_rect.left(), frame_rect.bottom() + 4.0))
                .show(ui.ctx(), |ui| {
                    Frame::new()
                        .fill(t.color("popover"))
                        .stroke(Stroke::new(1.0, t.color("border")))
                        .corner_radius(t.radius("control"))
                        .shadow(t.shadow("elevation-pop"))
                        .inner_margin(Margin::same(4))
                        .show(ui, |ui| {
                            let width = frame_rect.width() - 2.0 - 8.0;
                            ui.set_width(width);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (index, one) in open.iter().enumerate() {
                                let words = egui::WidgetText::from(
                                    TextRole::Body.rich(&t, *one).color(t.color("popover-foreground")),
                                )
                                .into_galley(
                                    ui,
                                    Some(egui::TextWrapMode::Truncate),
                                    width - 16.0,
                                    TextRole::Body.font(&t),
                                );
                                let (row, hit) =
                                    ui.allocate_exact_size(vec2(width, words.size().y + 8.0), Sense::click());
                                let marked = typing.marked == Some(index);
                                hit.widget_info(|| {
                                    egui::WidgetInfo::selected(egui::Role::ListItem, true, marked, *one)
                                });
                                if marked || hit.hovered() {
                                    ui.painter().rect_filled(row, t.radius("mini"), t.color("hover"));
                                }
                                ui.painter().galley(
                                    pos2(row.left() + 8.0, row.top() + 4.0),
                                    words,
                                    t.color("popover-foreground"),
                                );
                                if hit.clicked() {
                                    taken = Some(one);
                                }
                            }
                        });
                });
            area.response
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, &self.words.suggestions));
            typing.list = Some(area.response.rect);
            if let Some(one) = taken {
                add(one, tags, &mut typing);
                ui.memory_mut(|m| m.request_focus(input_id));
            }
        }
        ui.data_mut(|d| d.insert_temp(id, typing));
        *tags != before
    }
}
