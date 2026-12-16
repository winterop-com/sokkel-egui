//! A JSON value as a tree that folds, after sokkel-ui's `JsonTree`.

use egui::{Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::Value;

use crate::{Icon, TextRole, icons, tokens};

/// The words a JSON tree says: how many keys a folded object holds and how many items a folded
/// list holds, and the step that shows more. `{count}` is written grouped (1,200).
#[derive(Clone, Debug)]
pub struct JsonTreeWords {
    /// `{count} keys`, `{count} key` for one.
    pub keys: String,
    pub key: String,
    /// `{count} items`, `{count} item` for one.
    pub items: String,
    pub item: String,
    /// `Show {count} more`, `count` what a press adds.
    pub more: String,
}

impl Default for JsonTreeWords {
    fn default() -> Self {
        Self {
            keys: "{count} keys".into(),
            key: "{count} key".into(),
            items: "{count} items".into(),
            item: "{count} item".into(),
            more: "Show {count} more".into(),
        }
    }
}

impl JsonTreeWords {
    /// The words from the catalog installed on `ctx` (`jsonTree.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        let forms = |id: &str, one: &str, other: &str| match catalog.get(id) {
            Some(message) => crate::words::plural_forms(message),
            None => (one.to_owned(), other.to_owned()),
        };
        let (key, keys) = forms("jsonTree.keys", &english.key, &english.keys);
        let (item, items) = forms("jsonTree.items", &english.item, &english.items);
        Self {
            keys,
            key,
            items,
            item,
            // the catalog writes the count as ICU's `{count, number}`
            more: catalog
                .word("jsonTree.more", &english.more)
                .replace("{count, number}", "{count}"),
        }
    }
}

/// A JSON value as a tree in the code face at the small size, on lines 20 tall: an object or a list
/// opens and folds under a 14 chevron, its key 16 in, a folded one saying how many it holds; open,
/// its entries stand behind a guide line. Strings are green, numbers blue, true and false violet,
/// null muted. Nested values open `open` levels deep at first, and a long list or object shows
/// `limit` entries with a step that shows as many more. Each node and step is a Tab stop, Enter or
/// Space pressing it, ringed while it has the keyboard's focus. Its words come from the catalog
/// (`jsonTree.*`) unless given.
pub struct JsonTree<'a> {
    id: egui::Id,
    value: &'a Value,
    open: usize,
    limit: usize,
    words: Option<JsonTreeWords>,
}

impl<'a> JsonTree<'a> {
    pub fn new(id: impl egui::AsIdSalt, value: &'a Value) -> Self {
        Self {
            id: egui::Id::unique(id),
            value,
            open: 2,
            limit: 100,
            words: None,
        }
    }

    /// How many levels stand open at first.
    pub fn open(mut self, open: usize) -> Self {
        self.open = open;
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }

