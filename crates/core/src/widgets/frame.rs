//! The app frame every sokkel app has: [`Shell`] lays out a [`Rail`] of the app's places, a
//! [`TopBar`] with the trail, the page, and a [`StatusLine`] as one bar across the bottom edge.

use egui::{
    Align, CornerRadius, Layout, Rect, Response, Sense, Stroke, TextWrapMode, Ui, UiBuilder, Widget, WidgetText, pos2,
    vec2,
};

use super::panes::PanelSizing;
use super::server_menu::{Said, server_said, server_state_name};
use super::shortcuts::{KeyBinding, ShortcutGroup, ShortcutsDialog, ShortcutsDialogWords, shortcut_pressed};
use crate::{DropdownMenu, Icon, MenuItem, ServerMenuWords, ServerOwnState, ServerState, TextRole, icons, tokens};

/// One place in the rail: an id the app routes by, a label, a Lucide icon and an optional count.
#[derive(Clone, Debug)]
pub struct RailEntry {
    pub id: String,
    pub label: String,
    pub icon: Icon,
    pub count: Option<u32>,
    /// A line under the label, small and muted: what the place holds ("Everything at a glance").
    pub description: Option<String>,
    /// The kinds of [`DragData`](crate::DragData) the entry's row takes when dropped on it, inside a
    /// rail with [`Rail::drops`]: a song onto a playlist.
    pub takes: Vec<String>,
    /// A color drawn as a dot in the icon's place, for a label, a tag or a channel: a color token's
    /// name, such as `kind-teal`.
    pub dot: Option<String>,
    /// The entries under this one, one level deep, as the web's entry `entries`: expanded, the
    /// row folds them under it behind a chevron at its end, open at first while one of them is the
    /// place shown; collapsed, the entry stands for them, marked while one of them is shown.
    pub entries: Vec<RailEntry>,
    /// The entry is a press, not a place, as the web's entry `onSelect` in place of `href`: its
    /// row is a button that changes no route, drawn pressed while this holds true. A press lands in
    /// [`Rail::presses`].
    pub pressed: Option<bool>,
    /// Something new there without a number, as the web's `unread`: a small dot where a count
    /// would stand. A count, when given, wins.
    pub unread: bool,
    /// A parent's icon while it is unfolded, as the web's entry `openIcon` (a folder that opens):
    /// drawn in its icon's place, and no chevron is drawn.
    pub open_icon: Option<Icon>,
    /// Whether a parent is a place of its own (the default), as the web's parent with an `href`:
    /// its row chooses it and its chevron, or with an open icon its icon, folds it. Without, a press
    /// anywhere on its row folds and unfolds it.
    pub page: bool,
    /// Whether the entry has a mark (its icon or its dot); without, as the web's entry with no
    /// icon in a rail of text, its label stands at the row's start, and collapsed its initial
    /// stands in the icon's place.
    pub marked: bool,
}

impl RailEntry {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            count: None,
            description: None,
            takes: Vec::new(),
            dot: None,
            entries: Vec::new(),
            pressed: None,
            unread: false,
            open_icon: None,
            page: true,
            marked: true,
        }
    }

    /// An entry with no mark, as the web's entry without an `icon` in a rail of text, such as a
    /// conversation in a chat app's list: expanded, its label stands at the row's start (under a
    /// parent without a mark, 22 in); collapsed or in a strip, its initial stands in the icon's
    /// place.
    pub fn text(id: impl Into<String>, label: impl Into<String>) -> Self {
        let mut entry = Self::new(id, label, Icon::Circle);
        entry.marked = false;
        entry
    }

    /// The parent's icon while it is unfolded, as the web's `openIcon`: a folder that opens,
    /// drawn in place of the chevron. On a parent with a page of its own the icon is the button
    /// that folds it (28 square, 6 from the row's start), named by the label.
    pub fn open_icon(mut self, icon: Icon) -> Self {
        self.open_icon = Some(icon);
        self
    }

    /// Whether a parent is a place of its own (the default). `false` makes it a folder alone, as
    /// the web's parent without an `href`: a press anywhere on its row folds and unfolds it, and it
    /// is never the place shown.
    pub fn page(mut self, page: bool) -> Self {
        self.page = page;
        self
    }

    /// Something new there without a number: a dot at the row's end, or at the icon's corner in a
    /// collapsed rail, where a count would stand. A count wins.
    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    /// Makes the entry a press, not a place, as the web's entry `onSelect`: the same face and
    /// tooltip as a place's, drawn pressed (as the active place is) while `pressed`, and choosing it
    /// changes no route but lands its id in [`Rail::presses`]. For a ribbon that switches the column
    /// beside the rail.
    pub fn press(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// The entries under this one, as the web's `entries`; each is chosen by its own id.
    pub fn entries(mut self, entries: impl IntoIterator<Item = RailEntry>) -> Self {
        self.entries = entries.into_iter().collect();
        self
    }

    /// A dot in the token's color in place of the icon, as the web's entry `dot`.
    pub fn dot(mut self, token: impl Into<String>) -> Self {
        self.dot = Some(token.into());
        self
    }

    /// Makes the entry's row a place a [`DragData`](crate::DragData) of this kind is dropped on,
    /// inside a rail with [`Rail::drops`], as the web's entry `drop` with its `accepts`; called again
    /// for each further kind it takes.
    pub fn takes(mut self, kind: impl Into<String>) -> Self {
        self.takes.push(kind.into());
        self
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    /// The line under the label; an expanded rail draws the entry two lines tall.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A run of places under an optional title.
#[derive(Clone, Debug)]
pub struct RailGroup {
    pub title: Option<String>,
    pub entries: Vec<RailEntry>,
    /// The reader puts the group's entries in another order, as the web's group `onReorder`
    /// inside `RailDrops`: inside a rail with [`Rail::reorders`].
    pub reorder: bool,
    /// How the title is set, as the web's group `titleStyle`.
    pub title_style: RailTitleStyle,
}

/// How a rail group's title is set, as the web's `titleStyle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailTitleStyle {
    /// Small, upper case and tracked, over the app's sections.
    #[default]
    Caps,
    /// As written, at the size of an entry's label (`text.label`) in `muted-foreground`, 20 from
    /// the rail's start, level with the entries' marks: over a list of the app's own things, such
    /// as pinned items or projects. Collapsed, the same rule as a small title.
    Sentence,
}

/// How the rail marks the place shown, as the web's `activeStyle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailActiveStyle {
    /// The accent bar at the row's start over the wash.
    #[default]
    Bar,
    /// The wash alone, no bar (its room kept), every corner `radius-md`, for a list of the app's
    /// own things.
    Wash,
}

/// An item chosen from an entry's menu ([`Rail::actions`]): the entry's id, and the item's index
/// in the menu's depth-first order, as [`DropdownMenu::show`] numbers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailAction {
    pub entry: String,
    pub item: usize,
}

/// An entry's menu items, as the web's rail `actions(entry)`; `None`, or only separators, for no
/// menu.
pub type RailActions<'a> = &'a dyn Fn(&RailEntry) -> Option<Vec<MenuItem>>;

impl RailGroup {
    pub fn new(title: Option<&str>, entries: impl IntoIterator<Item = RailEntry>) -> Self {
        Self {
            title: title.map(Into::into),
            entries: entries.into_iter().collect(),
            reorder: false,
            title_style: RailTitleStyle::Caps,
        }
    }

    /// How the title is set: small upper case (the default), or as written at the label's size.
    pub fn title_style(mut self, style: RailTitleStyle) -> Self {
        self.title_style = style;
        self
    }

    /// The reader drags the group's entries into another order by their rows, and moves the
    /// focused one a place with Alt and the up and down arrows; the moves land in
    /// [`Rail::reorders`], and the app puts the entries in their new order.
    pub fn reorder(mut self, reorder: bool) -> Self {
        self.reorder = reorder;
        self
    }
}

/// An entry moved within its group: the group's index among the rail's groups, and the entry's
/// index before and after, as the web's `onReorder(from, to)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailReorder {
    pub group: usize,
    pub from: usize,
    pub to: usize,
}

/// The rail of an app's places, filling the height it is given: the app's mark and name, then
/// its groups. Collapsed, it shows the icons alone, each naming its place on hover. Each entry is
/// a target a tour's step can name, as `rail:<id>`.
#[must_use = "add it with `ui.add(...)`"]
pub struct Rail<'a> {
    name: String,
    groups: &'a [RailGroup],
    active: &'a mut String,
    collapsed: bool,
    toggle: Option<&'a mut bool>,
    collapse_with: RailCollapse,
    mark: Option<&'static str>,
    words: RailWords,
    body: Option<RailBody<'a>>,
    drops: Option<&'a mut Option<RailDrop>>,
    presses: Option<&'a mut Option<String>>,
    default_flyout: Option<String>,
    resizable: bool,
    strip: bool,
    /// A strip draws each entry's short label; without, it is the collapsed rail's size.
    labels: bool,
    foot: Option<ShellBanner<'a>>,
    reorders: Option<&'a mut Option<RailReorder>>,
    active_style: RailActiveStyle,
    actions: Option<(RailActions<'a>, &'a mut Option<RailAction>)>,
    expanded: Option<&'a mut Vec<String>>,
    home: Option<&'a mut bool>,
    ribbon: bool,
}

/// Whether an entry is said selected to a screen reader: a press that is on, or the place shown
/// (`shown`), in a ribbon too, as the web keeps `aria-current` on the place.
fn said(entry: &RailEntry, shown: bool) -> bool {
    entry.pressed == Some(true) || (entry.pressed.is_none() && shown)
}

/// What collapses an expanded rail, as the web's `collapseWith`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailCollapse {
    /// The control at the head's end.
    #[default]
    Button,
    /// The mark's tile, the toggle in both states: expanded, it shows the collapse icon under the
    /// pointer and no control stands at the head's end. In the drawer, and with no mark, the head
    /// keeps its control.
    Mark,
}

/// A thing let go on a rail entry that takes it: what was dragged, and the entry's id.
#[derive(Clone, Debug, PartialEq)]
pub struct RailDrop {
    pub entry: String,
    pub data: crate::DragData,
}

/// What a rail holds in place of its groups, after sokkel-ui's rail `body`: a heading, a row such
/// as a search, and the content the rail scrolls under them.
pub struct RailBody<'a> {
    pub title: Option<String>,
    pub search: Option<ShellBanner<'a>>,
    pub content: Box<dyn FnOnce(&mut Ui) + 'a>,
    /// The places stand over the body, both shown at once with no row back to the places, as the
    /// web's `places: 'above'`, for an app with a few places.
    pub places_above: bool,
}

/// The words a rail says.
#[derive(Clone, Debug)]
pub struct RailWords {
    pub collapse: String,
    pub expand: String,
    /// The row over a body that goes back to the places.
    pub places: String,
    /// The name of an entry's unread dot.
    pub unread: String,
    /// The name of the edge that resizes the rail.
    pub resize: String,
    /// Said once an entry is moved: `{item}`, `{place}` and `{count}` filled in.
    pub placed: String,
    /// The name of an entry's more button, `{item}` its label filled in (`rail.actions`).
    pub actions: String,
}

impl Default for RailWords {
    fn default() -> Self {
        Self {
            collapse: "Collapse the navigation".into(),
            expand: "Expand the navigation".into(),
            places: "All places".into(),
            unread: "Unread".into(),
            resize: "Resize the navigation".into(),
            placed: "{item} was dropped at {place} of {count}.".into(),
            actions: "Actions for {item}".into(),
        }
    }
}

impl<'a> Rail<'a> {
    pub fn new(name: impl Into<String>, groups: &'a [RailGroup], active: &'a mut String) -> Self {
        Self {
            name: name.into(),
            groups,
            active,
            collapsed: false,
            toggle: None,
            collapse_with: RailCollapse::Button,
            default_flyout: None,
            resizable: true,
            strip: false,
            labels: true,
            foot: None,
            reorders: None,
            mark: None,
            words: RailWords::default(),
            body: None,
            drops: None,
            presses: None,
            active_style: RailActiveStyle::Bar,
            actions: None,
            expanded: None,
            home: None,
            ribbon: false,
        }
    }

    /// The unfolded parents held from outside, as the web's `expanded` with `onExpandedChange`:
    /// the ids of the parents that stand unfolded. The rail reads them each frame and writes back
    /// what changes, a parent folded or unfolded by the reader, or unfolded as the active entry
    /// moves to or into it (a parent that is or holds the active entry starts unfolded, as
    /// without them). Ids that name no parent are kept.
    pub fn expanded(mut self, expanded: &'a mut Vec<String>) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Makes the expanded head's mark and name (the name alone with [`RailCollapse::Mark`]), and a
    /// strip's tile, a link to the app's home, as the web's `markHref`: a press sets `home`, and the
    /// app goes home.
    pub fn home(mut self, home: &'a mut bool) -> Self {
        self.home = Some(home);
        self
    }

    /// How the place shown is marked: the bar over the wash (the default), or the wash alone, as
    /// the web's `activeStyle`.
    pub fn active_style(mut self, style: RailActiveStyle) -> Self {
        self.active_style = style;
        self
    }

    /// A menu on each entry `actions` gives items for, as the web's rail `actions`: a more button
    /// (a ghost `xs` square with the ellipsis) at the expanded row's end, 4 in (32 beside a
    /// chevron), seen while the row is pointed at, holds the focus or its menu is open, and a Tab
    /// stop after the entry either way, named `words.actions`; while it shows the row's count or
    /// dot hides and its words fade out under it. Enter, Space or ArrowDown on it opens the menu
    /// (192 wide, its end at the button's), its first item focused, and Escape closes it, the focus
    /// back on the button; a secondary click anywhere on the row opens the same items at the
    /// pointer. The item chosen lands in `chosen`. Expanded rows and their children only: not a
    /// collapsed rail, a strip or a flyout.
    pub fn actions(mut self, actions: RailActions<'a>, chosen: &'a mut Option<RailAction>) -> Self {
        self.actions = Some((actions, chosen));
        self
    }

    /// Where a press entry's id ([`RailEntry::press`]) lands when it is chosen, as the web's entry
    /// `onSelect` runs; a rail without it drops its presses.
    pub fn presses(mut self, pressed: &'a mut Option<String>) -> Self {
        self.presses = Some(pressed);
        self
    }

    /// An editor's ribbon, as the web's `ribbon`: its presses ([`RailEntry::press`]) switch a
    /// column beside it, so a press that is on wears the paints of the place shown (the wash, and
    /// the bar in an expanded row) in place of the accent on its icon, and no place, nor a parent
    /// or flyout row holding it, is marked as shown, whatever `active` says. The place shown is
    /// still said selected to a screen reader.
    pub fn ribbon(mut self, ribbon: bool) -> Self {
        self.ribbon = ribbon;
        self
    }

    /// How an entry is painted: whether with the place's paints, and whether with a press's accent
    /// on its icon alone. `shown` is whether it is (or, folded, holds) the place shown.
    fn look(&self, entry: &RailEntry, shown: bool) -> (bool, bool) {
        let on = entry.pressed == Some(true);
        if self.ribbon {
            (on, false)
        } else {
            (entry.pressed.is_none() && shown, on)
        }
    }

    /// The rail takes drops, after sokkel-ui's `RailDrops`: while a [`DragData`](crate::DragData)
    /// is carried (egui's drag payload, `egui::DragAndDrop::set_payload`) whose kind an entry
    /// [`takes`](RailEntry::takes), the rail shows its places rather than its body, the entry's
    /// row is ringed while the thing is over it, and the thing let go there lands in `dropped`.
    /// A rail without it takes no drops.
    /// Lets the reader put a group's entries in another order, in the groups made with
    /// [`RailGroup::reorder`]: a move lands in `moved`, for the app to apply.
    pub fn reorders(mut self, moved: &'a mut Option<RailReorder>) -> Self {
        self.reorders = Some(moved);
        self
    }

    pub fn drops(mut self, dropped: &'a mut Option<RailDrop>) -> Self {
        self.drops = Some(dropped);
        self
    }

    /// The app's own content in place of the groups, as the web's `body`: a row at the top ("All
    /// places") shows the groups in its place, and a place chosen there brings the body back.
    /// Collapsed, the rail draws the groups' icons, a body having no icon form.
    pub fn body(mut self, body: RailBody<'a>) -> Self {
        self.body = Some(body);
        self
    }

    /// The reader narrows the rail to its icons and widens it again: a button at the head's end
    /// collapses it, and collapsed, its mark expands it, showing the open-panel icon under the
    /// pointer. `collapsed` holds the state; give the shell the same (`Shell::collapsed`).
    pub fn collapsible(mut self, collapsed: &'a mut bool) -> Self {
        self.collapsed = *collapsed;
        self.toggle = Some(collapsed);
        self
    }

    /// What collapses the expanded rail: the control at the head's end (the default), or the
    /// mark's tile, as the web's `collapseWith="mark"`.
    /// The parent whose flyout stands open at the start in a collapsed rail, as the web's
    /// `defaultFlyout`.
    pub fn default_flyout(mut self, parent: impl Into<String>) -> Self {
        self.default_flyout = Some(parent.into());
        self
    }

    pub fn collapse_with(mut self, with: RailCollapse) -> Self {
        self.collapse_with = with;
        self
    }

    pub fn words(mut self, words: RailWords) -> Self {
        self.words = words;
        self
    }

    /// The app's mark on the tile at the rail's head, as SVG drawn in `currentColor`, the way the
    /// web takes a mark; without one the tile shows the name's initial.
    pub fn mark(mut self, svg: &'static str) -> Self {
        self.mark = Some(svg);
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// The rail's width: 240 open, 57 collapsed (3.5rem and its edge).
    pub fn width(collapsed: bool) -> f32 {
        if collapsed { 57.0 } else { 240.0 }
    }

    /// The rail's width as drawn: collapsed, 57; open, the width the reader dragged its edge to
    /// (200 to 360), else 240, as the web's rail holds its own size from `defaultSize`.
    pub fn width_in(ctx: &egui::Context, collapsed: bool) -> f32 {
        let strip = ctx.data(|d| d.get_temp::<f32>(rail_strip_id())).unwrap_or(0.0);
        if strip > 0.0 {
            return strip;
        }
        if collapsed {
            return Self::width(true);
        }
        ctx.data_mut(|d| d.get_persisted::<f32>(rail_width_id()))
            .map_or(Self::width(false), |width| width.clamp(RAIL_MIN, RAIL_MAX))
    }

    /// The rail as a strip, as the web's `variant="strip"`: 72 wide, the mark's tile at the top,
    /// each entry a 36 tile over its short label, a parent opening its entries in a flyout. It
    /// neither collapses nor resizes, and the shell lays it out 72 wide.
    pub fn strip(mut self, strip: bool) -> Self {
        self.strip = strip;
        self
    }

    /// Whether a strip draws each entry's short label (the default). Without, as the web's
    /// `labels={false}`, it is the collapsed rail's size for an icon strip beside a sidebar of the
    /// app's own: 57 wide, its tile 32, each entry an icon named in a tooltip, a parent's flyout and
    /// the groups' rules as the collapsed rail draws them, and its foot's items stacked at the
    /// bottom, 4 apart.
    pub fn labels(mut self, labels: bool) -> Self {
        self.labels = labels;
        self
    }

    /// What a strip stacks at its foot, centered, 12 apart, from the bottom up: such as a button
    /// that makes something new and the account. The nav rail's foot is the shell's own cell.
    pub fn foot(mut self, foot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.foot = Some(Box::new(foot));
        self
    }

    /// Whether the end edge resizes the rail, and, collapsed, pulled outward expands it (the
    /// default); false keeps it fixed, as the web's `resizable={false}`.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The edge along the rail's end, as the web's `ResizeHandle`: 8 wide, a 2 wide `primary` line
    /// while hovered, focused or dragged. Expanded, it drags the width between 200 and 360, the
    /// arrows move it 16 a press, Home and End go to the ends, and Enter or a double press puts back
    /// 240; collapsed, pulled outward or pressed with Enter, Space or ArrowRight, it expands the rail.
    fn edge(&mut self, ui: &mut Ui, t: &crate::Tokens, id: egui::Id, rect: Rect, narrow: bool) {
        let handle = Rect::from_center_size(pos2(rect.right(), rect.center().y), vec2(8.0, rect.height()));
        let response = ui.interact(handle, id.with("edge"), Sense::click_and_drag());
        let width = rect.width();
        let word = &self.words.resize;
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, word);
            info.value = Some(f64::from(width));
            info
        });
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
        }
        if narrow {
            let pulled = response.dragged()
                && response
                    .interact_pointer_pos()
                    .is_some_and(|at| at.x > rect.right() + 24.0);
            let pressed = response.has_focus()
                && ui.input(|i| {
                    i.key_pressed(egui::Key::Enter)
                        || i.key_pressed(egui::Key::Space)
                        || i.key_pressed(egui::Key::ArrowRight)
                });
            if (pulled || pressed)
                && let Some(toggle) = self.toggle.as_deref_mut()
            {
                *toggle = false;
            }
        } else {
            let mut next: Option<Option<f32>> = None;
            if response.dragged()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                next = Some(Some((pointer.x - rect.left()).clamp(RAIL_MIN, RAIL_MAX).round()));
            }
            if response.double_clicked() {
                next = Some(None);
            }
            if response.has_focus() {
                ui.input_mut(|i| {
                    if i.key_pressed(egui::Key::ArrowRight) {
                        next = Some(Some((width + 16.0).clamp(RAIL_MIN, RAIL_MAX)));
                    } else if i.key_pressed(egui::Key::ArrowLeft) {
                        next = Some(Some((width - 16.0).clamp(RAIL_MIN, RAIL_MAX)));
                    } else if super::take_key(i, egui::Key::Home) {
                        next = Some(Some(RAIL_MIN));
                    } else if super::take_key(i, egui::Key::End) {
                        next = Some(Some(RAIL_MAX));
                    } else if i.key_pressed(egui::Key::Enter) {
                        next = Some(None);
                    }
                });
            }
            if let Some(next) = next {
                ui.ctx().data_mut(|d| match next {
                    Some(width) => d.insert_persisted(rail_width_id(), width),
                    None => d.remove::<f32>(rail_width_id()),
                });
                ui.ctx().request_repaint();
            }
        }
        if response.hovered() || response.dragged() || response.has_focus() {
            ui.painter().rect_filled(
                Rect::from_center_size(pos2(rect.right() - 1.0, rect.center().y), vec2(2.0, rect.height())),
                0.0,
                t.color("primary"),
            );
        }
    }
}

/// From this window width the side panel is a column; below it, a sheet over the frame
/// (`breakpoint-lg`).
const PANEL_COLUMN_FROM: f32 = 1024.0;
/// The narrowest and the widest the side panel's edge drags it, as the web's `minSize` and `maxSize`.
const PANEL_MIN: f32 = 280.0;
const PANEL_MAX: f32 = 640.0;

fn panel_size_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-panel-size")
}

/// The narrowest and the widest a reader can drag the rail, as the web's `minSize` and `maxSize`.
const RAIL_MIN: f32 = 200.0;
const RAIL_MAX: f32 = 360.0;

/// The width of the strip drawn last (72, or 57 without labels; 0 for a rail that is not one), for
/// the shell to lay it out that wide.
fn rail_strip_id() -> egui::Id {
    egui::Id::unique("sokkel-rail-strip")
}

