//! Panes beside a page: a column to move about in, after sokkel-ui's `SubNav`, and a panel of the
//! chosen thing's facts, after its `Inspector`.

use egui::{Rect, Sense, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};

use crate::{Icon, TextRole, icons, tokens};

/// A column at a page's start to move about in, after sokkel-ui's `SubNav`: the sidebar's ground,
/// a strong rule at its end, 8 across and 12 down, a row at its top (such as a search) and what it
/// lists under it, 12 apart. Its end edge drags it wider or narrower.
pub struct SubNav<'a> {
    id: egui::Id,
    size: &'a mut f32,
    min: f32,
    max: f32,
}

impl<'a> SubNav<'a> {
    /// `size` is its width, which a drag of its edge changes.
    pub fn new(id: impl egui::AsIdSalt, size: &'a mut f32) -> Self {
        Self {
            id: egui::Id::unique(id),
            size,
            min: 192.0,
            max: 400.0,
        }
    }

    /// Draws the column down `ui`'s whole height, `top` over `body`.
    pub fn show(self, ui: &mut Ui, top: impl FnOnce(&mut Ui), body: impl FnOnce(&mut Ui)) {
        let t = tokens(ui.ctx());
        let width = self.size.clamp(self.min, self.max);
        let room = ui.available_rect_before_wrap();
        let rect = Rect::from_min_size(room.min, vec2(width, room.height()));
        ui.allocate_rect(rect, Sense::hover());
        ui.painter().rect_filled(rect, 0.0, t.color("sidebar"));
        ui.painter().vline(
            rect.right() - 0.5,
            rect.y_range(),
            Stroke::new(1.0, t.color("border-strong")),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(vec2(8.0, 12.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.spacing_mut().item_spacing.y = 12.0;
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(4, 0))
            .show(&mut child, |ui| {
                ui.set_width(width - 16.0 - 8.0);
                top(ui);
            });
        egui::ScrollArea::vertical()
            .id_salt(self.id.with("list"))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.set_width(width - 16.0);
                body(ui);
            });
        let edge = Rect::from_min_max(
            pos2(rect.right() - 4.0, rect.top()),
            pos2(rect.right() + 4.0, rect.bottom()),
        );
        let grip = ui.interact(edge, self.id.with("edge"), Sense::drag());
        grip.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, "Resize the column"));
        if grip.hovered() || grip.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if grip.dragged() {
            *self.size = (width + grip.drag_delta().x).clamp(self.min, self.max);
        }
    }
}

/// The words an inspector says.
#[derive(Clone, Debug)]
pub struct InspectorWords {
    pub copy: String,
    pub copied: String,
}

impl Default for InspectorWords {
    fn default() -> Self {
        Self {
            copy: "Copy".into(),
            copied: "Copied".into(),
        }
    }
}

/// A panel of the chosen thing's facts, after sokkel-ui's `Inspector`: on the card ground in a
/// strong edge, its head with the title, the code in the code face with a button that copies it,
/// and a line of status under them; its body scrolling, its sections the inspector gap apart.
pub struct Inspector {
    id: egui::Id,
    title: String,
    code: Option<String>,
    status: Option<String>,
    width: f32,
    fit: bool,
    words: InspectorWords,
}

