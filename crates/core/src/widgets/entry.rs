//! A value typed as text into a field, after sokkel-ui's `entry.tsx` (`useEntry`, `TypedField`):
//! the input in a frame with the frame's buttons at its end, the value read from what is typed and
//! written back in one format once the field is left, and what does not read or falls outside the
//! bounds said with the field's issue mark, its action putting the bound in. The date and the time
//! fields are drawn by it.

use egui::{Id, Key, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::{FieldIssue, FieldWords, Input, IssueTone, RequiredMark};
use crate::{Icon, icons, tokens};

/// What a typed field keeps between frames: the text, the value it was last written from, whether
/// its problem is said yet, and whether its picker is open.
#[derive(Clone)]
pub(crate) struct EntryHeld<V> {
    pub text: String,
    pub from: Option<V>,
    pub told: bool,
    pub open: bool,
    /// The picker's place the keyboard is on.
    pub cursor: Option<i64>,
    /// The value was given from outside once, so a change after it writes the text again.
    pub seen: bool,
}

impl<V> Default for EntryHeld<V> {
    fn default() -> Self {
        Self {
            text: String::new(),
            from: None,
            told: true,
            open: false,
            cursor: None,
            seen: false,
        }
    }
}

/// The keys an open picker takes this frame, taken before the input could read them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PickerKeys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub page_up: bool,
    pub page_down: bool,
    pub home: bool,
    pub end: bool,
    /// Enter or Space: pick the place the keyboard is on.
    pub pick: bool,
}

/// What a picker drawn in its popup answers.
pub(crate) struct Picked<V> {
    pub value: Option<V>,
}

/// How a typed field reads, writes and bounds its value, and the words it says of them.
pub(crate) struct EntrySpec<'w, V> {
    pub id: Id,
    pub label: &'w str,
    pub read: &'w dyn Fn(&str) -> Option<V>,
    pub write: &'w dyn Fn(&V) -> String,
    pub before: &'w dyn Fn(&V, &V) -> bool,
    pub min: Option<V>,
    pub max: Option<V>,
    /// Said of text that does not read: its message and its example.
    pub unreadable: FieldIssue,
    pub under: &'w dyn Fn(&str) -> String,
    pub over: &'w dyn Fn(&str) -> String,
    pub use_bound: &'w dyn Fn(&str) -> String,
    pub clear: &'w str,
    pub pick: &'w str,
    pub pick_icon: Icon,
    pub placeholder: String,
    /// Words after the input in the muted ink, such as a zone.
    pub suffix: Option<String>,
}

/// What a field built on the typed field is given besides its value: its frame's words and states.
#[derive(Clone, Default)]
pub(crate) struct EntryLook {
    pub required: bool,
    pub required_mark: RequiredMark,
    pub hint: Option<String>,
    pub description: Option<String>,
    pub help: Option<String>,
    pub fallback: Option<String>,
    pub error: Option<String>,
    pub issues: Vec<FieldIssue>,
    pub issue_open: Option<bool>,
    pub below: bool,
    pub mono: bool,
    pub read_only: bool,
    pub enabled: bool,
    pub reason: Option<String>,
    pub open: Option<bool>,
    pub field_words: Option<FieldWords>,
    /// The frame alone, its label naming the input to a screen reader only; an issue edges it.
    pub bare: bool,
    /// The input takes the focus on this frame.
    pub focus: bool,
}

/// What a typed field answers.
#[derive(Clone, Debug, Default)]
pub(crate) struct EntryOut {
    pub changed: bool,
    /// What the field finds wrong itself (text that does not read, a value out of its bounds),
    /// whether or not it is said yet, as the web's `onIssueChange` hears it.
    pub issue: Option<FieldIssue>,
    pub open: bool,
    pub issue_open: bool,
    /// An action on an issue given from outside, by its place among those given and its own.
    pub action: Option<(usize, usize)>,
    /// Enter pressed in the input as it was left, the picker shut.
    pub entered: bool,
}