fn rail_strip_foot_id() -> egui::Id {
    egui::Id::unique("sokkel-rail-strip-foot")
}

/// Whether a part is drawn in a strip's foot, and whether that strip has labels, after sokkel-ui's
/// `RailStripFoot`: the account takes its compact face there.
pub(crate) fn strip_foot(ctx: &egui::Context) -> Option<bool> {
    ctx.data(|d| d.get_temp::<bool>(rail_strip_foot_id()))
}

/// Draws a strip's foot with `strip_foot` answering `labels` while it does.
fn draw_strip_foot(ui: &mut Ui, labels: bool, foot: impl FnOnce(&mut Ui)) {
    ui.ctx().data_mut(|d| d.insert_temp(rail_strip_foot_id(), labels));
    foot(ui);
    ui.ctx().data_mut(|d| d.remove::<bool>(rail_strip_foot_id()));
}

/// Where the width the reader dragged the rail to is kept, for the shell to lay it out by.
fn rail_width_id() -> egui::Id {
    egui::Id::unique("sokkel-rail-width")
}

impl Rail<'_> {
    /// Narrows or widens the rail from its mark or its head's control: the app's own flag, or,
    /// narrowed by the shell's rail mode, the reader's widening, the frame laid out again with it.
    fn set_collapsed(&mut self, ctx: &egui::Context, forced: bool, collapsed: bool) {
        if forced {
            set_rail_ask(
                ctx,
                RailAsk {
                    narrowed: true,
                    widened: !collapsed,
                },
            );
            ctx.request_discard("the rail was widened or narrowed");
        } else if let Some(toggle) = self.toggle.as_deref_mut() {
            *toggle = collapsed;
        }
    }

    /// While the shell asks for its places, for the phone's tab bar: takes the tab pressed there,
    /// a place it shows or a press it hands to the app, and hands up its first places.
    fn hand_places(&mut self, ctx: &egui::Context) {
        let mut handed = places(ctx);
        if !handed.asked {
            return;
        }
        if let Some(chosen) = handed.chosen.take() {
            let entry = self.groups.iter().flat_map(|g| &g.entries).find(|e| e.id == chosen);
            match entry {
                Some(entry) if entry.pressed.is_some() => {
                    if let Some(pressed) = self.presses.as_deref_mut() {
                        *pressed = Some(entry.id.clone());
                    }
                }
                Some(entry) => *self.active = entry.id.clone(),
                None => {}
            }
        }
        handed.tabs = place_tabs(self.groups, self.active, handed.count);
        handed.unread = self.words.unread.clone();
        ctx.data_mut(|d| d.insert_temp(places_id(), handed));
    }

    /// A collapsed parent's entries in a small flyout beside its icon, as the web's `Flyout`: a
    /// popover at least 176 wide, 12 past the icon and level with its top, padded 4, the parent's
    /// label over its entries in the rail's row look. True once it closes: an entry chosen,
    /// Escape, or a press outside it.
    fn flyout(
        &mut self,
        ui: &mut Ui,
        t: &crate::Tokens,
        id: egui::Id,
        parent: &RailEntry,
        trigger: Rect,
        beside: f32,
    ) -> bool {
        let mut close = false;
        let row = if is_phone(ui.ctx()) {
            t.length("spacing-finger")
        } else {
            t.density("row")
        };
        let area = egui::Area::new(id.with(("flyout", &parent.id)))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(trigger.right() + beside, trigger.top()))
            .show(ui.ctx(), |ui| {
                crate::widgets::menu::popover_frame(t).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    // as wide as its longest label asks, 176 at least
                    let widest = parent
                        .entries
                        .iter()
                        .map(|child| galley(ui, TextRole::Body, &child.label, f32::INFINITY).size().x + 52.0)
                        .fold(176.0 - 8.0, f32::max);
                    ui.set_width(widest);
                    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                        node.set_role(egui::accesskit::Role::Dialog);
                        node.set_label(parent.label.clone());
                    });
                    // the parent's label as a group label, 10 in, 4 over and 2 under
                    let label = super::group_label_galley(ui, &parent.label, widest - 20.0);
                    let (head, _) =
                        ui.allocate_exact_size(vec2(widest, 4.0 + t.text("xs").line_height + 2.0), Sense::hover());
                    ui.painter()
                        .galley(pos2(head.left() + 10.0, head.top() + 4.0), label, t.color("faint"));
                    for child in &parent.entries {
                        let (bounds, hit) = ui.allocate_exact_size(vec2(widest, row), Sense::click());
                        let (active, pressed) = self.look(child, *self.active == child.id);
                        let said = said(child, *self.active == child.id);
                        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, said, &child.label));
                        // with the wash alone, every corner `radius-md` and no bar
                        let wash = self.active_style == RailActiveStyle::Wash;
                        let (sm, md) = (t.radius("sm").nw, t.radius("md").nw);
                        let corners = if wash {
                            t.radius("md")
                        } else {
                            CornerRadius {
                                nw: sm,
                                sw: sm,
                                ne: md,
                                se: md,
                            }
                        };
                        let painter = ui.painter();
                        if active {
                            painter.rect_filled(bounds, corners, t.color("sidebar-accent"));
                        }
                        if active && !wash {
                            painter.rect_filled(
                                Rect::from_min_size(bounds.min, vec2(2.0, bounds.height())),
                                CornerRadius {
                                    nw: 2,
                                    sw: 2,
                                    ne: 0,
                                    se: 0,
                                },
                                t.color("sidebar-primary"),
                            );
                        } else if !active && hit.hovered() {
                            painter.rect_filled(bounds, corners, t.color("hover"));
                        }
                        super::focus_ring(painter, t, bounds, t.radius("md"), &hit);
                        let ink = if active {
                            t.color("sidebar-accent-foreground")
                        } else if hit.hovered() || pressed {
                            t.color("foreground")
                        } else {
                            t.color("muted-foreground")
                        };
                        let mark_ink = if pressed { t.color("sidebar-primary") } else { ink };
                        let line = bounds.center().y;
                        match &child.dot {
                            Some(token) => {
                                painter.circle_filled(pos2(bounds.left() + 12.0 + 8.0, line), 5.0, t.color(token));
                            }
                            None if child.marked => icons::paint(
                                painter,
                                pos2(bounds.left() + 12.0 + 8.0, line),
                                child.icon,
                                16.0,
                                mark_ink,
                            ),
                            None => {}
                        }
                        // without a mark the words stand at the row's start
                        let words_x = if child.marked || child.dot.is_some() {
                            40.0
                        } else {
                            12.0
                        };
                        let role = if active || pressed {
                            TextRole::Action
                        } else {
                            TextRole::Body
                        };
                        let words = galley(ui, role, &child.label, widest - words_x - 12.0);
                        ui.painter()
                            .galley(pos2(bounds.left() + words_x, line - words.size().y / 2.0), words, ink);
                        if child.count.is_some_and(|count| count > 0) || child.unread {
                            let center = pos2(bounds.right() - 12.0 - 4.0, line);
                            if let Some(count) = child.count.filter(|count| *count > 0) {
                                let rich = TextRole::Badge
                                    .rich(t, count.to_string())
                                    .variation("wght", t.weight(crate::Weight::Semibold));
                                let figure = WidgetText::from(rich).into_galley(
                                    ui,
                                    Some(TextWrapMode::Extend),
                                    f32::INFINITY,
                                    TextRole::Badge.font(t),
                                );
                                let at = pos2(bounds.right() - 12.0 - figure.size().x, line - figure.size().y / 2.0);
                                ui.painter().galley(at, figure, t.color("foreground"));
                            } else {
                                unread_dot(
                                    ui,
                                    ui.painter(),
                                    t,
                                    hit.id.with("unread"),
                                    center,
                                    false,
                                    &self.words.unread,
                                );
                            }
                        }
                        if hit.clicked() {
                            if child.pressed.is_some() {
                                if let Some(pressed) = self.presses.as_deref_mut() {
                                    *pressed = Some(child.id.clone());
                                }
                            } else {
                                *self.active = child.id.clone();
                            }
                            close = true;
                        }
                    }
                });
            });
        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let outside = ui.input(|i| i.pointer.any_pressed())
            && ui
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|at| !area.response.rect.contains(at) && !trigger.contains(at));
        close || escape || outside
    }
}

impl Rail<'_> {
    /// The strip: the mark's 36 tile in the head, then each group's entries as tiles over their
    /// labels, 12 apart, a 32 rule between groups, as the web's `Strip`.
    fn show_strip(mut self, ui: &mut Ui, t: &crate::Tokens, lights: Option<f32>) -> Response {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, t.color("sidebar"));
        painter.vline(
            rect.right() - 0.5,
            rect.top()..=rect.bottom(),
            Stroke::new(1.0, t.color("border-strong")),
        );
        // the head as tall as the top bar, the mark's tile centered in it; under the window's
        // buttons, the head stays empty and the tile stands 4 under it
        let head = Rect::from_min_size(rect.min, vec2(rect.width(), t.length("spacing-shell-top")));
        let mut y = head.bottom();
        let tile_center = if lights.is_some() {
            y += 4.0 + 36.0 + 4.0;
            pos2(head.center().x, head.bottom() + 4.0 + 18.0)
        } else {
            head.center()
        };
        let mark = Rect::from_center_size(tile_center, vec2(36.0, 36.0));
        painter.rect_filled(mark, t.radius("md"), t.color("primary"));
        paint_mark(ui, &painter, t, mark, self.mark, &self.name, 20.0);
        // the workspace's tile goes home
        if self.home.is_some() {
            let hit = ui.interact(mark, response.id.with("home"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &self.name));
            super::focus_ring(&painter, t, mark, t.radius("md"), &hit);
            if hit.clicked()
                && let Some(home) = self.home.as_deref_mut()
            {
                *home = true;
            }
        }
        // the entries' column: 4 in across, 8 down
        let column = rect.shrink2(vec2(4.0, 0.0));
        y += 8.0;
        let flyout_id = response.id.with("flyout");
        let started_id = response.id.with("flyout-started");
        if !ui.data(|d| d.get_temp::<bool>(started_id).unwrap_or(false)) {
            ui.data_mut(|d| d.insert_temp(started_id, true));
            if let Some(parent) = &self.default_flyout {
                ui.data_mut(|d| d.insert_temp(flyout_id, parent.clone()));
            }
        }
        let mut flyout: Option<String> = ui.data(|d| d.get_temp(flyout_id));
        let mut flyout_at: Option<(&RailEntry, Rect)> = None;
        let small = t.text("2xs");
        // the entries scroll under the head while they are taller than the strip, the foot's
        // items staying under them
        let places_top = y - 8.0;
        let foot_top_id = response.id.with("foot-top");
        let places_floor = if self.foot.is_some() {
            ui.data(|d| d.get_temp::<f32>(foot_top_id)).unwrap_or(rect.bottom()) - 8.0
        } else {
            rect.bottom()
        };
        let places_area = Rect::from_min_max(
            pos2(rect.left(), places_top),
            pos2(rect.right(), places_floor.max(places_top)),
        );
        let mut places_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(response.id.with("places-list"))
                .max_rect(places_area)
                .layout(Layout::top_down(Align::Min)),
        );
        places_ui.set_clip_rect(places_area.intersect(ui.clip_rect()));
        let places = egui::ScrollArea::vertical()
            .id_salt(response.id.with("places-scroll"))
            .auto_shrink([false, false])
            .show(&mut places_ui, |ui| {
                let painter = ui.painter().clone();
                let origin = ui.cursor().top();
                let mut y = origin + 8.0;
                for (index, group) in self.groups.iter().enumerate() {
                    if index > 0 {
                        // a 32 rule between groups, 12 from the entries either side
                        painter.hline(
                            rect.center().x - 16.0..=rect.center().x + 16.0,
                            y + 0.5,
                            Stroke::new(1.0, t.color("border-strong")),
                        );
                        y += 1.0 + 12.0;
                    }
                    for entry in &group.entries {
                        let holds = entry.entries.iter().any(|child| child.id == *self.active);
                        // a press that is on wears the accent on its icon alone, never the place's wash
                        let (active, pressed) = self.look(entry, *self.active == entry.id || holds);
                        let said = said(entry, *self.active == entry.id || holds);
                        let parent = !entry.entries.is_empty();
                        let bounds = Rect::from_min_size(
                            pos2(column.left(), y),
                            vec2(column.width(), 36.0 + 2.0 + small.line_height),
                        );
                        let hit = ui.interact(bounds, response.id.with(&entry.id), Sense::click());
                        super::tour_target(ui.ctx(), &format!("rail:{}", entry.id), bounds);
                        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, said, &entry.label));
                        super::focus_ring(&painter, t, bounds, t.radius("md"), &hit);
                        let open = parent && flyout.as_deref() == Some(entry.id.as_str());
                        if open {
                            flyout_at = Some((entry, bounds));
                        }
                        let tile =
                            Rect::from_center_size(pos2(bounds.center().x, bounds.top() + 18.0), vec2(36.0, 36.0));
                        if active {
                            painter.rect_filled(tile, t.radius("md"), t.color("sidebar-accent"));
                        } else if hit.hovered() || open {
                            painter.rect_filled(tile, t.radius("md"), t.color("hover"));
                        }
                        let ink = if active {
                            t.color("sidebar-accent-foreground")
                        } else if pressed {
                            t.color("sidebar-primary")
                        } else if hit.hovered() {
                            t.color("foreground")
                        } else {
                            t.color("muted-foreground")
                        };
                        match &entry.dot {
                            Some(token) => {
                                painter.circle_filled(tile.center(), 5.0, t.color(token));
                            }
                            None if entry.marked => icons::paint(&painter, tile.center(), entry.icon, 20.0, ink),
                            None => paint_initial(ui, &painter, t, tile.center(), &entry.label, ink),
                        }
                        // a count at the tile's corner, or else the unread dot
                        if let Some(count) = entry.count.filter(|count| *count > 0) {
                            corner_count(ui, &painter, t, tile, count);
                        } else if entry.unread {
                            let center = pos2(tile.right() - 2.0 - 4.0, tile.top() + 2.0 + 4.0);
                            unread_dot(ui, &painter, t, hit.id.with("unread"), center, true, &self.words.unread);
                        }
                        // the short label under the tile, medium and in the foreground while active
                        let rich = egui::RichText::new(&entry.label)
                            .size(small.size)
                            .line_height(Some(small.line_height))
                            .variation(
                                "wght",
                                if active || pressed {
                                    t.weight(crate::Weight::Medium)
                                } else {
                                    400.0
                                },
                            );
                        let label = WidgetText::from(rich).into_galley(
                            ui,
                            Some(TextWrapMode::Truncate),
                            bounds.width() - 4.0,
                            TextRole::Badge.font(t),
                        );
                        let label_ink = if active || pressed || hit.hovered() {
                            t.color("foreground")
                        } else {
                            t.color("muted-foreground")
                        };
                        painter.galley(
                            pos2(bounds.center().x - label.size().x / 2.0, tile.bottom() + 2.0),
                            label,
                            label_ink,
                        );
                        if hit.clicked() {
                            if parent {
                                flyout = (!open).then(|| entry.id.clone());
                                flyout_at = (!open).then_some((entry, bounds));
                            } else if entry.pressed.is_some() {
                                if let Some(pressed) = self.presses.as_deref_mut() {
                                    *pressed = Some(entry.id.clone());
                                }
                            } else {
                                *self.active = entry.id.clone();
                            }
                        }
                        y = bounds.bottom() + 12.0;
                    }
                }
                ui.set_width(rect.width());
                ui.allocate_space(vec2(0.0, (y - origin).max(0.0)));
                y
            });
        let y = places.inner.min(places.inner_rect.bottom());
        // the foot's items stacked at the bottom, 12 apart, 12 over the edge and 8 under the entries
        if let Some(foot) = self.foot.take() {
            let room = Rect::from_min_max(pos2(column.left(), y), pos2(column.right(), rect.bottom() - 12.0));
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(Layout::bottom_up(Align::Center)),
            );
            child.spacing_mut().item_spacing.y = 12.0;
            draw_strip_foot(&mut child, true, foot);
            // where its items start, so the entries above scroll short of them
            let top = child.min_rect().top();
            if ui.data(|d| d.get_temp::<f32>(foot_top_id)) != Some(top) {
                ui.data_mut(|d| d.insert_temp(foot_top_id, top));
                ui.ctx().request_discard("the strip's foot moved");
            }
        }
        // a parent's flyout, 8 beside the strip's entry
        if let Some((parent, trigger)) = flyout_at {
            if self.flyout(ui, t, response.id, parent, trigger, 8.0) {
                flyout = None;
            }
        } else {
            flyout = None;
        }
        ui.data_mut(|d| match &flyout {
            Some(open) => {
                d.insert_temp(flyout_id, open.clone());
            }
            None => d.remove::<String>(flyout_id),
        });
        response
    }
}

/// A count over an icon's corner: a round critical badge 16 tall at 600, ringed 2 in the rail's
/// ground, 4 over the tile and 6 past its end; 99+ above 99.
fn corner_count(ui: &Ui, painter: &egui::Painter, t: &crate::Tokens, tile: Rect, count: u32) {
    let spec = t.text("2xs");
    let words = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let rich = egui::RichText::new(words)
        .size(spec.size)
        .line_height(Some(spec.line_height))
        .variation("wght", t.weight(crate::Weight::Semibold));
    let figure =
        WidgetText::from(rich).into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Badge.font(t));
    let width = (figure.size().x + 8.0).max(16.0);
    let badge = Rect::from_min_size(pos2(tile.right() + 6.0 - width, tile.top() - 4.0), vec2(width, 16.0));
    painter.rect_filled(badge.expand(2.0), CornerRadius::same(10), t.color("sidebar"));
    painter.rect_filled(badge, CornerRadius::same(8), t.color("critical"));
    painter.galley(
        badge.center() - figure.size() / 2.0,
        figure,
        t.color("critical-foreground"),
    );
}

