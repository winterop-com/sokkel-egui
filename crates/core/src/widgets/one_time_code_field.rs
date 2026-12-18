//! A short code typed into its places, after sokkel-ui's `OneTimeCodeField`.

use egui::{CornerRadius, Event, Key, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{FieldWords, IssueTone};
use crate::{Icon, icons, tokens};

/// What a place of a one-time code takes, as the web's `characters`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeCharacters {
    /// Digits alone.
    #[default]
    Digits,
    /// Letters and digits.
    Alphanumeric,
}

impl CodeCharacters {
    /// Whether a place takes `c`.
    pub fn takes(self, c: char) -> bool {
        match self {
            CodeCharacters::Digits => c.is_ascii_digit(),
            CodeCharacters::Alphanumeric => c.is_ascii_alphanumeric(),
        }
    }
}

/// The places split into the groups given, as the web's `codeGroups`: the places' indices in each
/// group, one group when the sizes do not add up to `length`.
pub fn code_groups(length: usize, groups: &[usize]) -> Vec<Vec<usize>> {
    let sizes: Vec<usize> = if !groups.is_empty() && groups.iter().sum::<usize>() == length {
        groups.to_vec()
    } else {
        vec![length]
    };
    let mut next = 0;
    sizes
        .into_iter()
        .map(|size| {
            let group = (next..next + size).collect();
            next += size;
            group
        })
        .collect()
}

/// A pasted code without the separators it is written with ("123 456", "123-456"), so its
/// characters fill the places, as the web's `codeFromPaste`: any space, the hyphen, the dashes
/// U+2010 to U+2015 and the minus sign U+2212 are left out. A paste with any other character the
/// places do not take is still refused whole.
pub fn code_from_paste(pasted: &str) -> String {
    pasted.chars().filter(|&c| !is_code_separator(c)).collect()
}

/// A character a code is written with between its groups: the web's `\s` with the dashes.
fn is_code_separator(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}' || c == '-' || ('\u{2010}'..='\u{2015}').contains(&c) || c == '\u{2212}'
}

/// What a one-time code field answers with.
pub struct OneTimeCodeFieldResponse {
    /// The places' input: changed when a character is typed, pasted or taken away.
    pub response: Response,
    /// Every place was filled on this frame, as the web's `onComplete` hears: such as to send it.
    pub complete: bool,
}

/// A short code typed into its places, such as the one-time code a sign-in sends, after
/// sokkel-ui's `OneTimeCodeField`: a field (label, hint, description, help and issues) holding a
/// row of places, one character each, `density.control` square in the code face at `text.base`,
/// read from one input. A group's places share their edges, its ends rounded by `radius-control`;
/// groups stand 8 apart with a dash between them, and the row wraps between groups where the
/// field is narrower. While the input has focus the place the next character goes into wears the
/// ring's edge and a 3 ring at half strength, a caret blinking in it while it is empty.
///
/// It takes digits only by default (`characters`); a character it does not take is not typed, a
/// paste is taken whole when each of its characters is (its separators left out: spaces, the
/// hyphen, the dashes and the minus sign, [`code_from_paste`]), filling the places from the caret,
/// and Backspace takes the last one away. The app's refusal (`error`) edges every place
/// in the critical ink and is said under the places. `reason` shuts the field and says why on
/// hover, focus and a tap.
#[must_use = "show it with `.show(ui)`"]
pub struct OneTimeCodeField<'a> {
    id: egui::Id,
    label: String,
    value: &'a mut String,
    length: usize,
    groups: Vec<usize>,
    characters: CodeCharacters,
    hint: Option<String>,
    description: Option<String>,
    help: Option<String>,
    required: bool,
    required_mark: super::RequiredMark,
    error: Option<String>,
    issues: Vec<(IssueTone, String)>,
    below: bool,
    reason: Option<String>,
    enabled: bool,
    auto_focus: bool,
    words: Option<FieldWords>,
}

