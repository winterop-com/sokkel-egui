//! Panes beside a page: a column to move about in, after sokkel-ui's `SubNav`, and a panel of the
//! chosen thing's facts, after its `Inspector`.

use egui::{Rect, Sense, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};

use crate::{Icon, TextRole, icons, tokens};

/// From which window width a [`SubNav`] is drawn, as the web's `from`: below it the column takes no
/// room and the page reaches the same places another way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubNavFrom {
    /// At every width.
    Always,
    /// From 768 (`breakpoint-md`).
    Md,
    /// From 1024 (`breakpoint-lg`), the default.
    #[default]
    Lg,
    /// From 1280 (`breakpoint-xl`).
    Xl,
}

impl SubNavFrom {
    /// The narrowest window the column is drawn in.
    pub fn width(self) -> f32 {
        match self {
            Self::Always => 0.0,
            Self::Md => 768.0,
            Self::Lg => 1024.0,
            Self::Xl => 1280.0,
        }
    }
}

/// The words a sub nav says, as the web's `subNav` words.
#[derive(Clone, Debug, PartialEq)]
pub struct SubNavWords {
    /// The edge's name while the column is open.
    pub resize: String,
    /// The closed edge's name, which opens the column again.
    pub show: String,
    /// Said when the edge folds the column.
    pub folded: String,
    /// Said when the closed edge opens it.
    pub unfolded: String,
}

impl Default for SubNavWords {
    fn default() -> Self {
        Self {
            resize: "Resize the column".into(),
            show: "Show the column".into(),
            folded: "Column hidden".into(),
            unfolded: "Column shown".into(),
        }
    }
}

/// What a sub nav did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubNavResponse {
    /// Whether the column was drawn: false below its `from`.
    pub shown: bool,
    /// The edge folded the column (`Some(false)`) or the closed edge opened it (`Some(true)`), as the
    /// web's `onOpenChange`.
    pub open_changed: Option<bool>,
}

/// What a sub nav's top row draws of the app's: its search or its actions.
type TopPart<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// The narrowest a column is by default, and the widest, as the web's `minSize` and `maxSize`.
const SUB_NAV_MIN: f32 = 192.0;
const SUB_NAV_MAX: f32 = 400.0;
/// The width a double press or Enter on the edge puts back, as the web's `defaultSize`.
const SUB_NAV_DEFAULT: f32 = 240.0;

/// A column at a page's start to move about in, after sokkel-ui's `SubNav`: the sidebar's ground,
/// a strong rule at its end, 8 across and 12 down, a row at its top (a title, a search, actions at
/// its end) and what it holds under it, scrolling, 12 apart. It is drawn from `from` (lg by
/// default). Its end edge resizes it: a drag between 192 and 400, the arrows 16 a press, Home and
/// End to the ends, Enter or a double press back to the default, a 2 wide `primary` line while
/// hovered, focused or dragged. With [`open`](Self::open), a drag well past the narrowest (below
/// half of it) fades the column and a release folds it, as does ArrowLeft at the narrowest; folded,
/// its edge stays a keyboard stop that opens it again, each said aloud. The width eases as it folds
/// and opens, as far as motion allows.
pub struct SubNav<'a> {
    id: egui::Id,
    size: &'a mut f32,
    min: f32,
    max: f32,
    default_size: f32,
    title: Option<String>,
    label: Option<String>,
    actions: Option<TopPart<'a>>,
    from: SubNavFrom,
    open: Option<&'a mut bool>,
    resizable: bool,
    words: SubNavWords,
}

impl<'a> SubNav<'a> {
    /// `size` is its width, which a drag of its edge changes.
    pub fn new(id: impl egui::AsIdSalt, size: &'a mut f32) -> Self {
        Self {
            id: egui::Id::unique(id),
            size,
            min: SUB_NAV_MIN,
            max: SUB_NAV_MAX,
            default_size: SUB_NAV_DEFAULT,
            title: None,
            label: None,
            actions: None,
            from: SubNavFrom::default(),
            open: None,
            resizable: true,
            words: SubNavWords::default(),
        }
    }