/// Draws a typed field: the [`Field`](super::Field) round a frame holding the input, the clear
/// button while an optional field holds text, and the pick button that opens `picker` under the
/// frame, lined up with its start. `picker` draws the popup's content, given the value, the keys
/// it takes and the keyboard's place; it answers a value picked, which closes it.
pub(crate) fn typed_field<V: Clone + PartialEq + Send + Sync + 'static>(
    ui: &mut Ui,
    spec: &EntrySpec<'_, V>,
    look: &EntryLook,
    value: &mut Option<V>,
    picker: impl FnOnce(&mut Ui, &Option<V>, &PickerKeys, &mut Option<i64>) -> Picked<V>,
) -> EntryOut {
    let t = tokens(ui.ctx());
    let mut held: EntryHeld<V> = ui.data(|d| d.get_temp(spec.id)).unwrap_or_default();
    if !held.seen || held.from != *value {
        // a value given from outside writes the text again and is said at once
        held.text = value.as_ref().map(|v| (spec.write)(v)).unwrap_or_default();
        held.from = value.clone();
        held.told = true;
        held.seen = true;
    }
    if let Some(open) = look.open {
        held.open = open;
    }
    let editable = look.enabled && !look.read_only && look.reason.is_none();
    if !editable {
        held.open = false;
    }
    let mut out = EntryOut::default();
    let input_id = spec.id.with("input");
    let pick_id = spec.id.with("pick");
    // the keys an open picker takes, before the input reads them
    let mut keys = PickerKeys::default();
    if held.open {
        ui.input_mut(|i| {
            let none = egui::Modifiers::NONE;
            keys.up = i.consume_key(none, Key::ArrowUp);
            keys.down = i.consume_key(none, Key::ArrowDown);
            keys.left = i.consume_key(none, Key::ArrowLeft);
            keys.right = i.consume_key(none, Key::ArrowRight);
            keys.page_up = i.consume_key(none, Key::PageUp);
            keys.page_down = i.consume_key(none, Key::PageDown);
            keys.home = i.consume_key(none, Key::Home);
            keys.end = i.consume_key(none, Key::End);
            keys.pick = i.consume_key(none, Key::Enter) | i.consume_key(none, Key::Space);
        });
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            // closed, the focus back on the pick button
            held.open = false;
            ui.memory_mut(|m| m.request_focus(pick_id));
        }
    }
    // the field's own problem: text that does not read, or a value out of its bounds
    let typed = held.text.trim().to_owned();
    let unreadable = !typed.is_empty() && (spec.read)(&typed).is_none();
    let under = |v: &V| spec.min.as_ref().is_some_and(|min| (spec.before)(v, min));
    let over = |v: &V| spec.max.as_ref().is_some_and(|max| (spec.before)(max, v));
    let bound: Option<V> = value.as_ref().and_then(|v| {
        if under(v) {
            spec.min.clone()
        } else if over(v) {
            spec.max.clone()
        } else {
            None
        }
    });
    let own: Option<FieldIssue> = if unreadable {
        Some(spec.unreadable.clone())
    } else {
        bound.as_ref().map(|b| {
            let written = (spec.write)(b);
            let said = if spec.min.as_ref() == Some(b) && value.as_ref().is_some_and(under) {
                (spec.under)(&written)
            } else {
                (spec.over)(&written)
            };
            FieldIssue::critical(said).action((spec.use_bound)(&written))
        })
    };
    if held.told && own.is_none() {
        held.told = false;
    }
    let said = own.is_some() && held.told;
    // the issues the field shows: its own once said, the app's error, then the app's issues
    let mut issues: Vec<FieldIssue> = Vec::new();
    if said && let Some(own) = &own {
        issues.push(own.clone());
    }
    let given_from = issues.len();
    issues.extend(look.error.iter().map(|e| FieldIssue::critical(e.clone())));
    let error_count = issues.len() - given_from;
    issues.extend(look.issues.iter().cloned());
    let marked = !issues.is_empty() && !look.below && !look.bare;
    // drawn bare, a critical issue edges the input in place of the mark
    let edged = look.bare && issues.iter().any(|i| i.tone == IssueTone::Critical);
    out.issue = own.clone();

    let mut field = super::Field::new(spec.label)
        .required(look.required)
        .required_mark(look.required_mark)
        .hint(look.hint.clone())
        .description_if(look.description.clone())
        .help_if(look.help.clone())
        .fallback(look.fallback.clone())
        .issues(issues)
        .issue_open(look.issue_open)
        .issues_below(look.below)
        .reason(look.reason.clone());
    if let Some(words) = look.field_words.clone() {
        field = field.words(words);
    }
    let mut picked: Option<Option<V>> = None;
    let control = |ui: &mut Ui| {
        let width = ui.available_width();
        let side = t.density("control-xs");
        let clearable = editable && !look.required && !held.text.is_empty();
        let buttons = if editable {
            1.0 + f32::from(u8::from(clearable))
        } else {
            0.0
        };
        let room = if buttons > 0.0 {
            buttons * side + (buttons - 1.0) * 4.0 + if marked { 32.0 } else { 0.0 }
        } else {
            0.0
        };
        let height = super::FieldSize::Md.height(ui.ctx(), &t);
        let frame = Rect::from_min_size(ui.cursor().min, vec2(width, height));
        // a press anywhere in the frame but a button focuses the input
        let pressed_in = editable
            && ui.input(|i| i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|p| frame.contains(p)));
        let before = held.text.clone();
        let mut input = Input::new(&mut held.text)
            .id(input_id)
            .name(spec.label)
            .placeholder(spec.placeholder.clone())
            .width(width)
            .tabular(true)
            .mono(look.mono)
            .held(look.read_only)
            .enabled(look.enabled)
            .invalid(edged)
            .end_room(room);
        if let Some(suffix) = &spec.suffix {
            input = input.suffix(suffix.clone());
        }
        let response = ui.add(input);
        if look.focus && editable {
            response.request_focus();
        }
        out.entered = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        // the frame the input drew round its text, which its response does not cover
        let frame = Rect::from_min_size(frame.min, vec2(width, response.rect.height().max(height)));
        // the frame's buttons, `control-xs` square, 4 apart, 4 inside its end (past the mark's room)
        let end = frame.right() - 4.0 - if marked { 32.0 } else { 0.0 };
        let pick_rect = Rect::from_min_size(pos2(end - side, frame.center().y - side / 2.0), vec2(side, side));
        let clear_rect = pick_rect.translate(vec2(-side - 4.0, 0.0));
        let mut button_focused = false;
        if clearable {
            let hit = frame_button(ui, &t, clear_rect, spec.id.with("clear"), Icon::X, spec.clear, false);
            button_focused |= hit.has_focus();
            if hit.clicked() {
                held.text.clear();
                picked = Some(None);
                ui.memory_mut(|m| m.request_focus(input_id));
            }
        }
        if editable {
            let hit = frame_button(ui, &t, pick_rect, pick_id, spec.pick_icon, spec.pick, held.open);
            button_focused |= hit.has_focus();
            if hit.clicked() {
                held.open = !held.open;
                held.cursor = None;
            }
            let over_button = ui.input(|i| {
                i.pointer
                    .interact_pos()
                    .is_some_and(|p| pick_rect.contains(p) || (clearable && clear_rect.contains(p)))
            });
            if pressed_in && !over_button && !response.has_focus() {
                ui.memory_mut(|m| m.request_focus(input_id));
            }
            // Alt and the down arrow open the picker from the input
            if response.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, Key::ArrowDown)) {
                held.open = true;
                held.cursor = None;
            }
        }
        if button_focused {
            // focus anywhere in the frame: the ring edge and its 1px ring
            let radius = t.radius("control");
            let ring = match issues_worst(look, said) {
                Some(IssueTone::Critical) => (
                    t.color("critical"),
                    Stroke::new(3.0, t.color_at("critical", if t.dark { 0.4 } else { 0.2 })),
                ),
                Some(IssueTone::Warning) => (t.color("warning"), Stroke::new(1.0, t.color_at("warning", 0.25))),
                _ => (t.color("ring"), Stroke::new(1.0, t.color("ring"))),
            };
            ui.painter()
                .rect_stroke(frame, radius, Stroke::new(1.0, ring.0), egui::StrokeKind::Inside);
            ui.painter()
                .rect_stroke(frame, radius, ring.1, egui::StrokeKind::Outside);
        }
        if held.text != before {
            // text typed: the value follows when it reads, and stays as it was when it does not
            let trimmed = held.text.trim().to_owned();
            if trimmed.is_empty() {
                picked = Some(None);
            } else if let Some(v) = (spec.read)(&trimmed) {
                picked = Some(Some(v));
            }
        }
        if response.lost_focus() {
            // left: said from now on, and text that reads written again in the field's format
            held.told = true;
            let trimmed = held.text.trim().to_owned();
            if trimmed.is_empty() {
                held.text.clear();
            } else if let Some(v) = (spec.read)(&trimmed) {
                held.text = (spec.write)(&v);
            }
        }
        if held.open {
            let shown_value = picked.clone().unwrap_or_else(|| value.clone());
            let area = egui::Area::new(spec.id.with("picker"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos2(frame.left(), frame.bottom() + 4.0))
                .show(ui.ctx(), |ui| {
                    super::popup_frame(&t)
                        .show(ui, |ui| picker(ui, &shown_value, &keys, &mut held.cursor))
                        .inner
                });
            if let Some(v) = area.inner.value {
                held.text = (spec.write)(&v);
                held.told = true;
                picked = Some(Some(v));
                held.open = false;
                ui.memory_mut(|m| m.request_focus(pick_id));
            }
            let outside = ui.input(|i| i.pointer.any_pressed())
                && ui
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|p| !area.response.rect.contains(p) && !frame.contains(p));
            if outside {
                held.open = false;
            }
        }
        response
    };
    let (action, issue_open) = if look.bare {
        control(ui);
        (None, false)
    } else {
        let shown = field.show_full(ui, control);
        (shown.action, shown.issue_open)
    };
    // the bound put in by the own issue's action
    if let Some((place, _)) = action {
        if said && place == 0 {
            if let Some(b) = bound.clone() {
                held.text = (spec.write)(&b);
                held.told = true;
                picked = Some(Some(b));
            }
        } else {
            let first_given = given_from + error_count;
            if place >= first_given {
                out.action = Some((place - first_given, action.map_or(0, |a| a.1)));
            }
        }
    }
    if let Some(next) = picked
        && next != *value
    {
        *value = next;
        out.changed = true;
    }
    held.from = value.clone();
    out.open = held.open;
    out.issue_open = issue_open;
    ui.data_mut(|d| d.insert_temp(spec.id, held));
    out
}