impl Widget for Rail<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        // the window's own buttons, where the frame stands under a hidden title bar
        let lights = desktop_lights(ui.ctx());
        // in the shell's drawer: expanded, without its edge, its head's control closing the drawer
        let in_drawer = drawer(ui.ctx()).drawing;
        self.hand_places(ui.ctx());
        // narrowed by the shell's rail mode, until the reader widens it by its mark
        let ask = rail_ask(ui.ctx());
        let forced = ask.narrowed && !in_drawer && !self.strip;
        if forced {
            self.collapsed = !ask.widened;
        }
        // a strip, outside the drawer, draws on its own; the shell is told so it lays it out 72 wide
        let strip = self.strip && !in_drawer;
        let width = match (strip, self.labels) {
            (false, _) => 0.0,
            (true, true) => 72.0,
            (true, false) => Self::width(true),
        };
        let was = ui.ctx().data(|d| d.get_temp::<f32>(rail_strip_id())).unwrap_or(0.0);
        if was != width {
            ui.ctx().data_mut(|d| d.insert_temp(rail_strip_id(), width));
            ui.ctx().request_repaint();
        }
        if strip && self.labels {
            return self.show_strip(ui, &t, lights);
        }
        // a strip without labels is the collapsed rail, neither collapsing nor resizing, with a foot
        let bare = strip;
        if bare {
            self.collapsed = true;
            self.toggle = None;
            self.resizable = false;
        }
        let narrow = self.collapsed && !in_drawer;
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::hover());
        // the unfolded parents held from outside stand as given
        if let Some(expanded) = self.expanded.as_deref() {
            for parent in self
                .groups
                .iter()
                .flat_map(|g| &g.entries)
                .filter(|e| !e.entries.is_empty())
            {
                let open = expanded.contains(&parent.id);
                ui.data_mut(|d| d.insert_temp(response.id.with(("open", &parent.id)), open));
            }
        }
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, t.color("sidebar"));
        if !in_drawer {
            // collapsed under the window's buttons, the edge is left undrawn through the head, so
            // the strip under the buttons reads as one title bar
            let top = if narrow && lights.is_some() {
                rect.top() + t.length("spacing-shell-top")
            } else {
                rect.top()
            };
            painter.vline(
                rect.right() - 0.5,
                top..=rect.bottom(),
                Stroke::new(1.0, t.color("border-strong")),
            );
        }

        // the head: the app's mark, and its name when open
        let head = Rect::from_min_size(rect.min, vec2(rect.width(), t.length("spacing-shell-top")));
        // a 32 tile, 12 in from the edge, as sokkel-ui's `size-8` mark in its `px-3` head; after the
        // window's buttons where they stand in the head
        let start = match lights {
            Some(room) if !narrow && !in_drawer => room,
            _ => 12.0,
        };
        let mark = Rect::from_center_size(pos2(head.left() + start + 16.0, head.center().y), vec2(32.0, 32.0));
        // collapsed under the window's buttons, the head stays empty and the mark stands just below it
        let under = narrow && lights.is_some();
        let mark = if under {
            Rect::from_center_size(pos2(head.center().x, head.bottom() + 4.0 + 16.0), mark.size())
        } else if narrow {
            Rect::from_center_size(head.center(), mark.size())
        } else {
            mark
        };
        // the mark collapses the expanded rail too, given collapse_with Mark and a mark of its own;
        // in the drawer the head keeps its control
        let togglable = self.toggle.is_some() || forced;
        let mark_toggles = self.collapse_with == RailCollapse::Mark && self.mark.is_some() && !in_drawer && togglable;
        // collapsed and collapsible, the mark is the button that widens the rail again; expanded,
        // with mark_toggles, the one that narrows it
        let toggle_hit = ((narrow && togglable) || (!narrow && mark_toggles)).then(|| {
            let hit = ui.interact(mark, response.id.with("expand"), Sense::click());
            let word = if narrow {
                &self.words.expand
            } else {
                &self.words.collapse
            };
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
            hit
        });
        painter.rect_filled(mark, t.radius("md"), t.color("primary"));
        if let Some(hit) = &toggle_hit {
            super::focus_ring(&painter, &t, mark, t.radius("md"), hit);
        }
        if let Some(hit) = toggle_hit.as_ref().filter(|hit| hit.hovered()) {
            icons::paint(
                &painter,
                mark.center(),
                if narrow {
                    Icon::PanelLeftOpen
                } else {
                    Icon::PanelLeftClose
                },
                16.0,
                t.color("primary-foreground"),
            );
            if hit.clicked() {
                self.set_collapsed(ui.ctx(), forced, !narrow);
            }
        } else {
            paint_mark(ui, &painter, &t, mark, self.mark, &self.name, 16.0);
        }
        // a strip without labels: its tile goes home
        if narrow && bare && toggle_hit.is_none() && self.home.is_some() {
            let hit = ui.interact(mark, response.id.with("home"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &self.name));
            super::focus_ring(&painter, &t, mark, t.radius("md"), &hit);
            if hit.clicked()
                && let Some(home) = self.home.as_deref_mut()
            {
                *home = true;
            }
        }
        // open and collapsible, a button at the head's end narrows the rail (in the drawer, the
        // drawer's close stands there instead; with mark_toggles, none does)
        let collapse = (!narrow && !in_drawer && togglable && !mark_toggles)
            .then(|| Rect::from_center_size(pos2(head.right() - 12.0 - 16.0, head.center().y), vec2(32.0, 32.0)));
        if let Some(button) = collapse {
            let hit = ui.interact(button, response.id.with("collapse"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.collapse));
            frame_control(&painter, &t, button, &hit, Icon::PanelLeftClose);
            if hit.clicked() {
                self.set_collapsed(ui.ctx(), forced, true);
            }
        }
        if !narrow {
            // the name at the title size, semibold and tight, as `text-title font-semibold tracking-tight`
            let spec = t.text("detail-title");
            let rich = egui::RichText::new(&self.name)
                .size(spec.size)
                .line_height(Some(spec.line_height))
                .variation("wght", t.weight(crate::Weight::Semibold))
                .extra_letter_spacing(-0.025 * spec.size);
            let name = egui::WidgetText::from(rich).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (collapse.map_or(head.right() - 12.0, |b| b.left() - 8.0) - mark.right() - 8.0).max(1.0),
                TextRole::DetailTitle.font(&t),
            );
            let name_rect = Rect::from_min_size(
                pos2(mark.right() + 8.0, head.center().y - name.size().y / 2.0),
                name.size(),
            );
            painter.galley(name_rect.min, name, t.color("sidebar-foreground"));
            // the mark and the name a link home; the name alone where the mark collapses the rail
            if self.home.is_some() {
                let link = if mark_toggles { name_rect } else { mark.union(name_rect) };
                let hit = ui.interact(link, response.id.with("home"), Sense::click());
                hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &self.name));
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                super::focus_ring(&painter, &t, link.expand(2.0), t.radius("md"), &hit);
                if hit.clicked()
                    && let Some(home) = self.home.as_deref_mut()
                {
                    *home = true;
                }
            }
        }

        if in_drawer {
            // the head's end: the control that closes the drawer, 32 square
            let close = Rect::from_center_size(pos2(head.right() - 12.0 - 16.0, head.center().y), vec2(32.0, 32.0));
            let hit = ui.interact(close, response.id.with("close"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ShellWords::default().close));
            frame_control(&painter, &t, close, &hit, Icon::X);
            if hit.clicked() {
                set_drawer(ui.ctx(), |d| d.open = false);
            }
        }
        // a finger tall on a phone
        let row = if is_phone(ui.ctx()) {
            t.length("spacing-finger")
        } else {
            t.density("row")
        };
        // the body in place of the groups while it shows
        let view_id = response.id.with("view");
        let above = self.body.as_ref().is_some_and(|b| b.places_above);
        // a thing an entry takes, carried: the rail shows its places to drop it on
        let carried = self
            .drops
            .as_ref()
            .and_then(|_| egui::DragAndDrop::payload::<crate::DragData>(ui.ctx()))
            .filter(|data| {
                self.groups
                    .iter()
                    .flat_map(|g| &g.entries)
                    .any(|e| e.takes.contains(&data.kind))
            });
        let showing_body = !narrow
            && !above
            && carried.is_none()
            && self.body.is_some()
            && ui.data(|d| d.get_temp::<bool>(view_id)).unwrap_or(true);
        if showing_body && let Some(body) = self.body.take() {
            let mut y = head.bottom();
            let back = Rect::from_min_max(pos2(rect.left() + 8.0, y), pos2(rect.right() - 9.0, y + row));
            let hit = ui.interact(back, response.id.with("places"), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.places));
            if hit.hovered() {
                painter.rect_filled(back, t.radius("md"), t.color("hover"));
            }
            super::focus_ring(&painter, &t, back, t.radius("md"), &hit);
            let ink = if hit.hovered() {
                t.color("foreground")
            } else {
                t.color("muted-foreground")
            };
            icons::paint(
                &painter,
                pos2(back.left() + 12.0 + 8.0, back.center().y),
                Icon::ChevronLeft,
                16.0,
                ink,
            );
            let label = galley(ui, TextRole::Body, &self.words.places, back.width() - 52.0);
            painter.galley(
                pos2(back.left() + 40.0, back.center().y - label.size().y / 2.0),
                label,
                ink,
            );
            if hit.clicked() {
                ui.data_mut(|d| d.insert_temp(view_id, false));
            }
            y = back.bottom();
            draw_rail_body(ui, &t, rect, response.id, y, body);
            if self.resizable && !in_drawer {
                self.edge(ui, &t, response.id, rect, narrow);
            }
            return response;
        }
        // a first group without a title keeps 4 over its first entry, so the entry's focus is whole
        let untitled_top = if self.groups.first().is_some_and(|g| g.title.is_none()) {
            4.0
        } else {
            0.0
        };
        // collapsed under the window's buttons, the mark's own line (`py-1`) stands over the groups
        let y = head.bottom() + untitled_top + if under { 40.0 } else { 0.0 };
        // the collapsed parent whose flyout stands open, and where its icon is
        let flyout_id = response.id.with("flyout");
        // the first time it is drawn, the flyout the app names stands open
        let started_id = response.id.with("flyout-started");
        if !ui.data(|d| d.get_temp::<bool>(started_id).unwrap_or(false)) {
            ui.data_mut(|d| d.insert_temp(started_id, true));
            if let Some(parent) = &self.default_flyout {
                ui.data_mut(|d| d.insert_temp(flyout_id, parent.clone()));
            }
        }
        let mut flyout: Option<String> = if narrow {
            ui.data(|d| d.get_temp(flyout_id))
        } else {
            None
        };
        let mut flyout_at: Option<(&RailEntry, Rect)> = None;
        // an entry being moved: by a drag, held as its group and its place, or by the keys
        let drag_id = response.id.with("reorder-drag");
        let refocus_id = response.id.with("reorder-focus");
        let refocus: Option<String> = ui.data(|d| d.get_temp(refocus_id));
        let held: Option<(usize, usize)> = ui.data(|d| d.get_temp(drag_id));
        let mut moved: Option<(usize, usize, usize, String, usize)> = None;
        // the places scroll under the head while they are taller than the rail, as the web's
        // `overflow-y-auto` list: the head stays, and so does a strip's foot under them; over a body
        // they take at most half the rail, the body the rest
        let places_top = y - untitled_top;
        let foot_top_id = response.id.with("foot-top");
        let places_floor = if bare && self.foot.is_some() {
            ui.data(|d| d.get_temp::<f32>(foot_top_id)).unwrap_or(rect.bottom()) - 8.0
        } else {
            rect.bottom()
        };
        let both = above && self.body.is_some() && !narrow;
        let room = (places_floor - places_top).max(0.0);
        let places_area = Rect::from_min_max(pos2(rect.left(), places_top), pos2(rect.right(), places_top + room));
        let mut places_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(response.id.with("places-list"))
                .max_rect(places_area)
                .layout(Layout::top_down(Align::Min)),
        );
        places_ui.set_clip_rect(places_area.intersect(ui.clip_rect()));
        let places = egui::ScrollArea::vertical()
            .id_salt(response.id.with("places-scroll"))
            .auto_shrink([false, both])
            .max_height(if both { room / 2.0 } else { room })
            .show(&mut places_ui, |ui| {
                let painter = ui.painter().clone();
                let origin = ui.cursor().top();
                let mut y = origin + untitled_top;
                for (index, group) in self.groups.iter().enumerate() {
                    let sorting = self.reorders.is_some() && group.reorder;
                    let mut rows: Vec<(usize, Rect)> = Vec::new();
                    // the groups stand one under the other with no gap: the 4 after a group's last entry
                    // is its own gap, not one between groups
                    if index > 0 {
                        y -= 4.0;
                    }
                    if let Some(title) = &group.title {
                        // a title stands 16 under the entries before (`pt-4`), its line as tall as
                        // `text-xs` has it, then 6 (`pb-1.5`) and the group's 4 to its entries
                        let sentence = group.title_style == RailTitleStyle::Sentence && !narrow;
                        let title_line = if sentence {
                            TextRole::Label.line_height(&t)
                        } else {
                            t.text("xs").line_height
                        };
                        y += 16.0;
                        if sentence {
                            // as written at the label's size, 20 from the rail's start (the group's 8 and
                            // `px-3`), level with the entries' marks
                            let label = galley(ui, TextRole::Label, title, rect.width() - 40.0);
                            painter.galley(
                                pos2(rect.left() + 20.0, y + (title_line - label.size().y) / 2.0),
                                label,
                                t.color("muted-foreground"),
                            );
                        } else if narrow {
                            // the title's room kept, its rule centered in the title's line
                            painter.hline(
                                rect.left() + 16.0..=rect.right() - 16.0,
                                y + title_line / 2.0,
                                Stroke::new(1.0, t.color("border-strong")),
                            );
                        } else {
                            // the group label, laid where the rail puts it
                            let label = super::group_label_galley(ui, title, rect.width() - 32.0);
                            painter.galley(pos2(rect.left() + 16.0, y), label, t.color("faint"));
                        }
                        y += title_line + 10.0;
                    }
                    // a parent's entries follow it while it is open; collapsed, the parent stands for them
                    let mut drawn: Vec<(&RailEntry, Nested)> = Vec::new();
                    for entry in &group.entries {
                        if entry.entries.is_empty() {
                            drawn.push((entry, Nested::Plain));
                            continue;
                        }
                        let holds = entry.entries.iter().any(|child| child.id == *self.active);
                        let open_id = response.id.with(("open", &entry.id));
                        // a parent that is or holds the active entry starts unfolded, and one the active
                        // entry moves to or into later unfolds; the others stay as the reader left them
                        let reached = holds || *self.active == entry.id;
                        let seen_id = response.id.with(("seen", &entry.id));
                        let seen: Option<String> = ui.data(|d| d.get_temp(seen_id));
                        let moved_in = reached && seen.as_deref() != Some(self.active.as_str());
                        ui.data_mut(|d| d.insert_temp(seen_id, self.active.clone()));
                        if moved_in {
                            ui.data_mut(|d| d.insert_temp(open_id, true));
                        }
                        let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(reached);
                        if !narrow {
                            // the keys, as the web's `RailParent`: ArrowRight on the parent's row (or its
                            // chevron or fold button) unfolds it, ArrowLeft folds it, and from one of its
                            // entries folds it and gives its row the focus
                            let row_id = response.id.with(&entry.id);
                            let fold_id = response.id.with(("fold", &entry.id));
                            let more_id = response.id.with(("actions", &entry.id));
                            // the left and right arrows are the parent's, not egui's to move the focus by
                            let arrows = egui::EventFilter {
                                horizontal_arrows: true,
                                ..Default::default()
                            };
                            ui.memory_mut(|m| {
                                for id in [row_id, fold_id, more_id] {
                                    m.set_focus_lock_filter(id, arrows);
                                }
                                if open {
                                    for child in &entry.entries {
                                        m.set_focus_lock_filter(response.id.with(&child.id), arrows);
                                    }
                                }
                            });
                            let on_parent =
                                ui.memory(|m| m.has_focus(row_id) || m.has_focus(fold_id) || m.has_focus(more_id));
                            let on_child = open
                                && entry
                                    .entries
                                    .iter()
                                    .any(|child| ui.memory(|m| m.has_focus(response.id.with(&child.id))));
                            let fold_to = if on_parent && !open {
                                ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight))
                                    .then_some(true)
                            } else if (on_parent && open) || on_child {
                                ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft))
                                    .then_some(false)
                            } else {
                                None
                            };
                            if let Some(to) = fold_to {
                                open = to;
                                ui.data_mut(|d| d.insert_temp(open_id, to));
                                if on_child {
                                    ui.memory_mut(|m| m.request_focus(row_id));
                                }
                            }
                        }
                        drawn.push((entry, Nested::Parent { open, holds }));
                        if open && !narrow {
                            let marked = entry.marked || entry.dot.is_some();
                            drawn.extend(entry.entries.iter().map(|child| (child, Nested::Child { marked })));
                        }
                    }
                    for (entry, nested) in drawn {
                        // a described entry: 6 over and under its label's line and its description's lines,
                        // each as tall as its text role has it, wrapped beside the count as the web's
                        // `text-pretty` wraps them
                        let (label_line, help_line) = (TextRole::Body.line_height(&t), TextRole::Help.line_height(&t));
                        let described = !narrow && entry.description.is_some();
                        let parent = matches!(nested, Nested::Parent { .. });
                        let unfolded = matches!(nested, Nested::Parent { open: true, .. });
                        // a parent with an open icon draws no chevron; one that is no place of its own folds
                        // on a press anywhere on its row
                        let opens = parent && entry.open_icon.is_some();
                        let folds_by_row = parent && !entry.page && !narrow;
                        let marked = entry.marked || entry.dot.is_some();
                        // where the words start: after the mark, at the row's start without one, and under
                        // the parent's label as one of its entries
                        let words_x = match nested {
                            Nested::Child { marked: false } => 24.0,
                            Nested::Child { .. } => 40.0,
                            _ if marked => 40.0,
                            _ => 12.0,
                        };
                        // what waits at the row's end: a count or a dot, a parent's only with an open icon,
                        // which stands in its chevron's place
                        let shows_end = !parent || opens;
                        let count_room = entry.count.filter(|count| *count > 0).map_or(0.0, |count| {
                            let rich = TextRole::Badge
                                .rich(&t, count.to_string())
                                .variation("wght", t.weight(crate::Weight::Semibold));
                            WidgetText::from(rich)
                                .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Badge.font(&t))
                                .size()
                                .x
                                + 12.0
                        });
                        let words = entry.description.as_deref().filter(|_| described).map(|d| {
                            pretty_lines(ui, TextRole::Help, d, rect.width() - 17.0 - words_x - 12.0 - count_room)
                        });
                        let lines = words.as_ref().map_or(1, Vec::len) as f32;
                        let height = if described {
                            6.0 + label_line + help_line * lines + 6.0
                        } else {
                            row
                        };
                        let bounds = if narrow {
                            Rect::from_center_size(pos2(rect.center().x, y + row / 2.0), vec2(36.0, row))
                        } else {
                            Rect::from_min_max(pos2(rect.left() + 8.0, y), pos2(rect.right() - 9.0, y + height))
                        };
                        let line = if described {
                            bounds.top() + 6.0 + label_line / 2.0
                        } else {
                            bounds.center().y
                        };
                        // in a group the reader orders, a top-level row drags, and Alt with the arrows moves it
                        let place = (sorting && !matches!(nested, Nested::Child { .. }))
                            .then(|| group.entries.iter().position(|e| std::ptr::eq(e, entry)))
                            .flatten();
                        let sense = if place.is_some() {
                            Sense::click_and_drag()
                        } else {
                            Sense::click()
                        };
                        let hit = ui.interact(bounds, response.id.with(&entry.id), sense);
                        if let Some(place) = place {
                            rows.push((place, bounds));
                            if refocus.as_deref() == Some(entry.id.as_str()) {
                                hit.request_focus();
                                ui.data_mut(|d| d.remove::<String>(refocus_id));
                            }
                            if hit.drag_started() {
                                ui.data_mut(|d| d.insert_temp(drag_id, (index, place)));
                            }
                            if hit.has_focus() {
                                let step = ui.input_mut(|i| {
                                    if i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp) {
                                        Some(-1)
                                    } else if i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown) {
                                        Some(1)
                                    } else {
                                        None
                                    }
                                });
                                let count = group.entries.len() as i64;
                                if let Some(step) = step {
                                    let to = place as i64 + step;
                                    if (0..count).contains(&to) {
                                        moved =
                                            Some((index, place, to as usize, entry.label.clone(), group.entries.len()));
                                        ui.data_mut(|d| d.insert_temp(refocus_id, entry.id.clone()));
                                    }
                                }
                            }
                        }
                        // a tour's step can be about any entry, by `rail:<id>`
                        super::tour_target(ui.ctx(), &format!("rail:{}", entry.id), bounds);
                        // a parent is marked while one of its entries is shown and it is folded (or the
                        // rail collapsed), and set apart, unwashed, while it is open over it
                        let (holding, folded_over) = match nested {
                            Nested::Parent { open, holds } => {
                                (holds && open && !narrow && !self.ribbon, holds && (!open || narrow))
                            }
                            _ => (false, false),
                        };
                        // a press that is on wears the accent on its icon alone, never the place's wash
                        // and bar; in a ribbon it wears them, and no place does
                        let (active, pressed) = self.look(entry, *self.active == entry.id || folded_over);
                        let said = said(entry, *self.active == entry.id || folded_over);
                        // the ink the row's words and mark take, before the pointer
                        let row_ink = if active {
                            t.color("sidebar-accent-foreground")
                        } else if holding || pressed {
                            t.color("foreground")
                        } else {
                            t.color("muted-foreground")
                        };
                        let open_id = response.id.with(("open", &entry.id));
                        // the chevron at a parent's end folds and unfolds its entries, drawn over the row; a
                        // parent with an open icon and a page of its own folds by its icon instead, a button
                        // of its own over the icon's place
                        let mut chevron_drawn = None;
                        let mut fold_drawn = None;
                        let mut fold_focused = false;
                        if parent && !narrow && entry.page {
                            let button = if opens {
                                let top = if described {
                                    bounds.top() + 4.0
                                } else {
                                    bounds.center().y - 14.0
                                };
                                Rect::from_min_size(pos2(bounds.left() + 6.0, top), vec2(28.0, 28.0))
                            } else {
                                Rect::from_center_size(pos2(bounds.right() - 4.0 - 14.0, line), vec2(28.0, 28.0))
                            };
                            let fold = ui.interact(button, response.id.with(("fold", &entry.id)), Sense::click());
                            fold.widget_info(|| {
                                egui::WidgetInfo::selected(egui::Role::Button, true, unfolded, &entry.label)
                            });
                            ui.ctx()
                                .accesskit_node_builder(fold.id, |node| node.set_expanded(unfolded));
                            fold_focused = fold.has_focus();
                            if opens {
                                fold_drawn = Some((button, fold.clone()));
                            } else {
                                chevron_drawn = Some((button, unfolded, fold.hovered()));
                            }
                            super::focus_ring(&painter, &t, button, t.radius("md"), &fold);
                            if fold.clicked() {
                                ui.data_mut(|d| d.insert_temp(open_id, !unfolded));
                            }
                        }
                        if folds_by_row {
                            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &entry.label));
                            ui.ctx()
                                .accesskit_node_builder(hit.id, |node| node.set_expanded(unfolded));
                        } else {
                            hit.widget_info(|| {
                                egui::WidgetInfo::selected(egui::Role::Button, true, said, &entry.label)
                            });
                        }
                        // the entry's menu: its more button at the row's end, a Tab stop after the entry (and
                        // after its chevron or fold button), and the same items on a secondary click on the row
                        let menu = if narrow {
                            None
                        } else {
                            self.actions
                                .as_ref()
                                .and_then(|(actions, _)| actions(entry))
                                .filter(|items| items.iter().any(|item| !matches!(item, MenuItem::Separator)))
                        };
                        let more = menu.as_ref().map(|_| {
                            let side = t.density("control-xs");
                            // 4 from the row's end, 32 beside a chevron
                            let end = bounds.right() - if parent && !opens { 32.0 } else { 4.0 };
                            let top = if described {
                                bounds.top() + 8.0
                            } else {
                                bounds.center().y - side / 2.0
                            };
                            let button = Rect::from_min_size(pos2(end - side, top), vec2(side, side));
                            let trigger =
                                super::finger_hit(ui, button, response.id.with(("actions", &entry.id)), Sense::click());
                            let word = self.words.actions.replace("{item}", &entry.label);
                            trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &word));
                            (button, trigger)
                        });
                        // the menu shows its button while the row is pointed at, holds the focus or its menu
                        // is open: then the row's count or dot hides and its words fade out under it
                        let menu_open = more.as_ref().is_some_and(|(_, trigger)| {
                            egui::Popup::is_id_open(ui.ctx(), trigger.id.with("menu"))
                                || egui::Popup::is_id_open(ui.ctx(), hit.id.with("context-menu"))
                        });
                        let menu_shows = more.as_ref().is_some_and(|(_, trigger)| {
                            ui.rect_contains_pointer(bounds)
                                || hit.has_focus()
                                || fold_focused
                                || trigger.has_focus()
                                || menu_open
                        });
                        let flies = narrow && parent;
                        if flies && flyout.as_deref() == Some(entry.id.as_str()) {
                            flyout_at = Some((entry, bounds));
                        }
                        if hit.clicked() && flies {
                            // collapsed, a parent opens its entries in a flyout beside the rail
                            let open = flyout.as_deref() == Some(entry.id.as_str());
                            flyout = (!open).then(|| entry.id.clone());
                            flyout_at = (!open).then_some((entry, bounds));
                        } else if hit.clicked() && folds_by_row {
                            // a parent that is no place of its own folds and unfolds on a press on its row
                            ui.data_mut(|d| d.insert_temp(open_id, !unfolded));
                        } else if hit.clicked() && entry.pressed.is_some() {
                            // a press changes no route: its id goes to the app, which keeps the pressed state
                            if let Some(pressed) = self.presses.as_deref_mut() {
                                *pressed = Some(entry.id.clone());
                            }
                        } else if hit.clicked() {
                            *self.active = entry.id.clone();
                            // a place chosen in the drawer closes it, as a change of route does
                            set_drawer(ui.ctx(), |d| d.open = false);
                            // a place chosen while a body waits brings the body back
                            ui.data_mut(|d| d.insert_temp(view_id, true));
                        }
                        let hit = if narrow {
                            // to the rail's end, as sokkel-ui's Rail puts it
                            super::Tooltip::new(entry.label.clone())
                                .side(super::TooltipSide::Right)
                                .show(hit)
                        } else {
                            hit
                        };
                        // the start corners `radius-sm`, the end `radius-md`, in every state; with the wash
                        // alone every corner `radius-md`
                        let wash = self.active_style == RailActiveStyle::Wash;
                        let (sm, md) = (t.radius("sm").nw, t.radius("md").nw);
                        let row_corners = if wash {
                            t.radius("md")
                        } else {
                            CornerRadius {
                                nw: sm,
                                sw: sm,
                                ne: md,
                                se: md,
                            }
                        };
                        if active {
                            let corners = if narrow { t.radius("md") } else { row_corners };
                            painter.rect_filled(bounds, corners, t.color("sidebar-accent"));
                            if !narrow && !wash {
                                let edge = Rect::from_min_size(bounds.min, vec2(2.0, bounds.height()));
                                painter.rect_filled(
                                    edge,
                                    CornerRadius {
                                        nw: 2,
                                        sw: 2,
                                        ne: 0,
                                        se: 0,
                                    },
                                    t.color("sidebar-primary"),
                                );
                            }
                        } else if hit.hovered() || (flies && flyout.as_deref() == Some(entry.id.as_str())) {
                            // hovered, or a collapsed parent while its flyout is open
                            let corners = if narrow { t.radius("md") } else { row_corners };
                            painter.rect_filled(bounds, corners, t.color("hover"));
                        }
                        // a thing the entry takes, over its row: ringed on the hover ground, and taken once let go
                        if let Some(data) = carried.as_ref().filter(|data| entry.takes.contains(&data.kind))
                            && ui.rect_contains_pointer(bounds)
                        {
                            let md = t.radius("md").nw;
                            let corners = CornerRadius {
                                nw: 0,
                                sw: 0,
                                ne: md,
                                se: md,
                            };
                            // the hover ground once, where the row has not drawn it under the pointer
                            let ground = if hit.hovered() || active {
                                egui::Color32::TRANSPARENT
                            } else {
                                t.color("hover")
                            };
                            painter.rect(
                                bounds,
                                corners,
                                ground,
                                Stroke::new(2.0, t.color("ring")),
                                egui::StrokeKind::Inside,
                            );
                            if ui.input(|i| i.pointer.any_released())
                                && let Some(dropped) = self.drops.as_deref_mut()
                            {
                                egui::DragAndDrop::clear_payload(ui.ctx());
                                *dropped = Some(RailDrop {
                                    entry: entry.id.clone(),
                                    data: (**data).clone(),
                                });
                            }
                        }
                        // the frame's one keyboard focus look, the button's
                        super::focus_ring(&painter, &t, bounds, t.radius("md"), &hit);
                        let ink = if !active && hit.hovered() {
                            t.color("foreground")
                        } else {
                            row_ink
                        };
                        let mark_ink = if pressed { t.color("sidebar-primary") } else { ink };
                        // an unfolded parent's open icon in its icon's place
                        let icon = match entry.open_icon {
                            Some(open) if unfolded && !narrow => open,
                            _ => entry.icon,
                        };
                        // the entry's mark: its color dot (10 across), its icon, or none in a rail of text
                        // (collapsed, its initial)
                        let mark = |at: egui::Pos2| match &entry.dot {
                            Some(token) => {
                                painter.circle_filled(at, 5.0, t.color(token));
                            }
                            None if entry.marked => icons::paint(&painter, at, icon, 16.0, mark_ink),
                            None if narrow => paint_initial(ui, &painter, &t, at, &entry.label, mark_ink),
                            None => {}
                        };
                        if narrow {
                            mark(bounds.center());
                            // the count over the icon's corner: a round critical badge 16 tall, ringed in the
                            // rail's ground, 4 over the tile and 6 past its end
                            if let Some(count) = entry.count.filter(|count| *count > 0) {
                                corner_count(ui, &painter, &t, bounds, count);
                            } else if entry.unread {
                                // the unread dot at the tile's upper corner, 4 in, ringed in the rail's
                                // ground so it reads as cut out
                                let center = pos2(bounds.right() - 4.0 - 4.0, bounds.top() + 4.0 + 4.0);
                                unread_dot(
                                    ui,
                                    &painter,
                                    &t,
                                    hit.id.with("unread"),
                                    center,
                                    true,
                                    &self.words.unread,
                                );
                            }
                        } else {
                            // an entry under a parent has no mark: its label lines up under the parent's;
                            // a parent's fold button draws its icon itself
                            if !matches!(nested, Nested::Child { .. }) && fold_drawn.is_none() {
                                mark(pos2(bounds.left() + 12.0 + 8.0, line));
                            }
                            let role = if active || holding || pressed {
                                TextRole::Action
                            } else {
                                TextRole::Body
                            };
                            // with a menu the words run to the row's end (before its count, its dot or its
                            // chevron) and fade out over their last 32 while the menu's button shows
                            let words_end = if menu.is_some() {
                                let chevron_room = if parent && !opens && entry.page {
                                    36.0
                                } else if parent && !opens {
                                    12.0 + 16.0 + 12.0
                                } else {
                                    12.0
                                };
                                let end_room = if !shows_end {
                                    0.0
                                } else if count_room > 0.0 {
                                    count_room
                                } else if entry.unread {
                                    8.0 + 12.0
                                } else {
                                    0.0
                                };
                                bounds.right() - chevron_room - end_room
                            } else {
                                bounds.right() - 40.0
                            };
                            let words_from = painter.add(egui::Shape::Noop);
                            let label = galley(ui, role, &entry.label, words_end - bounds.left() - words_x);
                            painter.galley(pos2(bounds.left() + words_x, line - label.size().y / 2.0), label, ink);
                            if let Some(lines) = &words {
                                let quiet = if active {
                                    t.color("sidebar-accent-foreground").gamma_multiply(0.75)
                                } else {
                                    t.color("muted-foreground")
                                };
                                for (index, line) in lines.iter().enumerate() {
                                    let words = galley(ui, TextRole::Help, line, bounds.width() - words_x - 12.0);
                                    let middle = bounds.top() + 6.0 + label_line + help_line * (index as f32 + 0.5);
                                    painter.galley(
                                        pos2(bounds.left() + words_x, middle - words.size().y / 2.0),
                                        words,
                                        quiet,
                                    );
                                }
                            }
                            if menu_shows {
                                let words_to = painter.add(egui::Shape::Noop);
                                super::tree::fade_out(
                                    ui.ctx(),
                                    &painter,
                                    (words_from, words_to),
                                    egui::Rangef::new(words_end - 32.0, words_end - 20.0),
                                );
                            }
                            // the count or the dot, hidden under the menu's button while it shows
                            let mut end_painter = painter.clone();
                            if menu_shows {
                                end_painter.set_opacity(0.0);
                            }
                            if let Some(count) = entry.count.filter(|count| *count > 0 && shows_end) {
                                // the count at 600
                                let rich = TextRole::Badge
                                    .rich(&t, count.to_string())
                                    .variation("wght", t.weight(crate::Weight::Semibold));
                                let figure = WidgetText::from(rich).into_galley(
                                    ui,
                                    Some(TextWrapMode::Truncate),
                                    60.0,
                                    TextRole::Badge.font(&t),
                                );
                                let at = pos2(bounds.right() - 12.0 - figure.size().x, line - figure.size().y / 2.0);
                                end_painter.galley(at, figure, t.color("foreground"));
                            } else if entry.unread && shows_end {
                                // the unread dot at the row's end, level with the label
                                let center = pos2(bounds.right() - 12.0 - 4.0, line);
                                unread_dot(
                                    ui,
                                    &end_painter,
                                    &t,
                                    hit.id.with("unread"),
                                    center,
                                    false,
                                    &self.words.unread,
                                );
                            }
                        }
                        if let Some((chevron, open, hovered)) = chevron_drawn {
                            if hovered {
                                painter.rect_filled(chevron, t.radius("md"), t.color("hover"));
                            }
                            icons::paint(
                                &painter,
                                chevron.center(),
                                if open { Icon::ChevronDown } else { Icon::ChevronRight },
                                16.0,
                                t.color("muted-foreground"),
                            );
                        } else if folds_by_row && !opens {
                            // a folder's chevron at the row's end, part of the row that folds it
                            icons::paint(
                                &painter,
                                pos2(bounds.right() - 12.0 - 8.0, line),
                                if unfolded {
                                    Icon::ChevronDown
                                } else {
                                    Icon::ChevronRight
                                },
                                16.0,
                                t.color("muted-foreground"),
                            );
                        }
                        if let Some((button, fold)) = &fold_drawn {
                            // the fold button: the icon in the row's ink, the hover ground and foreground under
                            // the pointer
                            let fold_ink = if fold.hovered() {
                                painter.rect_filled(*button, t.radius("md"), t.color("hover"));
                                t.color("foreground")
                            } else {
                                row_ink
                            };
                            match &entry.dot {
                                Some(token) => {
                                    painter.circle_filled(button.center(), 5.0, t.color(token));
                                }
                                None if entry.marked => icons::paint(&painter, button.center(), icon, 16.0, fold_ink),
                                None => paint_initial(ui, &painter, &t, button.center(), &entry.label, fold_ink),
                            }
                        }
                        if let (Some(items), Some((button, trigger))) = (&menu, &more) {
                            // a ghost `xs` square: the ellipsis, the hover ground under the pointer and
                            // while its menu is open
                            let radius = CornerRadius::same(t.length("radius-control").min(10.0).floor() as u8);
                            if menu_shows {
                                let own_open = egui::Popup::is_id_open(ui.ctx(), trigger.id.with("menu"));
                                if trigger.hovered() || own_open {
                                    painter.rect_filled(*button, radius, t.color("hover"));
                                }
                                let more_ink = if trigger.hovered() || own_open {
                                    t.color("foreground")
                                } else {
                                    t.color("muted-foreground")
                                };
                                icons::paint(&painter, button.center(), Icon::Ellipsis, 12.0, more_ink);
                            }
                            super::focus_ring(&painter, &t, *button, radius, trigger);
                            let from_button = DropdownMenu::new(items).end(true).width(192.0).show(trigger);
                            let from_row = DropdownMenu::new(items).width(192.0).context(true).show(&hit);
                            if let Some(item) = from_button.or(from_row)
                                && let Some((_, chosen)) = self.actions.as_mut()
                            {
                                **chosen = Some(RailAction {
                                    entry: entry.id.clone(),
                                    item,
                                });
                            }
                        }
                        y += if narrow { row } else { height } + 4.0;
                    }
                    // a row dragged in this group: a 2 wide line where it would land, and the move once let go
                    if let Some((_, from)) = held.filter(|(g, _)| *g == index && sorting)
                        && let Some(pointer) = ui.input(|i| i.pointer.latest_pos())
                    {
                        let before = rows.iter().filter(|(_, r)| r.center().y < pointer.y).count();
                        let at_y = match rows.get(before) {
                            Some((_, r)) => r.top() - 2.0,
                            None => rows.last().map_or(y, |(_, r)| r.bottom() + 2.0),
                        };
                        if let Some((_, first)) = rows.first() {
                            painter.hline(first.left()..=first.right(), at_y, Stroke::new(2.0, t.color("primary")));
                        }
                        let to = if before > from { before - 1 } else { before };
                        if ui.input(|i| i.pointer.any_released()) {
                            ui.data_mut(|d| d.remove::<(usize, usize)>(drag_id));
                            if to != from
                                && let Some(entry) = group.entries.get(from)
                            {
                                moved = Some((index, from, to, entry.label.clone(), group.entries.len()));
                            }
                        }
                    }
                }
                // the list's own 12 under its last entry, as `pb-3`, once it scrolls
                ui.set_width(rect.width());
                ui.allocate_space(vec2(0.0, (y - origin + 8.0).max(0.0)));
                y
            });
        let y = places.inner.min(places.inner_rect.bottom());
        // a move lands with the app, and is said to a screen reader
        if let Some((group, from, to, label, count)) = moved
            && let Some(sink) = self.reorders.as_deref_mut()
        {
            *sink = Some(RailReorder { group, from, to });
            let said = self
                .words
                .placed
                .replace("{item}", &label)
                .replace("{place}", &(to + 1).to_string())
                .replace("{count}", &count.to_string());
            ui.data_mut(|d| d.insert_temp(response.id.with("reorder-said"), said));
        }
        if let Some(said) = ui.data(|d| d.get_temp::<String>(response.id.with("reorder-said"))) {
            let live = ui.interact(
                Rect::from_min_size(rect.min, vec2(1.0, 1.0)),
                response.id.with("reorder-live"),
                Sense::hover(),
            );
            ui.ctx().accesskit_node_builder(live.id, |node| {
                node.set_role(egui::accesskit::Role::Status);
                node.set_live(egui::accesskit::Live::Polite);
                node.set_label(said);
            });
        }
        // the end edge resizes the rail, or expands it collapsed; not in the drawer
        if self.resizable && !in_drawer {
            self.edge(ui, &t, response.id, rect, narrow);
        }
        // a strip without labels stacks its foot's items at the bottom, 4 apart, 12 over the edge
        if bare && let Some(foot) = self.foot.take() {
            let room = Rect::from_min_max(
                pos2(rect.left() + 8.0, y + 8.0),
                pos2(rect.right() - 9.0, rect.bottom() - 12.0),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("rail-strip-foot")
                    .max_rect(room)
                    .layout(Layout::bottom_up(Align::Center)),
            );
            child.spacing_mut().item_spacing.y = 4.0;
            draw_strip_foot(&mut child, false, foot);
            // where its items start, so the places above scroll short of them
            let top = child.min_rect().top();
            if ui.data(|d| d.get_temp::<f32>(foot_top_id)) != Some(top) {
                ui.data_mut(|d| d.insert_temp(foot_top_id, top));
                ui.ctx().request_discard("the rail's foot moved");
            }
        }
        // the open flyout: the parent's entries beside its icon
        if let Some((parent, trigger)) = flyout_at {
            if self.flyout(ui, &t, response.id, parent, trigger, 12.0) {
                flyout = None;
            }
        } else {
            flyout = None;
        }
        if narrow {
            ui.data_mut(|d| match &flyout {
                Some(open) => {
                    d.insert_temp(flyout_id, open.clone());
                }
                None => d.remove::<String>(flyout_id),
            });
        }
        // a body under the places, both shown at once
        if above
            && !narrow
            && let Some(body) = self.body.take()
        {
            draw_rail_body(ui, &t, rect, response.id, y, body);
        }
        // the unfolded parents back to the app, those it holds kept in their order and the newly
        // unfolded after them
        if let Some(expanded) = self.expanded.as_deref_mut() {
            let parents: Vec<&str> = self
                .groups
                .iter()
                .flat_map(|g| &g.entries)
                .filter(|e| !e.entries.is_empty())
                .map(|e| e.id.as_str())
                .collect();
            let open: Vec<&str> = parents
                .iter()
                .copied()
                .filter(|id| {
                    ui.data(|d| d.get_temp::<bool>(response.id.with(("open", *id))))
                        .unwrap_or(false)
                })
                .collect();
            let mut next: Vec<String> = expanded
                .iter()
                .filter(|id| open.contains(&id.as_str()) || !parents.contains(&id.as_str()))
                .cloned()
                .collect();
            for id in open {
                if !next.iter().any(|kept| kept == id) {
                    next.push(id.to_owned());
                }
            }
            if next != *expanded {
                *expanded = next;
            }
        }
        response
    }
}

