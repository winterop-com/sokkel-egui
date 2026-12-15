//! The period a report is made for, after sokkel-ui's `PeriodPicker`.

use egui::{Rect, Ui, pos2, vec2};

use super::{FieldWords, Input, IssueTone};
use crate::periods::{PeriodType, PeriodWords, parse_period, recent_periods};
use crate::{Catalog, Day, tokens};

/// The words a period picker says, by their message ids (`periodPicker.*`), beside the periods'
/// own ([`PeriodWords`]).
#[derive(Clone, Debug)]
pub struct PeriodPickerWords {
    /// The list's last row, which opens the typed input (`periodPicker.other`).
    pub other: String,
    /// The typed input's name (`periodPicker.typed`).
    pub typed: String,
    /// The trigger's words while nothing is chosen (`periodPicker.placeholder`).
    pub placeholder: String,
}

impl Default for PeriodPickerWords {
    fn default() -> Self {
        Self {
            other: "Other period".into(),
            typed: "Period id".into(),
            placeholder: "Choose a period".into(),
        }
    }
}

impl PeriodPickerWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = Catalog::of(ctx);
        let english = Self::default();
        Self {
            other: catalog.word("periodPicker.other", &english.other),
            typed: catalog.word("periodPicker.typed", &english.typed),
            placeholder: catalog.word("periodPicker.placeholder", &english.placeholder),
        }
    }
}

/// What a period picker answers.
#[derive(Clone, Debug, Default)]
pub struct PeriodPickerResponse {
    /// The chosen period changed, by the list or by typing.
    pub changed: bool,
    /// What is wrong with the typed id, or `None` once it reads or the input is empty, each frame,
    /// as the web's `onIssueChange` hears it.
    pub issue: Option<String>,
    /// Whether the typed input's issue mark is open after this frame.
    pub issue_open: bool,
}

/// A reporting period of one type, after sokkel-ui's `PeriodPicker`: the type's recent periods in a
/// select, newest first, each named with its id after it in the code face, and Other period last,
/// which opens an input under it, 6 apart, to type any id in, in the code face. A typed id that
/// names no period of the type keeps the value empty and is said by the issue mark at the input's
/// end, the input in the critical edge with the mark's room kept. Its words and the periods' come
/// from the installed catalog.
pub struct PeriodPicker<'a> {
    id: egui::Id,
    kind: PeriodType,
    value: &'a mut Option<String>,
    today: Day,
    count: Option<usize>,
    width: Option<f32>,
    enabled: bool,
    words: Option<PeriodPickerWords>,
    period_words: Option<PeriodWords>,
    field_words: Option<FieldWords>,
}

impl<'a> PeriodPicker<'a> {
    pub fn new(id: impl egui::AsIdSalt, kind: PeriodType, value: &'a mut Option<String>, today: Day) -> Self {
        Self {
            id: egui::Id::unique(id),
            kind,
            value,
            today,
            count: None,
            width: None,
            enabled: true,
            words: None,
            period_words: None,
            field_words: None,
        }
    }

    /// How many recent periods are listed; the type's own number when not given: 13 days, weeks or
    /// months, 9 two-month periods, quarters or half years, 6 years.
    pub fn count(mut self, count: Option<usize>) -> Self {
        self.count = count;
        self
    }

