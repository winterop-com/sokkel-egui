//! The one search for a page, after sokkel-ui's `Search`: a `SearchField` whose results open in a
//! popover under it, with a preview of the highlighted one beside them.

use egui::{Align, Id, Layout, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::search_results::{SearchGroup, SearchResult, marked};
use crate::{Catalog, Icon, SearchField, TextRole, icons, tokens};

/// The words a search says.
pub struct SearchWords {
    pub placeholder: String,
    pub empty: Box<dyn Fn(&str) -> String>,
    /// The way to the results page for the query.
    pub see_all: Box<dyn Fn(&str) -> String>,
    /// Said while the app's answer is awaited and nothing is listed.
    pub searching: String,
    /// Says the search failed, given the reason the app's search gave.
    pub failed: Box<dyn Fn(&str) -> String>,
    /// The way to ask a failed search again.
    pub retry: String,
    /// Says how many characters a search needs, shown once something shorter is typed.
    pub too_short: Box<dyn Fn(usize) -> String>,
}

impl Default for SearchWords {
    fn default() -> Self {
        Self {
            placeholder: "Search".into(),
            empty: Box::new(|query| format!("Nothing matches \u{201c}{query}\u{201d}.")),
            see_all: Box::new(|query| format!("See all results for \u{201c}{query}\u{201d}")),
            searching: "Searching".into(),
            failed: Box::new(|_| "The search did not answer.".into()),
            retry: "Retry".into(),
            too_short: Box::new(|least| format!("Type {least} characters or more to search.")),
        }
    }
}

impl SearchWords {
    /// The words as the catalog holds them (`search.*`), English where it has none.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        let word = |key: &str| catalog.get(&format!("search.{key}")).map(str::to_owned);
        let phrase =
            |key: &str, name: &'static str, fallback: Box<dyn Fn(&str) -> String>| -> Box<dyn Fn(&str) -> String> {
                match word(key) {
                    Some(message) => Box::new(move |value| crate::words::say(&message, &[(name, value)])),
                    None => fallback,
                }
            };
        Self {
            placeholder: word("placeholder").unwrap_or(english.placeholder),
            empty: phrase("empty", "query", english.empty),
            see_all: phrase("seeAll", "query", english.see_all),
            searching: word("searching").unwrap_or(english.searching),
            failed: phrase("failed", "reason", english.failed),
            retry: word("retry").unwrap_or(english.retry),
            too_short: match word("tooShort") {
                Some(message) => {
                    Box::new(move |least| crate::words::say(&message, &[("minQuery", &least.to_string())]))
                }
                None => english.too_short,
            },
        }
    }
}

/// What the search was asked this frame.
#[derive(Clone, Debug, Default)]
pub struct SearchResponse {
    /// A result opened: its group's kind and its id. The list closes.
    pub opened: Option<(String, String)>,
    /// The way to the results page was taken, for this query.
    pub see_all: Option<String>,
    /// Retry was chosen after the search failed: the app asks its search again.
    pub retry: bool,
}

/// What the preview pane draws for the highlighted result.
pub type SearchPreview<'a> = &'a dyn Fn(&SearchResult, &mut Ui);

/// The one search for a page, as sokkel-ui's `Search`: the app answers the query with `groups`
/// each frame, and they open in a popover under the field (512 wide, 736 with a preview, at most
/// 480 tall), grouped under their headings, each result its icon on a 32 muted tile, its title
/// with the query's words marked and a line under it. The list opens on typing, a press on the
/// field or Down, never on focus alone; the arrows move through it, Enter opens the highlighted
/// result, Escape closes it and a second Escape clears the field. With `see_all` the list ends in
/// a way to the full results page, which Enter also takes when nothing is listed.
pub struct Search<'a> {
    id: Id,
    query: &'a mut String,
    groups: &'a [SearchGroup],
    see_all: bool,
    preview: Option<SearchPreview<'a>>,
    width: Option<f32>,
    words: SearchWords,
    shortcut: bool,
    min_query: usize,
    searching: bool,
    failed: Option<String>,
    within: Option<Rect>,
}

#[derive(Clone, Copy, Default)]
struct State {
    open: bool,
    highlight: usize,
    /// When the app began to be awaited, on the context's clock.
    waiting_since: Option<f64>,
}

