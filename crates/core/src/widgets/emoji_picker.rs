//! The full list of emoji to pick from, after sokkel-ui's `EmojiPicker`: a search, a grid of the
//! emoji by group under sticky headings, and a tab per group along the foot.
//!
//! egui shapes no emoji sequences (see `crate::emoji`), so the picker offers no skin tones and no
//! country flags: the tone button is left out, and only one-glyph emoji are listed (the Flags group
//! keeps its few one-glyph flags).

use egui::{
    CursorIcon, Id, Key, Modifiers, Rect, ScrollArea, Sense, Stroke, TextWrapMode, Ui, UiBuilder, WidgetInfo,
    WidgetText, pos2, vec2,
};

use super::SearchField;
use crate::emoji::{EmojiGroup, EmojiItem, emoji_list, search_emoji};
use crate::{Icon, TextRole, icons, tokens};

/// The words the picker says.
#[derive(Clone, Debug)]
pub struct EmojiPickerWords {
    pub search: String,
    pub search_label: String,
    pub recent: String,
    pub smileys: String,
    pub people: String,
    pub animals: String,
    pub food: String,
    pub activities: String,
    pub travel: String,
    pub objects: String,
    pub symbols: String,
    pub flags: String,
    pub results: String,
    pub empty: String,
    pub tabs: String,
    pub label: String,
}

impl Default for EmojiPickerWords {
    fn default() -> Self {
        Self {
            search: "Search".into(),
            search_label: "Search emoji".into(),
            recent: "Recent".into(),
            smileys: "Smileys and emotion".into(),
            people: "People and body".into(),
            animals: "Animals and nature".into(),
            food: "Food and drink".into(),
            activities: "Activities".into(),
            travel: "Travel and places".into(),
            objects: "Objects".into(),
            symbols: "Symbols".into(),
            flags: "Flags".into(),
            results: "Search results".into(),
            empty: "No emoji found".into(),
            tabs: "Emoji groups".into(),
            label: "Emoji".into(),
        }
    }
}

impl EmojiPickerWords {
    /// The words from the catalog installed on `ctx` (`emojiPicker.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let e = Self::default();
        let word = |id: &str, english: &str| catalog.word(&format!("emojiPicker.{id}"), english);
        Self {
            search: word("search", &e.search),
            search_label: word("searchLabel", &e.search_label),
            recent: word("groups.recent", &e.recent),
            smileys: word("groups.smileys", &e.smileys),
            people: word("groups.people", &e.people),
            animals: word("groups.animals", &e.animals),
            food: word("groups.food", &e.food),
            activities: word("groups.activities", &e.activities),
            travel: word("groups.travel", &e.travel),
            objects: word("groups.objects", &e.objects),
            symbols: word("groups.symbols", &e.symbols),
            flags: word("groups.flags", &e.flags),
            results: word("results", &e.results),
            empty: word("empty", &e.empty),
            tabs: word("tabs", &e.tabs),
            label: word("label", &e.label),
        }
    }

    fn group(&self, group: EmojiGroup) -> &str {
        match group {
            EmojiGroup::Smileys => &self.smileys,
            EmojiGroup::People => &self.people,
            EmojiGroup::Animals => &self.animals,
            EmojiGroup::Food => &self.food,
            EmojiGroup::Activities => &self.activities,
            EmojiGroup::Travel => &self.travel,
            EmojiGroup::Objects => &self.objects,
            EmojiGroup::Symbols => &self.symbols,
            EmojiGroup::Flags => &self.flags,
        }
    }
}

fn icon(group: Option<EmojiGroup>) -> Icon {
    match group {
        None => Icon::Clock,
        Some(EmojiGroup::Smileys) => Icon::Smile,
        Some(EmojiGroup::People) => Icon::Hand,
        Some(EmojiGroup::Animals) => Icon::PawPrint,
        Some(EmojiGroup::Food) => Icon::Apple,
        Some(EmojiGroup::Activities) => Icon::Volleyball,
        Some(EmojiGroup::Travel) => Icon::Car,
        Some(EmojiGroup::Objects) => Icon::Lightbulb,
        Some(EmojiGroup::Symbols) => Icon::Heart,
        Some(EmojiGroup::Flags) => Icon::Flag,
    }
}

