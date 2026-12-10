//! A pane's own tab strip, for any side of a workspace, after sokkel-ui's `PaneTabs`.

use egui::{
    Align, CornerRadius, Id, Key, Layout, Modifiers, Rect, RectAlign, Sense, Stroke, TextWrapMode, Ui, UiBuilder,
    WidgetText, pos2, vec2,
};

use crate::{DropdownMenu, Icon, IconButton, MenuItem, Tokens, Weight, icons, tokens};

/// A button that acts on what a pane shows, such as a console's Clear: an `xs` ghost square with
/// its icon, named by its label, which its tooltip shows.
#[derive(Clone, Debug)]
pub struct PaneAction {
    pub id: String,
    pub label: String,
    pub icon: Icon,
    /// Drawn at the disabled opacity, taking no press, such as Clear on an empty console.
    pub disabled: bool,
}

impl PaneAction {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// One tab of a pane.
#[derive(Clone, Debug)]
pub struct PaneTab {
    pub id: String,
    pub label: String,
    /// Stands in for the label, named by it and showing it in a tooltip, when the labels do not fit
    /// the strip and every tab has one.
    pub icon: Option<Icon>,
    /// Draws a close button on the tab, and Delete or Backspace on it closes it, given
    /// [`PaneTabs::removable`].
    pub closable: bool,
    /// How many the tab holds, after its label in figures: the problems found, the lines logged.
    pub count: Option<u64>,
    /// The tab shows but cannot be shown. It still takes focus, so its `hint` can say why.
    pub disabled: bool,
    /// A tooltip on hover and focus, such as why the tab is off.
    pub hint: Option<String>,
    /// Buttons that act on the tab, at the strip's end before the add button while it is shown.
    pub actions: Vec<PaneAction>,
}

impl PaneTab {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            closable: false,
            count: None,
            disabled: false,
            hint: None,
            actions: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Buttons that act on the tab, at the strip's end while it is shown; the pressed one is in
    /// [`PaneTabsResponse::action`].
    pub fn actions(mut self, actions: Vec<PaneAction>) -> Self {
        self.actions = actions;
        self
    }
}

/// Which side of the workspace a pane stands on: its menu and its tooltips open toward the
/// workspace's middle, up from a bottom pane and down from a side one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaneSide {
    #[default]
    Left,
    Right,
    Bottom,
}

/// A pane's tab strip's step on the size scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneTabsSize {
    Xs,
    Sm,
    #[default]
    Md,
}

impl PaneTabsSize {
    /// The strip's height, a tab's padding at each side, and its text size's token.
    fn measures(self) -> (f32, f32, &'static str) {
        match self {
            Self::Xs => (28.0, 6.0, "2xs"),
            Self::Sm => (32.0, 8.0, "2xs"),
            Self::Md => (36.0, 10.0, "xs"),
        }
    }

    /// The strip's height.
    pub fn height(self) -> f32 {
        self.measures().0
    }
}

/// The words a pane's tabs say.
#[derive(Clone, Debug)]
pub struct PaneTabsWords {
    /// The add button.
    pub add: String,
    /// The button that opens the pane's menu.
    pub menu: String,
    /// A closable tab's close button: `{label}` the tab's label.
    pub close: String,
}

impl Default for PaneTabsWords {
    fn default() -> Self {
        Self {
            add: "Add a tab".into(),
            menu: "More actions".into(),
            close: "Close {label}".into(),
        }
    }
}

/// What a pane's tabs were asked this frame, each as the web's callback.
#[derive(Clone, Debug)]
pub struct PaneTabsResponse {
    /// The tab shown now, as `onValueChange`; the held value is already set to it.
    pub value_change: Option<String>,
    /// The add button was pressed, as `onAdd`.
    pub add: bool,
    /// The entry chosen in the add button's menu, by its index in `add_menu`.
    pub add_menu: Option<usize>,
    /// The entry chosen in the pane's menu, by its index in `menu`.
    pub menu: Option<usize>,
    /// The shown tab's action pressed, by its id.
    pub action: Option<String>,
    /// A closable tab closed, by its button, a middle click, Delete or Backspace, as `onRemove`.
    pub remove: Option<String>,
    /// Each tab's response this frame, by its id, for an app that drags a tab or opens a menu on
    /// it, as the web's `renderTab` wraps it.
    pub tabs: Vec<(String, egui::Response)>,
    /// Where the strip was drawn.
    pub strip: Rect,
}