    /// A group label over the content, such as Folders; the column's name too.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The column's name for a screen reader, where it has no title.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Controls at the end of the top row, 2 apart, such as a button that adds a page.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// The window width the column is drawn from; below it, it is not drawn.
    pub fn from(mut self, from: SubNavFrom) -> Self {
        self.from = from;
        self
    }

    /// Whether the column is shown, held by the app, as the web's `open` with `onOpenChange`: the
    /// edge folds it, its closed edge opens it, and the app's toggle brings it back at its width.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The narrowest and the widest a drag and the keys make it.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max.max(min);
        self
    }

    /// The width a double press or Enter on the edge puts back.
    pub fn default_size(mut self, size: f32) -> Self {
        self.default_size = size;
        self
    }

    /// Whether the end edge resizes (and folds) the column.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn words(mut self, words: SubNavWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the column down `ui`'s whole height: `top` in the top row after the title (a search,
    /// taking the room), before the actions, and `body` under it.
    pub fn show(self, ui: &mut Ui, top: impl FnOnce(&mut Ui), body: impl FnOnce(&mut Ui)) -> SubNavResponse {
        self.draw(ui, Some(Box::new(top)), body)
    }

    /// Draws the column with no search: the title and the actions over `body`.
    pub fn show_content(self, ui: &mut Ui, body: impl FnOnce(&mut Ui)) -> SubNavResponse {
        self.draw(ui, None, body)
    }

    fn draw<'b>(mut self, ui: &mut Ui, top: Option<TopPart<'b>>, body: impl FnOnce(&mut Ui)) -> SubNavResponse {
        let mut out = SubNavResponse::default();
        if ui.ctx().content_rect().width() < self.from.width() {
            return out;
        }
        out.shown = true;
        let t = tokens(ui.ctx());
        let width = self.size.clamp(self.min, self.max);
        let open = self.open.as_deref().copied().unwrap_or(true);
        let seconds = if ui.style().animation_time > 0.0 {
            t.duration("motion-base").unwrap_or(200.0) / 1000.0
        } else {
            0.0
        };
        let fold_below = self.min / 2.0;
        let folding_key = self.id.with("folding");
        let folding = open && ui.data(|d| d.get_temp::<bool>(folding_key)).unwrap_or(false);
        // the box eases to no width and back; the column inside keeps its width, so nothing reflows
        let shown_width =
            ui.ctx()
                .animate_value_with_time(self.id.with("ease"), if open { width } else { 0.0 }, seconds);
        let room = ui.available_rect_before_wrap();
        let rect = Rect::from_min_size(room.min, vec2(width, room.height()));
        let boxed = Rect::from_min_size(room.min, vec2(shown_width, room.height()));
        ui.allocate_rect(boxed, Sense::hover());
        let edge_id = self.id.with("edge");
        let said_id = self.id.with("said");
        if shown_width > 0.5 {
            let mut column = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            column.shrink_clip_rect(boxed);
            // a drag past foldBelow: the column at half strength, a release folding it
            let fade = ui
                .ctx()
                .animate_value_with_time(self.id.with("fade"), if folding { 0.4 } else { 1.0 }, seconds);
            column.multiply_opacity(fade);
            // folded or folding away, its content takes no focus
            if !open {
                column.disable();
            }
            let name = self.title.clone().or_else(|| self.label.clone());
            if let Some(name) = &name {
                column
                    .interact(rect, self.id.with("column"), Sense::hover())
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Complementary, true, name));
            }
            column.painter().rect_filled(rect, 0.0, t.color("sidebar"));
            column.painter().vline(
                rect.right() - 0.5,
                rect.y_range(),
                Stroke::new(1.0, t.color("border-strong")),
            );
            let mut inner = column.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect.shrink2(vec2(8.0, 12.0)))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            inner.spacing_mut().item_spacing.y = 0.0;
            let has_top = top.is_some() || self.title.is_some() || self.actions.is_some();
            if has_top {
                let title = self.title.clone();
                let actions = self.actions.take();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(4, 0))
                    .show(&mut inner, |ui| {
                        ui.set_width(width - 16.0 - 8.0);
                        ui.horizontal(|ui| {
                            ui.set_min_height(t.density("control-sm"));
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if let Some(actions) = actions {
                                    ui.scope(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        actions(ui);
                                    });
                                }
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    if let Some(title) = &title {
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::Label::new(group_label_text(&t, title))
                                                .truncate()
                                                .sense(Sense::hover()),
                                        )
                                        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, title));
                                    }
                                    if let Some(top) = top {
                                        top(ui);
                                    }
                                });
                            });
                        });
                    });
                inner.add_space(12.0);
            }
            egui::ScrollArea::vertical()
                .id_salt(self.id.with("list"))
                .auto_shrink([false, false])
                .show(&mut inner, |ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    ui.set_width(width - 16.0);
                    body(ui);
                });
        }
        if self.resizable {
            if open {
                self.edge(ui, &t, edge_id, rect, width, fold_below, folding_key, &mut out);
            } else if self.open.is_some() {
                self.closed_edge(ui, &t, edge_id, boxed, &mut out);
            }
        }
        if let Some(open) = out.open_changed {
            let said = if open { &self.words.unfolded } else { &self.words.folded };
            ui.data_mut(|d| d.insert_temp(said_id, said.clone()));
            if let Some(held) = self.open.as_deref_mut() {
                *held = open;
            }
            ui.ctx().request_repaint();
        }
        if let Some(words) = ui.data(|d| d.get_temp::<String>(said_id)) {
            super::announce(
                ui,
                said_id,
                Rect::from_min_size(room.min, vec2(0.0, 0.0)),
                false,
                &words,
            );
        }
        out
    }

    /// The open column's edge: drags, steps and puts back its width, and with `open` folds it.
    #[allow(clippy::too_many_arguments, reason = "the edge's place and what it answers")]
    fn edge(
        &mut self,
        ui: &mut Ui,
        t: &crate::Tokens,
        id: egui::Id,
        rect: Rect,
        width: f32,
        fold_below: f32,
        folding_key: egui::Id,
        out: &mut SubNavResponse,
    ) {
        let foldable = self.open.is_some();
        let handle = Rect::from_center_size(pos2(rect.right(), rect.center().y), vec2(8.0, rect.height()));
        let grip = ui.interact(handle, id, Sense::click_and_drag());
        let word = &self.words.resize;
        let (min, max) = (self.min, self.max);
        grip.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, word);
            info.value = Some(f64::from(width));
            info
        });
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_min_numeric_value(f64::from(min));
            node.set_max_numeric_value(f64::from(max));
        });
        if grip.hovered() || grip.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        let start_key = id.with("start");
        if grip.drag_started() {
            ui.data_mut(|d| d.insert_temp(start_key, width));
        }
        let mut next: Option<f32> = None;
        let mut folding = false;
        if grip.dragged()
            && let Some(pointer) = grip.interact_pointer_pos()
        {
            let under = pointer.x - rect.left();
            folding = foldable && under < fold_below;
            next = Some(under.clamp(min, max).round());
        }
        if grip.drag_stopped() {
            let was: bool = ui.data(|d| d.get_temp(folding_key)).unwrap_or(false);
            if was && foldable {
                // folded: it opens again at the width it had before the drag
                next = ui.data(|d| d.get_temp::<f32>(start_key));
                out.open_changed = Some(false);
            }
        }
        if grip.double_clicked() {
            next = Some(self.default_size);
        }
        if grip.has_focus() {
            ui.input_mut(|i| {
                // a new press of ArrowLeft at the narrowest folds; its repeats stop there
                let fresh_left = i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key {
                            key: egui::Key::ArrowLeft,
                            pressed: true,
                            repeat: false,
                            ..
                        }
                    )
                });
                if i.key_pressed(egui::Key::ArrowRight) {
                    next = Some((width + 16.0).clamp(min, max));
                } else if i.key_pressed(egui::Key::ArrowLeft) {
                    if foldable && width <= min && fresh_left {
                        out.open_changed = Some(false);
                    } else {
                        next = Some((width - 16.0).clamp(min, max));
                    }
                } else if super::take_key(i, egui::Key::Home) {
                    next = Some(min);
                } else if super::take_key(i, egui::Key::End) {
                    next = Some(max);
                } else if i.key_pressed(egui::Key::Enter) {
                    next = Some(self.default_size);
                }
            });
        }
        ui.data_mut(|d| d.insert_temp(folding_key, folding));
        if let Some(next) = next {
            *self.size = next;
            ui.ctx().request_repaint();
        }
        if grip.hovered() || grip.dragged() || grip.has_focus() {
            ui.painter().rect_filled(
                Rect::from_center_size(pos2(rect.right(), rect.center().y), vec2(2.0, rect.height())),
                0.0,
                t.color("primary"),
            );
        }
    }

    /// The folded column's edge: a keyboard stop at its place that the pointer passes through, named
    /// `words.show`, whose Enter, Space or ArrowRight opens the column again.
    fn closed_edge(&mut self, ui: &mut Ui, t: &crate::Tokens, id: egui::Id, boxed: Rect, out: &mut SubNavResponse) {
        let handle = Rect::from_center_size(pos2(boxed.right(), boxed.center().y), vec2(8.0, boxed.height()));
        let stop = ui.interact(handle, id, Sense::focusable_noninteractive());
        let word = &self.words.show;
        stop.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
        if stop.has_focus() {
            let pressed = ui.input_mut(|i| {
                i.key_pressed(egui::Key::Enter)
                    || i.key_pressed(egui::Key::Space)
                    || i.key_pressed(egui::Key::ArrowRight)
            });
            if pressed {
                out.open_changed = Some(true);
            }
            ui.painter().rect_filled(
                Rect::from_center_size(pos2(boxed.right() + 1.0, boxed.center().y), vec2(2.0, boxed.height())),
                0.0,
                t.color("primary"),
            );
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

/// Where a side panel is drawn: placed by the app, the shell's column, or the shell's sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PanelPlace {
    #[default]
    Page,
    Column,
    Sheet,
}

fn panel_place_id() -> egui::Id {
    egui::Id::unique("sokkel-side-panel-place")
}

/// Where the side panel drawn next stands: in the shell's column, its sheet (its head then names
/// the shown tab and keeps 8 at its end, the shell drawing neither its start edge nor its resize
/// edge), or placed by the app.
pub(crate) fn set_panel_place(ctx: &egui::Context, place: PanelPlace) {
    ctx.data_mut(|d| {
        if place == PanelPlace::Page {
            d.remove::<PanelPlace>(panel_place_id());
        } else {
            d.insert_temp(panel_place_id(), place);
        }
    });
}

fn panel_place(ctx: &egui::Context) -> PanelPlace {
    ctx.data(|d| d.get_temp::<PanelPlace>(panel_place_id()))
        .unwrap_or_default()
}

/// The side of the window a side panel stands on, as sokkel-ui's `side`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidePanelSide {
    /// At the window's end, its edge and resize edge at its start.
    #[default]
    Right,
    /// At the window's start, its edge and resize edge at its end, no room kept for a toggle.
    Left,
}