/// What the viewer did in the picker this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmojiPickerResponse {
    /// An emoji was picked (`onSelect`): the emoji and its name.
    pub select: Option<(String, String)>,
    /// Escape with no query: the picker asks to close (`onOpenChange`, with false).
    pub open_change: Option<bool>,
    /// The recent list after a pick (`onRecentChange`): the emoji first, the rest after it with it
    /// taken out, cut to the limit.
    pub recent: Option<Vec<String>>,
}

/// The recent list once `emoji` is picked, as the web's: the emoji first, the rest after it with it
/// taken out, cut to `limit`.
pub fn recent_after(recent: &[String], emoji: &str, limit: usize) -> Vec<String> {
    std::iter::once(emoji.to_owned())
        .chain(recent.iter().filter(|e| *e != emoji).cloned())
        .take(limit)
        .collect()
}

/// Where a picker that is not given its recent emoji keeps them in egui's persisted memory, which
/// eframe saves between runs in the app's storage: its store key and `.recent`, as the web's
/// storage key after the app's prefix.
pub fn emoji_recent_storage_id(store_key: &str) -> Id {
    Id::unique(format!("{store_key}.recent"))
}

/// The box's height (`layout.boxHeight`): the head, the grid and the tabs.
const BOX_HEIGHT: f32 = 384.0;
/// The tabs along the foot: 28 and 4 over and under.
const FOOT: f32 = 28.0 + 8.0;

/// The emoji in a row of the grid.
const COLUMNS: usize = 8;

/// A section of the grid: the recent ones, a group, or the search's results.
struct Section<'s> {
    group: Option<EmojiGroup>,
    title: String,
    items: Vec<&'s EmojiItem>,
}

/// The full list of emoji to pick from, 320 wide: a search (Down enters the grid, Enter picks the
/// first found), the emoji by group under their headings, 8 to a row (the arrows move across them,
/// Up from the first row goes back to the search, Enter picks), and a tab per group along the foot
/// that shows it. `recent` heads the list. Escape clears a query, then asks to close.
pub struct EmojiPicker<'a> {
    id_salt: Id,
    recent: Option<&'a [String]>,
    recent_limit: usize,
    store_key: String,
    auto_focus: bool,
    default_query: Option<String>,
    words: Option<EmojiPickerWords>,
}