/// Where an entry stands among a parent's: on its own, a parent (open or folded, holding the place
/// shown or not), or one of an open parent's entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nested {
    Plain,
    Parent {
        open: bool,
        holds: bool,
    },
    /// Under an open parent; `marked` whether the parent has a mark its label stands after.
    Child {
        marked: bool,
    },
}

/// A rail body's heading, its search and its content, scrolling, from `y` down the rail.
fn draw_rail_body(ui: &mut Ui, t: &crate::Tokens, rect: Rect, id: egui::Id, mut y: f32, body: RailBody<'_>) {
    let painter = ui.painter().clone();
    if let Some(title) = &body.title {
        // 16 over the heading's `text-xs` line, 6 under it, as `pt-4 pb-1.5`
        y += 16.0;
        let label = super::group_label_galley(ui, title, rect.width() - 32.0);
        painter.galley(pos2(rect.left() + 16.0, y), label, t.color("faint"));
        y += t.text("xs").line_height + 6.0;
    }
    if let Some(search) = body.search {
        y += 4.0;
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    pos2(rect.left() + 8.0, y),
                    pos2(rect.right() - 9.0, y + t.density("control")),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 2.0;
        search(&mut child);
        // the row a control tall, whatever its buttons' own hit areas
        y += t.density("control");
    }
    y += 8.0;
    let area = Rect::from_min_max(
        pos2(rect.left() + 8.0, y),
        pos2(rect.right() - 9.0, rect.bottom() - 12.0),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(area)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    egui::ScrollArea::vertical()
        .id_salt(id.with("body"))
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.set_width(area.width());
            (body.content)(ui);
        });
}

/// The app's mark on its tile's ink: the SVG, drawn in `currentColor`, or the name's initial.
fn paint_mark(
    ui: &Ui,
    painter: &egui::Painter,
    t: &crate::Tokens,
    tile: Rect,
    svg: Option<&str>,
    name: &str,
    glyph: f32,
) {
    match svg {
        Some(svg) => {
            // the mark's ink is `currentColor`: drawn white, then tinted with the tile's ink
            let white = svg.replace("currentColor", "#ffffff");
            let uri = format!("bytes://rail-mark-{}.svg", egui::Id::unique(svg).value());
            egui::Image::from_bytes(uri, white.into_bytes())
                .tint(t.color("primary-foreground"))
                .paint_at(ui, Rect::from_center_size(tile.center(), vec2(glyph, glyph)));
        }
        None => {
            let initial: String = name.chars().take(1).collect();
            painter.text(
                tile.center(),
                egui::Align2::CENTER_CENTER,
                initial,
                TextRole::Head.font(t),
                t.color("primary-foreground"),
            );
        }
    }
}

/// A control of the frame's own, such as the rail head's or the top bar's menu button: an icon in
/// `muted-foreground`, under the pointer the `hover` ground and the `foreground` ink, and the
/// frame's keyboard focus, the button's.
fn frame_control(painter: &egui::Painter, t: &crate::Tokens, rect: Rect, hit: &Response, icon: Icon) {
    if hit.hovered() {
        painter.rect_filled(rect, t.radius("md"), t.color("hover"));
    }
    let ink = if hit.hovered() {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(painter, rect.center(), icon, 16.0, ink);
    super::focus_ring(painter, t, rect, t.radius("md"), hit);
}

/// A top bar control on a phone: as `frame_control`, its focus outline inside it, since the bar is
/// barely taller than the control and an outline outside would be cut off at the window's top.
fn phone_control(painter: &egui::Painter, t: &crate::Tokens, rect: Rect, hit: &Response, icon: Icon) {
    if hit.hovered() {
        painter.rect_filled(rect, t.radius("md"), t.color("hover"));
    }
    let ink = if hit.hovered() {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(painter, rect.center(), icon, 16.0, ink);
    super::focus_ring_inset(painter, t, rect, t.radius("md"), hit);
}

/// `text` cut into lines no wider than `width`, as CSS `text-wrap: pretty` cuts them: a word at a
/// time, then a last line of one word takes the word before it down, when that fits.
fn pretty_lines(ui: &Ui, role: TextRole, text: &str, width: f32) -> Vec<String> {
    let t = tokens(ui.ctx());
    let wide = |line: &str| {
        WidgetText::from(role.rich(&t, line))
            .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, role.font(&t))
            .size()
            .x
    };
    let mut lines: Vec<Vec<&str>> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if wide(&format!("{} {word}", line.join(" "))) <= width => line.push(word),
            _ => lines.push(vec![word]),
        }
    }
    let count = lines.len();
    if count >= 2 && lines[count - 1].len() == 1 && lines[count - 2].len() >= 2 {
        let moved = lines[count - 2].pop().unwrap_or_default();
        let candidate = format!("{moved} {}", lines[count - 1].join(" "));
        if wide(&candidate) <= width {
            lines[count - 1].insert(0, moved);
        } else {
            lines[count - 2].push(moved);
        }
    }
    lines.into_iter().map(|line| line.join(" ")).collect()
}

fn galley(ui: &Ui, role: TextRole, text: &str, width: f32) -> std::sync::Arc<egui::Galley> {
    let t = tokens(ui.ctx());
    WidgetText::from(role.rich(&t, text)).into_galley(ui, Some(TextWrapMode::Truncate), width.max(1.0), role.font(&t))
}

/// A place in a trail, after sokkel-ui's `Crumb`: its words, whether it goes somewhere when
/// pressed (the web's `href`; the app routes by the index the press answers), and whether it is an
/// addressable code drawn in the code face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crumb {
    pub label: String,
    pub link: bool,
    pub code: bool,
}

impl Crumb {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            link: false,
            code: false,
        }
    }

    /// The crumb goes to its place when pressed, as the web's crumb with an `href`.
    pub fn link(mut self, link: bool) -> Self {
        self.link = link;
        self
    }

    /// The crumb in the code face, as the web's `code: true`.
    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }
}

/// A trail a page states for the shell's top bar, after sokkel-ui's `useShellTrail`, with the
/// frame it was stated in.
#[derive(Clone, Debug)]
struct StatedTrail {
    frame: u64,
    crumbs: Vec<Crumb>,
    ancestor: bool,
}

fn stated_trail_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-trail")
}

/// States `crumbs` as the trail of the shell's top bar, as sokkel-ui's `useShellTrail`: a
/// [`TopBar::in_shell`] draws it in place of its own while a page states it each frame. With
/// `ancestor` the trail ends at the place above the page (the web's `ends: 'ancestor'`). The bar is
/// drawn before the page, so a trail that changes lays the frame out again.
pub fn state_shell_trail(ctx: &egui::Context, crumbs: &[Crumb], ancestor: bool) {
    let frame = ctx.cumulative_frame_nr();
    let was: Option<StatedTrail> = ctx.data(|d| d.get_temp(stated_trail_id()));
    let same = was
        .as_ref()
        .is_some_and(|was| was.crumbs == crumbs && was.ancestor == ancestor && was.frame + 1 >= frame);
    ctx.data_mut(|d| {
        d.insert_temp(
            stated_trail_id(),
            StatedTrail {
                frame,
                crumbs: crumbs.to_vec(),
                ancestor,
            },
        );
    });
    if !same {
        ctx.request_discard("a page stated the top bar's trail");
    }
}

/// The trail a page stated this frame or the one before.
fn stated_trail(ctx: &egui::Context) -> Option<StatedTrail> {
    let frame = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<StatedTrail>(stated_trail_id()))
        .filter(|stated| stated.frame + 1 >= frame)
}

/// The bar over the page: the trail, ancestors muted and the current place in the action weight,
/// with the bar's own actions at its end.
pub struct TopBar<'a> {
    trail: &'a [&'a str],
    /// The trail as crumbs of their own, in place of `trail`.
    crumbs: Option<Vec<Crumb>>,
    /// The trail ends at the place above the screen, as the web's `trailEnds="ancestor"`.
    ancestor: bool,
    /// Draws a trail a page states with [`state_shell_trail`] in place of its own.
    in_shell: bool,
    search: Option<(String, String)>,
    mark: Option<&'static str>,
    /// The crumbs drawn in the code face, by index.
    codes: Vec<usize>,
    /// What stands before the trail, such as a search field.
    start: Option<ShellBanner<'a>>,
    /// The crumbs before the last go somewhere when pressed.
    linked: bool,
    /// What stands in the bar's middle, such as play controls.
    center: Option<ShellBanner<'a>>,
}

/// The frame's top bar alone, for a screen without the shell, after sokkel-ui's `AppBar`: the
/// app's mark, the trail and the actions, in the bar the shell draws (`spacing-shell-top` tall, the
/// sidebar's ground, a strong rule under it), so the screen reads as the same app. With `desktop`
/// it is the window's title strip, as the shell's is.
pub struct AppBar<'a> {
    bar: TopBar<'a>,
    desktop: Option<DesktopWindow>,
}

impl<'a> AppBar<'a> {
    pub fn new(trail: &'a [&'a str]) -> Self {
        Self {
            bar: TopBar::new(trail),
            desktop: None,
        }
    }

    pub fn mark(mut self, svg: &'static str) -> Self {
        self.bar = self.bar.mark(svg);
        self
    }

    pub fn desktop(mut self, desktop: DesktopWindow) -> Self {
        self.desktop = Some(desktop);
        self
    }

    pub fn show(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> TopBarResponse {
        let t = tokens(ui.ctx());
        let rect = Rect::from_min_size(
            ui.cursor().min,
            vec2(ui.available_width(), t.length("spacing-shell-top")),
        );
        let room = self
            .desktop
            .and_then(|d| d.traffic_lights)
            .map(|room| room.unwrap_or_else(|| t.length("spacing-traffic-lights")));
        ui.ctx().data_mut(|d| d.insert_temp(desktop_id(), room));
        if self.desktop.is_some() {
            let title = ui.interact(rect, desktop_id().with("app-bar"), Sense::click_and_drag());
            if title.double_clicked() {
                let zoomed = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!zoomed));
            } else if title.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
        }
        let shown = ui
            .scope_builder(UiBuilder::new().max_rect(rect), |ui| self.bar.show(ui, actions))
            .inner;
        ui.advance_cursor_after_rect(rect);
        shown
    }
}

