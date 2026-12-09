//! The strip across the top of a pane, after sokkel-ui's `PaneHeader`.

use egui::{Align, CornerRadius, Layout, Response, Sense, Stroke, TextWrapMode, Ui, WidgetText, vec2};

use crate::{TextRole, tokens};

/// Where a pane's head stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneHeaderVariant {
    /// On the pane's own ground, over a rule in the border's color.
    #[default]
    Plain,
    /// The head of a boxed section, on the section heads' ground over their rule.
    Panel,
}

/// A title drawn by the caller, such as a name renamed in place.
pub type PaneTitle<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// How large a pane's head is, as sokkel-ui's `PaneHeader` `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneHeaderSize {
    /// The title on one line in the section title's role, cut short.
    #[default]
    Md,
    /// The head of one thing's detail: its code over a larger title that wraps, and a line of
    /// chips under it, padded 16 across and 12 down, the three 8 apart.
    Lg,
}

/// The strip across the top of a pane, with a rule under it, as sokkel-ui's `PaneHeader`: at least
/// `panel-head` tall, `panel-pad` at its sides, the pane's title in the heading face and the section
/// heads' ink (4 over and under it), a quieter fact beside it, and actions 4 apart at its end. A
/// pane of tools alone leaves the title out. At [`PaneHeaderSize::Lg`] it heads one thing's
/// detail: the thing's `code` over a title in `detail-title` that wraps, and `chips` on a line
/// under it.
pub struct PaneHeader<'a> {
    title: Option<String>,
    title_ui: Option<PaneTitle<'a>>,
    meta: Option<String>,
    variant: PaneHeaderVariant,
    size: PaneHeaderSize,
    code: Option<String>,
    chips: Option<PaneTitle<'a>>,
}

impl Default for PaneHeader<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> PaneHeader<'a> {
    pub fn new() -> Self {
        Self {
            title: None,
            title_ui: None,
            meta: None,
            variant: PaneHeaderVariant::Plain,
            size: PaneHeaderSize::Md,
            code: None,
            chips: None,
        }
    }

    /// The head's size; `Lg` heads one thing's detail.
    pub fn size(mut self, size: PaneHeaderSize) -> Self {
        self.size = size;
        self
    }

    /// An addressable code over the title, such as HRB-142, in the code face (at `Lg`).
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// A line under the title, such as chips or labels, 6 apart and wrapping (at `Lg`).
    pub fn chips(mut self, chips: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.chips = Some(Box::new(chips));
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A title the caller draws, such as an `InlineEdit` at the heading's weight
    /// (`section_title_weight`), in place of `title`.
    pub fn title_with(mut self, title: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.title_ui = Some(Box::new(title));
        self
    }

    /// A count or a short fact beside the title, quieter than it.
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn variant(mut self, variant: PaneHeaderVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn show(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> Response {
        if self.size == PaneHeaderSize::Lg {
            return self.show_large(ui, actions);
        }
        let t = tokens(ui.ctx());
        let (fill, line) = self.paints(&t);
        let pad = t.density("panel-pad");
        let head = t.density("panel-head");
        let width = ui.available_width();
        let ground = ui.painter().add(egui::Shape::Noop);
        let spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let inner = ui.allocate_ui_with_layout(vec2(width, head), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(vec2(width, head));
            ui.add_space(pad);
            let titled = self.title.is_some() || self.title_ui.is_some();
            if titled {
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    // as tall as the title's line, not egui's least height for something to
                    // press: the head stays `panel-head` tall, as the web's
                    let line = WidgetText::from(TextRole::SectionTitle.rich(&t, "A"))
                        .into_galley(ui, None, f32::INFINITY, TextRole::SectionTitle.font(&t))
                        .size()
                        .y;
                    let row = vec2(ui.available_width(), line);
                    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if let Some(title) = self.title_ui {
                            title(ui);
                        } else if let Some(title) = &self.title {
                            let role = TextRole::SectionTitle;
                            let ink = t.color_or("section-head-ink", t.color("foreground"));
                            let galley = WidgetText::from(role.rich(&t, title)).into_galley(
                                ui,
                                Some(TextWrapMode::Truncate),
                                ui.available_width(),
                                role.font(&t),
                            );
                            let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                            ui.painter().galley(rect.min, galley, ink);
                        }
                        if let Some(meta) = &self.meta {
                            ui.label(TextRole::Help.rich(&t, meta).color(t.color("muted-foreground")));
                        }
                    });
                    ui.add_space(4.0);
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(pad);
                ui.spacing_mut().item_spacing.x = 4.0;
                actions(ui);
            });
        });
        ui.spacing_mut().item_spacing = spacing;
        let rect = inner.response.rect;
        if let Some(fill) = fill {
            ui.painter()
                .set(ground, egui::Shape::rect_filled(rect, CornerRadius::ZERO, fill));
        }
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, line));
        inner.response
    }

    /// The head of one thing's detail: padded 16 across and 12 down, at least `panel-head` tall,
    /// the code, the title and the chips in a column 8 apart, the actions at its end on the first
    /// line, then the rule under it.
    fn show_large(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> Response {
        let t = tokens(ui.ctx());
        let head = t.density("panel-head");
        let width = ui.available_width();
        let (fill, line) = self.paints(&t);
        let ground = ui.painter().add(egui::Shape::Noop);
        let spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let inner = egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                let room = width - 32.0;
                ui.set_min_size(vec2(room, head - 24.0));
                ui.set_width(room);
                let top = ui.cursor().min;
                // the actions at the end of the first line, the column in the room they leave
                let mut end = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(egui::Rect::from_min_size(top, vec2(room, head - 24.0)))
                        .layout(Layout::right_to_left(Align::Min)),
                );
                end.spacing_mut().item_spacing.x = 4.0;
                actions(&mut end);
                let used = end.min_rect().width();
                let column = if used > 0.0 { (room - used - 8.0).max(0.0) } else { room };
                ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    if let Some(code) = &self.code {
                        let help = t.text("help");
                        let rich = egui::RichText::new(code)
                            .font(crate::code_font(ui.ctx(), &t, TextRole::Help))
                            .line_height(Some(help.line_height))
                            .color(t.color("muted-foreground"));
                        ui.add(egui::Label::new(rich).truncate());
                    }
                    if let Some(title) = self.title_ui {
                        title(ui);
                    } else if let Some(title) = &self.title {
                        let ink = t.color_or("section-head-ink", t.color("foreground"));
                        ui.add(egui::Label::new(TextRole::DetailTitle.rich(&t, title).color(ink)).wrap());
                    }
                    if let Some(chips) = self.chips {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                            chips(ui);
                        });
                    }
                });
            });
        ui.spacing_mut().item_spacing = spacing;
        let rect = inner.response.rect;
        if let Some(fill) = fill {
            ui.painter()
                .set(ground, egui::Shape::rect_filled(rect, CornerRadius::ZERO, fill));
        }
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, line));
        inner.response
    }

    /// The head's ground, if it has one, and its rule's color.
    fn paints(&self, t: &crate::Tokens) -> (Option<egui::Color32>, egui::Color32) {
        match self.variant {
            PaneHeaderVariant::Plain => (None, t.color("border")),
            PaneHeaderVariant::Panel => (
                Some(t.color_or("section-head-ground", t.color("muted"))),
                t.color_or("section-head-line", t.color("border")),
            ),
        }
    }
}

/// The weight a pane's title is set at, for a title the caller draws to match it.
pub fn section_title_weight(ui: &Ui) -> f32 {
    tokens(ui.ctx()).text(TextRole::SectionTitle.key()).weight
}