fn issues_worst(look: &EntryLook, own_said: bool) -> Option<IssueTone> {
    if own_said || look.error.is_some() || look.issues.iter().any(|i| i.tone == IssueTone::Critical) {
        Some(IssueTone::Critical)
    } else {
        look.issues.first().map(|_| IssueTone::Warning)
    }
}

/// A button inside a typed field's frame, as the web's `FRAME_BUTTON`: `control-xs` square,
/// `radius-sm`, the icon 14 in the muted ink, the hover ground and the foreground ink under the
/// pointer and while its popup is open, and the focus outline drawn inside it.
pub(crate) fn frame_button(
    ui: &mut Ui,
    t: &crate::Tokens,
    rect: Rect,
    id: Id,
    icon: Icon,
    label: &str,
    open: bool,
) -> egui::Response {
    let hit = ui.interact(rect, id, Sense::click());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if hit.hovered() || open {
        ui.painter().rect_filled(rect, t.radius("sm"), t.color("hover"));
    }
    let ink = t.color(if hit.hovered() {
        "foreground"
    } else {
        "muted-foreground"
    });
    icons::paint(ui.painter(), rect.center(), icon, 14.0, ink);
    super::focus_ring_inset(ui.painter(), t, rect, t.radius("sm"), &hit);
    let label = label.to_owned();
    hit.on_hover_text(label)
}