impl<'a> EmojiPicker<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            recent: None,
            recent_limit: 24,
            store_key: "emoji".into(),
            auto_focus: true,
            default_query: None,
            words: None,
        }
    }

    /// The emoji picked lately, newest first, held by the app: a Recent section and tab ahead of
    /// the groups. Not given, the picker keeps them itself under `store_key` in egui's persisted
    /// memory ([`emoji_recent_storage_id`]), which eframe saves between runs in the app's storage;
    /// either way a pick answers the new list ([`EmojiPickerResponse::recent`]).
    pub fn recent(mut self, recent: &'a [String]) -> Self {
        self.recent = Some(recent);
        self
    }

    /// How many recent emoji are kept (24).
    pub fn recent_limit(mut self, limit: usize) -> Self {
        self.recent_limit = limit;
        self
    }

    /// Where the picker keeps its recent emoji when the app does not hold them (`emoji`, kept as
    /// `emoji.recent`).
    pub fn store_key(mut self, key: impl Into<String>) -> Self {
        self.store_key = key.into();
        self
    }

    /// Takes the focus into the search when it is first drawn (on by default).
    pub fn auto_focus(mut self, on: bool) -> Self {
        self.auto_focus = on;
        self
    }

    /// The search the picker starts with.
    pub fn default_query(mut self, query: impl Into<String>) -> Self {
        self.default_query = Some(query.into());
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: EmojiPickerWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> EmojiPickerResponse {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| EmojiPickerWords::from_catalog(ui.ctx()));
        let store = emoji_recent_storage_id(&self.store_key);
        let recent: Vec<String> = match self.recent {
            Some(recent) => recent.to_vec(),
            None => ui.data_mut(|d| d.get_persisted(store)).unwrap_or_default(),
        };
        let id = ui.make_persistent_id(self.id_salt);
        let list = emoji_list(ui.ctx());
        let mut out = EmojiPickerResponse::default();
        let query_id = id.with("query");
        let mut query: String = ui
            .data(|d| d.get_temp(query_id))
            .unwrap_or_else(|| self.default_query.clone().unwrap_or_default());
        let cursor_id = id.with("cursor");
        let mut cursor: Option<usize> = ui.data(|d| d.get_temp(cursor_id)).flatten();
        // the cursor moved by a key on the frame before: its cell takes the focus now
        let reach_id = id.with("reach");
        let reach: bool = ui.data_mut(|d| d.remove_temp(reach_id)).unwrap_or(false);
        let width = 320.0;
        let cell = (width - 16.0) / COLUMNS as f32;

        // the sections: what a query finds, or the recent ones and each group the fonts draw
        let mut sections: Vec<Section> = Vec::new();
        let searching = !query.trim().is_empty();
        if searching {
            sections.push(Section {
                group: None,
                title: words.results.clone(),
                items: search_emoji(&list, &query),
            });
        } else {
            let recent: Vec<&EmojiItem> = recent
                .iter()
                .filter_map(|emoji| list.iter().find(|item| &item.emoji == emoji))
                .collect();
            if !recent.is_empty() {
                sections.push(Section {
                    group: None,
                    title: words.recent.clone(),
                    items: recent,
                });
            }
            for group in EmojiGroup::ALL {
                let items: Vec<&EmojiItem> = list.iter().filter(|item| item.group == group).collect();
                if !items.is_empty() {
                    sections.push(Section {
                        group: Some(group),
                        title: words.group(group).to_owned(),
                        items,
                    });
                }
            }
        }
        let cells: Vec<&EmojiItem> = sections
            .iter()
            .flat_map(|section| section.items.iter().copied())
            .collect();
        if cursor.is_some_and(|at| at >= cells.len()) {
            cursor = None;
        }

        let mut shown_tab = None;
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

            // the head: the search, 8 in at the top and sides, 6 over the grid
            ui.add_space(8.0);
            let search = ui
                .horizontal(|ui| {
                    ui.add_space(8.0);
                    SearchField::new(id.with("search"), &mut query)
                        .placeholder(&words.search)
                        .width(width - 16.0)
                        .show(ui)
                })
                .inner;
            if self.auto_focus && !ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) {
                search.request_focus();
                ui.data_mut(|d| d.insert_temp(id.with("focused"), true));
            }
            if search.has_focus()
                && !cells.is_empty()
                && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown))
            {
                // down from the search, to the grid's first cell
                cursor = Some(0);
                ui.data_mut(|d| d.insert_temp(reach_id, true));
            }
            // a one-line field gives up the focus on Enter and Escape: read them as it does
            if search.lost_focus() {
                let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
                if enter && searching {
                    if let Some(first) = cells.first() {
                        out.select = Some((first.emoji.clone(), first.name.clone()));
                    }
                    search.request_focus();
                }
                if escape {
                    if query.is_empty() {
                        out.open_change = Some(false);
                    } else {
                        query.clear();
                        search.request_focus();
                    }
                }
            }
            ui.add_space(6.0);
            // the grid takes what the box has left between the head and the tabs
            let grid_height = (BOX_HEIGHT - (ui.cursor().top() - ui.min_rect().top()) - FOOT).max(1.0);

            // the grid, 8 in at its sides and foot, a section per group
            let mut at = 0;
            let mut tops: Vec<(Option<EmojiGroup>, f32)> = Vec::new();
            let scroll = ScrollArea::vertical()
                .id_salt(id.with("grid"))
                .max_height(grid_height)
                .min_scrolled_height(grid_height)
                .auto_shrink([false, false]);
            let wanted_tab: Option<Option<EmojiGroup>> = ui.data(|d| d.get_temp(id.with("tab")));
            let mut head = 0.0;
            let scrolled = scroll.show(ui, |ui| {
                ui.set_width(width);
                if cells.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(TextRole::Body.rich(&t, &words.empty).color(t.color("muted-foreground")));
                    });
                    return;
                }
                // each heading's section, top and foot, and its words, to stick once all is laid out
                let mut heads: Vec<(f32, f32, std::sync::Arc<egui::Galley>)> = Vec::new();
                for section in &sections {
                    let top = ui.cursor().top();
                    tops.push((section.group, top));
                    // the heading, 4 across, 6 over and 4 under
                    let title = WidgetText::from(
                        TextRole::Badge
                            .rich(&t, &section.title)
                            .color(t.color("muted-foreground")),
                    )
                    .into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextRole::Badge.font(&t),
                    );
                    let (_, heading) = ui.allocate_exact_size(vec2(width, 6.0 + title.size().y + 4.0), Sense::hover());
                    heading.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &section.title));
                    head = 6.0 + title.size().y + 4.0;
                    if wanted_tab == Some(section.group) && !searching {
                        ui.scroll_to_rect(
                            Rect::from_min_size(pos2(0.0, top), vec2(1.0, 1.0)),
                            Some(egui::Align::Min),
                        );
                    }
                    let rows = section.items.len().div_ceil(COLUMNS);
                    let (grid, _) = ui.allocate_exact_size(vec2(width, rows as f32 * cell), Sense::hover());
                    for (index, item) in section.items.iter().enumerate() {
                        let rect = Rect::from_min_size(
                            grid.min + vec2(8.0 + (index % COLUMNS) as f32 * cell, (index / COLUMNS) as f32 * cell),
                            vec2(cell, cell),
                        );
                        // only the cell last reached is a tab stop, as the web's roving tabIndex
                        let stop = cursor.unwrap_or(0) == at;
                        let sense = if stop { Sense::click() } else { Sense::CLICK };
                        let press = ui.interact(rect, id.with(("cell", at)), sense);
                        press.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &item.name));
                        let current = cursor == Some(at);
                        if current && reach && !press.has_focus() {
                            press.request_focus();
                            // clear of the heading that sticks over the grid's top
                            ui.scroll_to_rect(rect.with_min_y(rect.top() - head), None);
                        }
                        // a cell reached by Tab or a press takes the cursor
                        if (press.gained_focus() || press.clicked()) && !current {
                            cursor = Some(at);
                        }
                        if press.hovered() || press.has_focus() {
                            ui.painter().rect_filled(rect, t.radius("md"), t.color("hover"));
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        // the focus outline inside the cell, which the grid's edge would cut
                        super::focus_ring_inset(ui.painter(), &t, rect, t.radius("md"), &press);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &item.emoji,
                            egui::FontId::proportional(t.text("emoji").size),
                            t.color("popover-foreground"),
                        );
                        if press.clicked() {
                            out.select = Some((item.emoji.clone(), item.name.clone()));
                        }
                        at += 1;
                    }
                    heads.push((top, ui.cursor().top(), title));
                }
                // the headings stick at the grid's top while their section scrolls under them,
                // the next one pushing the last up, on the popover's ground over the cells
                let view = ui.clip_rect().top();
                for (index, (top, foot, title)) in heads.into_iter().enumerate() {
                    let y = view.max(top).min(foot - head);
                    if y <= top {
                        // at rest in its place
                        ui.painter().galley(
                            pos2(8.0 + 4.0 + ui.max_rect().left(), top + 6.0),
                            title,
                            t.color("muted-foreground"),
                        );
                        continue;
                    }
                    let band = Rect::from_min_size(pos2(ui.max_rect().left() + 8.0, y), vec2(width - 16.0, head));
                    ui.painter().rect_filled(band, 0.0, t.color("popover"));
                    ui.painter()
                        .galley(pos2(band.left() + 4.0, y + 6.0), title, t.color("muted-foreground"));
                    // the cells under it are not reached through it
                    let _ = ui.interact(band, id.with(("heading", index)), Sense::CLICK);
                }
                ui.add_space(8.0);
            });
            ui.data_mut(|d| d.remove::<Option<EmojiGroup>>(id.with("tab")));

            // the keys in the grid: across, by rows in the same column, to the ends
            if let Some(now) = cursor.filter(|now| ui.memory(|m| m.has_focus(id.with(("cell", *now))))) {
                let place = place_of(&sections, now);
                let mut next = None;
                ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                        next = Some((now + 1).min(cells.len() - 1));
                    }
                    if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                        next = Some(now.saturating_sub(1));
                    }
                    if i.consume_key(Modifiers::NONE, Key::Home) {
                        next = Some(0);
                    }
                    if i.consume_key(Modifiers::NONE, Key::End) {
                        next = Some(cells.len() - 1);
                    }
                    if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                        next = row_step(&sections, place, 1);
                    }
                    if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                        next = row_step(&sections, place, -1);
                        if next.is_none() {
                            // up from the first row, back to the search
                            cursor = None;
                            search.request_focus();
                        }
                    }
                    if i.consume_key(Modifiers::NONE, Key::Enter) {
                        let item = cells[now];
                        out.select = Some((item.emoji.clone(), item.name.clone()));
                    }
                    if i.consume_key(Modifiers::NONE, Key::Escape) {
                        out.open_change = Some(false);
                    }
                });
                if let Some(next) = next {
                    cursor = Some(next);
                    ui.data_mut(|d| d.insert_temp(reach_id, true));
                }
                // the arrows stay in the grid rather than moving the focus
                if let Some(focused) = ui.memory(|m| m.focused()) {
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            focused,
                            egui::EventFilter {
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                ..Default::default()
                            },
                        );
                    });
                }
            }

            // the section in view, for the current tab
            // the content stands in screen places already moved by the scroll
            let offset = scrolled.inner_rect.top();
            let current = tops
                .iter()
                .rev()
                .find(|(_, top)| *top <= offset + 1.0)
                .or(tops.first())
                .map(|(group, _)| *group);

            // the tabs along the foot, ruled over in border, 6 by 4, 2 between
            let (foot, _) = ui.allocate_exact_size(vec2(width, FOOT), Sense::hover());
            ui.painter()
                .hline(foot.x_range(), foot.top(), Stroke::new(1.0, t.color("border")));
            let mut tabs: Vec<Option<EmojiGroup>> = Vec::new();
            if !recent.is_empty() {
                tabs.push(None);
            }
            tabs.extend(sections.iter().filter_map(|section| section.group).map(Some));
            if searching {
                tabs = EmojiGroup::ALL
                    .into_iter()
                    .filter(|group| list.iter().any(|item| item.group == *group))
                    .map(Some)
                    .collect();
            }
            // one tab stop along the tabs, the current one (the first while searching), and the
            // tab the arrows have reached; the arrows stop at the first and the last
            let tab_cursor_id = id.with("tab-cursor");
            let mut tab_cursor: Option<usize> = ui.data(|d| d.get_temp(tab_cursor_id)).flatten();
            // the tab an arrow went to on the frame before, which takes the focus now
            let tab_refocus: Option<usize> = ui.data_mut(|d| d.remove_temp(id.with("tab-refocus")));
            let stop = if searching {
                0
            } else {
                tabs.iter().position(|group| current == Some(*group)).unwrap_or(0)
            };
            let mut tab_focused = false;
            let mut tab_step: Option<usize> = None;
            for (index, group) in tabs.iter().enumerate() {
                let rect = Rect::from_min_size(
                    pos2(foot.left() + 6.0 + index as f32 * 30.0, foot.top() + 4.0),
                    vec2(28.0, 28.0),
                );
                let name = group.map_or(words.recent.as_str(), |group| words.group(group));
                let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(("emoji-tab", index)));
                let sense = if index == stop || tab_cursor == Some(index) {
                    Sense::click()
                } else {
                    Sense::CLICK
                };
                let (rect, press) = child.allocate_exact_size(vec2(28.0, 28.0), sense);
                press.widget_info(|| WidgetInfo::labeled(egui::Role::Tab, true, name));
                if tab_refocus == Some(index) {
                    press.request_focus();
                }
                if press.has_focus() {
                    tab_focused = true;
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            press.id,
                            egui::EventFilter {
                                horizontal_arrows: true,
                                ..Default::default()
                            },
                        );
                    });
                    let (left, right) = ui.input_mut(|i| {
                        (
                            i.consume_key(Modifiers::NONE, Key::ArrowLeft),
                            i.consume_key(Modifiers::NONE, Key::ArrowRight),
                        )
                    });
                    if left {
                        tab_step = Some(index.saturating_sub(1));
                    } else if right {
                        tab_step = Some((index + 1).min(tabs.len() - 1));
                    } else {
                        tab_cursor = Some(index);
                    }
                }
                let is_current = !searching && current == Some(*group);
                if press.hovered() {
                    ui.painter().rect_filled(rect, t.radius("md"), t.color("hover"));
                }
                let ink = if is_current {
                    t.color("primary-ink")
                } else if press.hovered() {
                    t.color("foreground")
                } else {
                    t.color("muted-foreground")
                };
                icons::paint(ui.painter(), rect.center(), icon(*group), 16.0, ink);
                if is_current {
                    ui.painter().rect_filled(
                        Rect::from_min_max(
                            pos2(rect.left() + 4.0, rect.bottom() + 2.0),
                            pos2(rect.right() - 4.0, rect.bottom() + 4.0),
                        ),
                        1.0,
                        t.color("primary"),
                    );
                }
                super::focus_ring_inset(ui.painter(), &t, rect, t.radius("md"), &press);
                if press.clicked() {
                    shown_tab = Some(*group);
                }
            }
            if let Some(step) = tab_step {
                tab_cursor = Some(step);
                ui.data_mut(|d| d.insert_temp(id.with("tab-refocus"), step));
                ui.ctx().request_repaint();
            } else if !tab_focused && tab_refocus.is_none() {
                tab_cursor = None;
            }
            ui.data_mut(|d| d.insert_temp(tab_cursor_id, tab_cursor));
        });
        if let Some(group) = shown_tab {
            query.clear();
            ui.data_mut(|d| d.insert_temp(id.with("tab"), group));
            ui.ctx().request_repaint();
        }
        ui.data_mut(|d| {
            d.insert_temp(query_id, query);
            d.insert_temp(cursor_id, cursor);
        });
        if let Some((emoji, _)) = &out.select {
            let next = recent_after(&recent, emoji, self.recent_limit);
            if self.recent.is_none() {
                ui.data_mut(|d| d.insert_persisted(store, next.clone()));
            }
            out.recent = Some(next);
        }
        out
    }
}