    /// The picker this wide rather than across its room, as one among a section's actions.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Neither the select nor the typed input can be used: faded, the pointer not allowed.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The picker's own words; from the installed catalog when not given.
    pub fn words(mut self, words: PeriodPickerWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The periods' labels and the typed id's issues; from the installed catalog when not given.
    pub fn period_words(mut self, words: PeriodWords) -> Self {
        self.period_words = Some(words);
        self
    }

    /// What the issue mark says before the issue; from the installed catalog when not given.
    pub fn field_words(mut self, words: FieldWords) -> Self {
        self.field_words = Some(words);
        self
    }

    /// Draws the picker; the issue with a typed id, if any.
    pub fn show(self, ui: &mut Ui) -> Option<String> {
        self.show_full(ui).issue
    }

    /// Draws the picker, and answers what changed and what is wrong with a typed id.
    pub fn show_full(self, ui: &mut Ui) -> PeriodPickerResponse {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| PeriodPickerWords::from_catalog(ui.ctx()));
        let period_words = self
            .period_words
            .clone()
            .unwrap_or_else(|| PeriodWords::from_catalog(ui.ctx()));
        let field_words = self
            .field_words
            .clone()
            .unwrap_or_else(|| FieldWords::from_catalog(ui.ctx()));
        let periods = recent_periods(self.kind, self.today, self.count.unwrap_or_else(|| self.kind.recent()));
        let typing_id = self.id.with("typing");
        let (mut typing, mut text): (bool, String) = ui.data(|d| d.get_temp(typing_id)).unwrap_or_else(|| {
            let listed = self.value.as_ref().is_none_or(|v| periods.iter().any(|p| p.id == *v));
            (
                !listed,
                if listed {
                    String::new()
                } else {
                    self.value.clone().unwrap_or_default()
                },
            )
        });
        let mut labels: Vec<String> = periods.iter().map(|p| period_words.label(p)).collect();
        labels.push(words.other.clone());
        let mut codes: Vec<String> = periods.iter().map(|p| p.id.clone()).collect();
        codes.push(String::new());
        let mut at = if typing {
            periods.len()
        } else {
            self.value
                .as_ref()
                .and_then(|v| periods.iter().position(|p| p.id == *v))
                .unwrap_or(usize::MAX)
        };
        let mut out = PeriodPickerResponse::default();
        let before = self.value.clone();
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let enabled = self.enabled;
        let kind = self.kind;
        let value = self.value;
        let id = self.id;
        ui.allocate_ui_with_layout(vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            if !enabled {
                ui.disable();
            }
            ui.spacing_mut().item_spacing.y = 6.0;
            let picked = ui.add(
                crate::Select::new(&mut at, labels, &words.placeholder)
                    .codes(codes)
                    // a rule before Other period, with no name over it
                    .groups([(0, ""), (periods.len(), "")])
                    .placeholder(&words.placeholder)
                    .width(width),
            );
            if !enabled && picked.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
            }
            if picked.changed() {
                if at == periods.len() {
                    typing = true;
                    *value = parse_period(&text, Some(kind)).map(|p| p.id);
                } else if let Some(period) = periods.get(at) {
                    typing = false;
                    *value = Some(period.id.clone());
                }
            }
            if typing {
                let typed_before = text.clone();
                let issue = (!text.trim().is_empty())
                    .then(|| period_words.issue(&text, kind))
                    .flatten();
                // the input in the code face; while its issue shows, the critical edge and the
                // mark's room at its end
                let side = t.density("control-sm");
                // the frame's own end, which the input's response, inset by the room, does not reach
                let frame_right = ui.cursor().min.x + width;
                let input = ui.add(
                    Input::new(&mut text)
                        .name(&words.typed)
                        .placeholder(kind.example())
                        .mono(true)
                        .width(width)
                        .invalid(issue.is_some())
                        .end_room(if issue.is_some() { side } else { 0.0 }),
                );
                if !enabled && input.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
                }
                if text != typed_before {
                    *value = parse_period(&text, Some(kind)).map(|p| p.id);
                }
                // said of the text as it is now
                let issue = (!text.trim().is_empty())
                    .then(|| period_words.issue(&text, kind))
                    .flatten();
                if let Some(said) = &issue {
                    use super::schema_form::mark::{MarkWords, Shown, issue_mark};
                    let shown = [Shown {
                        tone: IssueTone::Critical,
                        text: said.clone(),
                        detail: None,
                        fix: None,
                        actions: Vec::new(),
                    }];
                    let spot = Rect::from_center_size(
                        pos2(frame_right - 4.0 - side / 2.0, input.rect.center().y),
                        vec2(side, side),
                    );
                    let mark_id = id.with("issue");
                    let open: bool = ui.data(|d| d.get_temp(mark_id)).unwrap_or(false);
                    let use_fix = |_: &serde_json::Value| String::new();
                    let mark_words = MarkWords {
                        critical: &field_words.critical,
                        warning: &field_words.warning,
                        use_fix: &use_fix,
                    };
                    let said = issue_mark(ui, mark_id, spot, &shown, open, &mark_words);
                    let now = if said.toggled { !open } else { open && !said.closed };
                    ui.data_mut(|d| d.insert_temp(mark_id, now));
                    out.issue_open = now;
                }
                out.issue = issue;
            }
        });
        ui.data_mut(|d| d.insert_temp(typing_id, (typing, text)));
        out.changed = *value != before;
        out
    }
}
