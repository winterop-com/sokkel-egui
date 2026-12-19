//! One work item of a board as a side panel's tab holds it, after sokkel-ui's `BoardItemPanel`,
//! and its checklist, after its `BoardChecklist`.

use std::sync::Arc;

use egui::{Rect, Ui, UiBuilder, WidgetText, pos2, vec2};

use super::panes::{PanelSectionPaint, section_drawn};
use super::section::Tools;
use super::table::thousands;
use crate::{
    Badge, BadgeVariant, Checkbox, DescriptionList, Icon, PaneHeader, PaneHeaderSize, Progress, Timeline,
    TimelineEvent, tokens,
};

/// One step of a work item's checklist and whether it is done.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChecklistStep {
    pub text: String,
    pub done: bool,
}

impl ChecklistStep {
    pub fn new(text: impl Into<String>, done: bool) -> Self {
        Self {
            text: text.into(),
            done,
        }
    }
}

/// A step ticked or unticked: its place in the checklist and whether it is now done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChecklistChange {
    pub index: usize,
    pub done: bool,
}

/// Words said from the steps done and the steps in all.
pub type SayCount = Arc<dyn Fn(usize, usize) -> String + Send + Sync>;

/// The words a checklist says.
#[derive(Clone)]
pub struct BoardChecklistWords {
    /// The heading, from the steps done and the steps in all: `Checklist 2/4`.
    pub title: SayCount,
    /// The bar's name: `Checklist done`.
    pub progress: String,
}

impl Default for BoardChecklistWords {
    fn default() -> Self {
        Self {
            title: Arc::new(|done, total| format!("Checklist {}/{}", thousands(done), thousands(total))),
            progress: "Checklist done".into(),
        }
    }
}

impl std::fmt::Debug for BoardChecklistWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoardChecklistWords")
            .field("progress", &self.progress)
            .finish_non_exhaustive()
    }
}

/// The words a work item's panel says: its sections' headings, and its checklist's words.
#[derive(Clone, Debug)]
pub struct BoardItemPanelWords {
    pub description: String,
    pub fields: String,
    pub activity: String,
    pub checklist: BoardChecklistWords,
}

impl Default for BoardItemPanelWords {
    fn default() -> Self {
        Self {
            description: "Description".into(),
            fields: "Fields".into(),
            activity: "Activity".into(),
            checklist: BoardChecklistWords::default(),
        }
    }
}

/// A work item's checklist as a section of its panel, after sokkel-ui's `BoardChecklist`: its
/// heading with the steps done of the steps in all, a bar 4 tall filled in `primary` as far, and
/// each step a checkbox field that ticks it (the whole row its label), a done step's words in
/// `muted-foreground` and struck through. The steps reach 4 into the section's padding on each
/// side. The checklist is held from outside: with [`BoardChecklist::on_step_change`] a tick is
/// returned for the app to keep; without it the steps are read only, at the disabled opacity.
pub struct BoardChecklist {
    steps: Vec<ChecklistStep>,
    on_change: bool,
    words: BoardChecklistWords,
}

impl BoardChecklist {
    pub fn new(steps: impl IntoIterator<Item = ChecklistStep>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            on_change: false,
            words: BoardChecklistWords::default(),
        }
    }

    /// The steps tick and untick, each tick returned from `show`, as the web's `onStepChange`.
    pub fn on_step_change(mut self, on: bool) -> Self {
        self.on_change = on;
        self
    }

    pub fn words(mut self, words: BoardChecklistWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the checklist as the last section of its tab; returns the step ticked or unticked.
    pub fn show(self, ui: &mut Ui) -> Option<ChecklistChange> {
        let look = PanelSectionPaint::of(&tokens(ui.ctx()), "board-item-panel");
        self.show_section(ui, false, look)
    }

    fn show_section(self, ui: &mut Ui, rule: bool, look: PanelSectionPaint) -> Option<ChecklistChange> {
        let done = self.steps.iter().filter(|step| step.done).count();
        let total = self.steps.len();
        let title = (self.words.title)(done, total);
        let share = if total == 0 {
            0.0
        } else {
            done as f32 / total as f32 * 100.0
        };
        let mut change = None;
        ui.push_id("board-checklist", |ui| {
            section_drawn(ui, &title, None::<Tools<'_>>, rule, look, |ui| {
                ui.add(Progress::new(share).no_value().name(&self.words.progress));
                // the steps reach 4 past the padding on each side, so the boxes line up with the heading
                let top = ui.cursor().min;
                let room = Rect::from_min_size(
                    pos2(top.x - 4.0, top.y),
                    vec2(ui.available_width() + 8.0, f32::INFINITY),
                );
                let mut list = ui.new_child(
                    UiBuilder::new()
                        .id_salt("steps")
                        .max_rect(room)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                list.spacing_mut().item_spacing.y = 0.0;
                for (index, step) in self.steps.iter().enumerate() {
                    let mut ticked = step.done;
                    let response = list.push_id(index, |ui| {
                        ui.add(
                            Checkbox::new(&mut ticked, &step.text)
                                .field()
                                .quiet_checked(true)
                                .enabled(self.on_change),
                        )
                    });
                    if response.inner.changed() {
                        change = Some(ChecklistChange { index, done: ticked });
                    }
                }
                let height = list.min_rect().height();
                ui.allocate_space(vec2(ui.available_width(), height));
            });
        });
        change
    }
}

/// What a work item's panel answered this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoardItemPanelResponse {
    /// A step of the checklist ticked or unticked, for the app to keep.
    pub checklist_change: Option<ChecklistChange>,
}