/// A cell's section, and its place in that section.
fn place_of(sections: &[Section], at: usize) -> (usize, usize) {
    let mut start = 0;
    for (index, section) in sections.iter().enumerate() {
        if at < start + section.items.len() {
            return (index, at - start);
        }
        start += section.items.len();
    }
    (sections.len().saturating_sub(1), 0)
}

/// The cell a row up or down from `place`, in the same column where the row has one (its last
/// cell where it is short), crossing into the section before or after; `None` past the ends.
fn row_step(sections: &[Section], (section, index): (usize, usize), by: i32) -> Option<usize> {
    let start = |s: usize| sections[..s].iter().map(|section| section.items.len()).sum::<usize>();
    let column = index % COLUMNS;
    let row = index / COLUMNS;
    let rows = |s: usize| sections[s].items.len().div_ceil(COLUMNS);
    let (to_section, to_row) = if by > 0 {
        if row + 1 < rows(section) {
            (section, row + 1)
        } else if section + 1 < sections.len() {
            (section + 1, 0)
        } else {
            return None;
        }
    } else if row > 0 {
        (section, row - 1)
    } else if section > 0 {
        (section - 1, rows(section - 1) - 1)
    } else {
        return None;
    };
    let length = sections[to_section].items.len();
    let index = (to_row * COLUMNS + column).min(length - 1);
    Some(start(to_section) + index)
}