/// What the top bar was asked this frame.
pub struct TopBarResponse {
    pub response: Response,
    /// Its search button was pressed: open the palette.
    pub search: bool,
    /// A crumb before the last was pressed, with [`TopBar::linked`]: its index in the trail.
    pub crumb: Option<usize>,
}

impl<'a> TopBar<'a> {
    pub fn new(trail: &'a [&'a str]) -> Self {
        Self {
            trail,
            crumbs: None,
            ancestor: false,
            in_shell: false,
            search: None,
            mark: None,
            start: None,
            codes: Vec::new(),
            linked: false,
            center: None,
        }
    }

    /// The trail as crumbs, each saying whether it is a link and a code, in place of the words
    /// given to [`TopBar::new`] with [`TopBar::linked`] and [`TopBar::code`].
    pub fn crumbs(mut self, crumbs: Vec<Crumb>) -> Self {
        self.crumbs = Some(crumbs);
        self
    }

    /// The trail holds only the screens above this one, as the web's `trailEnds="ancestor"`: no
    /// crumb is the current place, every link stays a link, a chevron follows the last, and below
    /// 768 the last crumb alone is the way back, after a chevron pointing back.
    pub fn ancestor(mut self, ancestor: bool) -> Self {
        self.ancestor = ancestor;
        self
    }

    /// The bar is the shell's, as the web's `inShell`: a trail a page states with
    /// [`state_shell_trail`] (a [`PageHeader`](crate::PageHeader) in a shell) stands in place of
    /// the bar's own, ending as the page said.
    pub fn in_shell(mut self, in_shell: bool) -> Self {
        self.in_shell = in_shell;
        self
    }

    /// What stands in the bar's middle, as the web's `center`: play controls or a mode switch,
    /// centered on the bar whatever its start and end hold, in a row 2 apart.
    pub fn center(mut self, center: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.center = Some(Box::new(center));
        self
    }

    /// The crumbs before the last are links to their places, as the web's crumbs with an `href`:
    /// the pointer's hand and the foreground's ink over one, its press answered as
    /// [`TopBarResponse::crumb`].
    pub fn linked(mut self, linked: bool) -> Self {
        self.linked = linked;
        self
    }

    /// The crumb at `index` in the code face, as an addressable code is (the web's crumb
    /// `code: true`), such as an incident's `INC-41`.
    pub fn code(mut self, index: usize) -> Self {
        self.codes.push(index);
        self
    }

    /// Something before the trail, 12 before it, as the web's top bar `search`: a search field.
    /// Below 768 it is not drawn: it gives way to the palette's button ([`TopBar::search`]).
    pub fn start(mut self, start: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.start = Some(Box::new(start));
        self
    }

    /// The palette's button at the bar's end, a field-like button with its word and the keys that
    /// open the palette, as sokkel-ui's top bar draws it in a shell with a palette.
    pub fn search(mut self, word: impl Into<String>, keys: impl Into<String>) -> Self {
        self.search = Some((word.into(), keys.into()));
        self
    }

    /// The app's mark on a 28 tile before the trail, for a screen without the rail that carries it
    /// (an `AppBar`), as SVG drawn in `currentColor`.
    pub fn mark(mut self, svg: &'static str) -> Self {
        self.mark = Some(svg);
        self
    }

    pub fn show(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> TopBarResponse {
        let t = tokens(ui.ctx());
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, t.color("sidebar"));
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, t.color("border-strong")),
        );
        // where no rail stands between, or a collapsed one narrower than the window's buttons, the
        // bar leaves the rest of their room at its start
        let window = ui.ctx().content_rect().left();
        let lights = desktop_lights(ui.ctx()).map_or(0.0, |room| (room - (rect.left() - window)).max(0.0));
        let inner = Rect::from_min_max(
            pos2(rect.left() + 12.0 + lights, rect.top()),
            pos2(rect.right() - 12.0, rect.bottom()),
        );
        let mut searched = false;
        let mut crumb_pressed = None;
        // the trail a page in the shell states, else the bar's own
        let stated = if self.in_shell { stated_trail(ui.ctx()) } else { None };
        let (trail, ancestor) = match stated {
            Some(stated) => (stated.crumbs, stated.ancestor),
            None => (
                self.crumbs.unwrap_or_else(|| {
                    let last = self.trail.len().saturating_sub(1);
                    self.trail
                        .iter()
                        .enumerate()
                        .map(|(i, label)| {
                            Crumb::new(*label)
                                .link(self.linked && (i != last || self.ancestor))
                                .code(self.codes.contains(&i))
                        })
                        .collect()
                }),
                self.ancestor,
            ),
        };
        // on a phone the last crumb alone, and the palette's button an icon; the search field at
        // the start gives way to it
        let phone = is_phone(ui.ctx());
        let first = if phone { trail.len().saturating_sub(1) } else { 0 };
        let start = self.start.filter(|_| !phone);
        let field = start.is_some();
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                if let Some(svg) = self.mark {
                    let (tile, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                    ui.painter().rect_filled(tile, t.radius("md"), t.color("primary"));
                    paint_mark(ui, ui.painter(), &t, tile, Some(svg), "", 16.0);
                    ui.add_space(12.0 - ui.spacing().item_spacing.x);
                }
                if let Some(start) = start {
                    start(ui);
                    ui.add_space(12.0 - ui.spacing().item_spacing.x);
                }
                // crumbs and chevrons 4 apart
                ui.spacing_mut().item_spacing.x = 4.0;
                let last = trail.len().saturating_sub(1);
                for (i, crumb) in trail.iter().enumerate().skip(first) {
                    // a chevron after every crumb but the current one, not drawn on a phone
                    if i > first && !phone {
                        trail_chevron(ui, &t);
                    }
                    let current = i == last && !ancestor;
                    let (role, ink) = if current {
                        (TextRole::Action, t.color("foreground"))
                    } else {
                        (TextRole::Body, t.color("muted-foreground"))
                    };
                    let plain = role.rich(&t, &crumb.label);
                    let plain = if crumb.code {
                        let spec = t.text(role.key());
                        plain.font(crate::mono_font(ui.ctx(), crate::mono_size(&t, spec.size), spec.weight))
                    } else {
                        plain
                    };
                    let rich = plain.clone().color(ink);
                    if crumb.link && !current {
                        // on a phone the ancestor's last crumb is the way back: a chevron pointing
                        // back, 16, 2 before it
                        if phone && ancestor {
                            let (chevron, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                            icons::paint(
                                ui.painter(),
                                chevron.center(),
                                Icon::ChevronLeft,
                                16.0,
                                t.color("faint"),
                            );
                            ui.add_space(2.0 - ui.spacing().item_spacing.x);
                        }
                        // drawn in its own ink, which the pointer over it changes, in the code face
                        // when it is a code
                        let galley = WidgetText::from(plain).into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            role.font(&t),
                        );
                        let (place, hit) = ui.allocate_exact_size(galley.size(), Sense::click());
                        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &crumb.label));
                        let ink = if hit.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            t.color("foreground")
                        } else {
                            ink
                        };
                        ui.painter().galley(place.min, galley, ink);
                        super::focus_ring(ui.painter(), &t, place, t.radius("sm"), &hit);
                        if hit.clicked() {
                            crumb_pressed = Some(i);
                        }
                    } else {
                        ui.label(rich);
                    }
                }
                // an ancestor trail ends on a chevron too
                if ancestor && !phone && !trail.is_empty() {
                    trail_chevron(ui, &t);
                }
                // from the end: the actions last, 6 apart, then the palette's button 12 before them
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let before = ui.cursor().right();
                    actions(ui);
                    if ui.cursor().right() < before {
                        ui.add_space(6.0);
                    }
                    if let Some((word, keys)) = &self.search {
                        searched = if phone {
                            search_icon(ui, word).clicked()
                        } else if field {
                            palette_keys_button(ui, word, keys).clicked()
                        } else {
                            search_button(ui, word, keys).clicked()
                        };
                    }
                });
            },
        );
        if let Some(center) = self.center {
            // centered by the width it took when last drawn; a new width lays the frame out again
            let key = response.id.with("center-width");
            let width: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
            let room = Rect::from_min_max(pos2(rect.center().x - width / 2.0, rect.top()), rect.max);
            let mut row = ui.new_child(
                UiBuilder::new()
                    .max_rect(room)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            row.spacing_mut().item_spacing.x = 2.0;
            center(&mut row);
            let took = row.min_rect().width();
            if (took - width).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(key, took));
                ui.ctx().request_discard("the top bar's middle was measured");
            }
        }
        TopBarResponse {
            response,
            search: searched,
            crumb: crumb_pressed,
        }
    }
}

/// The chevron between a top bar's crumbs: 14, faint.
fn trail_chevron(ui: &mut Ui, t: &crate::Tokens) {
    let (chevron, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
    icons::paint(
        ui.painter(),
        chevron.center(),
        Icon::ChevronRight,
        14.0,
        t.color("faint"),
    );
}

/// The palette's button on a phone: a magnifier on a finger square, with no edge or ground.
fn search_icon(ui: &mut Ui, word: &str) -> Response {
    let t = tokens(ui.ctx());
    let finger = t.length("spacing-finger");
    let (rect, response) = ui.allocate_exact_size(vec2(finger, finger), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
    phone_control(ui.painter(), &t, rect, &response, Icon::Search);
    response
}

/// The palette's button beside a search field at the bar's start, as the web's: a control tall,
/// 8 at each side, a field's ground and edge, and the keys alone in the code face, small.
fn palette_keys_button(ui: &mut Ui, word: &str, keys: &str) -> Response {
    let t = tokens(ui.ctx());
    let spec = t.text(TextRole::Help.key());
    let font = crate::mono_font(ui.ctx(), crate::mono_size(&t, spec.size), spec.weight);
    // the code face has no ⌘: it is drawn as the icon, smaller, as the web's fallback face draws it
    let glyph = font.size * 0.75;
    let commands = keys.matches('⌘').count();
    let rest = keys.replace('⌘', "");
    let text = ui.painter().layout_no_wrap(rest, font, egui::Color32::PLACEHOLDER);
    let width = commands as f32 * glyph + text.size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(width + 16.0 + 2.0, t.density("control")), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
    let hot = response.hovered();
    let edge = if hot {
        t.color("border-strong")
    } else {
        t.color("border")
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        t.radius("control"),
        t.color("field"),
        Stroke::new(1.0, edge),
        egui::StrokeKind::Inside,
    );
    let ink = if hot {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    let mut x = rect.center().x - width / 2.0;
    for _ in 0..commands {
        icons::paint(
            painter,
            pos2(x + glyph / 2.0, rect.center().y),
            Icon::Command,
            glyph,
            ink,
        );
        x += glyph;
    }
    painter.galley(pos2(x, rect.center().y - text.size().y / 2.0), text, ink);
    // the frame's one keyboard focus look, the button's: a press does not focus it
    super::focus_ring(painter, &t, rect, t.radius("control"), &response);
    response.on_hover_text(word)
}

/// An entry's unread dot, 8 across in `foreground`, ringed 2 in the rail's ground where it stands
/// over an icon; named for a screen reader.
fn unread_dot(
    ui: &Ui,
    painter: &egui::Painter,
    t: &crate::Tokens,
    id: egui::Id,
    center: egui::Pos2,
    ringed: bool,
    said: &str,
) {
    if ringed {
        painter.circle_filled(center, 6.0, t.color("sidebar"));
    }
    painter.circle_filled(center, 4.0, t.color("foreground"));
    let place = Rect::from_center_size(center, vec2(8.0, 8.0));
    ui.interact(place, id, Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, said));
}

/// An entry without a mark, where its icon would stand (collapsed, in a strip, or as a fold
/// button): its label's first letter in `text-xs` at 600, as the web's `EntryMark` with `initial`.
fn paint_initial(ui: &Ui, painter: &egui::Painter, t: &crate::Tokens, at: egui::Pos2, label: &str, ink: egui::Color32) {
    let Some(first) = label.chars().next() else {
        return;
    };
    let rich = TextRole::Badge
        .rich(t, first.to_string())
        .variation("wght", t.weight(crate::Weight::Semibold));
    let letter =
        WidgetText::from(rich).into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Badge.font(t));
    painter.galley(at - letter.size() / 2.0, letter, ink);
}

/// The palette's button: 224 wide, a control tall, a field's ground and edge, a magnifier, the word
/// and the keys in a key cap at its end.
fn search_button(ui: &mut Ui, word: &str, keys: &str) -> Response {
    let t = tokens(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(224.0, t.density("control")), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
    let hot = response.hovered();
    let painter = ui.painter();
    let edge = if hot {
        t.color("border-strong")
    } else {
        t.color("border")
    };
    painter.rect(
        rect,
        t.radius("control"),
        t.color("field"),
        Stroke::new(1.0, edge),
        egui::StrokeKind::Inside,
    );
    let ink = if hot {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(
        painter,
        pos2(rect.left() + 10.0 + 8.0, rect.center().y),
        Icon::Search,
        16.0,
        ink,
    );
    let label = galley(ui, TextRole::Body, word, rect.width() - 90.0);
    painter.galley(
        pos2(rect.left() + 34.0, rect.center().y - label.size().y / 2.0),
        label,
        ink,
    );
    // the key cap: muted ground, the small radius, the help size
    let cap_text = super::keys_galley(ui, &t, TextRole::Badge, keys, 0.0);
    let cap = Rect::from_min_size(
        pos2(rect.right() - 6.0 - cap_text.size().x - 10.0, rect.center().y - 10.0),
        vec2(cap_text.size().x + 10.0, 20.0),
    );
    painter.rect_filled(cap, t.radius("sm"), t.color("muted"));
    painter.galley(
        pos2(cap.left() + 5.0, cap.center().y - cap_text.size().y / 2.0),
        cap_text,
        t.color("muted-foreground"),
    );
    // the frame's one keyboard focus look, the button's: a press does not focus it
    super::focus_ring(painter, &t, rect, t.radius("control"), &response);
    response
}

/// How the status line's note is inked: quiet in the foot's own ink, live, a warning, an error.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusTone {
    #[default]
    Quiet,
    Live,
    Warn,
    Error,
}

/// A server among the status line's facts, after sokkel-ui's `StatusServer`: a dot in its state's
/// color, pulsing while the app asks, and its name; while the server is neither well nor being asked
/// its state's words follow the name in the state's ink. Its states and their words are the server
/// menu's ([`ServerMenu`](super::ServerMenu)), so the top bar and the foot say a server's state alike.
#[derive(Clone, Debug)]
pub struct StatusServer {
    name: String,
    state: ServerState,
    /// The app's own states: their names, words and color tokens.
    states: Vec<(String, String, String)>,
    code: bool,
    words: ServerMenuWords,
}

impl StatusServer {
    /// What the server is called, such as its host or the deployment's name, and its state.
    pub fn new(name: impl Into<String>, state: ServerState) -> Self {
        Self {
            name: name.into(),
            state,
            states: Vec::new(),
            code: false,
            words: ServerMenuWords::default(),
        }
    }

    /// The app's own states with their words and colors, such as `degraded` in `warning`; one named
    /// `up`, `down` or `checking` changes that state's words or color.
    pub fn states(mut self, states: &[ServerOwnState<'_>]) -> Self {
        self.states = states
            .iter()
            .map(|s| (s.name.to_owned(), s.words.to_owned(), s.color.to_owned()))
            .collect();
        self
    }

    /// The name drawn as an identifier, in the foreground's code face.
    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    /// The states' words: a server menu's, so the two say a state alike.
    pub fn words(mut self, words: ServerMenuWords) -> Self {
        self.words = words;
        self
    }

    fn said(&self, t: &crate::Tokens) -> Said {
        let name = server_state_name(self.state);
        let own = self
            .states
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, words, color)| (words.as_str(), color.as_str()));
        server_said(t, &self.words, own, self.state)
    }
}

/// One fact at the status line's end: a plain one, a labelled value, or a server.
enum StatusFact {
    Plain(String),
    /// A label, its value, and whether the value is code.
    Item(String, String, bool),
    Server(StatusServer),
}

/// The foot strip across the window's bottom edge: a note at the start with a dot for its tone,
/// and short facts at the end.
#[must_use = "add it with `ui.add(...)`"]
pub struct StatusLine {
    note: String,
    tone: StatusTone,
    live: bool,
    /// The facts in the order they were given.
    facts: Vec<StatusFact>,
}

impl StatusLine {
    pub fn new(note: impl Into<String>) -> Self {
        Self {
            note: note.into(),
            tone: StatusTone::Quiet,
            live: false,
            facts: Vec::new(),
        }
    }

    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = tone;
        self
    }

    /// The note says something happening now: a dot in its ink before it, pulsing.
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// A labelled value at the end, as `StatusItem`: the label muted, the value in the foot's ink.
    pub fn item(mut self, label: impl Into<String>, value: impl ToString) -> Self {
        self.facts
            .push(StatusFact::Item(label.into(), value.to_string(), false));
        self
    }

    /// A labelled value that is code, such as a version: the value in the foreground's code face.
    pub fn item_code(mut self, label: impl Into<String>, value: impl ToString) -> Self {
        self.facts.push(StatusFact::Item(label.into(), value.to_string(), true));
        self
    }

    pub fn fact(mut self, fact: impl Into<String>) -> Self {
        self.facts.push(StatusFact::Plain(fact.into()));
        self
    }

    /// The server the app talks to, as one fact at the end ([`StatusServer`]).
    pub fn server(mut self, server: StatusServer) -> Self {
        self.facts.push(StatusFact::Server(server));
        self
    }
}

/// A fact laid out: its lead (a label, or a server's dot), its value, and a server's state words.
struct LaidFact {
    lead: f32,
    value: std::sync::Arc<egui::Galley>,
    words: Option<std::sync::Arc<egui::Galley>>,
}

impl LaidFact {
    fn width(&self) -> f32 {
        self.lead + self.value.size().x + self.words.as_ref().map_or(0.0, |w| 6.0 + w.size().x)
    }
}

impl Widget for StatusLine {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::hover());
        let ground = t.color_or("page-foot-ground", t.color("background"));
        let line = t.color_or("page-foot-line", t.color("border"));
        let quiet = t.color_or("page-foot-ink", t.color("muted-foreground"));
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, ground);
        painter.hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, line));
        let ink = match self.tone {
            StatusTone::Quiet => quiet,
            StatusTone::Live => t.color_or("info-ink", t.color("info")),
            StatusTone::Warn => t.color_or("warning-ink", t.color("warning")),
            StatusTone::Error => t.color_or("critical-ink", t.color("destructive")),
        };
        // the facts at the end, 12 in and 12 apart, in at most 70% of the line (`max-w-[70%]`): each
        // keeps its whole width, one with no room left drops out of sight whole, from the end, and a
        // fact alone in a strip too narrow for it has its value (a server's name) cut short in its
        // own box
        let code_galley = |text: &str, room: f32| {
            let rich = egui::RichText::new(text).font(crate::mono_font(
                ui.ctx(),
                crate::mono_small_size(&t, TextRole::Help.font(&t).size),
                400.0,
            ));
            WidgetText::from(rich).into_galley(ui, Some(TextWrapMode::Truncate), room.max(1.0), TextRole::Help.font(&t))
        };
        let value_galley = |text: &str, code: bool, room: f32| {
            if code {
                code_galley(text, room)
            } else {
                galley(ui, TextRole::Help, text, room)
            }
        };
        let saids: Vec<Option<Said>> = self
            .facts
            .iter()
            .map(|fact| match fact {
                StatusFact::Server(server) => Some(server.said(&t)),
                _ => None,
            })
            .collect();
        // a server's state in words while it is neither well nor being asked, at 500
        let state_words = |said: &Said, server: &StatusServer| {
            (!said.well && server.state != ServerState::Checking).then(|| {
                WidgetText::from(
                    TextRole::Help
                        .rich(&t, &said.words)
                        .variation("wght", t.weight(crate::Weight::Medium)),
                )
                .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Help.font(&t))
            })
        };
        let lay = |index: usize, room: f32| -> LaidFact {
            match &self.facts[index] {
                StatusFact::Plain(fact) => LaidFact {
                    lead: 0.0,
                    value: value_galley(fact, false, room),
                    words: None,
                },
                StatusFact::Item(label, value, code) => {
                    let lead = galley(ui, TextRole::Help, label, f32::INFINITY).size().x + 6.0;
                    LaidFact {
                        lead,
                        value: value_galley(value, *code, room - lead),
                        words: None,
                    }
                }
                StatusFact::Server(server) => {
                    let said = saids[index].as_ref().expect("a server's state");
                    let words = state_words(said, server);
                    // the dot and 6, the name in what the words leave
                    let lead = 8.0 + 6.0;
                    let rest = room - lead - words.as_ref().map_or(0.0, |w| 6.0 + w.size().x);
                    LaidFact {
                        lead,
                        value: value_galley(&server.name, server.code, rest),
                        words,
                    }
                }
            }
        };
        // as many whole facts from the first as fit, at least the first
        let budget = rect.width() * 0.7;
        let mut used = 0.0;
        let mut shown = 0;
        for i in 0..self.facts.len() {
            let next = used + lay(i, f32::INFINITY).width() + if i > 0 { 12.0 } else { 0.0 };
            if next > budget {
                break;
            }
            used = next;
            shown = i + 1;
        }
        let alone = shown == 0 && !self.facts.is_empty();
        let count = if alone { 1 } else { shown };
        let mut right = rect.right() - 12.0;
        for i in (0..count).rev() {
            let room = if alone { budget.max(1.0) } else { f32::INFINITY };
            let laid = lay(i, room);
            let mid = rect.center().y;
            let left = right - laid.width();
            match &self.facts[i] {
                StatusFact::Server(server) => {
                    let said = saids[i].as_ref().expect("a server's state");
                    // the dot pulses while the app asks, as `animate-pulse`; still while motion is off
                    let alpha = if server.state == ServerState::Checking && ui.style().animation_time > 0.0 {
                        ui.ctx().request_repaint();
                        let time = ui.input(|i| i.time) as f32;
                        0.5 + 0.5 * (time * std::f32::consts::PI).cos().abs()
                    } else {
                        1.0
                    };
                    painter.circle_filled(pos2(left + 4.0, mid), 4.0, said.color.gamma_multiply(alpha));
                    let name_ink = if server.code { t.color("foreground") } else { quiet };
                    let x = left + laid.lead;
                    let name_width = laid.value.size().x;
                    painter.galley(pos2(x, mid - laid.value.size().y / 2.0), laid.value, name_ink);
                    if let Some(words) = laid.words {
                        painter.galley(pos2(x + name_width + 6.0, mid - words.size().y / 2.0), words, said.ink);
                    }
                }
                StatusFact::Item(label, _, code) => {
                    let label = galley(ui, TextRole::Help, label, f32::INFINITY);
                    painter.galley(
                        pos2(left, mid - label.size().y / 2.0),
                        label,
                        t.color("muted-foreground"),
                    );
                    let value_ink = if *code { t.color("foreground") } else { quiet };
                    painter.galley(
                        pos2(left + laid.lead, mid - laid.value.size().y / 2.0),
                        laid.value,
                        value_ink,
                    );
                }
                StatusFact::Plain(_) => {
                    painter.galley(pos2(left, mid - laid.value.size().y / 2.0), laid.value, quiet);
                }
            }
            right = left - 12.0;
        }
        let mut x = rect.left() + 12.0;
        if self.live {
            let center = pos2(x + 4.0, rect.center().y);
            painter.circle_filled(center, 4.0, ink);
            // a second dot at half strength pulsing out from it, as `animate-ping`: twice its size and
            // gone by three quarters of each second; still while motion is off. Each frame redraws
            // the window, so the pulse asks for 20 a second while it shows and none in the quarter
            // second it is gone
            if ui.style().animation_time > 0.0 {
                let phase = ui.input(|i| i.time) % 1.0;
                if phase < 0.75 {
                    let p = (phase / 0.75) as f32;
                    // cubic-bezier(0, 0, 0.2, 1), near enough: a cubic ease out
                    let eased = 1.0 - (1.0 - p).powi(3);
                    painter.circle_filled(center, 4.0 * (1.0 + eased), ink.gamma_multiply(0.5 * (1.0 - eased)));
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
                } else {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_secs_f64(1.0 - phase));
                }
            }
            x += 16.0;
        }
        let note = galley(ui, TextRole::Help, &self.note, (right - x).max(1.0));
        painter.galley(pos2(x, rect.center().y - note.size().y / 2.0), note, ink);
        response
    }
}