/// How long an answer is awaited before the list shows the wait, in seconds, as the web's
/// `wait-shown`.
const WAIT_SHOWN: f64 = 0.3;

impl<'a> Search<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, query: &'a mut String, groups: &'a [SearchGroup]) -> Self {
        Self {
            id: Id::unique(("sokkel-search", id)),
            query,
            groups,
            see_all: false,
            preview: None,
            width: None,
            words: SearchWords::default(),
            shortcut: true,
            min_query: 1,
            searching: false,
            failed: None,
            within: None,
        }
    }

    /// Whether `/` reaches the field while nothing else has the keyboard, drawn at its end; on by
    /// default, off for a search that is not the page's, such as a map's.
    pub fn shortcut(mut self, shortcut: bool) -> Self {
        self.shortcut = shortcut;
        self
    }

    /// The characters needed before the results show; shorter, the list says how many it needs.
    /// 1 by default.
    pub fn min_query(mut self, least: usize) -> Self {
        self.min_query = least.max(1);
        self
    }

    /// The app's answer to the query is awaited: what is listed stays and cannot be chosen,
    /// dimmed once the wait has run 300 ms; with nothing listed the list says it is searching then.
    pub fn searching(mut self, searching: bool) -> Self {
        self.searching = searching;
        self
    }

    /// The app's search failed, for this reason: the list says so, with Retry in the results'
    /// place, which [`SearchResponse::retry`] answers.
    pub fn failed(mut self, reason: Option<impl Into<String>>) -> Self {
        self.failed = reason.map(Into::into);
        self
    }

    /// Keep the results within a box, such as the map the search stands over, rather than the
    /// window alone.
    pub fn within(mut self, within: Rect) -> Self {
        self.within = Some(within);
        self
    }

    /// End the list in a way to the full results page.
    pub fn see_all(mut self, see_all: bool) -> Self {
        self.see_all = see_all;
        self
    }

    pub fn preview(mut self, preview: SearchPreview<'a>) -> Self {
        self.preview = Some(preview);
        self
    }

    /// The field's width; as `SearchField` takes it otherwise.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn words(mut self, words: SearchWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> SearchResponse {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        let mut out = SearchResponse::default();
        let mut state: State = ctx.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let before = self.query.clone();
        let mut field = SearchField::new(self.id.with("field"), self.query);
        if self.shortcut {
            field = field.keys("/");
        }
        field = field.placeholder(&self.words.placeholder);
        if let Some(width) = self.width {
            field = field.width(width);
        }
        let response = field.show(ui);
        let typed = *self.query != before;
        if typed {
            state.open = true;
            state.highlight = 0;
        }
        if response.clicked() {
            state.open = true;
        }
        let trimmed = self.query.trim().to_owned();
        let now = ctx.input(|i| i.time);
        // results awaited: those listed stay, out of reach, dimmed once the wait is slow
        let stale = self.searching && self.failed.is_none();
        state.waiting_since = if stale {
            Some(state.waiting_since.unwrap_or(now))
        } else {
            None
        };
        let slow = state.waiting_since.is_some_and(|since| now - since >= WAIT_SHOWN);
        if stale && !slow {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(WAIT_SHOWN));
        }
        let failed = self.failed.is_some();
        let entries: Vec<(&SearchGroup, &SearchResult)> = if stale || failed {
            Vec::new()
        } else {
            self.groups
                .iter()
                .flat_map(|g| g.results.iter().map(move |r| (g, r)))
                .collect()
        };
        let see_all = self.see_all && !trimmed.is_empty();
        // the options before the way to the results page: the results, or Retry after a failure
        let lead = if failed { 1 } else { entries.len() };
        let count = lead + usize::from(see_all);
        let long_enough = trimmed.chars().count() >= self.min_query;
        if response.has_focus() {
            // the field keeps Escape while there is a list to close or words to clear, rather than
            // egui taking it to let go of the focus
            let keeps = state.open || !self.query.is_empty();
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: keeps,
                        ..Default::default()
                    },
                )
            });
            let (down, up, enter, escape) = ctx.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::Enter),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
                )
            });
            if down {
                if state.open {
                    state.highlight = (state.highlight + 1).min(count.saturating_sub(1));
                } else {
                    state.open = true;
                }
            }
            if up {
                state.highlight = state.highlight.saturating_sub(1);
            }
            if escape {
                if state.open && !trimmed.is_empty() {
                    state.open = false;
                } else {
                    self.query.clear();
                    state.open = false;
                }
            }
            if enter && state.open && long_enough {
                choose(&entries, failed, state.highlight, see_all, &trimmed, &mut out);
            }
        }
        // Enter takes the focus from egui's field; the list stays bound to what was typed
        if response.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) && state.open && long_enough {
            choose(&entries, failed, state.highlight, see_all, &trimmed, &mut out);
        }
        let short = state.open && !trimmed.is_empty() && !long_enough;
        let shown = (state.open && long_enough) || short;
        if shown {
            let width: f32 = if self.preview.is_some() { 736.0 } else { 512.0 };
            let screen = match self.within {
                Some(within) => within.intersect(ctx.content_rect()),
                None => ctx.content_rect(),
            };
            // a margin of 16 within the window; none within a box of the app's
            let margin = if self.within.is_some() { 0.0 } else { 16.0 };
            let width = width.min(screen.width() - margin * 2.0).max(response.rect.width());
            let at = pos2(
                response.rect.left().min(screen.right() - margin - width),
                response.rect.bottom() + 4.0,
            );
            let area = egui::Area::new(self.id.with("results"))
                .order(egui::Order::Foreground)
                .fixed_pos(at)
                .show(&ctx, |ui| {
                    super::popup_frame(&t).show(ui, |ui| {
                        ui.set_width(width - 2.0);
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        let list_height = 480.0 - if see_all { 45.0 } else { 0.0 };
                        let highlighted = entries.get(state.highlight).map(|(_, r)| *r);
                        ui.horizontal_top(|ui| {
                            let list_width = if self.preview.is_some() && highlighted.is_some() {
                                (width - 2.0) * 0.55
                            } else {
                                width - 2.0
                            };
                            ui.allocate_ui_with_layout(
                                vec2(list_width, list_height),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    egui::ScrollArea::vertical()
                                        .id_salt(self.id.with("list"))
                                        .max_height(list_height)
                                        .auto_shrink([false, true])
                                        .show(ui, |ui| {
                                            egui::Frame::new().inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                                                ui.set_width(list_width - 12.0);
                                                if short {
                                                    // how many characters a search needs
                                                    ui.add_space(4.0);
                                                    ui.horizontal(|ui| {
                                                        ui.add_space(6.0);
                                                        ui.add(
                                                            egui::Label::new(
                                                                TextRole::Body
                                                                    .rich(&t, (self.words.too_short)(self.min_query))
                                                                    .color(t.color("muted-foreground")),
                                                            )
                                                            .wrap(),
                                                        );
                                                    });
                                                    ui.add_space(4.0);
                                                    return;
                                                }
                                                let listed = self.groups.iter().any(|g| !g.results.is_empty());
                                                if failed {
                                                    // the failure said, with Retry in the results' place
                                                    let reason = self.failed.as_deref().unwrap_or_default();
                                                    ui.add_space(8.0);
                                                    ui.horizontal(|ui| {
                                                        ui.add_space(8.0);
                                                        ui.add(
                                                            egui::Label::new(
                                                                TextRole::Body
                                                                    .rich(&t, (self.words.failed)(reason))
                                                                    .color(t.color("muted-foreground")),
                                                            )
                                                            .wrap(),
                                                        );
                                                    });
                                                    ui.add_space(4.0);
                                                    let on = state.highlight == 0;
                                                    let row = retry_row(ui, &self.words.retry, on);
                                                    if row.hovered()
                                                        && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                                    {
                                                        state.highlight = 0;
                                                    }
                                                    if row.clicked() {
                                                        out.retry = true;
                                                    }
                                                    return;
                                                }
                                                if !listed && stale {
                                                    // until the wait is slow the line keeps its room unseen
                                                    ui.add_space(24.0);
                                                    ui.vertical_centered(|ui| {
                                                        let ink = if slow {
                                                            t.color("muted-foreground")
                                                        } else {
                                                            egui::Color32::TRANSPARENT
                                                        };
                                                        let galley = egui::WidgetText::from(
                                                            TextRole::Body.rich(&t, &self.words.searching),
                                                        )
                                                        .into_galley(
                                                            ui,
                                                            Some(egui::TextWrapMode::Extend),
                                                            f32::INFINITY,
                                                            TextRole::Body.font(&t),
                                                        );
                                                        let size = vec2(16.0 + 8.0 + galley.size().x, galley.size().y);
                                                        let (line, _) = ui.allocate_exact_size(size, Sense::hover());
                                                        if slow {
                                                            super::spinner(
                                                                ui,
                                                                ui.painter(),
                                                                pos2(line.left() + 8.0, line.center().y),
                                                                6.0,
                                                                t.color("faint"),
                                                            );
                                                        }
                                                        ui.painter().galley(
                                                            pos2(line.left() + 24.0, line.top()),
                                                            galley,
                                                            ink,
                                                        );
                                                    });
                                                    ui.add_space(24.0);
                                                    return;
                                                }
                                                // an earlier answer, dimmed once the wait is slow
                                                if stale && slow {
                                                    ui.set_opacity(0.5);
                                                }
                                                if !listed {
                                                    ui.add_space(24.0);
                                                    ui.vertical_centered(|ui| {
                                                        ui.label(
                                                            TextRole::Body
                                                                .rich(&t, (self.words.empty)(&trimmed))
                                                                .color(t.color("muted-foreground")),
                                                        );
                                                    });
                                                    ui.add_space(24.0);
                                                }
                                                let mut index = 0;
                                                for group in self.groups.iter().filter(|g| !g.results.is_empty()) {
                                                    ui.horizontal(|ui| {
                                                        ui.add_space(8.0);
                                                        ui.vertical(|ui| {
                                                            ui.add_space(6.0);
                                                            super::group_label(ui, &group.title);
                                                            ui.add_space(4.0);
                                                        });
                                                    });
                                                    for result in &group.results {
                                                        let on = !stale && state.highlight == index;
                                                        let row = option_row(ui, result, &trimmed, on);
                                                        if row.hovered()
                                                            && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                                        {
                                                            state.highlight = index;
                                                        }
                                                        if row.clicked() && !stale {
                                                            out.opened = Some((group.kind.clone(), result.id.clone()));
                                                        }
                                                        index += 1;
                                                    }
                                                }
                                            });
                                        });
                                },
                            );
                            if let (Some(preview), Some(result)) = (self.preview, highlighted) {
                                let rect = ui.available_rect_before_wrap();
                                ui.painter().vline(
                                    rect.left() + 0.5,
                                    rect.top()..=rect.top() + list_height,
                                    Stroke::new(1.0, t.color("border")),
                                );
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width(), list_height),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        egui::ScrollArea::vertical()
                                            .id_salt(self.id.with("preview"))
                                            .max_height(list_height)
                                            .show(ui, |ui| {
                                                egui::Frame::new().inner_margin(egui::Margin::same(12)).show(
                                                    ui,
                                                    |ui| {
                                                        ui.set_width(ui.available_width());
                                                        preview(result, ui);
                                                    },
                                                );
                                            });
                                    },
                                );
                            }
                        });
                        if see_all && !short {
                            let rect = ui.available_rect_before_wrap();
                            ui.painter()
                                .hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, t.color("border")));
                            egui::Frame::new().inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                                let on = state.highlight == lead;
                                let (row, hit) =
                                    ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                                if on || hit.hovered() {
                                    ui.painter().rect_filled(row, t.radius("md"), t.color("accent"));
                                }
                                let ink = if on {
                                    t.color("accent-foreground")
                                } else {
                                    t.color("muted-foreground")
                                };
                                let words = (self.words.see_all)(&trimmed);
                                let galley = egui::WidgetText::from(TextRole::Body.rich(&t, words)).into_galley(
                                    ui,
                                    Some(egui::TextWrapMode::Truncate),
                                    row.width() - 40.0,
                                    TextRole::Body.font(&t),
                                );
                                ui.painter().galley(
                                    pos2(row.left() + 8.0, row.center().y - galley.size().y / 2.0),
                                    galley,
                                    ink,
                                );
                                icons::paint(
                                    ui.painter(),
                                    pos2(row.right() - 8.0 - 8.0, row.center().y),
                                    Icon::ArrowRight,
                                    16.0,
                                    ink,
                                );
                                if hit.clicked() {
                                    out.see_all = Some(trimmed.clone());
                                }
                            });
                        }
                    });
                });
            // a press outside the field and the list closes it
            let outside = ctx.input(|i| i.pointer.any_pressed())
                && ctx
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|p| !area.response.rect.contains(p) && !response.rect.contains(p));
            if outside {
                state.open = false;
            }
        }
        if out.opened.is_some() || out.see_all.is_some() {
            state.open = false;
            self.query.clear();
        }
        ctx.data_mut(|d| d.insert_temp(self.id, state));
        out
    }
}