/// How a side panel in the shell sizes, handed to the shell for its column on each pass, as the
/// web's `SidePanel` holds `minSize`, `maxSize`, `resizable`, `defaultSize` and `size`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PanelSizing {
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) resizable: bool,
    /// The width it starts at and a double press puts back, when the panel names one.
    pub(crate) rest: Option<f32>,
    /// The width the app holds, when it does.
    pub(crate) held: Option<f32>,
    pub(crate) pass: u64,
}

impl PanelSizing {
    /// The same options, whatever pass they were handed on.
    pub(crate) fn same(&self, other: &Self) -> bool {
        Self { pass: 0, ..*self } == Self { pass: 0, ..*other }
    }
}

fn panel_sizing_id() -> egui::Id {
    egui::Id::unique("sokkel-side-panel-sizing")
}

/// The sizing the shell's panel handed it on this pass or the one before.
pub(crate) fn panel_sizing(ctx: &egui::Context) -> Option<PanelSizing> {
    let sizing: PanelSizing = ctx.data(|d| d.get_temp(panel_sizing_id()))?;
    (ctx.cumulative_pass_nr().saturating_sub(sizing.pass) <= 1).then_some(sizing)
}

fn panel_size_answer_id() -> egui::Id {
    egui::Id::unique("sokkel-side-panel-size-answer")
}