/// The room the page's scroll bar keeps at the page's end, as the web's `scroller-thin`: a stable
/// gutter `scrollbar-width` wide.
pub fn scroll_gutter(tokens: &crate::Tokens) -> f32 {
    tokens.length("scrollbar-width")
}

/// The window is a phone's or a folded foldable's: narrower than 768, sokkel-ui's `md`. Below it
/// the rail is a drawer, the top bar keeps its last crumb, its search field gives way and its
/// palette button is an icon, and rows are a finger tall.
pub fn is_phone(ctx: &egui::Context) -> bool {
    ctx.content_rect().width() < 768.0
}

/// Whether the shell's drawer is open, and whether the rail is being drawn in it.
#[derive(Clone, Copy, Debug, Default)]
struct Drawer {
    open: bool,
    drawing: bool,
}

fn drawer_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-drawer")
}

fn drawer(ctx: &egui::Context) -> Drawer {
    ctx.data(|d| d.get_temp(drawer_id())).unwrap_or_default()
}

fn set_drawer(ctx: &egui::Context, change: impl FnOnce(&mut Drawer)) {
    let mut state = drawer(ctx);
    change(&mut state);
    ctx.data_mut(|d| d.insert_temp(drawer_id(), state));
}

/// The words the shell says, English by default, as sokkel-ui's `ShellWords`.
#[derive(Clone, Debug)]
pub struct ShellWords {
    /// The top bar's menu button, which opens the rail as a drawer below 768.
    pub menu: String,
    /// What closes the drawer: its scrim and the rail head's control in it.
    pub close: String,
    /// The toggle in an open side panel's corner, and its edge's drag.
    pub hide_panel: String,
    pub resize_panel: String,
    /// The top bar's toggle that opens the side panel while it is shut.
    pub show_panel: String,
    /// What `?` does, as the shortcuts dialog lists it (`shell.openShortcuts`).
    pub open_shortcuts: String,
    /// The name of the panel's tab strip at the foot below 768 (`shell.panelTabs`).
    pub panel_tabs: String,
    /// The name of the phone's tab bar of places (`shell.places`).
    pub places: String,
}

impl Default for ShellWords {
    fn default() -> Self {
        Self {
            menu: "Open the navigation".into(),
            close: "Close the navigation".into(),
            hide_panel: "Hide the panel".into(),
            resize_panel: "Resize the side panel".into(),
            show_panel: "Show the panel".into(),
            open_shortcuts: "Show the keyboard shortcuts".into(),
            panel_tabs: "Panel".into(),
            places: "Places".into(),
        }
    }
}

/// Whether the shell's panel is open: the app's own flag, or a screen's panel's, which the shell
/// answers through the context's data.
enum PanelOpen<'a> {
    App(&'a mut bool),
    /// A screen's panel by its claim's id, as open as it was laid out; `held` when the screen holds
    /// it, else the shell holds it for the screen.
    Screen {
        id: egui::Id,
        open: bool,
        held: bool,
    },
}

impl PanelOpen<'_> {
    fn get(&self) -> bool {
        match self {
            PanelOpen::App(open) => **open,
            PanelOpen::Screen { open, .. } => *open,
        }
    }

    /// Opens or closes it: the app's flag, or the screen's panel told (and the shell's own hold of
    /// it set), the frame laid out again with it.
    fn set(&mut self, ctx: &egui::Context, next: bool) {
        match self {
            PanelOpen::App(open) => **open = next,
            PanelOpen::Screen { id, open, held } => {
                *open = next;
                if !*held {
                    ctx.data_mut(|d| d.insert_temp(own_open_id(*id), next));
                }
                ctx.data_mut(|d| d.insert_temp(panel_answer_id(), (*id, next)));
                ctx.request_discard("a screen's panel was opened or closed");
            }
        }
    }

    /// Leaves the room a screen's panel is drawn into for the screen, on this pass.
    fn publish(&self, ctx: &egui::Context, area: Rect, layer: egui::LayerId, sheet: bool, hidden: bool) {
        if let PanelOpen::Screen { id, .. } = self {
            let slot = PanelSlot {
                id: *id,
                area,
                layer,
                sheet,
                hidden,
                pass: ctx.cumulative_pass_nr(),
            };
            ctx.data_mut(|d| d.insert_temp(panel_slot_id(), slot));
        }
    }
}

/// A screen's hold on the shell's panel, made on each pass it is drawn.
#[derive(Clone, Debug, PartialEq)]
struct PanelClaim {
    id: egui::Id,
    /// Whether it is open, when the screen holds it; `None` when the shell does.
    open: Option<bool>,
    words: ShellPanelWords,
    pass: u64,
}

/// Where the shell left room for a screen's panel on this pass.
#[derive(Clone, Copy, Debug)]
struct PanelSlot {
    id: egui::Id,
    area: Rect,
    layer: egui::LayerId,
    sheet: bool,
    /// Shut, drawn unseen so its tabs reach the shell's strip.
    hidden: bool,
    pass: u64,
}

fn panel_claim_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-panel-claim")
}

fn panel_slot_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-panel-slot")
}

fn panel_answer_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-panel-answer")
}

/// The shell's own hold on a screen's panel that neither holds it nor starts it open.
fn own_open_id(claim: egui::Id) -> egui::Id {
    egui::Id::unique("sokkel-shell-panel-own").with(claim)
}

/// The pass a shell is being drawn on, so a screen's panel knows it stands in one.
fn shell_pass_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-pass")
}

/// The claim a screen made on this pass or the one before, if it still stands.
fn current_claim(ctx: &egui::Context) -> Option<PanelClaim> {
    let claim: PanelClaim = ctx.data(|d| d.get_temp(panel_claim_id()))?;
    (ctx.cumulative_pass_nr().saturating_sub(claim.pass) <= 1).then_some(claim)
}

/// The words a screen's panel names the shell's panel toggle with, in place of the shell's, as
/// sokkel-ui's `ShellPanelWords`.
#[derive(Clone, Debug, PartialEq)]
pub struct ShellPanelWords {
    /// The toggle's name while the panel is closed (`shellPanel.show`).
    pub show: String,
    /// The toggle's name while it is open, and the press beside its sheet's (`shellPanel.hide`).
    pub hide: String,
}

impl Default for ShellPanelWords {
    fn default() -> Self {
        Self {
            show: "Show the details".into(),
            hide: "Hide the details".into(),
        }
    }
}

impl ShellPanelWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &crate::Catalog) -> Self {
        let english = Self::default();
        Self {
            show: catalog.word("shellPanel.show", &english.show),
            hide: catalog.word("shellPanel.hide", &english.hide),
        }
    }
}

/// What a screen's panel answers with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShellPanelResponse {
    /// Whether the panel is open.
    pub open: bool,
    /// The shell's toggle, a press beside its sheet or Escape opened or closed it on this frame,
    /// as the web's `onOpenChange` hears.
    pub changed: bool,
    /// Whether the panel was drawn: false outside a shell, while it is closed, and on the first
    /// pass a screen hands it over.
    pub shown: bool,
}

/// A screen's side panel handed to the shell while the screen is drawn, in place of the app's own
/// [`Shell::panel`], after sokkel-ui's `ShellPanel`: shown from the page part (a screen's code),
/// it draws its panel (a [`SidePanel`](super::SidePanel) with its detail) where the shell stands
/// its panel, the right column from 1024 and a sheet below it, with the shell's toggle in the
/// window's corner named by `words` (`shellPanel.show` and `shellPanel.hide`). The latest screen to
/// hand one is drawn; the app's own panel is back once none is shown. Outside a shell it draws
/// nothing.
///
/// `open` holds whether it is open from the screen, so a list opens it on the row chosen; given
/// `default_open` alone it holds that itself from there; given neither the shell holds it, open
/// from 1024 and closed below it. The shell lays out its frame before the page is drawn, so a
/// panel first handed over (or opened or closed) has the frame laid out again before it is shown.
#[must_use = "show it with `.show(ui, ...)`"]
pub struct ShellPanel<'a> {
    id: egui::Id,
    open: Option<&'a mut bool>,
    default_open: Option<bool>,
    words: Option<ShellPanelWords>,
}

impl<'a> ShellPanel<'a> {
    pub fn new(id: impl egui::AsIdSalt) -> Self {
        Self {
            id: egui::Id::unique(id),
            open: None,
            default_open: None,
            words: None,
        }
    }

    /// Whether the panel is open, held by the screen: the shell's toggle, a press beside its sheet
    /// and Escape set it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the panel starts open when `open` is not given; the panel holds it from there.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = Some(open);
        self
    }

    pub fn words(mut self, words: ShellPanelWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Hands the panel to the shell and, where the shell has room for it on this pass, draws it
    /// with `panel`.
    pub fn show(mut self, ui: &mut Ui, panel: impl FnOnce(&mut Ui)) -> ShellPanelResponse {
        let ctx = ui.ctx().clone();
        let pass = ctx.cumulative_pass_nr();
        let mut response = ShellPanelResponse {
            open: false,
            changed: false,
            shown: false,
        };
        if ctx.data(|d| d.get_temp::<u64>(shell_pass_id())) != Some(pass) {
            return response;
        }
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ShellPanelWords::from_catalog(&crate::Catalog::of(&ctx)));
        let own_id = self.id.with("open");
        let mut own: Option<bool> = ctx.data(|d| d.get_temp::<bool>(own_id)).or(self.default_open);
        // what the shell's toggle, the scrim or Escape said of this panel
        let answer: Option<(egui::Id, bool)> = ctx.data_mut(|d| d.get_temp(panel_answer_id()));
        if let Some((who, next)) = answer
            && who == self.id
        {
            ctx.data_mut(|d| d.remove::<(egui::Id, bool)>(panel_answer_id()));
            response.changed = true;
            if let Some(open) = &mut self.open {
                **open = next;
                own = Some(next);
            } else if own.is_some() {
                own = Some(next);
            }
        }
        let held = match &self.open {
            Some(open) => Some(**open),
            None => own,
        };
        if let Some(own) = own
            && self.open.is_none()
        {
            ctx.data_mut(|d| d.insert_temp(own_id, own));
        }
        let claim = PanelClaim {
            id: self.id,
            open: held,
            words,
            pass,
        };
        // the shell laid out its frame with the claim it found: another one, or none, is laid out
        // again
        let found = ctx.data(|d| d.get_temp::<PanelClaim>(panel_claim_id()));
        let stands = found.as_ref().is_some_and(|found| {
            pass.saturating_sub(found.pass) <= 1
                && found.id == claim.id
                && found.open == claim.open
                && found.words == claim.words
        });
        ctx.data_mut(|d| d.insert_temp(panel_claim_id(), claim));
        if !stands {
            ctx.request_discard("a screen handed the shell its panel");
        }
        let slot = ctx
            .data(|d| d.get_temp::<PanelSlot>(panel_slot_id()))
            .filter(|slot| slot.id == self.id && slot.pass == pass);
        response.open = held.unwrap_or_else(|| {
            ctx.data(|d| d.get_temp(own_open_id(self.id)))
                .unwrap_or(ctx.content_rect().width() >= PANEL_COLUMN_FROM)
        });
        let Some(slot) = slot.filter(|_| stands) else {
            return response;
        };
        let mut child = ui.new_child(
            UiBuilder::new()
                .layer_id(slot.layer)
                .max_rect(slot.area)
                .layout(Layout::top_down(Align::Min)),
        );
        child.set_clip_rect(slot.area);
        if slot.hidden {
            // shut while the strip stands: drawn unseen, so its tabs reach the strip
            child.set_invisible();
        }
        let place = if slot.sheet {
            super::panes::PanelPlace::Sheet
        } else {
            super::panes::PanelPlace::Column
        };
        super::panes::set_panel_place(&ctx, place);
        panel(&mut child);
        super::panes::set_panel_place(&ctx, super::panes::PanelPlace::Page);
        response.shown = !slot.hidden;
        response
    }
}

/// Which part of the frame [`Shell::show`] is asking for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShellPart {
    Rail,
    /// The cell at the rail's foot, level with the status line: the account.
    RailFoot,
    Top,
    Page,
    Foot,
}

/// Where the shell's rail stands, as the web's `railMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailMode {
    /// As the app holds it ([`Shell::collapsed`]).
    #[default]
    App,
    /// Narrowed to its icons at every width it stands in the frame, its mark widening it for the
    /// reader until the mode changes.
    Collapsed,
    /// Out of the frame: the top bar's menu button opens it as the drawer at every width.
    Hidden,
    /// No rail, no drawer and no menu button at any width, for a frame with no places to go.
    None,
}

/// How a phone reaches the app's places below 768, as the web's `phoneNav`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhoneNav {
    /// The whole rail behind the top bar's menu button.
    #[default]
    Drawer,
    /// The rail's first places with an icon also as a tab bar along the window's foot.
    Tabs,
}

/// The shell's ask of the rail on this pass: narrowed by `RailMode::Collapsed`, and whether the
/// reader has widened it again by its mark since.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RailAsk {
    narrowed: bool,
    widened: bool,
}

fn rail_ask_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-rail-ask")
}

fn rail_ask(ctx: &egui::Context) -> RailAsk {
    ctx.data(|d| d.get_temp(rail_ask_id())).unwrap_or_default()
}

fn set_rail_ask(ctx: &egui::Context, ask: RailAsk) {
    ctx.data_mut(|d| d.insert_temp(rail_ask_id(), ask));
}

/// One of the rail's places as the phone's tab bar draws it, handed up by the rail.
#[derive(Clone, Debug)]
struct PlaceTab {
    id: String,
    label: String,
    icon: Icon,
    dot: Option<String>,
    count: Option<u32>,
    unread: bool,
    /// The place shown, or a parent holding it.
    shown: bool,
    /// A press rather than a place: on or off, its id handed to the app.
    pressed: Option<bool>,
}

/// The rail's places handed to the shell for the phone's tab bar, and the tab pressed there for
/// the rail to take on its next draw.
#[derive(Clone, Debug, Default)]
struct Places {
    /// Whether the shell asks for them on this pass, and how many.
    asked: bool,
    count: usize,
    tabs: Vec<PlaceTab>,
    /// The unread dot's name, the rail's own word.
    unread: String,
    chosen: Option<String>,
}

fn places_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-places")
}

fn places(ctx: &egui::Context) -> Places {
    ctx.data(|d| d.get_temp(places_id())).unwrap_or_default()
}

fn set_places(ctx: &egui::Context, change: impl FnOnce(&mut Places)) {
    let mut state = places(ctx);
    change(&mut state);
    ctx.data_mut(|d| d.insert_temp(places_id(), state));
}

/// The rail's first `count` places that have an icon and lead somewhere or press, as the web's
/// `railTabs`: a parent that is no place of its own is left out.
fn place_tabs(groups: &[RailGroup], active: &str, count: usize) -> Vec<PlaceTab> {
    groups
        .iter()
        .flat_map(|group| &group.entries)
        .filter(|entry| entry.marked && (entry.entries.is_empty() || entry.page))
        .take(count)
        .map(|entry| PlaceTab {
            id: entry.id.clone(),
            label: entry.label.clone(),
            icon: entry.icon,
            dot: entry.dot.clone(),
            count: entry.count,
            unread: entry.unread,
            shown: entry.pressed.is_none()
                && (entry.id == active || entry.entries.iter().any(|child| child.id == active)),
            pressed: entry.pressed,
        })
        .collect()
}

fn desktop_id() -> egui::Id {
    egui::Id::unique("sokkel-shell-desktop")
}

/// Room at the frame's top start for the window's own buttons, where the shell stands in a desktop
/// window whose title bar is hidden (`Shell::desktop`).
fn desktop_lights(ctx: &egui::Context) -> Option<f32> {
    ctx.data(|d| d.get_temp::<Option<f32>>(desktop_id())).flatten()
}

/// A desktop window whose native title bar is hidden, its content running under where the bar
/// was, as sokkel-ui's desktop shells open theirs (Tauri's `Overlay`, Electron's `hiddenInset`):
/// the shell's top strip is then the window's title bar (`Shell::desktop`).
pub fn desktop_viewport(viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
    viewport
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
}

/// How the frame stands in a desktop window whose native title bar is hidden, after sokkel-ui's
/// `DesktopWindow`: the frame's top strip is then the window's title bar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DesktopWindow {
    /// Room at the strip's start for the window's own buttons, which macOS draws over the frame:
    /// `spacing-traffic-lights` (80) when `Some` without a width of its own. `None` off macOS.
    pub traffic_lights: Option<Option<f32>>,
}

impl DesktopWindow {
    /// The window's buttons drawn over the frame's top start on macOS, nothing elsewhere.
    pub fn native() -> Self {
        Self {
            traffic_lights: cfg!(target_os = "macos").then_some(None),
        }
    }
}

/// The frame: the rail at the start, the top bar over the page, and the status line as one bar
/// across the bottom, within the rect it is given.
pub struct Shell<'a> {
    collapsed: bool,
    /// Where the rail stands: in the frame, narrowed, behind the top bar's menu button, or nowhere.
    rail_mode: RailMode,
    /// The app gives a foot: the status line's row across the window's bottom.
    foot: bool,
    /// How a phone reaches the app's places, and how many of them its tab bar holds.
    phone_nav: PhoneNav,
    phone_tabs: usize,
    framed: bool,
    desktop: Option<DesktopWindow>,
    words: ShellWords,
    banner: Option<ShellBanner<'a>>,
    panel: Option<(PanelOpen<'a>, Option<ShellBanner<'a>>)>,
    /// The open panel kept to be drawn as a sheet over the frame once its parts are drawn.
    sheet: Option<(PanelOpen<'a>, Option<ShellBanner<'a>>)>,
    /// A screen's panel's toggle words, while a screen hands the shell its panel ([`ShellPanel`]).
    screen_words: Option<ShellPanelWords>,
    /// A screen's open column's edge and toggle, drawn over its panel once the page has drawn it.
    chrome: Option<(Rect, f32, PanelOpen<'a>)>,
    panel_width: f32,
    /// What the top bar leaves at its end for the shut panel's toggle.
    top_inset: f32,
    bottom: Option<ShellBanner<'a>>,
    /// The sizing the panel's column was laid out with on this pass.
    sizing_used: Option<PanelSizing>,
    /// Below 768 the panel's tabs stand in a strip at the foot.
    panel_strip: bool,
    /// Where the panel's strip stands on this pass, while it does: the sheet rises from it.
    strip: Option<Rect>,
    keys: ShellKeys<'a>,
}

/// The keys the shell answers: the app's bindings and the shortcuts dialog it holds.
#[derive(Default)]
struct ShellKeys<'a> {
    bindings: &'a [KeyBinding],
    ran: Option<&'a mut Vec<String>>,
    dialog: Option<(&'a mut bool, &'a [ShortcutGroup])>,
    words: Option<ShortcutsDialogWords>,
    open_shortcuts: String,
}

impl ShellKeys<'_> {
    /// Hears this pass's keys, after the page has taken its own, and draws the shortcuts dialog
    /// while it is open. `covered` says the shell's sheet or drawer stands over the page.
    fn finish(self, ctx: &egui::Context, covered: bool) {
        let ShellKeys {
            bindings,
            ran,
            dialog,
            words,
            open_shortcuts,
        } = self;
        if bindings.is_empty() && dialog.is_none() {
            return;
        }
        // the shell's own `?`, yielding to every binding of the app's, listed in the dialog
        let mut all: Vec<KeyBinding> = bindings.to_vec();
        if dialog.is_some() {
            all.push(KeyBinding::new(SHORTCUTS_ID, "?").label(open_shortcuts));
        }
        let open = dialog.as_ref().is_some_and(|(open, _)| **open);
        // quiet while the dialog is open, as under any other layer
        let heard = shortcut_pressed(ctx, &all, covered || open);
        let mut asked = false;
        let mut theirs = Vec::new();
        for id in heard {
            if id == SHORTCUTS_ID && dialog.is_some() {
                asked = true;
            } else {
                theirs.push(id);
            }
        }
        if let Some(ran) = ran {
            *ran = theirs;
        }
        if let Some((open, groups)) = dialog {
            if asked {
                *open = true;
            }
            let mut dialog = ShortcutsDialog::new(open).bindings(&all).groups(groups);
            if let Some(words) = words {
                dialog = dialog.words(words);
            }
            dialog.show(ctx);
        }
    }
}

/// The shell's own binding for `?`.
const SHORTCUTS_ID: &str = "sokkel-shell-shortcuts";

/// What a shell's banner line draws.
type ShellBanner<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