impl Inspector {
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>) -> Self {
        Self {
            id: egui::Id::unique(id),
            title: title.into(),
            code: None,
            status: None,
            width: 360.0,
            fit: false,
            words: InspectorWords::default(),
        }
    }

    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Small muted words under the title, such as the thing's kind.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// As tall as what it holds, at most the height given (its body scrolling past it), as the
    /// web's card stands in a column: measured on the frame before.
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// Draws the panel `height` tall, or at most that with [`Inspector::fit`].
    pub fn show(self, ui: &mut Ui, height: f32, body: impl FnOnce(&mut Ui)) {
        let t = tokens(ui.ctx());
        let pad = t.density("inspector-pad");
        let fit_id = self.id.with("fit");
        let height = match ui.data(|d| d.get_temp::<f32>(fit_id)) {
            Some(fitted) if self.fit => fitted.min(height),
            _ => height,
        };
        let (rect, _) = ui.allocate_exact_size(vec2(self.width, height), Sense::hover());
        let radius = t.radius("surface");
        ui.painter().rect_filled(rect, radius, t.color("card"));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.spacing_mut().item_spacing.y = 0.0;
        // inside the edge, as the web's padding stands inside its border
        let inset = pad + 1.0;
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: inset as i8,
                right: inset as i8,
                top: inset as i8,
                bottom: pad as i8,
            })
            .show(&mut child, |ui| {
                ui.set_width(self.width - 2.0 * inset);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(
                    egui::Label::new(
                        TextRole::DetailTitle
                            .rich(&t, &self.title)
                            .color(t.color("card-foreground")),
                    )
                    .wrap(),
                );
                if let Some(code) = &self.code {
                    // a row as tall as its copy button, `control-xs`
                    let xs = t.density("control-xs");
                    let line = vec2(ui.available_width(), xs);
                    let row = egui::Layout::left_to_right(egui::Align::Center);
                    ui.allocate_ui_with_layout(line, row, |ui| {
                        ui.set_height(xs);
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let mono = crate::mono_font(
                            ui.ctx(),
                            crate::mono_small_size(&t, TextRole::Help.font(&t).size),
                            400.0,
                        );
                        ui.label(egui::RichText::new(code).font(mono).color(t.color("muted-foreground")));
                        let copied_id = self.id.with("copied");
                        let now = ui.input(|i| i.time);
                        let copied = ui
                            .data(|d| d.get_temp::<f64>(copied_id))
                            .is_some_and(|at| now - at < 1.5);
                        let (slot, hit) = ui.allocate_exact_size(vec2(xs, xs), Sense::click());
                        let words = if copied { &self.words.copied } else { &self.words.copy };
                        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
                        if hit.hovered() {
                            ui.painter().rect_filled(slot, t.radius("md"), t.color("hover"));
                        }
                        icons::paint(
                            ui.painter(),
                            slot.center(),
                            if copied { Icon::Check } else { Icon::Copy },
                            12.0,
                            t.color("muted-foreground"),
                        );
                        if hit.clicked() {
                            ui.ctx().copy_text(code.clone());
                            ui.data_mut(|d| d.insert_temp(copied_id, now));
                        }
                    });
                }
                if let Some(status) = &self.status {
                    ui.add_space(10.0);
                    ui.label(TextRole::Help.rich(&t, status).color(t.color("muted-foreground")));
                }
            });
        // the head's rule, 1 tall under its padding
        let rule = child.cursor().top();
        child
            .painter()
            .hline(rect.x_range(), rule + 0.5, Stroke::new(1.0, t.color("border")));
        let scrolled = egui::ScrollArea::vertical()
            .id_salt(self.id.with("body"))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                // under the head's rule, and inside the edge
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(inset as i8))
                    .show(ui, |ui| {
                        ui.set_width(self.width - 2.0 * inset);
                        ui.spacing_mut().item_spacing.y = t.density("inspector-gap");
                        body(ui);
                    });
            });
        if self.fit {
            let fitted = (rule - rect.top() + scrolled.content_size.y).ceil();
            let was = ui.data(|d| d.get_temp::<f32>(fit_id));
            if was.is_none_or(|was| (was - fitted).abs() > 0.5) {
                ui.data_mut(|d| d.insert_temp(fit_id, fitted));
                ui.ctx().request_discard("the inspector fits what it holds");
            }
        }
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, t.color("border-strong")),
            egui::StrokeKind::Inside,
        );
    }
}

/// One part of an inspector's body, after sokkel-ui's `InspectorSection`: its title small and
/// semibold, and what it holds 12 under it.
pub fn inspector_section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 12.0;
        let galley = WidgetText::from(
            TextRole::Help
                .rich(&t, title)
                .variation("wght", t.weight(crate::Weight::Semibold)),
        )
        .into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            ui.available_width(),
            TextRole::Help.font(&t),
        );
        // the heading's line is 16 tall (`leading-4`), its words in the middle
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
        let at = egui::pos2(row.left(), row.center().y - galley.size().y / 2.0);
        ui.painter().galley(at, galley, t.color("foreground"));
        body(ui);
    });
}