/// The shell's edge resized a panel whose width the app holds: the panel tells the app.
pub(crate) fn answer_panel_size(ctx: &egui::Context, width: f32) {
    ctx.data_mut(|d| d.insert_temp(panel_size_answer_id(), width));
}

/// A side panel's tabs, handed to the shell for its strip at the foot below 768.
#[derive(Clone, Debug)]
pub(crate) struct StripTabs {
    pub(crate) labels: Vec<String>,
    pub(crate) icons: Vec<Option<Icon>>,
    pub(crate) active: usize,
    pub(crate) pass: u64,
}

fn strip_tabs_id() -> egui::Id {
    egui::Id::unique("sokkel-side-panel-strip-tabs")
}

fn strip_choice_id() -> egui::Id {
    egui::Id::unique("sokkel-side-panel-strip-choice")
}

/// The tabs the shell's panel handed it on this pass or the one before.
pub(crate) fn strip_tabs(ctx: &egui::Context) -> Option<StripTabs> {
    let tabs: StripTabs = ctx.data(|d| d.get_temp(strip_tabs_id()))?;
    (ctx.cumulative_pass_nr().saturating_sub(tabs.pass) <= 1).then_some(tabs)
}

/// A tab chosen in the shell's strip: the panel shows it on its next pass.
pub(crate) fn choose_strip_tab(ctx: &egui::Context, index: usize) {
    ctx.data_mut(|d| d.insert_temp(strip_choice_id(), index));
}