/// Retry, after a failed search: its icon and its word, the accent ground while highlighted.
fn retry_row(ui: &mut Ui, word: &str, on: bool) -> egui::Response {
    let t = tokens(ui.ctx());
    let (rect, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
    if on {
        ui.painter().rect_filled(rect, t.radius("md"), t.color("accent"));
    }
    let (ink, quiet) = if on {
        (t.color("accent-foreground"), t.color("accent-foreground"))
    } else {
        (t.color("foreground"), t.color("muted-foreground"))
    };
    icons::paint(
        ui.painter(),
        pos2(rect.left() + 8.0 + 8.0, rect.center().y),
        Icon::RotateCw,
        16.0,
        quiet,
    );
    let galley = egui::WidgetText::from(TextRole::Body.rich(&t, word)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        rect.width() - 42.0,
        TextRole::Body.font(&t),
    );
    ui.painter().galley(
        pos2(rect.left() + 8.0 + 16.0 + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    hit
}

/// The result, Retry or the way to the results page at `index`, as Enter takes it.
fn choose(
    entries: &[(&SearchGroup, &SearchResult)],
    failed: bool,
    index: usize,
    see_all: bool,
    query: &str,
    out: &mut SearchResponse,
) {
    if failed {
        match index {
            0 => out.retry = true,
            _ if see_all => out.see_all = Some(query.to_owned()),
            _ => {}
        }
        return;
    }
    match entries.get(index) {
        Some((group, result)) => out.opened = Some((group.kind.clone(), result.id.clone())),
        None if see_all => out.see_all = Some(query.to_owned()),
        None => {}
    }
}

/// One result in the list: 8 across and 6 over and under, the accent ground while highlighted;
/// its icon on a 32 muted tile, 10 before its title over its line, the query's words marked.
fn option_row(ui: &mut Ui, result: &SearchResult, query: &str, on: bool) -> egui::Response {
    let t = tokens(ui.ctx());
    let tile = 32.0;
    let (rect, hit) = ui.allocate_exact_size(vec2(ui.available_width(), tile + 12.0), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &result.title));
    if on {
        ui.painter().rect_filled(rect, t.radius("md"), t.color("accent"));
    }
    let mut x = rect.left() + 8.0;
    let ground = if on { t.color("accent") } else { t.color("popover") };
    if crate::widgets::search_results::result_tile(
        ui,
        &t,
        result,
        pos2(x, rect.center().y),
        tile,
        &[t.color("popover"), ground],
    ) {
        x += tile + 10.0;
    }
    let (ink, quiet) = if on {
        (t.color("accent-foreground"), t.color("accent-foreground"))
    } else {
        (t.color("foreground"), t.color("muted-foreground"))
    };
    let mut end = rect.right() - 8.0;
    if let Some(meta) = &result.meta {
        let galley = egui::WidgetText::from(TextRole::Help.rich(&t, meta)).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Help.font(&t),
        );
        end -= galley.size().x;
        ui.painter()
            .galley(pos2(end, rect.center().y - galley.size().y / 2.0), galley, quiet);
        end -= 10.0;
    }
    let room = (end - x).max(1.0);
    let title = ui
        .painter()
        .layout_job(marked(ui, &result.title, query, TextRole::Body, 400.0, ink, room));
    let detail = result.detail.as_ref().map(|d| {
        ui.painter()
            .layout_job(marked(ui, d, query, TextRole::Help, 400.0, quiet, room))
    });
    let height = title.size().y + detail.as_ref().map_or(0.0, |d| d.size().y);
    let mut y = rect.center().y - height / 2.0;
    let title_height = title.size().y;
    ui.painter().galley(pos2(x, y), title, ink);
    y += title_height;
    if let Some(detail) = detail {
        ui.painter().galley(pos2(x, y), detail, quiet);
    }
    hit
}