/// The side of its trigger a popover opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverSide {
    #[default]
    Top,
    Right,
    Bottom,
    Left,
}

/// How a popover lines up along the side of its trigger it opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverAlign {
    #[default]
    Start,
    Center,
    End,
}

/// What happened to the popover this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmojiPickerPopoverResponse {
    /// An emoji was picked (`onSelect`): the emoji and its name.
    pub select: Option<(String, String)>,
    /// Whether it is open after this frame.
    pub open: bool,
    /// It opened this frame.
    pub opened: bool,
    /// It closed this frame.
    pub closed: bool,
    /// The recent list after a pick (`onRecentChange`).
    pub recent: Option<Vec<String>>,
}

/// Whether the popover is open, and which opening it is: each opening draws a fresh picker, its
/// search empty and focused, as the web's popover mounts its picker anew.
#[derive(Clone, Copy, Debug, Default)]
struct Opening {
    open: bool,
    count: u64,
}

/// How far the popover keeps from the window's edges (`layout.popoverEdge`).
const POPOVER_EDGE: f32 = 8.0;

/// The emoji picker in a popover opened by a trigger, after sokkel-ui's `EmojiPickerPopover`: on
/// the popup's look (the popover's ground, a `border-strong` edge, `radius-surface`,
/// `elevation-pop`) with no pad of its own, `side_offset` (4) from the trigger on `side` (top),
/// lined up by `align` (start), turned to the other side where there is no room and kept 8 from the
/// window's edges. A press on the trigger opens and closes it; a pick goes to
/// [`EmojiPickerPopoverResponse::select`] and closes it (unless `close_on_pick` is off); Escape
/// clears the search first, then closes it with the focus back on the trigger; a press outside it
/// closes it.
pub struct EmojiPickerPopover<'a> {
    id: Id,
    recent: Option<&'a [String]>,
    recent_limit: usize,
    store_key: String,
    side: PopoverSide,
    align: PopoverAlign,
    side_offset: f32,
    close_on_pick: bool,
    default_open: bool,
    corners: Option<f32>,
    words: Option<EmojiPickerWords>,
}