/// A pane's own tab strip, after sokkel-ui's `PaneTabs`: its tabs in small capitals, the shown one
/// in the foreground over a line in the primary ink, then at the strip's end an add button (or a
/// menu of `add_menu`), a more button with the pane's `menu`, and the app's own `end`. The shown
/// tab's own `actions` stand before the add button.
///
/// The arrows move the focus between the tabs, wrapping, and Home and End to the first and the
/// last, without showing them; Enter or Space shows one. A `closable` tab draws a close button,
/// and a middle click, Delete or Backspace on it closes it. A tab says how many it holds with
/// `count`, and a `disabled` tab shows but cannot be shown, its `hint` saying why.
///
/// When the labels do not fit the strip and every tab has an icon, each tab stands as its icon,
/// named by its label, which its tooltip shows; otherwise the tabs keep their labels and scroll
/// sideways. [`PaneTabs::show`] draws the strip alone, for a panel the app draws;
/// [`PaneTabs::show_with`] draws the shown tab's content under it, filling the rest and scrolling.
#[must_use = "draw it with `show` or `show_with`"]
pub struct PaneTabs<'a> {
    id: Id,
    tabs: &'a [PaneTab],
    value: &'a mut String,
    add: bool,
    add_menu: Option<&'a [MenuItem]>,
    menu: Option<&'a [MenuItem]>,
    removable: bool,
    side: PaneSide,
    size: PaneTabsSize,
    label: Option<String>,
    words: PaneTabsWords,
    /// Drawn as a side panel's head draws it: as tall as the head, with no rule and no inset of
    /// its own (`h-full border-b-0 ps-0 pe-0`).
    head: Option<f32>,
}

impl<'a> PaneTabs<'a> {
    /// The strip of `tabs`, `value` the shown tab's id: one not among them shows the first.
    pub fn new(id: impl egui::AsIdSalt, tabs: &'a [PaneTab], value: &'a mut String) -> Self {
        Self {
            id: Id::unique(id),
            tabs,
            value,
            add: false,
            add_menu: None,
            menu: None,
            removable: false,
            side: PaneSide::Left,
            size: PaneTabsSize::Md,
            label: None,
            words: PaneTabsWords::default(),
            head: None,
        }
    }

    /// The strip as a side panel's head holds it: `height` tall, its rule and its inset left to
    /// the head, as the web's `SidePanel` gives it `h-full border-b-0 ps-0 pe-0`.
    pub(crate) fn in_head(mut self, height: f32) -> Self {
        self.head = Some(height);
        self
    }

    /// Draws the add button at the strip's end, as the web's `onAdd`.
    pub fn add_button(mut self, add: bool) -> Self {
        self.add = add;
        self
    }

    /// Entries behind the add button, which opens them in place of adding, such as the panels a
    /// person may bring back, as the web's `addMenu`.
    pub fn add_menu(mut self, items: &'a [MenuItem]) -> Self {
        self.add_menu = Some(items);
        self
    }

    /// Entries for the whole pane, behind the more button at the strip's end.
    pub fn menu(mut self, items: &'a [MenuItem]) -> Self {
        self.menu = Some(items);
        self
    }

