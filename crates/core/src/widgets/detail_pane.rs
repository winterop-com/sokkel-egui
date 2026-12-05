//! One thing's detail as a side panel's tab holds it, after sokkel-ui's `DetailPane`.

use egui::{TextWrapMode, Ui, WidgetText};

use super::panes::{PanelSectionPaint, section_drawn};
use super::section::Tools;
use crate::{DescriptionList, tokens};

/// One titled block of a [`DetailPane`], after sokkel-ui's `DetailPaneSection`: a sentence, the
/// facts, then anything else it shows, with small buttons at its heading's end.
pub struct DetailSection<'a> {
    id: String,
    title: String,
    summary: Option<String>,
    facts: Option<DescriptionList<'a>>,
    content: Option<Tools<'a>>,
    actions: Option<Tools<'a>>,
}

impl<'a> DetailSection<'a> {
    /// A section keyed by `id` under the heading `title`.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            summary: None,
            facts: None,
            content: None,
            actions: None,
        }
    }

    /// A sentence over the facts, such as who did what.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// The thing's facts, its terms beside their values: the list's `code`, `numeric`, `maybe`,
    /// `item` and `wide` pairs. The pane sets them side by side, the terms in the pane's column.
    pub fn facts(mut self, facts: DescriptionList<'a>) -> Self {
        self.facts = Some(facts);
        self
    }

    /// What follows the facts: a preview, the steps of a run, a change.
    pub fn content(mut self, content: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.content = Some(Box::new(content));
        self
    }

    /// Small buttons at the end of the section's heading that act on the whole section, drawn
    /// from the end, 4 apart.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// The section's id.
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// One thing's detail as a side panel's tab holds it, after sokkel-ui's `DetailPane`: titled
/// sections one under the other (each a panel section, 16 across and 12 down, its pieces 8 apart),
/// each with an optional sentence, its facts as a side-by-side description list, and whatever else
/// it shows after them; then the thing's verbs on a line at the end, 16 across and 12 down, 8
/// apart, wrapping. A rule in `border` under every section but the last one drawn. It has no ground
/// of its own: it stands on the side panel's `sidebar`.
pub struct DetailPane<'a> {
    sections: Vec<DetailSection<'a>>,
    actions: Option<Tools<'a>>,
    /// The term column's width; `None` for as wide as each section's longest term.
    term_width: Option<f32>,
}

impl<'a> Default for DetailPane<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> DetailPane<'a> {
    pub fn new() -> Self {
        Self {
            sections: Vec::new(),
            actions: None,
            term_width: None,
        }
    }

    /// Adds a section after the ones before it.
    pub fn section(mut self, section: DetailSection<'a>) -> Self {
        self.sections.push(section);
        self
    }

    /// The verbs for the thing on a line after the sections, such as Download and Rename.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Each section's term column `width` wide, as the web's `termWidth` given a length. By default
    /// (`auto`) it is as wide as the section's longest term, at most 40 percent of the section.
    pub fn term_width(mut self, width: f32) -> Self {
        self.term_width = Some(width);
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let t = tokens(ui.ctx());
        let paint = |piece: &str| t.paint(&format!("detail-pane.base.rest.{piece}"));
        let look = PanelSectionPaint::of(&t, "detail-pane");
        let term_ink = paint("term")
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("muted-foreground"));
        let term_width = self.term_width;
        let count = self.sections.len();
        let has_actions = self.actions.is_some();
        ui.push_id("detail-pane", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, section) in self.sections.into_iter().enumerate() {
                // the last piece drawn takes no rule: the last section when no verbs follow it
                let rule = index + 1 < count || has_actions;
                let DetailSection {
                    id,
                    title,
                    summary,
                    facts,
                    content,
                    actions,
                } = section;
                ui.push_id(&id, |ui| {
                    section_drawn(ui, &title, actions, rule, look, |ui| {
                        if let Some(summary) = summary {
                            let sm = t.text("sm");
                            let rich = egui::RichText::new(summary)
                                .size(sm.size)
                                .line_height(Some(sm.line_height))
                                .extra_letter_spacing(sm.tracking * sm.size)
                                .variation("wght", sm.weight);
                            let galley = WidgetText::from(rich).into_galley(
                                ui,
                                Some(TextWrapMode::Wrap),
                                ui.available_width(),
                                egui::FontId::proportional(sm.size),
                            );
                            ui.label(galley);
                        }
                        if let Some(facts) = facts.filter(|f| !f.is_empty()) {
                            let facts = match term_width {
                                Some(width) => facts.side(width),
                                None => facts.term_width_auto(),
                            };
                            facts.term_ink(term_ink).show(ui);
                        }
                        if let Some(content) = content {
                            content(ui);
                        }
                    });
                });
            }
            if let Some(actions) = self.actions {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                            actions(ui);
                        });
                    });
            }
        });
    }
}