/// A panel's resize edge, as sokkel-ui's `ResizeHandle`: an 8 wide hit area centered on `x` down
/// `y`, named `label`; a drag moves it, the arrows by 16 (`grows` says which way widens: 1 for a
/// left panel's end edge, -1 for a right panel's start edge), Home and End to `min` and `max`, and
/// Enter or a double press puts back the width. A 2 wide `primary` line shows inside the panel's
/// edge while it is hovered, focused or dragged. Answers with the width asked for, `None` inside
/// for the width put back.
#[allow(clippy::too_many_arguments, reason = "an edge's place, size and range")]
pub(crate) fn panel_resize_edge(
    ui: &mut Ui,
    id: egui::Id,
    x: f32,
    y: egui::Rangef,
    width: f32,
    (min, max): (f32, f32),
    grows: f32,
    label: &str,
) -> Option<Option<f32>> {
    let t = tokens(ui.ctx());
    let edge = Rect::from_x_y_ranges(x - 4.0..=x + 4.0, y);
    let grip = ui.interact(edge, id, Sense::click_and_drag());
    grip.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, label);
        info.value = Some(f64::from(width));
        info
    });
    if grip.hovered() || grip.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    let mut next: Option<Option<f32>> = None;
    if grip.dragged() {
        next = Some(Some((width + grows * grip.drag_delta().x).clamp(min, max)));
    }
    if grip.double_clicked() {
        next = Some(None);
    }
    if grip.has_focus() {
        let (wider, narrower) = if grows > 0.0 {
            (egui::Key::ArrowRight, egui::Key::ArrowLeft)
        } else {
            (egui::Key::ArrowLeft, egui::Key::ArrowRight)
        };
        ui.input_mut(|i| {
            if i.key_pressed(wider) {
                next = Some(Some((width + 16.0).clamp(min, max)));
            } else if i.key_pressed(narrower) {
                next = Some(Some((width - 16.0).clamp(min, max)));
            } else if super::take_key(i, egui::Key::Home) {
                next = Some(Some(min));
            } else if super::take_key(i, egui::Key::End) {
                next = Some(Some(max));
            } else if i.key_pressed(egui::Key::Enter) {
                next = Some(None);
            }
        });
    }
    if grip.hovered() || grip.dragged() || grip.has_focus() {
        // the line stands inside the panel: right of a right panel's start, left of a left one's end
        let line_x = if grows > 0.0 { x - 1.0 } else { x + 1.0 };
        ui.painter().rect_filled(
            Rect::from_center_size(pos2(line_x, y.center()), vec2(2.0, y.span())),
            0.0,
            t.color("primary"),
        );
    }
    if next.is_some() {
        ui.ctx().request_repaint();
    }
    next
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
    side: Option<SidePanelSide>,
    resizable: bool,
    min_size: f32,
    max_size: f32,
    default_size: Option<f32>,
    size: Option<&'a mut f32>,
    words: Option<SidePanelWords>,
}