    /// Closable tabs close, as the web's `onRemove` given.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    pub fn side(mut self, side: PaneSide) -> Self {
        self.side = side;
        self
    }

    pub fn size(mut self, size: PaneTabsSize) -> Self {
        self.size = size;
        self
    }

    /// The name of the tab list, for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn words(mut self, words: PaneTabsWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the strip alone, `end` the app's controls after the add and more buttons.
    pub fn show(self, ui: &mut Ui, end: impl FnOnce(&mut Ui)) -> PaneTabsResponse {
        self.strip(ui, end)
    }

    /// Draws the strip, then the shown tab's content under it, filling the rest and scrolling:
    /// `content` is asked for it by its id.
    pub fn show_with(
        self,
        ui: &mut Ui,
        end: impl FnOnce(&mut Ui),
        content: impl FnOnce(&str, &mut Ui),
    ) -> PaneTabsResponse {
        let id = self.id;
        let response = self.strip(ui, end);
        let shown = response
            .value_change
            .clone()
            .or_else(|| ui.data(|d| d.get_temp::<String>(id.with("shown"))));
        if let Some(shown) = shown {
            egui::ScrollArea::vertical()
                .id_salt(id.with(("panel", &shown)))
                .auto_shrink([false, false])
                .show(ui, |ui| content(&shown, ui));
        }
        response
    }

    fn strip(self, ui: &mut Ui, end: impl FnOnce(&mut Ui)) -> PaneTabsResponse {
        let t = tokens(ui.ctx());
        let (height, pad, text) = self.size.measures();
        let height = self.head.unwrap_or(height);
        let mut out = PaneTabsResponse {
            value_change: None,
            add: false,
            add_menu: None,
            menu: None,
            action: None,
            remove: None,
            tabs: Vec::new(),
            strip: Rect::NOTHING,
        };
        if !self.tabs.iter().any(|tab| tab.id == *self.value)
            && let Some(first) = self.tabs.first()
        {
            *self.value = first.id.clone();
        }
        ui.data_mut(|d| d.insert_temp(self.id.with("shown"), self.value.clone()));
        let actions: &[PaneAction] = self
            .tabs
            .iter()
            .find(|tab| tab.id == *self.value)
            .map_or(&[], |tab| tab.actions.as_slice());
        let (strip, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        out.strip = strip;
        if self.head.is_none() {
            ui.painter().hline(
                strip.x_range(),
                strip.bottom() - 0.5,
                Stroke::new(1.0, t.color("border")),
            );
        }
        let inner = if self.head.is_some() {
            strip
        } else {
            strip.shrink2(vec2(4.0, 0.0))
        };
        // the end first, so the tabs take the room it leaves
        let has_end = self.add || self.add_menu.is_some() || self.menu.is_some() || !actions.is_empty();
        let mut tail = ui.new_child(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::right_to_left(Align::Center)),
        );
        tail.spacing_mut().item_spacing.x = 2.0;
        end(&mut tail);
        let opens = match self.side {
            PaneSide::Bottom => RectAlign::TOP,
            _ => RectAlign::BOTTOM,
        };
        let small = matches!(self.size, PaneTabsSize::Xs | PaneTabsSize::Sm);
        let button = |icon: Icon, word: &str| {
            let b = IconButton::new(icon, word).tip(opens);
            if small { b.xs() } else { b }
        };
        let to_end = self.side != PaneSide::Left;
        let up = self.side == PaneSide::Bottom;
        if let Some(items) = self.menu {
            let trigger = tail.add(button(Icon::Ellipsis, &self.words.menu));
            out.menu = DropdownMenu::new(items).width(176.0).end(to_end).up(up).show(&trigger);
        }
        if let Some(items) = self.add_menu {
            let trigger = tail.add(button(Icon::Plus, &self.words.add));
            out.add_menu = DropdownMenu::new(items).width(176.0).end(to_end).up(up).show(&trigger);
        } else if self.add && tail.add(button(Icon::Plus, &self.words.add)).clicked() {
            out.add = true;
        }
        // the shown tab's own actions, before the add button
        for action in actions.iter().rev() {
            let pressed = tail
                .add(
                    IconButton::new(action.icon, &action.label)
                        .xs()
                        .tip(opens)
                        .enabled(!action.disabled),
                )
                .clicked();
            if pressed {
                out.action = Some(action.id.clone());
            }
        }
        let taken = tail.min_rect().width();
        let room = if taken > 1.0 || has_end {
            Rect::from_min_max(inner.min, pos2(inner.right() - taken - 4.0, inner.bottom()))
        } else {
            inner
        };
        let face = |tab: &PaneTab, ui: &Ui| face(ui, &t, tab, text);
        let close_room = |tab: &PaneTab| if tab.closable && self.removable { 24.0 } else { 0.0 };
        let labeled: f32 = self
            .tabs
            .iter()
            .map(|tab| 2.0 * pad + face(tab, ui).width + close_room(tab))
            .sum::<f32>()
            + 2.0 * self.tabs.len().saturating_sub(1) as f32;
        let as_icons =
            labeled > room.width() + 0.5 && !self.tabs.is_empty() && self.tabs.iter().all(|tab| tab.icon.is_some());
        let mut strip_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(room)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let ids: Vec<Id> = self.tabs.iter().map(|tab| self.id.with(("tab", &tab.id))).collect();
        let mut chosen = None;
        egui::ScrollArea::horizontal()
            .id_salt(self.id.with("tabs"))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, true])
            .show(&mut strip_ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.set_min_height(height);
                for (index, tab) in self.tabs.iter().enumerate() {
                    let shown = *self.value == tab.id;
                    let drawn = face(tab, ui);
                    let closing = close_room(tab);
                    let width = if as_icons {
                        2.0 * pad + 16.0 + drawn.count_width
                    } else {
                        2.0 * pad + drawn.width
                    } + closing;
                    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                    let hit = ui.interact(rect, ids[index], Sense::click());
                    let name = match (as_icons, tab.count) {
                        (true, Some(count)) => format!("{} {count}", tab.label),
                        _ => tab.label.clone(),
                    };
                    hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, !tab.disabled, shown, &name));
                    let ink = if shown {
                        t.color("foreground")
                    } else if tab.disabled {
                        t.color("faint")
                    } else if hit.hovered() {
                        t.color("foreground")
                    } else {
                        t.color("muted-foreground")
                    };
                    let painter = ui.painter();
                    let at = rect.left() + pad;
                    if as_icons {
                        let icon = tab.icon.unwrap_or(Icon::Square);
                        icons::paint(painter, pos2(at + 8.0, rect.center().y), icon, 16.0, ink);
                        if let Some(galley) = drawn.count {
                            let x = at + 16.0 + 6.0;
                            painter.galley(
                                pos2(x, rect.center().y - galley.size().y / 2.0),
                                galley,
                                ink.gamma_multiply(0.7),
                            );
                        }
                    } else {
                        let y = rect.center().y - drawn.label.size().y / 2.0;
                        let label_width = drawn.label.size().x;
                        painter.galley(pos2(at, y), drawn.label, ink);
                        if let Some(galley) = drawn.count {
                            let x = at + label_width + 6.0;
                            painter.galley(
                                pos2(x, rect.center().y - galley.size().y / 2.0),
                                galley,
                                ink.gamma_multiply(0.7),
                            );
                        }
                    }
                    if shown {
                        painter.rect_filled(
                            Rect::from_min_max(
                                pos2(rect.left() + 6.0, rect.bottom() - 2.0),
                                pos2(rect.right() - 6.0, rect.bottom()),
                            ),
                            CornerRadius::ZERO,
                            t.color("primary"),
                        );
                    }
                    super::focus_ring_inset(painter, &t, rect, CornerRadius::ZERO, &hit);
                    let hint = tab.hint.clone().or_else(|| as_icons.then(|| tab.label.clone()));
                    let hit = match hint {
                        Some(hint) => super::tooltip_aside(hit, hint, opens),
                        None => hit,
                    };
                    let mut closed = false;
                    if closing > 0.0 {
                        let slot =
                            Rect::from_center_size(pos2(rect.right() - 4.0 - 8.0, rect.center().y), vec2(16.0, 16.0));
                        let said = self.words.close.replace("{label}", &tab.label);
                        let button = ui.interact(slot, ids[index].with("close"), Sense::CLICK);
                        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &said));
                        let lit = button.hovered();
                        if lit {
                            ui.painter().rect_filled(slot, t.radius("sm"), t.color("hover"));
                        }
                        let tone = if lit { "foreground" } else { "muted-foreground" };
                        icons::paint(ui.painter(), slot.center(), Icon::X, 12.0, t.color(tone));
                        if button.clicked() || hit.middle_clicked() {
                            closed = true;
                        }
                    }
                    if hit.has_focus() {
                        let count = self.tabs.len();
                        let moved = ui.input_mut(|i| {
                            if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                                Some((index + 1) % count)
                            } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                                Some((index + count - 1) % count)
                            } else if i.consume_key(Modifiers::NONE, Key::Home) {
                                Some(0)
                            } else if i.consume_key(Modifiers::NONE, Key::End) {
                                Some(count - 1)
                            } else {
                                None
                            }
                        });
                        if let Some(next) = moved {
                            ui.memory_mut(|m| m.request_focus(ids[next]));
                        }
                        if closing > 0.0
                            && ui.input_mut(|i| {
                                i.consume_key(Modifiers::NONE, Key::Delete)
                                    || i.consume_key(Modifiers::NONE, Key::Backspace)
                            })
                        {
                            closed = true;
                        }
                    }
                    if closed {
                        out.remove = Some(tab.id.clone());
                    } else if hit.clicked() && !tab.disabled && !shown {
                        chosen = Some(tab.id.clone());
                    }
                    out.tabs.push((tab.id.clone(), hit));
                }
            });
        if let Some(label) = &self.label {
            let rect = room;
            let list = ui.interact(rect, self.id.with("list"), Sense::hover());
            list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TabList, true, label));
        }
        if let Some(id) = chosen {
            *self.value = id.clone();
            ui.data_mut(|d| d.insert_temp(self.id.with("shown"), id.clone()));
            out.value_change = Some(id);
        }
        out
    }
}