impl<'a> EmojiPickerPopover<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id_salt),
            recent: None,
            recent_limit: 24,
            store_key: "emoji".into(),
            side: PopoverSide::Top,
            align: PopoverAlign::Start,
            side_offset: 4.0,
            close_on_pick: true,
            default_open: false,
            corners: None,
            words: None,
        }
    }

    /// Its corners in place of `radius-surface`, as a call bar's corners its open bar's.
    pub fn corners(mut self, radius: f32) -> Self {
        self.corners = Some(radius);
        self
    }

    /// The emoji picked lately, newest first, heading the list; kept by the picker under
    /// `store_key` when not given.
    pub fn recent(mut self, recent: &'a [String]) -> Self {
        self.recent = Some(recent);
        self
    }

    /// How many recent emoji are kept (24).
    pub fn recent_limit(mut self, limit: usize) -> Self {
        self.recent_limit = limit;
        self
    }

    /// Where the picker keeps its recent emoji when the app does not hold them (`emoji`, kept as
    /// `emoji.recent`).
    pub fn store_key(mut self, key: impl Into<String>) -> Self {
        self.store_key = key.into();
        self
    }

    /// The side of the trigger it opens on (top by default).
    pub fn side(mut self, side: PopoverSide) -> Self {
        self.side = side;
        self
    }

    /// How it lines up along that side (start by default).
    pub fn align(mut self, align: PopoverAlign) -> Self {
        self.align = align;
        self
    }

    /// How far it stands from the trigger (4 by default).
    pub fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }

    /// Closes once an emoji is picked (on by default); off to pick several in a row.
    pub fn close_on_pick(mut self, on: bool) -> Self {
        self.close_on_pick = on;
        self
    }

    /// Open the first time it is drawn.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: EmojiPickerWords) -> Self {
        self.words = Some(words);
        self
    }

    fn opening(&self, ctx: &egui::Context) -> Opening {
        ctx.data(|d| d.get_temp(self.id.with("opening"))).unwrap_or(Opening {
            open: self.default_open,
            count: 0,
        })
    }

    /// Whether it is open, to draw the trigger pressed.
    pub fn is_open(&self, ctx: &egui::Context) -> bool {
        self.opening(ctx).open
    }

    /// Opens or closes it from outside.
    pub fn set_open(&self, ctx: &egui::Context, open: bool) {
        let mut opening = self.opening(ctx);
        if open && !opening.open {
            opening.count += 1;
        }
        opening.open = open;
        ctx.data_mut(|d| d.insert_temp(self.id.with("opening"), opening));
    }

    /// Draws the popover beside `trigger`, the button that opens it, drawn just before.
    pub fn show(self, ui: &Ui, trigger: &egui::Response) -> EmojiPickerPopoverResponse {
        let ctx = ui.ctx().clone();
        let was = self.opening(&ctx);
        let mut out = EmojiPickerPopoverResponse::default();
        let mut open = was.open;
        if trigger.clicked() {
            open = !open;
        }
        if open && was.open && trigger.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            open = false;
        }
        let mut give_back = false;
        if open {
            let t = tokens(&ctx);
            let area_id = self.id.with("popover");
            let window = ctx.content_rect();
            let size = ctx
                .memory(|m| m.area_rect(area_id))
                .map_or(vec2(320.0 + 2.0, 384.0), |rect| rect.size());
            let at = place(
                trigger.rect,
                size,
                window,
                self.side,
                self.align,
                self.side_offset,
                POPOVER_EDGE,
            );
            let count = was.count + u64::from(!was.open);
            let words = self.words.unwrap_or_else(|| EmojiPickerWords::from_catalog(&ctx));
            let recent = self.recent;
            let (limit, store_key) = (self.recent_limit, self.store_key.clone());
            let area = egui::Area::new(area_id)
                .order(egui::Order::Foreground)
                .fixed_pos(at)
                .show(&ctx, |ui| {
                    let mut frame = super::popup_frame(&t);
                    if let Some(radius) = self.corners {
                        frame = frame.corner_radius(egui::CornerRadius::same(radius.round() as u8));
                    }
                    frame
                        .show(ui, |ui| {
                            let mut picker = EmojiPicker::new(self.id.with(("picker", count)))
                                .recent_limit(limit)
                                .store_key(store_key)
                                .words(words.clone());
                            if let Some(recent) = recent {
                                picker = picker.recent(recent);
                            }
                            picker.show(ui)
                        })
                        .inner
                });
            area.response
                .widget_info(|| WidgetInfo::labeled(egui::Role::Dialog, true, &words.label));
            let asked = area.inner;
            out.recent = asked.recent;
            if let Some(picked) = asked.select {
                out.select = Some(picked);
                if self.close_on_pick {
                    open = false;
                    // picked from the keyboard, the focus goes back to the trigger
                    give_back = !ui.input(|i| i.pointer.any_pressed() || i.pointer.any_released());
                }
            }
            if asked.open_change == Some(false) {
                open = false;
                give_back = true;
            }
            // a press away from the popover and its trigger closes it
            let away = ui.input(|i| i.pointer.any_pressed())
                && ctx
                    .pointer_interact_pos()
                    .is_some_and(|at| !area.response.rect.contains(at) && !trigger.rect.contains(at));
            if away {
                open = false;
            }
        }
        if give_back {
            trigger.request_focus();
        }
        out.open = open;
        out.opened = open && !was.open;
        out.closed = !open && was.open;
        ctx.data_mut(|d| {
            d.insert_temp(
                self.id.with("opening"),
                Opening {
                    open,
                    count: was.count + u64::from(out.opened),
                },
            );
        });
        if out.opened || out.closed {
            ctx.request_repaint();
        }
        out
    }
}