/// How a side panel heads a single tab, as sokkel-ui's `soleTab`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoleTab {
    /// The tab's label as the panel's title.
    #[default]
    Title,
    /// The tab as a tab strip of one, as a panel of several heads them.
    Tab,
}

/// What a side panel was asked this frame.
#[derive(Clone, Debug, Default)]
pub struct SidePanelResponse {
    /// The strip's add button was pressed, as the web's `onAdd`.
    pub add: bool,
    /// The entry chosen in the panel's menu behind the more button, by its index.
    pub menu: Option<usize>,
    /// A closable tab was closed, by its index, as the web's `onRemove`.
    pub remove: Option<usize>,
}

fn panel_sheet_id() -> egui::Id {
    egui::Id::unique("sokkel-side-panel-sheet")
}

/// Whether a side panel is drawn in the shell's sheet: its head then names the shown tab and keeps
/// 8 at its end, the shell drawing neither its start edge nor its resize edge.
pub(crate) fn set_panel_sheet(ctx: &egui::Context, sheet: bool) {
    ctx.data_mut(|d| {
        if sheet {
            d.insert_temp(panel_sheet_id(), true);
        } else {
            d.remove::<bool>(panel_sheet_id());
        }
    });
}

fn panel_sheet(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(panel_sheet_id())).unwrap_or(false)
}

/// A side panel's content, after sokkel-ui's `SidePanel`, filling the shell's panel column: its
/// head as tall as the top bar with a rule under it, holding its tabs (or the one tab's title), 48
/// clear at its end for the shell's toggle; under it the chosen tab's content, scrolling. When the
/// tabs' labels do not fit that room and every tab has an icon, each tab stands as its icon, its
/// label in a tooltip; tabs without icons keep their labels and scroll sideways. In the shell's
/// sheet (below 1024) its head names the shown tab and keeps 8 at its end.
pub struct SidePanel<'a> {
    id: egui::Id,
    tabs: &'a [&'a str],
    icons: &'a [Icon],
    active: &'a mut usize,
    sole_tab: SoleTab,
    add: bool,
    menu: Option<&'a [crate::MenuItem]>,
    closable: bool,
    end_room: Option<f32>,
}