/// A tab's face laid out: its label in small capitals, its count in figures, and their width.
struct Face {
    label: std::sync::Arc<egui::Galley>,
    count: Option<std::sync::Arc<egui::Galley>>,
    /// The label and the count, 6 apart.
    width: f32,
    /// The count and the 6 before it, beside an icon.
    count_width: f32,
}

fn face(ui: &Ui, t: &Tokens, tab: &PaneTab, text: &str) -> Face {
    let spec = t.text(text);
    let rich = egui::RichText::new(tab.label.to_uppercase())
        .size(spec.size)
        .line_height(Some(spec.line_height))
        .extra_letter_spacing(0.025 * spec.size)
        .variation("wght", t.weight(Weight::Medium));
    let label = WidgetText::from(rich).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        egui::FontId::proportional(spec.size),
    );
    let count = tab.count.map(|count| {
        // the code face at its regular weight, as tall in x-height as mono beside small text
        let font = crate::mono_font(ui.ctx(), crate::mono_small_size(t, spec.size), 400.0);
        let job = crate::tabular_job(
            ui.ctx(),
            &count.to_string(),
            egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER),
        );
        ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
    });
    let count_width = count.as_ref().map_or(0.0, |g| 6.0 + g.size().x);
    Face {
        width: label.size().x + count_width,
        label,
        count,
        count_width,
    }
}