impl Default for Shell<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Shell<'a> {
    pub fn new() -> Self {
        Self {
            collapsed: false,
            rail_mode: RailMode::App,
            foot: true,
            phone_nav: PhoneNav::Drawer,
            phone_tabs: 4,
            framed: false,
            desktop: None,
            words: ShellWords::default(),
            banner: None,
            panel: None,
            sheet: None,
            screen_words: None,
            chrome: None,
            panel_width: 352.0,
            top_inset: 0.0,
            bottom: None,
            sizing_used: None,
            panel_strip: false,
            strip: None,
            keys: ShellKeys::default(),
        }
    }

    /// Below 768 the side panel's tabs stand in a strip at the window's foot, under the status
    /// line, in place of the panel's toggle, as the web's `panelStrip`: a tab raises the panel as a
    /// sheet from the strip on that tab, another tab switches the sheet to it, and the open tab, a
    /// press above the sheet or Escape lowers it. The tabs are the panel's `SidePanel`'s, drawn
    /// unseen while the sheet is down so the strip knows them.
    pub fn panel_strip(mut self, strip: bool) -> Self {
        self.panel_strip = strip;
        self
    }

    /// The keys the app binds, as the web's `useShortcuts`: heard after the page has drawn, quiet
    /// in a field and under a layer unless a binding asks, a sequence such as G then D waiting a
    /// second for its second key; the ids of those that ran this pass are put in `ran` for the app
    /// to answer. Those with a label are listed in the shortcuts dialog.
    pub fn keys(mut self, bindings: &'a [KeyBinding], ran: &'a mut Vec<String>) -> Self {
        self.keys.bindings = bindings;
        self.keys.ran = Some(ran);
        self
    }

    /// The keyboard shortcuts dialog, held by the shell and opened on `?` outside a field, as the
    /// web's `shortcuts`: it lists every key bound with a label ([`Shell::keys`]), the shell's own
    /// `?`, then `groups` for keys the app answers itself. `open` holds it, so the account menu's
    /// Keyboard shortcuts or a palette row may open it too.
    pub fn shortcuts(mut self, open: &'a mut bool, groups: &'a [ShortcutGroup]) -> Self {
        self.keys.dialog = Some((open, groups));
        self
    }

    pub fn shortcuts_words(mut self, words: ShortcutsDialogWords) -> Self {
        self.keys.words = Some(words);
        self
    }

    /// A strip docked across the whole window between the content and the status line, under the
    /// rail and the side panel, as the web's `bottom`: for what belongs to the whole app rather than
    /// one screen, such as a player. It is as tall as what it draws, measured as it is drawn, so a
    /// player grown from its top edge takes its room from the rail and the page; the rail's foot cell
    /// stays level with the status line under it.
    pub fn bottom(mut self, bottom: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.bottom = Some(Box::new(bottom));
        self
    }

    /// Draws the bottom strip standing on `floor` across `left..right`, as tall as it was when last
    /// drawn, and answers with where its top is. A strip drawn another height than it was asks for
    /// the frame to be laid out again.
    fn place_bottom(&mut self, ui: &mut Ui, left: f32, right: f32, floor: f32) -> f32 {
        let Some(bottom) = self.bottom.take() else {
            return floor;
        };
        let held_id = egui::Id::unique("sokkel-shell-bottom");
        let held: f32 = ui.ctx().data(|d| d.get_temp(held_id)).unwrap_or(0.0);
        let top = floor - held;
        let area = Rect::from_min_max(pos2(left, top), pos2(right, floor.max(top + 1.0)));
        let drawn = ui
            .scope_builder(
                UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    bottom(ui);
                },
            )
            .response
            .rect;
        let height = drawn.height().max(0.0);
        if (height - held).abs() > 0.5 {
            ui.ctx().data_mut(|d| d.insert_temp(held_id, height));
            ui.ctx().request_discard("the shell's bottom strip changed its height");
        }
        top
    }

    /// A side panel as the frame's right column while `open`, after the web's `Shell` `panel`: the
    /// window's height down to the status line, its head level with the top bar (a `SidePanel`
    /// fills it), `panel_width` wide at first (352) and dragged wider or narrower by its start edge, with the
    /// toggle that hides it in its head's corner, which sets `open` false.
    pub fn panel(mut self, open: &'a mut bool, panel: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.panel = Some((PanelOpen::App(open), Some(Box::new(panel))));
        self
    }

    /// The width the side panel opens at and a double press on its edge puts back, as the web's
    /// `SidePanel` `defaultSize`; 352 when not given.
    pub fn panel_width(mut self, width: f32) -> Self {
        self.panel_width = width;
        self
    }

    /// Draws the open side panel at the end of `column` and answers with what is left of it. Below
    /// 1024 the open panel is kept for [`Shell::place_sheet`], and the column keeps the shut
    /// panel's toggle.
    fn place_panel(&mut self, ui: &mut Ui, column: Rect) -> Rect {
        let Some((mut open, panel)) = self.panel.take() else {
            return column;
        };
        let sheet = ui.ctx().content_rect().width() < PANEL_COLUMN_FROM;
        if open.get() && sheet {
            self.panel_toggle(ui, column, None);
            self.sheet = Some((open, panel));
            return column;
        }
        if !open.get() {
            self.panel_toggle(ui, column, Some(&mut open));
            return column;
        }
        self.place_column(ui, column, open, panel)
    }

    /// The shut panel's toggle at the top bar's end, a control square 8 from the edge, the bar
    /// keeping clear of it; a press opens the panel.
    fn panel_toggle(&mut self, ui: &mut Ui, column: Rect, open: Option<&mut PanelOpen<'a>>) {
        {
            // shut, its toggle stands at the top bar's end, a control square 8 from the edge, and
            // the bar keeps clear of it
            let t = tokens(ui.ctx());
            let top = t.length("spacing-shell-top");
            let control = t.density("control");
            let toggle = Rect::from_center_size(
                pos2(column.right() - 8.0 - control / 2.0, column.top() + top / 2.0),
                vec2(control, control),
            );
            // the top bar's ground and rule under it, as the bar beside it has them
            let strip = Rect::from_min_max(
                pos2(column.right() - control - 8.0, column.top()),
                pos2(column.right(), column.top() + top),
            );
            ui.painter().rect_filled(strip, CornerRadius::ZERO, t.color("sidebar"));
            ui.painter().hline(
                strip.x_range(),
                strip.bottom() - 0.5,
                Stroke::new(1.0, t.color("border-strong")),
            );
            let hit = ui.interact(toggle, egui::Id::unique("sokkel-shell-panel-show"), Sense::click());
            // pressed while its sheet is up, named for what a press does
            let shown = open.is_none();
            let word = if shown { self.hide_word() } else { self.show_word() };
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, shown, &word));
            let ink = if hit.hovered() {
                ui.painter().rect_filled(toggle, t.radius("md"), t.color("hover"));
                t.color("foreground")
            } else if shown {
                t.color("foreground")
            } else {
                t.color("muted-foreground")
            };
            icons::paint(ui.painter(), toggle.center(), Icon::PanelRight, 16.0, ink);
            super::focus_ring(ui.painter(), &t, toggle, t.radius("md"), &hit);
            if hit.clicked()
                && let Some(open) = open
            {
                open.set(ui.ctx(), true);
            }
            self.top_inset = control + 8.0;
        }
    }

    /// The panel's sizing: what its `SidePanel` handed over on the last pass (its `min_size`,
    /// `max_size`, `resizable`, `default_size` and `size`), else 280 to 640 at `panel_width`.
    fn sizing(&mut self, ctx: &egui::Context) -> PanelSizing {
        let sizing = super::panes::panel_sizing(ctx).unwrap_or(PanelSizing {
            min: PANEL_MIN,
            max: PANEL_MAX,
            resizable: true,
            rest: None,
            held: None,
            pass: 0,
        });
        self.sizing_used = Some(sizing);
        sizing
    }

    /// The panel's width under `sizing`: the app's, the reader's last drag, or its rest.
    fn panel_width_of(&self, ctx: &egui::Context, sizing: &PanelSizing) -> f32 {
        sizing
            .held
            .or_else(|| ctx.data(|d| d.get_temp(panel_size_id())))
            .unwrap_or(sizing.rest.unwrap_or(self.panel_width))
            .clamp(sizing.min, sizing.max)
    }

    /// The open panel as the column's end, its start edge resizing it. A screen's panel is drawn
    /// by the screen into the room left for it, its edge and toggle over it once the page is drawn.
    fn place_column(
        &mut self,
        ui: &mut Ui,
        column: Rect,
        mut open: PanelOpen<'a>,
        panel: Option<ShellBanner<'_>>,
    ) -> Rect {
        let t = tokens(ui.ctx());
        let sizing = self.sizing(ui.ctx());
        let width = self
            .panel_width_of(ui.ctx(), &sizing)
            .min((column.width() - 320.0).clamp(sizing.min, sizing.max));
        let area = Rect::from_min_max(pos2(column.right() - width, column.top()), column.max);
        ui.painter().rect_filled(area, CornerRadius::ZERO, t.color("sidebar"));
        match panel {
            Some(panel) => {
                ui.scope_builder(
                    UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)),
                    |ui| {
                        ui.set_clip_rect(area.intersect(ui.clip_rect()));
                        super::panes::set_panel_place(ui.ctx(), super::panes::PanelPlace::Column);
                        panel(ui);
                        super::panes::set_panel_place(ui.ctx(), super::panes::PanelPlace::Page);
                    },
                );
                self.column_chrome(ui, area, width, &mut open, sizing);
            }
            None => {
                open.publish(ui.ctx(), area, ui.layer_id(), false, false);
                self.chrome = Some((area, width, open));
            }
        }
        Rect::from_min_max(column.min, pos2(area.left(), column.bottom()))
    }

    /// The open column's start edge and the toggle that hides it, over the panel.
    fn column_chrome(&self, ui: &mut Ui, area: Rect, width: f32, open: &mut PanelOpen<'_>, sizing: PanelSizing) {
        let t = tokens(ui.ctx());
        let size_id = panel_size_id();
        ui.painter().vline(
            area.left() + 0.5,
            area.y_range(),
            Stroke::new(1.0, t.color("border-strong")),
        );
        // the toggle that hides it, in its head's corner: a control square 8 from the window's end,
        // as the shut one stands
        let top = t.length("spacing-shell-top");
        let control = t.density("control");
        let toggle = Rect::from_center_size(
            pos2(area.right() - 8.0 - control / 2.0, area.top() + top / 2.0),
            vec2(control, control),
        );
        let hit = ui.interact(toggle, size_id.with("toggle"), Sense::click());
        let word = self.hide_word();
        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, true, &word));
        if hit.hovered() {
            ui.painter().rect_filled(toggle, t.radius("md"), t.color("hover"));
        }
        // the open panel's toggle is in the foreground's ink
        icons::paint(
            ui.painter(),
            toggle.center(),
            Icon::PanelRight,
            16.0,
            t.color("foreground"),
        );
        super::focus_ring(ui.painter(), &t, toggle, t.radius("md"), &hit);
        if hit.clicked() {
            open.set(ui.ctx(), false);
        }
        if !sizing.resizable {
            return;
        }
        // its start edge drags it wider or narrower, the arrows move it 16 a press (ArrowLeft wider),
        // Home and End go to the ends, and Enter or a double press puts back its width; a 2 wide
        // primary line shows while it is hovered, focused or dragged
        let next = super::panes::panel_resize_edge(
            ui,
            size_id.with("edge"),
            area.left(),
            area.y_range(),
            width,
            (sizing.min, sizing.max),
            -1.0,
            &self.words.resize_panel,
        );
        if let Some(next) = next {
            let rest = sizing.rest.unwrap_or(self.panel_width).clamp(sizing.min, sizing.max);
            if sizing.held.is_some() {
                // the app holds the width: its panel hears the new one on the next pass
                super::panes::answer_panel_size(ui.ctx(), next.unwrap_or(rest));
                ui.ctx().request_discard("the side panel's held width changed");
            }
            ui.ctx().data_mut(|d| match next {
                Some(width) => {
                    d.insert_temp(size_id, width);
                }
                None => d.remove::<f32>(size_id),
            });
        }
    }

    /// The panel's tabs as a strip at the window's foot, after sokkel-ui's `PanelTabStrip`: a rule
    /// over the sidebar's ground, the tabs side by side 4 apart, each a finger tall or more, its
    /// icon over its label; the open tab on `secondary` in the foreground's ink at 500, the others
    /// muted until the pointer is over them. A press raises the sheet on that tab, the open tab
    /// lowers it, and the arrows, Home and End move between the tabs without pressing them.
    fn panel_strip_tabs(&self, ui: &mut Ui, strip: Rect, tabs: &super::panes::StripTabs, open: &mut PanelOpen<'_>) {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        ui.painter().rect_filled(strip, CornerRadius::ZERO, t.color("sidebar"));
        ui.painter().hline(
            strip.x_range(),
            strip.top() + 0.5,
            Stroke::new(1.0, t.color("border-strong")),
        );
        let id = egui::Id::unique("sokkel-shell-panel-strip");
        let list = ui.interact(strip, id, Sense::hover());
        list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TabList, true, &self.words.panel_tabs));
        // padded 8 across and 6 down, the tabs sharing the room 4 apart
        let inner = Rect::from_min_max(strip.min + vec2(8.0, 6.0), strip.max - vec2(8.0, 6.0));
        let count = tabs.labels.len();
        let gap = 4.0;
        let width = ((inner.width() - gap * (count - 1) as f32) / count as f32).max(t.length("spacing-finger"));
        let is_open = open.get();
        let mut pressed = None;
        let mut focus = None;
        for (index, label) in tabs.labels.iter().enumerate() {
            let rect = Rect::from_min_size(
                pos2(inner.left() + index as f32 * (width + gap), inner.top()),
                vec2(width, inner.height()),
            );
            let hit = ui.interact(rect, id.with(index), Sense::click());
            let on = is_open && index == tabs.active;
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, label));
            if on {
                ui.painter().rect_filled(rect, t.radius("md"), t.color("secondary"));
            } else if hit.hovered() {
                ui.painter().rect_filled(rect, t.radius("md"), t.color("hover"));
            }
            let ink = if on || hit.hovered() {
                t.color("foreground")
            } else {
                t.color("muted-foreground")
            };
            let icon = tabs.icons.get(index).copied().flatten();
            let role = if icon.is_some() { TextRole::Help } else { TextRole::Body };
            let mut rich = role.rich(&t, label);
            if on {
                rich = rich.variation("wght", t.weight(crate::Weight::Medium));
            }
            let words = WidgetText::from(rich).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (rect.width() - 8.0).max(1.0),
                role.font(&t),
            );
            // the icon at 20 over the label, 2 apart, the two centered in the tab
            let tall = words.size().y + icon.map_or(0.0, |_| 20.0 + 2.0);
            let mut y = rect.center().y - tall / 2.0;
            if let Some(icon) = icon {
                icons::paint(ui.painter(), pos2(rect.center().x, y + 10.0), icon, 20.0, ink);
                y += 22.0;
            }
            ui.painter()
                .galley(pos2(rect.center().x - words.size().x / 2.0, y), words, ink);
            super::focus_ring(ui.painter(), &t, rect, t.radius("md"), &hit);
            if hit.has_focus() {
                ui.input_mut(|i| {
                    if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                        focus = Some((index + 1) % count);
                    } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                        focus = Some((index + count - 1) % count);
                    } else if super::take_key(i, egui::Key::Home) {
                        focus = Some(0);
                    } else if super::take_key(i, egui::Key::End) {
                        focus = Some(count - 1);
                    }
                });
            }
            if hit.clicked() {
                pressed = Some(index);
            }
        }
        if let Some(next) = focus {
            ctx.memory_mut(|m| m.request_focus(id.with(next)));
        }
        if let Some(index) = pressed {
            if is_open && index == tabs.active {
                open.set(&ctx, false);
            } else {
                if index != tabs.active {
                    super::panes::choose_strip_tab(&ctx, index);
                }
                if is_open {
                    ctx.request_discard("the shell's strip chose another tab");
                } else {
                    open.set(&ctx, true);
                }
            }
        }
    }

    /// The shut panel drawn unseen where its sheet would stand, so its `SidePanel` hands the shell
    /// its tabs for the strip; a screen's panel is told to draw unseen.
    fn draw_unseen(&self, ui: &mut Ui, rect: Rect, open: &PanelOpen<'_>, panel: Option<ShellBanner<'_>>) {
        let t = tokens(ui.ctx());
        let area = Rect::from_min_max(pos2(rect.left(), rect.top() + t.length("spacing-shell-top")), rect.max);
        match panel {
            Some(panel) => {
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(area)
                        .layout(Layout::top_down(Align::Min))
                        .invisible(),
                    |ui| {
                        super::panes::set_panel_place(ui.ctx(), super::panes::PanelPlace::Sheet);
                        panel(ui);
                        super::panes::set_panel_place(ui.ctx(), super::panes::PanelPlace::Page);
                    },
                );
            }
            None => open.publish(ui.ctx(), area, ui.layer_id(), true, true),
        }
    }

    /// Below 1024 the open panel as a sheet over the frame, from the window's end, after the web's
    /// shell sheet: on a scrim a press on which (or Escape) lowers it, the panel's width at most 48
    /// short of the window's far edge, on the sidebar's ground with the popups' elevation, and no
    /// start edge or resize edge; the panel's head names the shown tab.
    fn place_sheet(&mut self, ctx: &egui::Context, rect: Rect) {
        let Some((mut open, panel)) = self.sheet.take() else {
            return;
        };
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            open.set(ctx, false);
            return;
        }
        // a screen's sheet was laid before the page, which drew the panel into it
        if panel.is_some() {
            self.draw_sheet(ctx, rect, &mut open, panel);
        }
    }

    /// A screen's open sheet laid before the page, so the screen draws its panel over the sheet's
    /// ground.
    fn lay_screen_sheet(&mut self, ctx: &egui::Context, rect: Rect) {
        if let Some((mut open, panel)) = self.sheet.take() {
            if panel.is_none() {
                self.draw_sheet(ctx, rect, &mut open, None);
            }
            self.sheet = Some((open, panel));
        }
    }

    /// The sheet: the scrim, the sheet's ground, and the panel in it (or the room a screen's panel
    /// is drawn into).
    fn draw_sheet(&self, ctx: &egui::Context, rect: Rect, open: &mut PanelOpen<'_>, panel: Option<ShellBanner<'_>>) {
        let t = tokens(ctx);
        let sizing = super::panes::panel_sizing(ctx).unwrap_or(PanelSizing {
            min: PANEL_MIN,
            max: PANEL_MAX,
            resizable: true,
            rest: None,
            held: None,
            pass: 0,
        });
        let width = self.panel_width_of(ctx, &sizing).min(rect.width() - 48.0);
        let hide = self.hide_word();
        egui::Area::new(egui::Id::unique("sokkel-shell-sheet"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let scrim = ui.interact(rect, egui::Id::unique("sokkel-shell-sheet-scrim"), Sense::click());
                scrim.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hide));
                ui.painter().rect_filled(rect, CornerRadius::ZERO, t.color("scrim"));
                if scrim.clicked() {
                    open.set(ctx, false);
                }
                // from the strip, the sheet rises across the window under the top bar, its top
                // corners rounded; else it slides in from the window's end
                let (area, corners) = if self.strip.is_some() {
                    let radius = t.radius("surface");
                    (
                        Rect::from_min_max(pos2(rect.left(), rect.top() + t.length("spacing-shell-top")), rect.max),
                        CornerRadius {
                            nw: radius.nw,
                            ne: radius.ne,
                            sw: 0,
                            se: 0,
                        },
                    )
                } else {
                    (
                        Rect::from_min_max(pos2(rect.right() - width, rect.top()), rect.max),
                        CornerRadius::ZERO,
                    )
                };
                // risen from the strip, its shadow stays above the strip, which stands in front
                if self.strip.is_some() {
                    ui.set_clip_rect(rect);
                }
                let shadow = t.shadow("elevation-pop");
                ui.painter().add(shadow.as_shape(area, corners));
                ui.painter().rect_filled(area, corners, t.color("sidebar"));
                // the panel's own presses stay with it, not the scrim under it
                let _ = ui.interact(area, egui::Id::unique("sokkel-shell-sheet-ground"), Sense::click());
                match panel {
                    Some(panel) => {
                        ui.scope_builder(
                            UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)),
                            |ui| {
                                ui.set_clip_rect(area);
                                super::panes::set_panel_place(ui.ctx(), super::panes::PanelPlace::Sheet);
                                panel(ui);
                                super::panes::set_panel_place(ui.ctx(), super::panes::PanelPlace::Page);
                            },
                        );
                    }
                    None => open.publish(ctx, area, ui.layer_id(), true, false),
                }
            });
    }

    /// The panel's toggle's name while it is shut: a screen's panel's words, or the shell's.
    fn show_word(&self) -> String {
        self.screen_words
            .as_ref()
            .map_or_else(|| self.words.show_panel.clone(), |w| w.show.clone())
    }

    /// The panel's toggle's name while it is open, and the scrim's beside its sheet.
    fn hide_word(&self) -> String {
        self.screen_words
            .as_ref()
            .map_or_else(|| self.words.hide_panel.clone(), |w| w.hide.clone())
    }

    /// A screen's panel stands in place of the app's while one is handed over ([`ShellPanel`]):
    /// the shell takes the claim the page made on the last pass.
    fn take_screen_panel(&mut self, ctx: &egui::Context) {
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| d.insert_temp(shell_pass_id(), pass));
        ctx.data_mut(|d| d.remove::<PanelSlot>(panel_slot_id()));
        let Some(claim) = current_claim(ctx) else {
            return;
        };
        let open = claim.open.unwrap_or_else(|| {
            ctx.data(|d| d.get_temp(own_open_id(claim.id)))
                .unwrap_or(ctx.content_rect().width() >= PANEL_COLUMN_FROM)
        });
        self.screen_words = Some(claim.words.clone());
        self.panel = Some((
            PanelOpen::Screen {
                id: claim.id,
                open,
                held: claim.open.is_some(),
            },
            None,
        ));
    }

    /// After the page: a screen's column's edge and toggle over its panel, and a screen gone since
    /// the last pass lays the frame out again without its panel.
    fn finish_screen_panel(&mut self, ui: &mut Ui) {
        if let Some((area, width, mut open)) = self.chrome.take() {
            let sizing = self.sizing_used.unwrap_or_else(|| self.sizing(ui.ctx()));
            self.column_chrome(ui, area, width, &mut open, sizing);
        }
        let ctx = ui.ctx();
        if self.screen_words.is_some()
            && ctx
                .data(|d| d.get_temp::<PanelClaim>(panel_claim_id()))
                .is_none_or(|claim| claim.pass != ctx.cumulative_pass_nr())
        {
            ctx.request_discard("a screen's panel went away");
        }
    }

    /// A line across the page's column between the top bar and the page, such as a `Banner` saying
    /// the server is not answering, as the web's `banner`: the page stands under it.
    pub fn banner(mut self, banner: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.banner = Some(Box::new(banner));
        self
    }

    /// Draws the banner across the top of `page` and answers with the page under it.
    fn place_banner(&mut self, ui: &mut Ui, page: Rect) -> Rect {
        let Some(banner) = self.banner.take() else {
            return page;
        };
        let drawn = ui
            .scope_builder(
                UiBuilder::new().max_rect(page).layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_clip_rect(page.intersect(ui.clip_rect()));
                    ui.spacing_mut().item_spacing.y = 0.0;
                    banner(ui);
                },
            )
            .response
            .rect;
        Rect::from_min_max(pos2(page.left(), drawn.bottom().min(page.bottom())), page.max)
    }

    /// The frame stands in a desktop window whose native title bar is hidden (eframe's
    /// `with_titlebar_shown(false)` and `with_fullsize_content_view(true)`): its top strip, the
    /// rail's head and the top bar, is the window's title bar, dragged to move the window and
    /// double-clicked to zoom it, and with `traffic_lights` the rail's head leaves room at its start
    /// for the window's own buttons.
    pub fn desktop(mut self, desktop: DesktopWindow) -> Self {
        self.desktop = Some(desktop);
        self
    }

    pub fn words(mut self, words: ShellWords) -> Self {
        self.words = words;
        self
    }

    /// Whether the frame has a rail, as the web's `rail={null}` with `railMode="none"` leaves it
    /// out: without one the top bar, the page and the status line span the window, no part is
    /// asked for `ShellPart::Rail` or `ShellPart::RailFoot`, and a phone's top bar has no menu.
    /// `rail(false)` is `rail_mode(RailMode::None)`.
    pub fn rail(mut self, rail: bool) -> Self {
        if !rail {
            self.rail_mode = RailMode::None;
        } else if self.rail_mode == RailMode::None {
            self.rail_mode = RailMode::App;
        }
        self
    }

    /// Where the rail stands whatever the app holds, as the web's `railMode`: `Collapsed` narrows
    /// it to its icons at every width it stands in the frame, its mark widening it for the reader
    /// until the mode changes; `Hidden` leaves it out of the frame, the top bar's menu button
    /// opening it as the drawer at every width; `None` draws no rail, no drawer and no menu button.
    pub fn rail_mode(mut self, mode: RailMode) -> Self {
        self.rail_mode = mode;
        self
    }

    /// Whether the app gives a foot, the status line it draws in `ShellPart::Foot` (the default).
    /// Without one, as the web's shell with no `foot`, there is no strip and no foot row: the
    /// rail's foot cell (`ShellPart::RailFoot`) stands at the rail's own foot, the content (or the
    /// bottom strip) reaches the window's bottom edge, and `ShellPart::Foot` is not asked for. The
    /// page keeps its place as the foot comes and goes.
    pub fn foot(mut self, foot: bool) -> Self {
        self.foot = foot;
        self
    }

    /// How a phone reaches the app's places below 768, as the web's `phoneNav`: with
    /// [`PhoneNav::Tabs`] the rail's first places that have an icon also stand as a tab bar along
    /// the window's foot, under the status line and the panel's strip, each its icon over its
    /// label, the place shown on the accent's wash; the whole rail, the account with it, stays in
    /// the drawer. The bar is fed from the [`Rail`] drawn in `ShellPart::Rail`, so the app names its
    /// places once: a tab sets the rail's active place, or hands a press to [`Rail::presses`].
    pub fn phone_nav(mut self, nav: PhoneNav) -> Self {
        self.phone_nav = nav;
        self
    }

    /// How many of the rail's places the phone's tab bar holds, as the web's `phoneTabs` (4).
    pub fn phone_tabs(mut self, count: usize) -> Self {
        self.phone_tabs = count;
        self
    }

    /// Whether the rail stands in the frame, beside the page, outside the drawer.
    fn rail_in_frame(&self) -> bool {
        matches!(self.rail_mode, RailMode::App | RailMode::Collapsed)
    }

    /// Whether there is a rail at all, in the frame or as the drawer.
    fn has_rail(&self) -> bool {
        self.rail_mode != RailMode::None
    }

    /// Lay the frame out for a collapsed rail.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// An edge around the whole frame, for a frame drawn inside a page (a story) rather than a window.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Fill the whole window with the frame, to its edges, whatever margin the `Ui` it is given has:
    /// an app's frame.
    pub fn show_window(self, ui: &mut Ui, part: impl FnMut(ShellPart, &mut Ui)) {
        let window = ui.ctx().content_rect();
        let mut child = ui.new_child(UiBuilder::new().max_rect(window).layout(Layout::top_down(Align::Min)));
        child.set_clip_rect(window);
        self.show(&mut child, window, part);
    }

    /// Fill `rect` with the frame, asking `part` to draw each piece in its place.
    pub fn show(mut self, ui: &mut Ui, rect: Rect, mut part: impl FnMut(ShellPart, &mut Ui)) {
        self.take_screen_panel(ui.ctx());
        let mut keys = std::mem::take(&mut self.keys);
        keys.open_shortcuts = self.words.open_shortcuts.clone();
        {
            let t = tokens(ui.ctx());
            let top = t.length("spacing-shell-top");
            // in a desktop window the top strip is its title bar: sensed before the parts, so every
            // control drawn in the strip after it takes its own presses
            let room = self
                .desktop
                .and_then(|d| d.traffic_lights)
                .map(|room| room.unwrap_or_else(|| t.length("spacing-traffic-lights")));
            ui.ctx().data_mut(|d| d.insert_temp(desktop_id(), room));
            if self.desktop.is_some() {
                let strip = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + top));
                let title = ui.interact(strip, desktop_id().with("strip"), Sense::click_and_drag());
                if title.double_clicked() {
                    let zoomed = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!zoomed));
                } else if title.drag_started() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            }
        }
        // the rail narrowed by the mode, until the reader widens it by its mark
        let ask = rail_ask(ui.ctx());
        let narrowed = self.rail_mode == RailMode::Collapsed;
        let ask = RailAsk {
            narrowed,
            widened: narrowed && ask.widened,
        };
        set_rail_ask(ui.ctx(), ask);
        let collapsed = if ask.narrowed { !ask.widened } else { self.collapsed };
        set_places(ui.ctx(), |p| p.asked = false);
        if is_phone(ui.ctx()) {
            let ctx = ui.ctx().clone();
            let covered = self.show_phone(ui, rect, part);
            keys.finish(&ctx, covered);
            set_rail_ask(
                &ctx,
                RailAsk {
                    narrowed: false,
                    ..rail_ask(&ctx)
                },
            );
            return;
        }
        // hidden, the rail is the drawer at every width; else the drawer is a phone's alone
        let hidden = self.rail_mode == RailMode::Hidden;
        if !hidden {
            set_drawer(ui.ctx(), |d| d.open = false);
        }
        let t = tokens(ui.ctx());
        let foot = t.length("spacing-shell-foot");
        let top = t.length("spacing-shell-top");
        let in_frame = self.rail_in_frame();
        let rail_width = if in_frame {
            Rail::width_in(ui.ctx(), collapsed)
        } else {
            0.0
        };
        // with a foot, its row across the window's bottom; without, none
        let foot_row = if self.foot { foot } else { 0.0 };
        // the bottom strip across the window over the foot row, the rail and the column over it
        let floor = self.place_bottom(ui, rect.left(), rect.right(), rect.bottom() - foot_row);
        // with a foot the rail runs to the bottom strip, its foot cell level with the status line
        // under the page; without one the cell stands at the rail's own foot, on the strip
        let (rail, rail_foot) = if self.foot {
            (
                Rect::from_min_max(rect.min, pos2(rect.left() + rail_width, floor)),
                Rect::from_min_max(
                    pos2(rect.left(), rect.bottom() - foot),
                    pos2(rect.left() + rail_width, rect.bottom()),
                ),
            )
        } else {
            (
                Rect::from_min_max(rect.min, pos2(rect.left() + rail_width, floor - foot)),
                Rect::from_min_max(pos2(rect.left(), floor - foot), pos2(rect.left() + rail_width, floor)),
            )
        };
        // the content's column, less the side panel at its end while it is open
        let column = Rect::from_min_max(pos2(rail.right(), rect.top()), pos2(rect.right(), floor));
        let column = self.place_panel(ui, column);
        let top_bar = Rect::from_min_max(column.min, pos2(column.right() - self.top_inset, rect.top() + top));
        let page = Rect::from_min_max(pos2(column.left(), top_bar.bottom()), column.max);
        ui.painter()
            .rect_filled(page, CornerRadius::ZERO, t.color("background"));
        let page = self.place_banner(ui, page);
        // the page's scroller keeps a thin track at its end whether or not it scrolls, as the web's
        // `scrollbar-gutter: stable` with a `scrollbar-width` bar: its content stands that short of
        // the window's edge
        let page_content = Rect::from_min_max(page.min, pos2(page.right() - scroll_gutter(&t), page.bottom()));
        let foot_strip = Rect::from_min_max(pos2(rail.right(), rect.bottom() - foot), rect.max);
        ui.painter()
            .rect_filled(page, CornerRadius::ZERO, t.color("background"));
        // the rail's foot cell on the rail's ground, whatever an app puts in it, or none
        if in_frame {
            ui.painter()
                .rect_filled(rail_foot, CornerRadius::ZERO, t.color("sidebar"));
        }
        // hidden, the top bar's menu button at its start opens the rail as the drawer
        let top_row = if hidden {
            ui.painter()
                .rect_filled(top_bar, CornerRadius::ZERO, t.color("sidebar"));
            let control = t.density("control");
            let row = self.menu_button(ui, top_bar, control);
            ui.painter().hline(
                top_bar.left()..=row.left(),
                top_bar.bottom() - 0.5,
                Stroke::new(1.0, t.color("border-strong")),
            );
            row
        } else {
            top_bar
        };
        let mut drawn: Vec<(ShellPart, Rect)> = Vec::new();
        if in_frame {
            drawn.push((ShellPart::Rail, rail));
            drawn.push((ShellPart::RailFoot, rail_foot));
        }
        drawn.push((ShellPart::Top, top_row));
        drawn.push((ShellPart::Page, page_content));
        if self.foot {
            drawn.push((ShellPart::Foot, foot_strip));
        }
        self.lay_screen_sheet(ui.ctx(), rect);
        for (which, area) in drawn {
            draw_part(ui, which, area, &mut part);
        }
        if self.framed {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, t.color("border-strong")),
                egui::StrokeKind::Inside,
            );
        }
        self.finish_screen_panel(ui);
        self.check_sizing(ui.ctx());
        ui.allocate_rect(rect, Sense::hover());
        let mut covered = self.sheet.is_some();
        self.place_sheet(ui.ctx(), rect);
        if hidden {
            covered |= self.place_drawer(ui, rect, &mut part);
        }
        keys.finish(ui.ctx(), covered);
        // a rail drawn outside the frame is not narrowed by it
        set_rail_ask(
            ui.ctx(),
            RailAsk {
                narrowed: false,
                ..rail_ask(ui.ctx())
            },
        );
    }

    /// A panel whose options changed since the column was laid out has the frame laid out again.
    fn check_sizing(&self, ctx: &egui::Context) {
        let Some(used) = self.sizing_used else {
            return;
        };
        if let Some(now) = super::panes::panel_sizing(ctx)
            && now.pass == ctx.cumulative_pass_nr()
            && !now.same(&used)
        {
            ctx.request_discard("the side panel's options changed");
        }
    }

    /// Below 768: no rail in the frame; the top bar, the page and the status line across the
    /// window, and the top bar's menu button opening the rail as a drawer over them, expanded, with
    /// the account at its foot. A press on the scrim, Escape, the drawer's close or a place chosen
    /// in it closes it. With `PhoneNav::Tabs` the rail's first places stand as a tab bar along the
    /// window's foot, under the status line and the panel's strip.
    fn show_phone(mut self, ui: &mut Ui, rect: Rect, mut part: impl FnMut(ShellPart, &mut Ui)) -> bool {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        let foot = if self.foot { t.length("spacing-shell-foot") } else { 0.0 };
        let top = t.length("spacing-shell-top");
        let finger = t.length("spacing-finger");
        let top_bar = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + top));
        // with the phone's tabs, the rail hands up its places, drawn unseen while the drawer is shut
        let tabbing = self.phone_nav == PhoneNav::Tabs && self.has_rail();
        if tabbing {
            let count = self.phone_tabs;
            set_places(&ctx, |p| {
                p.asked = true;
                p.count = count;
            });
            if !drawer(&ctx).open {
                let unseen = Rect::from_min_size(rect.min, vec2(Rail::width(false), rect.height()));
                ui.scope_builder(
                    UiBuilder::new()
                        .id_salt("sokkel-shell-places-unseen")
                        .max_rect(unseen)
                        .layout(Layout::top_down(Align::Min))
                        .invisible(),
                    |ui| {
                        ui.set_clip_rect(unseen);
                        part(ShellPart::Rail, ui);
                    },
                );
            }
        }
        let place_tabs = if tabbing { places(&ctx).tabs } else { Vec::new() };
        // the tab bar: a rule, then the tabs `spacing-shell-tabs` tall
        let tabs_height = if place_tabs.is_empty() {
            0.0
        } else {
            1.0 + t.length("spacing-shell-tabs")
        };
        let tab_bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - tabs_height), rect.max);
        // with the panel's strip, its tabs stand at the window's foot under the status line
        let stripped = self.panel.is_some() && self.panel_strip;
        let tabs = stripped
            .then(|| super::panes::strip_tabs(&ctx))
            .flatten()
            .filter(|tabs| !tabs.labels.is_empty());
        let strip_height = if tabs.is_some() {
            t.length("spacing-shell-tabs")
        } else {
            0.0
        };
        let strip = Rect::from_min_max(
            pos2(rect.left(), tab_bar.top() - strip_height),
            pos2(rect.right(), tab_bar.top()),
        );
        let rect_above = Rect::from_min_max(rect.min, pos2(rect.right(), strip.top()));
        let floor = self.place_bottom(ui, rect.left(), rect.right(), strip.top() - foot);
        let page = Rect::from_min_max(pos2(rect.left(), top_bar.bottom()), pos2(rect.right(), floor));
        ui.painter()
            .rect_filled(page, CornerRadius::ZERO, t.color("background"));
        let page = self.place_banner(ui, page);
        let page_content = Rect::from_min_max(page.min, pos2(page.right() - scroll_gutter(&t), page.bottom()));
        let foot_strip = Rect::from_min_max(pos2(rect.left(), strip.top() - foot), pos2(rect.right(), strip.top()));
        ui.painter()
            .rect_filled(page, CornerRadius::ZERO, t.color("background"));
        // the top bar's ground and rule under the menu button, then its own row after it, 8 on
        ui.painter()
            .rect_filled(top_bar, CornerRadius::ZERO, t.color("sidebar"));
        // the panel's toggle at the bar's end, or its strip at the foot; open, the panel is a sheet
        // over the frame, rising from the strip while it stands
        if let Some((mut open, panel)) = self.panel.take() {
            match &tabs {
                Some(tabs) => self.panel_strip_tabs(ui, strip, tabs, &mut open),
                None if open.get() => self.panel_toggle(ui, rect, None),
                None => self.panel_toggle(ui, rect, Some(&mut open)),
            }
            if open.get() {
                self.sheet = Some((open, panel));
            } else if stripped {
                // shut, the panel is drawn unseen, so its tabs reach the strip
                self.draw_unseen(ui, rect_above, &open, panel);
                if tabs.is_none() && super::panes::strip_tabs(&ctx).is_some() {
                    ctx.request_discard("the side panel's tabs reached the shell's strip");
                }
            }
        }
        self.strip = tabs.is_some().then_some(strip);
        if !place_tabs.is_empty() {
            self.place_tab_bar(ui, tab_bar, &place_tabs);
        }
        self.lay_screen_sheet(&ctx, rect_above);
        let top_bar = Rect::from_min_max(top_bar.min, pos2(top_bar.right() - self.top_inset, top_bar.bottom()));
        // without a rail there is no drawer to open: the bar's own row starts where the menu would
        let row = if self.has_rail() {
            self.menu_button(ui, top_bar, finger)
        } else {
            let start = desktop_lights(&ctx).unwrap_or(12.0).max(12.0);
            Rect::from_min_max(pos2(top_bar.left() + start - 12.0, top_bar.top()), top_bar.max)
        };
        let mut drawn = vec![(ShellPart::Top, row), (ShellPart::Page, page_content)];
        if self.foot {
            drawn.push((ShellPart::Foot, foot_strip));
        }
        for (which, area) in drawn {
            draw_part(ui, which, area, &mut part);
        }
        ui.painter().hline(
            top_bar.x_range(),
            top_bar.bottom() - 0.5,
            Stroke::new(1.0, t.color("border-strong")),
        );
        self.finish_screen_panel(ui);
        self.check_sizing(&ctx);
        ui.allocate_rect(rect, Sense::hover());
        let sheet = self.sheet.is_some();
        self.place_sheet(&ctx, rect_above);
        self.place_drawer(ui, rect, &mut part) || sheet
    }

    /// The top bar's menu button, `side` square, at the bar's start (after the window's buttons
    /// where they stand over it), as the rail's head control looks, opening the drawer; answers with
    /// the bar's own row after it, 8 on.
    fn menu_button(&self, ui: &mut Ui, top_bar: Rect, side: f32) -> Rect {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        let start = desktop_lights(&ctx).unwrap_or(12.0).max(12.0);
        let menu = Rect::from_min_size(
            pos2(top_bar.left() + start, top_bar.center().y - side / 2.0),
            vec2(side, side),
        );
        let menu_hit = ui.interact(menu, drawer_id().with("menu"), Sense::click());
        menu_hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.menu));
        let open = drawer(&ctx).open;
        ctx.accesskit_node_builder(menu_hit.id, |node| node.set_expanded(open));
        // as the rail's head control looks, on a phone a finger square with its focus outline inside
        if is_phone(&ctx) {
            phone_control(ui.painter(), &t, menu, &menu_hit, Icon::Menu);
        } else {
            frame_control(ui.painter(), &t, menu, &menu_hit, Icon::Menu);
        }
        if menu_hit.clicked() {
            set_drawer(&ctx, |d| d.open = true);
        }
        Rect::from_min_max(pos2(menu.right() + 8.0 - 12.0, top_bar.top()), top_bar.max)
    }

    /// The rail as the drawer over the frame while it is open: the scrim, a press on which closes
    /// it, and the rail expanded the window's height, its account at the foot. Escape closes it.
    /// Answers whether it stands over the page.
    fn place_drawer(&self, ui: &mut Ui, rect: Rect, part: &mut impl FnMut(ShellPart, &mut Ui)) -> bool {
        let ctx = ui.ctx().clone();
        if !self.has_rail() || !drawer(&ctx).open {
            return false;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            set_drawer(&ctx, |d| d.open = false);
            return true;
        }
        let t = tokens(&ctx);
        let foot = t.length("spacing-shell-foot");
        egui::Area::new(drawer_id().with("area"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(&ctx, |ui| {
                // the scrim over the frame, a press on it closing the drawer
                let scrim = ui.interact(rect, drawer_id().with("scrim"), Sense::click());
                scrim.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.close));
                ui.painter().rect_filled(rect, CornerRadius::ZERO, t.color("scrim"));
                if scrim.clicked() {
                    set_drawer(&ctx, |d| d.open = false);
                }
                // the drawer: the rail expanded, the window's height, its account at the foot
                let width = Rail::width(false);
                let panel = Rect::from_min_size(rect.min, vec2(width, rect.height()));
                // the drawer wears the popups' elevation, as the web's `shadow-pop`
                let shadow = t.shadow("elevation-pop");
                ui.painter().add(shadow.as_shape(panel, CornerRadius::ZERO));
                ui.painter().rect_filled(panel, CornerRadius::ZERO, t.color("sidebar"));
                let rail = Rect::from_min_max(panel.min, pos2(panel.right(), panel.bottom() - foot));
                let rail_foot = Rect::from_min_max(pos2(panel.left(), panel.bottom() - foot), panel.max);
                set_drawer(&ctx, |d| d.drawing = true);
                for (which, area) in [(ShellPart::Rail, rail), (ShellPart::RailFoot, rail_foot)] {
                    ui.scope_builder(
                        UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)),
                        |ui| {
                            ui.set_clip_rect(area);
                            part(which, ui);
                        },
                    );
                }
                set_drawer(&ctx, |d| d.drawing = false);
                ui.painter().hline(
                    panel.x_range(),
                    rail_foot.top() + 0.5,
                    Stroke::new(1.0, t.color("border-strong")),
                );
            });
        true
    }

    /// The phone's tab bar of the rail's first places, after the web's `RailTabs`: a rule on the
    /// sidebar's ground, then the tabs sharing the row 8 in and 4 apart, each a finger tall or more,
    /// its icon in a 48 by 28 tile over its label in `text-xs`; the place shown on
    /// `sidebar-accent` with its label medium in the foreground, a pressed press's icon in the
    /// accent, a count or the unread dot at the tile's corner. A tab is handed to the rail, which
    /// takes it on its next draw: the frame is laid out again at once.
    fn place_tab_bar(&self, ui: &mut Ui, bar: Rect, tabs: &[PlaceTab]) {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        ui.painter().rect_filled(bar, CornerRadius::ZERO, t.color("sidebar"));
        ui.painter().hline(
            bar.x_range(),
            bar.top() + 0.5,
            Stroke::new(1.0, t.color("border-strong")),
        );
        let id = egui::Id::unique("sokkel-shell-place-tabs");
        let nav = ui.interact(bar, id, Sense::hover());
        nav.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &self.words.places));
        ctx.accesskit_node_builder(nav.id, |node| {
            node.set_role(egui::accesskit::Role::Navigation);
            node.set_label(self.words.places.clone());
        });
        let unread = places(&ctx).unread;
        let inner = Rect::from_min_max(bar.min + vec2(8.0, 1.0 + 4.0), bar.max - vec2(8.0, 4.0));
        let count = tabs.len();
        let gap = 4.0;
        let width = ((inner.width() - gap * (count - 1) as f32) / count as f32).max(1.0);
        let small = t.text("xs");
        let mut chosen = None;
        for (index, tab) in tabs.iter().enumerate() {
            let rect = Rect::from_min_size(
                pos2(inner.left() + index as f32 * (width + gap), inner.top()),
                vec2(width, inner.height().max(t.length("spacing-finger"))),
            );
            let hit = ui.interact(rect, id.with(&tab.id), Sense::click());
            let pressed = tab.pressed == Some(true);
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Link, true, tab.shown || pressed, &tab.label));
            let hovered = hit.hovered();
            // the tile and the label, 2 apart, centered in the tab
            let tall = 28.0 + 2.0 + small.line_height;
            let top = rect.center().y - tall / 2.0;
            let tile = Rect::from_center_size(pos2(rect.center().x, top + 14.0), vec2(48.0, 28.0));
            if tab.shown {
                ui.painter()
                    .rect_filled(tile, t.radius("md"), t.color("sidebar-accent"));
            } else if hovered {
                ui.painter().rect_filled(tile, t.radius("md"), t.color("hover"));
            }
            let ink = if tab.shown {
                t.color("sidebar-accent-foreground")
            } else if pressed {
                t.color("sidebar-primary")
            } else if hovered {
                t.color("foreground")
            } else {
                t.color("muted-foreground")
            };
            match &tab.dot {
                Some(token) => {
                    ui.painter().circle_filled(tile.center(), 5.0, t.color(token));
                }
                None => icons::paint(ui.painter(), tile.center(), tab.icon, 20.0, ink),
            }
            // a count at the icon's corner, or else the unread dot
            let icon_box = Rect::from_center_size(tile.center(), vec2(20.0, 20.0)).expand(4.0);
            if let Some(count) = tab.count.filter(|count| *count > 0) {
                corner_count(ui, ui.painter(), &t, icon_box, count);
            } else if tab.unread {
                let center = pos2(tile.right() - 10.0 - 4.0, tile.top() + 2.0 + 4.0);
                unread_dot(ui, ui.painter(), &t, hit.id.with("unread"), center, true, &unread);
            }
            let strong = tab.shown || pressed;
            let rich = egui::RichText::new(&tab.label)
                .size(small.size)
                .line_height(Some(small.line_height))
                .variation("wght", if strong { t.weight(crate::Weight::Medium) } else { 400.0 });
            let label = WidgetText::from(rich).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (rect.width() - 4.0).max(1.0),
                TextRole::Help.font(&t),
            );
            let label_ink = if strong || hovered {
                t.color("foreground")
            } else {
                t.color("muted-foreground")
            };
            ui.painter().galley(
                pos2(rect.center().x - label.size().x / 2.0, tile.bottom() + 2.0),
                label,
                label_ink,
            );
            super::focus_ring(ui.painter(), &t, rect, t.radius("md"), &hit);
            if hit.clicked() {
                chosen = Some(tab.id.clone());
            }
        }
        if let Some(chosen) = chosen {
            set_places(&ctx, |p| p.chosen = Some(chosen));
            ctx.request_discard("a place was chosen from the phone's tabs");
        }
    }
}

/// Draws one of the frame's parts in `area`, by an id of its own, so a part keeps its state as
/// the others come and go (a foot shown on some pages keeps the page where it was).
fn draw_part(ui: &mut Ui, which: ShellPart, area: Rect, part: &mut impl FnMut(ShellPart, &mut Ui)) {
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(("sokkel-shell-part", which))
            .max_rect(area)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(area.intersect(ui.clip_rect()));
            part(which, ui);
        },
    );
}