/// The words a side panel says, as sokkel-ui's `SidePanelWords`.
#[derive(Clone, Debug, PartialEq)]
pub struct SidePanelWords {
    /// The resize edge's name (`sidePanel.resize`).
    pub resize: String,
}

impl Default for SidePanelWords {
    fn default() -> Self {
        Self {
            resize: "Resize the side panel".into(),
        }
    }
}

impl SidePanelWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &crate::Catalog) -> Self {
        let english = Self::default();
        Self {
            resize: catalog.word("sidePanel.resize", &english.resize),
        }
    }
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
            side: None,
            resizable: true,
            min_size: 280.0,
            max_size: 640.0,
            default_size: None,
            size: None,
            words: None,
        }
    }

    /// Places the panel itself at the start (`Left`) or the end (`Right`) of the room it is given,
    /// as the web's `side`, for a panel an app sets beside its page rather than in the shell's
    /// column: on the sidebar's ground at its own width, with a 1px `border-strong` edge on its inner
    /// side and the resize edge there, its head keeping 8 at its end. The shell's column and sheet
    /// stand at the window's end whatever is given.
    pub fn side(mut self, side: SidePanelSide) -> Self {
        self.side = Some(side);
        self
    }

    /// Whether the inner edge drags to resize it, as the web's `resizable` (on by default); off, the
    /// edge is drawn and holds still.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The narrowest the edge makes it, as the web's `minSize`: 280 by default.
    pub fn min_size(mut self, min: f32) -> Self {
        self.min_size = min;
        self
    }

    /// The widest the edge makes it, as the web's `maxSize`: 640 by default.
    pub fn max_size(mut self, max: f32) -> Self {
        self.max_size = max;
        self
    }

    /// The width it starts at and a double press or Enter on the edge puts back, as the web's
    /// `defaultSize`: 352, or the shell's `panel_width`, when not given.
    pub fn default_size(mut self, size: f32) -> Self {
        self.default_size = Some(size);
        self
    }

    /// The width, held by the app, as the web's `size` with `onSizeChange`: the edge sets it.
    pub fn size(mut self, size: &'a mut f32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn words(mut self, words: SidePanelWords) -> Self {
        self.words = Some(words);
        self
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
    pub fn show(mut self, ui: &mut Ui, content: impl FnOnce(usize, &mut Ui)) -> SidePanelResponse {
        let ctx = ui.ctx().clone();
        let place = panel_place(&ctx);
        let pass = ctx.cumulative_pass_nr();
        if place == PanelPlace::Page {
            if let Some(side) = self.side {
                return self.show_placed(ui, side, content);
            }
            return self.draw(ui, place, content);
        }
        // in the shell: a tab chosen in its strip, a width its edge set, then the options and the
        // tabs handed to it for this pass
        if let Some(chosen) = ctx.data_mut(|d| d.remove_temp::<usize>(strip_choice_id()))
            && chosen < self.tabs.len()
        {
            *self.active = chosen;
        }
        if let Some(width) = ctx.data_mut(|d| d.remove_temp::<f32>(panel_size_answer_id()))
            && let Some(size) = self.size.as_deref_mut()
        {
            *size = width;
        }
        let sizing = PanelSizing {
            min: self.min_size,
            max: self.max_size.max(self.min_size),
            resizable: self.resizable,
            rest: self.default_size,
            held: self.size.as_deref().copied(),
            pass,
        };
        let strip = StripTabs {
            labels: self.tabs.iter().map(|l| (*l).to_owned()).collect(),
            icons: (0..self.tabs.len()).map(|i| self.icons.get(i).copied()).collect(),
            active: (*self.active).min(self.tabs.len().saturating_sub(1)),
            pass,
        };
        ctx.data_mut(|d| {
            d.insert_temp(panel_sizing_id(), sizing);
            d.insert_temp(strip_tabs_id(), strip);
        });
        self.draw(ui, place, content)
    }

    /// A panel the app placed beside its page at `side`: its own width, ground, edge and resize
    /// edge, the panel drawn inside.
    fn show_placed(
        mut self,
        ui: &mut Ui,
        side: SidePanelSide,
        content: impl FnOnce(usize, &mut Ui),
    ) -> SidePanelResponse {
        let t = tokens(ui.ctx());
        let room = ui.available_rect_before_wrap();
        let left = side == SidePanelSide::Left;
        let (min, max) = (self.min_size, self.max_size.max(self.min_size));
        let size_id = self.id.with("size");
        let rest = self.default_size.unwrap_or(352.0);
        let held = self
            .size
            .as_deref()
            .copied()
            .or_else(|| ui.ctx().data(|d| d.get_temp::<f32>(size_id)))
            .unwrap_or(rest);
        // never wider than its room; a left panel leaves room for the half of its edge past its end
        let width = held
            .clamp(min, max)
            .min(room.width() - if left { 4.0 } else { 0.0 })
            .max(0.0);
        let area = if left {
            Rect::from_min_size(room.min, vec2(width, room.height()))
        } else {
            Rect::from_min_max(pos2(room.right() - width, room.top()), room.max)
        };
        ui.painter()
            .rect_filled(area, egui::CornerRadius::ZERO, t.color("sidebar"));
        if self.end_room.is_none() {
            self.end_room = Some(8.0);
        }
        let resizable = self.resizable;
        let label = self
            .words
            .clone()
            .unwrap_or_else(|| SidePanelWords::from_catalog(&crate::Catalog::of(ui.ctx())))
            .resize;
        let id = self.id;
        let size = self.size.take();
        let answer = ui
            .scope_builder(
                egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.set_clip_rect(area.intersect(ui.clip_rect()));
                    self.draw(ui, PanelPlace::Page, content)
                },
            )
            .inner;
        ui.allocate_rect(area, Sense::hover());
        // the edge on its inner side, and the resize edge over it
        let edge_x = if left { area.right() - 0.5 } else { area.left() + 0.5 };
        ui.painter()
            .vline(edge_x, area.y_range(), Stroke::new(1.0, t.color("border-strong")));
        if resizable {
            let x = if left { area.right() } else { area.left() };
            let grows = if left { 1.0 } else { -1.0 };
            if let Some(next) =
                panel_resize_edge(ui, id.with("edge"), x, area.y_range(), width, (min, max), grows, &label)
            {
                let next = next.unwrap_or(rest).clamp(min, max);
                match size {
                    Some(size) => *size = next,
                    None => {
                        ui.ctx().data_mut(|d| d.insert_temp(size_id, next));
                    }
                }
            }
        }
        answer
    }

    fn draw(self, ui: &mut Ui, place: PanelPlace, content: impl FnOnce(usize, &mut Ui)) -> SidePanelResponse {
        let t = tokens(ui.ctx());
        let mut answer = SidePanelResponse::default();
        let room = ui.available_rect_before_wrap();
        let top = t.length("spacing-shell-top");
        let head = Rect::from_min_size(room.min, vec2(room.width(), top));
        let sheet = place == PanelPlace::Sheet;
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
