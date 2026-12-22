//! A collapsible group of a dashboard's panels under a heading, after sokkel-ui's `DashboardRow`.

use egui::{CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, TextWrapMode, Ui, WidgetText, pos2, vec2};

use super::dashboard::{DashboardGrid, GridCells};
use crate::{Icon, TextRole, Weight, icons, tokens};

/// The words a dashboard row says, English by default: how many panels a collapsed row holds,
/// one form for one and one for the rest, each with `{n}` where the count goes.
#[derive(Clone, Debug)]
pub struct DashboardRowWords {
    pub panel: String,
    pub panels: String,
}

impl Default for DashboardRowWords {
    fn default() -> Self {
        Self {
            panel: "{n} panel".into(),
            panels: "{n} panels".into(),
        }
    }
}

impl DashboardRowWords {
    /// The words from the catalog installed on `ctx` (`dashboardRow.panels`), English where it
    /// lacks them.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        match crate::Catalog::of(ctx).get("dashboardRow.panels") {
            Some(message) => {
                let (panel, panels) = crate::words::plural_forms(message);
                Self { panel, panels }
            }
            None => Self::default(),
        }
    }

    /// `count` panels as a collapsed row says it, the count grouped as en-US writes it: `1 panel`,
    /// `1,200 panels`.
    pub fn count(&self, count: usize) -> String {
        let form = if count == 1 { &self.panel } else { &self.panels };
        crate::words::say(form, &[("n", &crate::numbers::locale_number(count as f64))])
    }
}

/// What a dashboard row answered this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DashboardRowResponse {
    /// Whether the row is open after this frame.
    pub open: bool,
    /// The toggle was pressed (or Enter or Space on it) this frame.
    pub toggled: bool,
}

type RowActions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A collapsible group of a dashboard's panels under a heading, as sokkel-ui's `DashboardRow`:
/// a head 28 tall of the toggle (a 16 chevron in `muted-foreground`, the title in `text.sm` at
/// medium weight, and while collapsed the count in `text.xs`), a 1 tall rule in `border` running
/// to the end and the app's actions; 6 under it, the panels in a [`DashboardGrid`] of their own,
/// dense unless asked otherwise. Collapsed, the grid is gone and the chevron turns a quarter to
/// point at the title. The row holds whether it is open from [`default_open`](Self::default_open)
/// unless the app holds it with [`open`](Self::open).
#[must_use = "draw it with `show`"]
pub struct DashboardRow<'a> {
    id: Id,
    title: String,
    count: Option<usize>,
    open: Option<&'a mut bool>,
    default_open: bool,
    dense: bool,
    actions: Option<RowActions<'a>>,
    words: Option<DashboardRowWords>,
}

impl<'a> DashboardRow<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self {
            id: Id::unique(("sokkel-dashboard-row", id_salt)),
            title: title.into(),
            count: None,
            open: None,
            default_open: true,
            dense: true,
            actions: None,
            words: None,
        }
    }

    /// How many panels the row holds, said after the title while it is collapsed.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Whether the row is open, held by the app: a press on the toggle flips it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the row starts open when the row holds it itself; open by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Whether its grid packs the panels 6 apart; on by default.
    pub fn dense(mut self, dense: bool) -> Self {
        self.dense = dense;
        self
    }

    /// The app's controls at the head's end.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// The row's words over the catalog's.
    pub fn words(mut self, words: DashboardRowWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Draws the head, and while open the grid with the cells `add` gives it.
    pub fn show(self, ui: &mut Ui, add: impl FnOnce(&mut GridCells<'a>)) -> DashboardRowResponse {
        let t = tokens(ui.ctx());
        let held_key = self.id.with("open");
        let mut open = match &self.open {
            Some(open) => **open,
            None => ui.data(|d| d.get_temp::<bool>(held_key)).unwrap_or(self.default_open),
        };
        let words = self.words.unwrap_or_else(|| DashboardRowWords::from_catalog(ui.ctx()));
        let spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let width = ui.available_width();
        let (head, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
        // the actions first, at the head's end, so the toggle and the rule take what they leave
        let mut tools = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(self.id.with("actions"))
                .max_rect(head)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        if let Some(actions) = self.actions {
            tools.spacing_mut().item_spacing = spacing;
            actions(&mut tools);
        }
        let taken = tools.min_rect().width();
        let end = if taken > 0.5 {
            head.right() - taken - 8.0
        } else {
            head.right()
        };
        // the toggle: the chevron, the title and the count 4 apart, 6 at its end; it narrows
        // before the rule does, the title cut short
        let count = self.count.filter(|_| !open).map(|count| {
            WidgetText::from(TextRole::Help.rich(&t, words.count(count))).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Help.font(&t),
            )
        });
        let count_room = count.as_ref().map_or(0.0, |count| 4.0 + 4.0 + count.size().x);
        let room = (end - head.left() - 16.0 - 4.0 - count_room - 6.0 - 8.0).max(1.0);
        let title = WidgetText::from(
            TextRole::Body
                .rich(&t, &self.title)
                .variation("wght", t.weight(Weight::Medium)),
        )
        .into_galley(ui, Some(TextWrapMode::Truncate), room, TextRole::Body.font(&t));
        let toggle_width = 16.0 + 4.0 + title.size().x + count_room + 6.0;
        let toggle = Rect::from_min_size(head.left_top(), vec2(toggle_width, head.height()));
        let said = match (&self.count, open) {
            (Some(count), false) => format!("{} {}", self.title, words.count(*count)),
            _ => self.title.clone(),
        };
        let response = ui.interact(toggle, self.id.with("toggle"), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &said));
        if response.clicked() {
            open = !open;
        }
        // heard as expanded or collapsed, as the web's collapsible trigger
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_expanded(open));
        let painter = ui.painter();
        let turn = if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 };
        icons::paint_turned(
            painter,
            pos2(toggle.left() + 8.0, toggle.center().y),
            Icon::ChevronDown,
            16.0,
            t.color("muted-foreground"),
            turn,
        );
        // in the page's ink, at rest and under the pointer alike
        let ink = t.color("foreground");
        let x = toggle.left() + 16.0 + 4.0;
        painter.galley(pos2(x, toggle.center().y - title.size().y / 2.0), title.clone(), ink);
        if let Some(count) = count {
            let at = pos2(x + title.size().x + 4.0 + 4.0, toggle.center().y - count.size().y / 2.0);
            painter.galley(at, count, t.color("muted-foreground"));
        }
        if response.has_focus() {
            painter.rect_stroke(
                toggle,
                t.radius("md"),
                Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                StrokeKind::Outside,
            );
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        // the rule between the toggle and the actions
        let rule_start = toggle.right() + 8.0;
        if end > rule_start {
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(rule_start, head.center().y - 0.5),
                    pos2(end, head.center().y + 0.5),
                ),
                CornerRadius::ZERO,
                t.color("border"),
            );
        }
        if response.clicked() {
            ui.ctx().request_repaint();
        }
        match self.open {
            Some(held) => *held = open,
            None => {
                ui.data_mut(|d| d.insert_temp(held_key, open));
            }
        }
        ui.spacing_mut().item_spacing = spacing;
        if open {
            ui.add_space(6.0);
            DashboardGrid::new(self.id.with("grid")).dense(self.dense).show(ui, add);
        }
        DashboardRowResponse {
            open,
            toggled: response.clicked(),
        }
    }
}