impl<'a> SidePanel<'a> {
    pub fn new(id: impl egui::AsIdSalt, tabs: &'a [&'a str], active: &'a mut usize) -> Self {
        Self {
            id: egui::Id::unique(id),
            tabs,
            icons: &[],
            active,
            sole_tab: SoleTab::Title,
            add: false,
            menu: None,
            closable: false,
            end_room: None,
        }
    }

    /// Each tab's icon, in the tabs' order: the tabs stand as these when their labels do not fit.
    pub fn icons(mut self, icons: &'a [Icon]) -> Self {
        self.icons = icons;
        self
    }

    /// How a single tab is headed: its label as the panel's title (the default), or a tab strip of
    /// one. A panel with an add button or a menu heads one tab as tabs either way.
    pub fn sole_tab(mut self, sole_tab: SoleTab) -> Self {
        self.sole_tab = sole_tab;
        self
    }

    /// The strip's add button at the tabs' end, as the web's `onAdd`, answered as
    /// [`SidePanelResponse::add`].
    pub fn add_button(mut self, add: bool) -> Self {
        self.add = add;
        self
    }

    /// The panel's menu behind the strip's more button, as the web's `menu`, answered as
    /// [`SidePanelResponse::menu`].
    pub fn menu(mut self, items: &'a [crate::MenuItem]) -> Self {
        self.menu = Some(items);
        self
    }

    /// Every tab closes, by its close button, a middle click, Delete or Backspace, as the web's
    /// tabs `closable` with `onRemove`, answered as [`SidePanelResponse::remove`].
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// The room the head keeps at its end: 48 for the shell's toggle by default, 8 for a panel
    /// placed in the page or at the window's start, where no toggle stands over it.
    pub fn end_room(mut self, room: f32) -> Self {
        self.end_room = Some(room);
        self
    }

    /// Draws the panel, `content` asked for the chosen tab by its index.
    pub fn show(self, ui: &mut Ui, content: impl FnOnce(usize, &mut Ui)) -> SidePanelResponse {
        let t = tokens(ui.ctx());
        let mut answer = SidePanelResponse::default();
        let room = ui.available_rect_before_wrap();
        let top = t.length("spacing-shell-top");
        let head = Rect::from_min_size(room.min, vec2(room.width(), top));
        let sheet = panel_sheet(ui.ctx());
        // the content stands right under the head's rule
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.allocate_rect(head, Sense::hover());
        ui.painter().hline(
            head.x_range(),
            head.bottom() - 0.5,
            Stroke::new(1.0, t.color("border-strong")),
        );
        let end = if sheet { 8.0 } else { self.end_room.unwrap_or(48.0) };
        let titled =
            sheet || (self.tabs.len() == 1 && self.sole_tab == SoleTab::Title && !self.add && self.menu.is_none());
        let active = (*self.active).min(self.tabs.len().saturating_sub(1));
        if titled {
            // the shown tab's label, padded 6 across in the head's 8, cut short
            let label = self.tabs.get(active).copied().unwrap_or_default();
            let galley = WidgetText::from(
                TextRole::Body
                    .rich(&t, label)
                    .variation("wght", t.weight(crate::Weight::Medium)),
            )
            .into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (head.width() - 16.0 - end).max(1.0),
                TextRole::Body.font(&t),
            );
            ui.painter().galley(
                pos2(head.left() + 14.0, head.center().y - galley.size().y / 2.0),
                galley,
                t.color("foreground"),
            );
        } else {
            // the tabs, a pane's own strip, take the head's height and its room before the
            // toggle's 48, 8 in from the start, as the web's `PaneTabs` in the panel's head
            let room_rect = Rect::from_min_max(
                pos2(head.left() + 8.0, head.top()),
                pos2(head.right() - end, head.bottom()),
            );
            let tabs: Vec<super::PaneTab> = self
                .tabs
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let tab = super::PaneTab::new(index.to_string(), *label).closable(self.closable);
                    match self.icons.get(index) {
                        Some(icon) if self.icons.len() == self.tabs.len() => tab.icon(*icon),
                        _ => tab,
                    }
                })
                .collect();
            let mut value = self.active.to_string();
            let mut strip = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let mut tabs_ui = super::PaneTabs::new(self.id.with("tabs"), &tabs, &mut value)
                .flush(top - 1.0)
                .side(super::PaneSide::Right)
                .add_button(self.add)
                .removable(self.closable);
            if let Some(menu) = self.menu {
                tabs_ui = tabs_ui.menu(menu);
            }
            let response = tabs_ui.show(&mut strip, |_| {});
            if let Some(chosen) = response.value_change.and_then(|id| id.parse().ok()) {
                *self.active = chosen;
            }
            answer.add = response.add;
            answer.menu = response.menu;
            answer.remove = response.remove.and_then(|id| id.parse().ok());
        }
        let active = (*self.active).min(self.tabs.len().saturating_sub(1));
        egui::ScrollArea::vertical()
            .id_salt(self.id.with(("body", active)))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(room.width());
                ui.spacing_mut().item_spacing.y = 0.0;
                content(active, ui);
            });
        answer
    }
}

/// A titled block inside a side panel, after sokkel-ui's `PanelSection`: a quiet capital heading
/// over its content, 8 apart, 16 in and 12 over and under, a rule under it.
pub fn panel_section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    section_drawn(ui, title, None::<fn(&mut Ui)>, true, side_panel_section_paint(ui), body);
}

/// A [`panel_section`] standing last in its panel, as the web's `last:border-b-0`: no rule under it.
pub fn panel_section_last(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    section_drawn(
        ui,
        title,
        None::<fn(&mut Ui)>,
        false,
        side_panel_section_paint(ui),
        body,
    );
}