/// Where a popover of `size` stands beside `trigger`: on `side`, turned to the other side where
/// that one has no room and the other more, lined up by `align`, and kept inside `window` less the
/// edge (8 for the emoji picker's, the overlay inset for an event's details).
pub(super) fn place(
    trigger: Rect,
    size: egui::Vec2,
    window: Rect,
    side: PopoverSide,
    align: PopoverAlign,
    offset: f32,
    edge: f32,
) -> egui::Pos2 {
    let inner = window.shrink(edge);
    let line_up = |start: f32, end: f32, length: f32| match align {
        PopoverAlign::Start => start,
        PopoverAlign::Center => (start + end - length) / 2.0,
        PopoverAlign::End => end - length,
    };
    // the wanted side where it fits, or where it has more room than the other
    let pick = |wanted: f32, room_wanted: f32, other: f32, room_other: f32| {
        if room_wanted >= 0.0 || room_wanted >= room_other {
            wanted
        } else {
            other
        }
    };
    let keep = |at: f32, length: f32, low: f32, high: f32| at.min(high - length).max(low);
    let (x, y) = match side {
        PopoverSide::Top | PopoverSide::Bottom => {
            let above = trigger.top() - offset - size.y;
            let below = trigger.bottom() + offset;
            let room_above = above - inner.top();
            let room_below = inner.bottom() - (below + size.y);
            let y = if side == PopoverSide::Top {
                pick(above, room_above, below, room_below)
            } else {
                pick(below, room_below, above, room_above)
            };
            (line_up(trigger.left(), trigger.right(), size.x), y)
        }
        PopoverSide::Left | PopoverSide::Right => {
            let before = trigger.left() - offset - size.x;
            let after = trigger.right() + offset;
            let room_before = before - inner.left();
            let room_after = inner.right() - (after + size.x);
            let x = if side == PopoverSide::Left {
                pick(before, room_before, after, room_after)
            } else {
                pick(after, room_after, before, room_before)
            };
            (x, line_up(trigger.top(), trigger.bottom(), size.y))
        }
    };
    pos2(
        keep(x, size.x, inner.left(), inner.right()),
        keep(y, size.y, inner.top(), inner.bottom()),
    )
}