/// One work item of a board as a side panel's tab holds it, after sokkel-ui's `BoardItemPanel`:
/// a head ([`PaneHeader`] at [`PaneHeaderSize::Lg`]) with the item's code over its title and a
/// line of its column's chip (a secondary badge with the column's icon) and its labels, then its
/// description, its fields, its checklist ([`BoardChecklist`]) and its activity, each a panel
/// section of its own, drawn only when given and not empty, a rule under each but the last. It has
/// no ground of its own: it stands on the side panel's `sidebar`.
pub struct BoardItemPanel<'a> {
    code: Option<String>,
    title: String,
    state: Option<(String, Option<Icon>)>,
    labels: Option<Tools<'a>>,
    description: Option<String>,
    fields: Option<DescriptionList<'a>>,
    checklist: Vec<ChecklistStep>,
    on_checklist_change: bool,
    activity: Vec<TimelineEvent>,
    words: BoardItemPanelWords,
}

impl<'a> BoardItemPanel<'a> {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            code: None,
            title: title.into(),
            state: None,
            labels: None,
            description: None,
            fields: None,
            checklist: Vec::new(),
            on_checklist_change: false,
            activity: Vec::new(),
            words: BoardItemPanelWords::default(),
        }
    }

    /// The item's code over its title, such as HRB-142.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// The column it stands in, as a chip with the column's icon before its label.
    pub fn state(mut self, label: impl Into<String>, icon: Option<Icon>) -> Self {
        self.state = Some((label.into(), icon));
        self
    }

    /// Its labels on the chips' line after the column's chip, such as badges in kind colors.
    pub fn labels(mut self, labels: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.labels = Some(Box::new(labels));
        self
    }

    /// What the item is about, as prose.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Its fields as terms beside values (project, assignee, due date, reporter), the term
    /// column as wide as the longest term.
    pub fn fields(mut self, fields: DescriptionList<'a>) -> Self {
        self.fields = Some(fields);
        self
    }

    /// Its checklist; the section is drawn only when it has steps.
    pub fn checklist(mut self, steps: impl IntoIterator<Item = ChecklistStep>) -> Self {
        self.checklist = steps.into_iter().collect();
        self
    }

    /// The checklist's steps tick and untick, each tick returned in the response's
    /// `checklist_change`, as the web's `onChecklistChange`; without it they are read only.
    pub fn on_checklist_change(mut self, on: bool) -> Self {
        self.on_checklist_change = on;
        self
    }

    /// What happened to it, oldest first.
    pub fn activity(mut self, events: impl IntoIterator<Item = TimelineEvent>) -> Self {
        self.activity = events.into_iter().collect();
        self
    }

    pub fn words(mut self, words: BoardItemPanelWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> BoardItemPanelResponse {
        let t = tokens(ui.ctx());
        let look = PanelSectionPaint::of(&t, "board-item-panel");
        let Self {
            code,
            title,
            state,
            labels,
            description,
            fields,
            checklist,
            on_checklist_change,
            activity,
            words,
        } = self;
        let fields = fields.filter(|fields| !fields.is_empty());
        let drawn = [
            description.is_some(),
            fields.is_some(),
            !checklist.is_empty(),
            !activity.is_empty(),
        ];
        let last = drawn.iter().rposition(|&on| on);
        let rule = |at: usize| last.is_some_and(|last| at < last);
        let mut response = BoardItemPanelResponse::default();
        ui.push_id("board-item-panel", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut head = PaneHeader::new().size(PaneHeaderSize::Lg).title(title);
            if let Some(code) = code {
                head = head.code(code);
            }
            if state.is_some() || labels.is_some() {
                head = head.chips(move |ui| {
                    if let Some((label, icon)) = state {
                        let badge = Badge::new(label).variant(BadgeVariant::Secondary);
                        ui.add(match icon {
                            Some(icon) => badge.icon(icon),
                            None => badge,
                        });
                    }
                    if let Some(labels) = labels {
                        labels(ui);
                    }
                });
            }
            head.show(ui, |_| {});
            if let Some(description) = description {
                section_drawn(ui, &words.description, None::<Tools<'_>>, rule(0), look, |ui| {
                    // the small words on lines 24 tall, wrapping evenly (`text-pretty`)
                    let sm = t.text("sm");
                    let width = ui.available_width();
                    let lay = |text: &str| {
                        let rich = egui::RichText::new(text)
                            .size(sm.size)
                            .line_height(Some(24.0))
                            .extra_letter_spacing(sm.tracking * sm.size)
                            .variation("wght", sm.weight)
                            .color(t.color("foreground"));
                        WidgetText::from(rich).into_galley(
                            ui,
                            Some(egui::TextWrapMode::Wrap),
                            width,
                            egui::FontId::proportional(sm.size),
                        )
                    };
                    let pretty = super::pretty_breaks(&description, lay);
                    ui.label(lay(&pretty));
                });
            }
            if let Some(fields) = fields {
                section_drawn(ui, &words.fields, None::<Tools<'_>>, rule(1), look, |ui| {
                    fields.term_width_auto().show(ui);
                });
            }
            if !checklist.is_empty() {
                response.checklist_change = BoardChecklist::new(checklist)
                    .on_step_change(on_checklist_change)
                    .words(words.checklist.clone())
                    .show_section(ui, rule(2), look);
            }
            if !activity.is_empty() {
                section_drawn(ui, &words.activity, None::<Tools<'_>>, rule(3), look, |ui| {
                    Timeline::new(activity).show(ui);
                });
            }
        });
        response
    }
}