/// A [`panel_section`] with controls at its heading's end, as the web's `PanelSection` `actions`:
/// a small button such as Clear. The heading's row is at least 28 tall with them, reaching 4 into
/// the padding over and under it, so the section is as tall as one without.
pub fn panel_section_actions(ui: &mut Ui, title: &str, actions: impl FnOnce(&mut Ui), body: impl FnOnce(&mut Ui)) {
    let look = side_panel_section_paint(ui);
    section_drawn(ui, title, Some(actions), true, look, body);
}

/// A side panel's section paints, `side-panel.base.rest.section` and `.heading`.
fn side_panel_section_paint(ui: &Ui) -> PanelSectionPaint {
    PanelSectionPaint::of(&tokens(ui.ctx()), "side-panel")
}

/// The paints a panel section draws: its rule and its heading's ink.
#[derive(Clone, Copy)]
pub(crate) struct PanelSectionPaint {
    pub rule: egui::Color32,
    pub heading: egui::Color32,
}

impl PanelSectionPaint {
    /// `part`'s section rule and heading ink, at rest: `<part>.base.rest.section` and `.heading`.
    pub fn of(t: &crate::Tokens, part: &str) -> Self {
        let paint = |piece: &str| t.paint(&format!("{part}.base.rest.{piece}"));
        Self {
            rule: paint("section")
                .and_then(|p| p.rule)
                .unwrap_or_else(|| t.color("border")),
            heading: paint("heading").and_then(|p| p.ink).unwrap_or_else(|| t.color("faint")),
        }
    }
}

/// A panel section: 16 in and 12 over and under, its pieces 8 apart, the heading in a row 20 tall
/// (with `actions`, 28 tall reaching 4 into the padding each way, the actions at its end 4 apart),
/// and, with `rule`, a 1 wide rule under it.
pub(crate) fn section_drawn<A: FnOnce(&mut Ui)>(
    ui: &mut Ui,
    title: &str,
    actions: Option<A>,
    rule: bool,
    look: PanelSectionPaint,
    body: impl FnOnce(&mut Ui),
) {
    let t = tokens(ui.ctx());
    let drawn = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            // the heading's row is 20 tall in the flow, its words in the middle
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
            let row = if actions.is_some() {
                row.expand2(vec2(0.0, 4.0))
            } else {
                row
            };
            let mut head = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(row)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            head.add(egui::Label::new(group_label_text(&t, title).color(look.heading)).truncate());
            if let Some(actions) = actions {
                head.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    actions(ui);
                });
            }
            body(ui);
        })
        .response
        .rect;
    if rule {
        ui.painter()
            .hline(drawn.x_range(), drawn.bottom() - 0.5, Stroke::new(1.0, look.rule));
    }
}

/// A quiet capital heading, after sokkel-ui's `GroupLabel`: the small words at medium weight in
/// capitals, tracked a little, in the faint ink.
pub fn group_label(ui: &mut Ui, title: &str) {
    let t = tokens(ui.ctx());
    ui.add(egui::Label::new(group_label_text(&t, title)).truncate());
}

/// A group label's words as rich text (text.xs at 500, in capitals, tracked 0.025em, in faint),
/// for a part that lays the label out itself, as the rail does.
pub fn group_label_text(t: &crate::Tokens, title: &str) -> egui::RichText {
    let spec = t.text("help");
    TextRole::Help
        .rich(t, title.to_uppercase())
        .variation("wght", t.weight(crate::Weight::Medium))
        .extra_letter_spacing(spec.size * 0.025)
        .color(t.color("faint"))
}

/// A group label laid out in `width`, cut to one line, for a part that paints it where it goes.
pub fn group_label_galley(ui: &Ui, title: &str, width: f32) -> std::sync::Arc<egui::Galley> {
    let t = tokens(ui.ctx());
    egui::WidgetText::from(group_label_text(&t, title)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        width,
        TextRole::Help.font(&t),
    )
}