impl<'a> OneTimeCodeField<'a> {
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, value: &'a mut String) -> Self {
        Self {
            id: egui::Id::unique(id),
            label: label.into(),
            value,
            length: 6,
            groups: Vec::new(),
            characters: CodeCharacters::Digits,
            hint: None,
            description: None,
            help: None,
            required: false,
            required_mark: super::RequiredMark::Star,
            error: None,
            issues: Vec::new(),
            below: true,
            reason: None,
            enabled: true,
            auto_focus: false,
            words: None,
        }
    }

    /// How many characters the code has, one place each; 6 unless given.
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.max(1);
        self
    }

    /// How the places are grouped, as `[3, 3]` for two groups of three with a dash between; one
    /// group when they do not add up to the length.
    pub fn groups(mut self, groups: impl IntoIterator<Item = usize>) -> Self {
        self.groups = groups.into_iter().collect();
        self
    }

    pub fn characters(mut self, characters: CodeCharacters) -> Self {
        self.characters = characters;
        self
    }

    /// A short note beside the label, such as where the code was sent.
    pub fn hint(mut self, hint: Option<impl Into<String>>) -> Self {
        self.hint = hint.map(Into::into);
        self
    }

    pub fn description(mut self, description: Option<impl Into<String>>) -> Self {
        self.description = description.map(Into::into);
        self
    }

    pub fn help(mut self, help: Option<impl Into<String>>) -> Self {
        self.help = help.map(Into::into);
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// How `required` is marked: the star, or the word after the label, as the web's
    /// `requiredMark`.
    pub fn required_mark(mut self, mark: super::RequiredMark) -> Self {
        self.required_mark = mark;
        self
    }

    /// Why the code is refused, as one critical issue, such as the server's word that it is wrong.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn issues(mut self, issues: impl IntoIterator<Item = (IssueTone, String)>) -> Self {
        self.issues = issues.into_iter().collect();
        self
    }

    /// The issues behind the issue mark at the row's end rather than as lines under the places,
    /// as the web's `issuePlacement="mark"`.
    pub fn issues_marked(mut self, marked: bool) -> Self {
        self.below = !marked;
        self
    }

    /// Why the code cannot be typed now: the field is shut, faded, and says why on hover, focus
    /// and a tap; the reason is its description to a screen reader.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Takes the focus as it is first drawn.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// The words the field's issues are said with.
    pub fn words(mut self, words: FieldWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> OneTimeCodeFieldResponse {
        let words = self.words.clone().unwrap_or_else(|| FieldWords::from_catalog(ui.ctx()));
        let mut field = super::Field::new(&self.label)
            .required(self.required)
            .required_mark(self.required_mark)
            .hint(self.hint.clone())
            .help_if(self.help.clone())
            // the error is the first issue: the places wear its edge themselves
            .issues(
                self.error
                    .iter()
                    .map(|text| (IssueTone::Critical, text.clone()))
                    .chain(self.issues.iter().cloned()),
            )
            .issues_below(self.below)
            .words(words);
        if let Some(description) = &self.description {
            field = field.description(description);
        }
        let mut complete = false;
        let response = field.show(ui, |ui| self.places(ui, &mut complete));
        OneTimeCodeFieldResponse { response, complete }
    }

    /// The row of places and the one input that takes the typing.
    fn places(self, ui: &mut Ui, complete: &mut bool) -> Response {
        let t = tokens(ui.ctx());
        let enabled = self.enabled && self.reason.is_none() && ui.is_enabled();
        let side = t.density("control");
        let gap = 8.0;
        let dash = 16.0;
        let groups = code_groups(self.length, &self.groups);
        // the space a mark at the row's end takes, when the issues are behind one
        let marked = !self.below && (self.error.is_some() || !self.issues.is_empty());
        // the row wraps between groups (a dash going with the group after it), 8 apart each way
        let room = ui.available_width() - if marked { 36.0 } else { 0.0 };
        let mut lines: Vec<Vec<(usize, f32)>> = vec![Vec::new()];
        let mut x = 0.0;
        for (at, group) in groups.iter().enumerate() {
            let width = group.len() as f32 * side;
            let lead = if at == 0 { 0.0 } else { gap + dash + gap };
            let line = lines.last_mut().expect("a line");
            if !line.is_empty() && x + lead + width > room {
                lines.push(vec![(at, 0.0)]);
                x = width;
            } else {
                let start = x + lead;
                lines.last_mut().expect("a line").push((at, start));
                x = start + width;
            }
        }
        let widest = lines
            .iter()
            .map(|line| {
                line.last()
                    .map_or(0.0, |&(at, start)| start + groups[at].len() as f32 * side)
            })
            .fold(0.0, f32::max);
        let height = lines.len() as f32 * side + (lines.len() - 1) as f32 * gap;
        let (rect, _) = ui.allocate_exact_size(vec2(widest, height), Sense::hover());
        let mut response = ui.interact(rect, self.id, Sense::click());
        let id = response.id;
        if self.auto_focus && enabled {
            let seen = id.with("auto-focused");
            if !ui.data(|d| d.get_temp::<bool>(seen).unwrap_or(false)) {
                response.request_focus();
                ui.data_mut(|d| d.insert_temp(seen, true));
            }
        }
        let shut = self.reason.is_some() && self.enabled && ui.is_enabled();
        if shut {
            // shut, the field stays a stop that says why on hover, focus and a tap, and the reason
            // is its description, as a shut button's is
            if response.clicked() {
                response.request_focus();
            }
            if let Some(reason) = &self.reason {
                if response.hovered() || response.has_focus() {
                    response.show_tooltip_text(reason.clone());
                }
                let reason = reason.clone();
                ui.ctx().accesskit_node_builder(id, |node| node.set_description(reason));
            }
        } else if !enabled {
            if response.has_focus() {
                response.surrender_focus();
            }
        } else if response.clicked() {
            response.request_focus();
        }
        let focused = enabled && response.has_focus();
        let before = self.value.clone();
        if focused {
            let length = self.length;
            let characters = self.characters;
            let value = &mut *self.value;
            ui.input_mut(|i| {
                for event in &i.events {
                    match event {
                        Event::Text(text) | Event::Ime(egui::ImeEvent::Commit(text)) => {
                            for c in text.chars() {
                                if characters.takes(c) && value.chars().count() < length {
                                    value.push(c);
                                }
                            }
                        }
                        Event::Paste(text) => {
                            // taken whole when every character in it is taken, its separators left out
                            let kept: Vec<char> = code_from_paste(text).chars().collect();
                            if !kept.is_empty() && kept.iter().all(|c| characters.takes(*c)) {
                                let room = length.saturating_sub(value.chars().count());
                                value.extend(kept.into_iter().take(room));
                            }
                        }
                        _ => {}
                    }
                }
                if i.consume_key(egui::Modifiers::NONE, Key::Backspace) {
                    value.pop();
                }
            });
            // a phone's keyboard comes up for the places, as for an input
            ui.output_mut(|o| {
                o.ime = Some(egui::output::IMEOutput {
                    purpose: egui::IMEPurpose::Normal,
                    rect,
                    cursor_rect: rect,
                    should_interrupt_composition: false,
                });
            });
        }
        // a value given longer than the places, or with characters they do not take, is kept to them
        let typed: String = self
            .value
            .chars()
            .filter(|c| self.characters.takes(*c))
            .take(self.length)
            .collect();
        if typed != *self.value {
            *self.value = typed;
        }
        if *self.value != before {
            response.mark_changed();
            if self.value.chars().count() == self.length {
                *complete = true;
            }
        }
        let label = self.label.clone();
        let shown = self.value.clone();
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::text_edit(enabled, &before, &shown, "");
            info.label = Some(label.clone());
            info
        });
        // the places, drawn from what the input holds
        let invalid = self.error.is_some() || self.issues.iter().any(|(tone, _)| *tone == IssueTone::Critical);
        let fade = |color: egui::Color32| super::dim(color, enabled);
        let edge = fade(if invalid {
            t.color_at("critical", 0.8)
        } else {
            t.color("input")
        });
        let ground = if t.dark {
            Some(fade(t.color_at("input", 0.3)))
        } else {
            None
        };
        let ink = fade(t.color("foreground"));
        let base = t.text("base");
        let font = crate::mono_font(ui.ctx(), crate::mono_size(&t, base.size), base.weight);
        let filled: Vec<char> = self.value.chars().collect();
        let active = focused.then(|| filled.len().min(self.length - 1));
        let radius = t.radius("control");
        let painter = ui.painter();
        let mut active_place: Option<(Rect, CornerRadius)> = None;
        for (row, line) in lines.iter().enumerate() {
            let y = rect.top() + row as f32 * (side + gap);
            for (place_at, &(at, start)) in line.iter().enumerate() {
                let group = &groups[at];
                let left = rect.left() + start;
                if place_at > 0 {
                    // the dash before a group, 8 from each
                    icons::paint(
                        painter,
                        pos2(left - gap - dash / 2.0, y + side / 2.0),
                        Icon::Minus,
                        dash,
                        ink,
                    );
                }
                let whole = Rect::from_min_size(pos2(left, y), vec2(group.len() as f32 * side, side));
                if let Some(ground) = ground {
                    painter.rect_filled(whole, radius, ground);
                }
                painter.rect_stroke(whole, radius, Stroke::new(1.0, edge), StrokeKind::Inside);
                for (k, &index) in group.iter().enumerate() {
                    let place = Rect::from_min_size(pos2(left + k as f32 * side, y), vec2(side, side));
                    if k > 0 {
                        painter.vline(place.left() + 0.5, place.y_range(), Stroke::new(1.0, edge));
                    }
                    if let Some(c) = filled.get(index) {
                        painter.text(
                            place.center(),
                            egui::Align2::CENTER_CENTER,
                            c.to_string(),
                            font.clone(),
                            ink,
                        );
                    }
                    if active == Some(index) {
                        let first = k == 0;
                        let last = k + 1 == group.len();
                        let corners = CornerRadius {
                            nw: if first { radius.nw } else { 0 },
                            sw: if first { radius.sw } else { 0 },
                            ne: if last { radius.ne } else { 0 },
                            se: if last { radius.se } else { 0 },
                        };
                        active_place = Some((place, corners));
                    }
                }
            }
        }
        if shut {
            super::focus_ring(painter, &t, rect, radius, &response);
        }
        // the active place over its neighbours: the ring's edge and a 3 ring at half strength (in
        // the critical ink while invalid), a caret blinking in it while it is empty
        if let Some((place, corners)) = active_place {
            let (edge, ring) = if invalid {
                (t.color("critical"), t.color("invalid-ring"))
            } else {
                (t.color("ring"), t.color_at("ring", 0.5))
            };
            painter.rect_stroke(place, corners, Stroke::new(3.0, ring), StrokeKind::Outside);
            painter.rect_stroke(place, corners, Stroke::new(1.0, edge), StrokeKind::Inside);
            if filled.len() < self.length {
                let now = ui.input(|i| i.time);
                // on for most of a second, off a while, as the web's `caret-blink`
                let phase = now.rem_euclid(1.0);
                if !(0.2..0.5).contains(&phase) {
                    painter.vline(
                        place.center().x,
                        (place.center().y - 8.0)..=(place.center().y + 8.0),
                        Stroke::new(1.0, t.color("foreground")),
                    );
                }
                let next = if phase < 0.2 {
                    0.2 - phase
                } else if phase < 0.5 {
                    0.5 - phase
                } else {
                    1.2 - phase
                };
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(next));
            }
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::{code_from_paste, code_groups};

    #[test]
    fn a_paste_leaves_out_the_separators_a_code_is_written_with() {
        assert_eq!(code_from_paste("123 456"), "123456");
        assert_eq!(code_from_paste(" 123-456\n"), "123456");
        assert_eq!(code_from_paste("123\u{2013}456\u{a0}"), "123456");
        assert_eq!(code_from_paste("123\u{2010}4\u{2015}5\u{2212}6"), "123456");
        assert_eq!(
            code_from_paste("12a 456"),
            "12a456",
            "a character the places may refuse stays"
        );
    }

    #[test]
    fn places_are_grouped_as_given_when_the_groups_add_up() {
        assert_eq!(code_groups(6, &[3, 3]), vec![vec![0, 1, 2], vec![3, 4, 5]]);
        assert_eq!(code_groups(6, &[3, 2]), vec![vec![0, 1, 2, 3, 4, 5]]);
        assert_eq!(code_groups(4, &[]), vec![vec![0, 1, 2, 3]]);
    }
}
