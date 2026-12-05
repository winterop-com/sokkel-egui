//! The full list of emoji to pick from, after sokkel-ui's `EmojiPicker`: a search, a grid of the
//! emoji by group under sticky headings, and a tab per group along the foot.
//!
//! egui shapes no emoji sequences (see `crate::emoji`), so the picker offers no skin tones and no
//! country flags: the tone button is left out, and only one-glyph emoji are listed (the Flags group
//! keeps its few one-glyph flags).

use egui::{
    CursorIcon, Id, Key, Modifiers, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder,
    WidgetInfo, WidgetText, pos2, vec2,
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
    /// An emoji was picked: the emoji and its name.
    pub picked: Option<(String, String)>,
    /// Escape with no query: the picker asks to close.
    pub close: bool,
}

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
    recent: &'a [String],
    auto_focus: bool,
    default_query: Option<String>,
    words: EmojiPickerWords,
}

impl<'a> EmojiPicker<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            recent: &[],
            auto_focus: true,
            default_query: None,
            words: EmojiPickerWords::default(),
        }
    }

    /// The emoji picked lately, newest first: a Recent section and tab ahead of the groups.
    pub fn recent(mut self, recent: &'a [String]) -> Self {
        self.recent = recent;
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

    pub fn words(mut self, words: EmojiPickerWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> EmojiPickerResponse {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let list = emoji_list(ui.ctx());
        let mut out = EmojiPickerResponse::default();
        let query_id = id.with("query");
        let mut query: String = ui
            .data(|d| d.get_temp(query_id))
            .unwrap_or_else(|| self.default_query.clone().unwrap_or_default());
        let cursor_id = id.with("cursor");
        let mut cursor: Option<usize> = ui.data(|d| d.get_temp(cursor_id)).flatten();
        let width = 320.0;
        let cell = (width - 16.0) / COLUMNS as f32;

        // the sections: what a query finds, or the recent ones and each group the fonts draw
        let mut sections: Vec<Section> = Vec::new();
        let searching = !query.trim().is_empty();
        if searching {
            sections.push(Section {
                group: None,
                title: self.words.results.clone(),
                items: search_emoji(&list, &query),
            });
        } else {
            let recent: Vec<&EmojiItem> = self
                .recent
                .iter()
                .filter_map(|emoji| list.iter().find(|item| &item.emoji == emoji))
                .collect();
            if !recent.is_empty() {
                sections.push(Section {
                    group: None,
                    title: self.words.recent.clone(),
                    items: recent,
                });
            }
            for group in EmojiGroup::ALL {
                let items: Vec<&EmojiItem> = list.iter().filter(|item| item.group == group).collect();
                if !items.is_empty() {
                    sections.push(Section {
                        group: Some(group),
                        title: self.words.group(group).to_owned(),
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
                        .placeholder(&self.words.search)
                        .width(width - 16.0)
                        .show(ui)
                })
                .inner;
            if self.auto_focus && !ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) {
                search.request_focus();
                ui.data_mut(|d| d.insert_temp(id.with("focused"), true));
            }
            if search.has_focus() {
                ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::ArrowDown) && !cells.is_empty() {
                        cursor = Some(0);
                    }
                });
            }
            // a one-line field gives up the focus on Enter and Escape: read them as it does
            if search.lost_focus() {
                let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
                if enter && searching {
                    if let Some(first) = cells.first() {
                        out.picked = Some((first.emoji.clone(), first.name.clone()));
                    }
                    search.request_focus();
                }
                if escape {
                    if query.is_empty() {
                        out.close = true;
                    } else {
                        query.clear();
                        search.request_focus();
                    }
                }
            }
            ui.add_space(6.0);

            // the grid, 8 in at its sides and foot, a section per group
            let mut at = 0;
            let mut tops: Vec<(Option<EmojiGroup>, f32)> = Vec::new();
            let scroll = ScrollArea::vertical()
                .id_salt(id.with("grid"))
                .max_height(280.0)
                .min_scrolled_height(280.0)
                .auto_shrink([false, false]);
            let wanted_tab: Option<Option<EmojiGroup>> = ui.data(|d| d.get_temp(id.with("tab")));
            let mut head = 0.0;
            let scrolled = scroll.show(ui, |ui| {
                ui.set_width(width);
                if cells.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            TextRole::Body
                                .rich(&t, &self.words.empty)
                                .color(t.color("muted-foreground")),
                        );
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
                        let press = ui.interact(rect, id.with(("cell", at)), Sense::click());
                        press.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &item.name));
                        let current = cursor == Some(at);
                        if current && !press.has_focus() {
                            press.request_focus();
                            // clear of the heading that sticks over the grid's top
                            ui.scroll_to_rect(rect.with_min_y(rect.top() - head), None);
                        }
                        // a cell reached by Tab or a press takes the cursor
                        if press.gained_focus() && !current {
                            cursor = Some(at);
                        }
                        if press.hovered() || press.has_focus() {
                            ui.painter().rect_filled(rect, t.radius("md"), t.color("hover"));
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if press.has_focus() {
                            ui.painter().rect_stroke(
                                rect,
                                t.radius("md"),
                                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                                StrokeKind::Inside,
                            );
                        }
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &item.emoji,
                            egui::FontId::proportional(t.text("emoji").size),
                            t.color("popover-foreground"),
                        );
                        if press.clicked() {
                            out.picked = Some((item.emoji.clone(), item.name.clone()));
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
            if let Some(now) = cursor.filter(|_| ui.memory(|m| m.focused()).is_some_and(|f| f != search.id)) {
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
                        out.picked = Some((item.emoji.clone(), item.name.clone()));
                    }
                    if i.consume_key(Modifiers::NONE, Key::Escape) {
                        out.close = true;
                    }
                });
                if let Some(next) = next {
                    cursor = Some(next);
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
            let (foot, _) = ui.allocate_exact_size(vec2(width, 28.0 + 8.0), Sense::hover());
            ui.painter()
                .hline(foot.x_range(), foot.top(), Stroke::new(1.0, t.color("border")));
            let mut tabs: Vec<Option<EmojiGroup>> = Vec::new();
            if !self.recent.is_empty() {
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
            for (index, group) in tabs.iter().enumerate() {
                let rect = Rect::from_min_size(
                    pos2(foot.left() + 6.0 + index as f32 * 30.0, foot.top() + 4.0),
                    vec2(28.0, 28.0),
                );
                let name = group.map_or(self.words.recent.as_str(), |group| self.words.group(group));
                let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(("emoji-tab", index)));
                let (rect, press) = child.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                press.widget_info(|| WidgetInfo::labeled(egui::Role::Tab, true, name));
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
                if press.has_focus() {
                    ui.painter().rect_stroke(
                        rect,
                        t.radius("md"),
                        Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                        StrokeKind::Outside,
                    );
                }
                if press.clicked() {
                    shown_tab = Some(*group);
                }
            }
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