    pub fn words(mut self, words: JsonTreeWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> egui::Response {
        let words = self
            .words
            .take()
            .unwrap_or_else(|| JsonTreeWords::from_catalog(ui.ctx()));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.node(ui, &words, self.id, None, self.value, 0);
        })
        .response
    }

    #[allow(clippy::too_many_lines, reason = "a node draws its head, entries, step and close")]
    fn node(&self, ui: &mut Ui, words: &JsonTreeWords, id: egui::Id, name: Option<&str>, value: &Value, depth: usize) {
        let t = tokens(ui.ctx());
        let mono = crate::mono_font(
            ui.ctx(),
            crate::mono_small_size(&t, TextRole::Help.font(&t).size),
            400.0,
        );
        let text = |s: &str, ink: &str| egui::RichText::new(s).font(mono.clone()).color(t.color(ink));
        // a line of words `lead` in, each part after the room given with it: the whole line's
        // rect, and the words' own
        let line = |ui: &mut Ui, parts: Vec<(egui::RichText, f32)>, lead: f32| -> (Response, Rect) {
            let mut job = egui::text::LayoutJob::default();
            for (part, room) in parts {
                // laid out alone, then added with its room before it: a part added with room is
                // never merged into the one before it
                let mut alone = egui::text::LayoutJob::default();
                part.line_height(Some(20.0)).append_to(
                    &mut alone,
                    ui.style(),
                    egui::FontSelection::Default,
                    egui::Align::Center,
                );
                // a part is one section
                if let Some(section) = alone.sections.into_iter().next() {
                    job.append(&alone.text, room, section.format);
                }
            }
            job.wrap.max_width = (ui.available_width() - lead).max(1.0);
            // a long string breaks at any character, as the web's `break-all`
            job.wrap.break_anywhere = true;
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y.max(20.0)), Sense::hover());
            let words = Rect::from_min_size(
                pos2(rect.left() + lead, rect.top()),
                vec2(galley.size().x, rect.height()),
            );
            ui.painter().galley(words.min, galley, t.color("foreground"));
            (response, words)
        };
        // the keyboard's ring on a node's or the step's own edge, no offset
        let ring = |ui: &Ui, rect: Rect, response: &Response| {
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    t.radius("sm"),
                    Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                    StrokeKind::Outside,
                );
            }
        };
        let key = name.map(|n| text(&format!("{n}: "), "foreground"));
        let (entries, list): (Vec<(String, &Value)>, bool) = match value {
            Value::Array(items) => (
                items.iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
                true,
            ),
            Value::Object(map) => (map.iter().map(|(k, v)| (k.clone(), v)).collect(), false),
            scalar => {
                let shown = match scalar {
                    Value::Null => text("null", "muted-foreground"),
                    Value::String(s) => text(&format!("\"{s}\""), "kind-green-ink"),
                    Value::Number(n) => text(&n.to_string(), "kind-blue-ink"),
                    Value::Bool(b) => text(&b.to_string(), "kind-violet-ink"),
                    _ => text("", "muted-foreground"),
                };
                line(ui, key.into_iter().chain([shown]).map(|p| (p, 0.0)).collect(), 16.0);
                return;
            }
        };
        let open_id = id.with("open");
        let mut expanded: bool = ui.data(|d| d.get_temp(open_id)).unwrap_or(depth < self.open);
        let (start, end) = if list { ("[", "]") } else { ("{", "}") };
        let mut parts: Vec<(egui::RichText, f32)> = key.into_iter().map(|p| (p, 0.0)).collect();
        parts.push((text(start, "muted-foreground"), 0.0));
        if !expanded {
            let count = super::table::thousands(entries.len());
            let said = match (list, entries.len() == 1) {
                (true, true) => &words.item,
                (true, false) => &words.items,
                (false, true) => &words.key,
                (false, false) => &words.keys,
            }
            .replace("{count}", &count);
            // 4 in from each bracket, as the web's `px-1`
            parts.push((text(&said, "muted-foreground"), 4.0));
            parts.push((text(end, "muted-foreground"), 4.0));
        }
        // the key 16 in, level with a leaf's, after the 14 chevron
        let (head, words_rect) = line(ui, parts, 16.0);
        let node = Rect::from_min_max(head.rect.min, pos2(words_rect.right(), head.rect.bottom()));
        let hit = ui.interact(node, id.with("toggle"), Sense::click());
        hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, expanded, name.unwrap_or(start)));
        if hit.hovered() {
            ui.painter().rect_filled(node, t.radius("sm"), t.color("hover"));
        }
        ring(ui, node, &hit);
        icons::paint(
            ui.painter(),
            pos2(node.left() + 7.0, node.center().y),
            if expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            },
            14.0,
            t.color("muted-foreground"),
        );
        if hit.clicked() {
            expanded = !expanded;
            ui.data_mut(|d| d.insert_temp(open_id, expanded));
        }
        if !expanded {
            return;
        }
        let shown_id = id.with("shown");
        let mut shown: usize = ui.data(|d| d.get_temp(shown_id)).unwrap_or(self.limit);
        let body = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // 7 in to the guide's 1, then 4 more, as the web's `ml-1.75 border-l pl-1`
                ui.add_space(7.0 + 1.0 + 4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (child, item) in entries.iter().take(shown) {
                        let label = (!list).then_some(child.as_str());
                        self.node(ui, words, id.with(child), label, item, depth + 1);
                    }
                    let step = self.limit.min(entries.len().saturating_sub(shown));
                    if step > 0 {
                        let said = words.more.replace("{count}", &super::table::thousands(step));
                        let (_, place) = line(ui, vec![(text(&said, "primary-ink"), 0.0)], 16.0);
                        let press = ui.interact(place, id.with("more"), Sense::click());
                        press.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &said));
                        if press.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().hline(
                                place.x_range(),
                                place.center().y + 6.5,
                                Stroke::new(1.0, t.color("primary-ink")),
                            );
                        }
                        ring(ui, place, &press);
                        if press.clicked() {
                            shown += self.limit;
                            ui.data_mut(|d| d.insert_temp(shown_id, shown));
                        }
                    }
                })
            })
            .response;
        ui.painter().vline(
            body.rect.left() + 7.5,
            body.rect.y_range(),
            Stroke::new(1.0, t.color("border")),
        );
        line(ui, vec![(text(end, "muted-foreground"), 0.0)], 16.0);
    }
}
