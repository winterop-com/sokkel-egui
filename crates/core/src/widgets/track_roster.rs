//! The tracks a console watches as one list, after sokkel-ui's `TrackRoster`.

use std::cell::RefCell;
use std::sync::Arc;

use egui::{Id, Painter, Rect, Ui};

use super::{
    Cell, Column, DataTable, Filter, FilterBar, FilterBarWords, FilterField, FilterType, FilterValue,
    FreshnessThresholds, GroupLabel, TableState, TableVariant, TableWords, TrackCard, TrackCardWords, TrackGlyph,
    TrackGlyphSize, TrackKind, TrackState, filter_rows,
};
use crate::{TrackAffiliation, tokens};

/// A picture of a track, painted to cover the square it is given.
pub type TrackThumbnail = Arc<dyn Fn(&Painter, Rect) + Send + Sync>;

/// One track as the roster lists it: what its card shows, as sokkel-ui's `TrackRosterItem`.
#[derive(Clone)]
pub struct TrackRosterItem {
    pub id: String,
    pub name: String,
    /// Its id in the code face after the name; left out, the card shows `id` where it differs
    /// from the name.
    pub code: Option<String>,
    pub kind: TrackKind,
    pub affiliation: TrackAffiliation,
    pub heading: Option<f32>,
    pub thumbnail: Option<TrackThumbnail>,
    pub states: Vec<TrackState>,
    pub detail: Option<String>,
    /// When it was last heard from, in milliseconds since the epoch.
    pub updated_at: Option<i64>,
}

impl TrackRosterItem {
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: TrackKind, affiliation: TrackAffiliation) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            code: None,
            kind,
            affiliation,
            heading: None,
            thumbnail: None,
            states: Vec::new(),
            detail: None,
            updated_at: None,
        }
    }

    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn heading(mut self, degrees: f32) -> Self {
        self.heading = Some(degrees);
        self
    }

    pub fn thumbnail(mut self, paint: impl Fn(&Painter, Rect) + Send + Sync + 'static) -> Self {
        self.thumbnail = Some(Arc::new(paint));
        self
    }

    pub fn states(mut self, states: impl IntoIterator<Item = impl Into<TrackState>>) -> Self {
        self.states = states.into_iter().map(Into::into).collect();
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn updated_at(mut self, ms: i64) -> Self {
        self.updated_at = Some(ms);
        self
    }
}

/// The words a track roster says, English by default, as sokkel-ui's `TrackRosterWords`
/// (`trackRoster.*`), with its cards', its table's and its filter bar's.
#[derive(Clone, Debug)]
pub struct TrackRosterWords {
    /// The search field's placeholder (`trackRoster.search`).
    pub search: String,
    /// The filter field and sort choice of the affiliation (`trackRoster.affiliation`).
    pub affiliation: String,
    /// The filter field and sort choice of the kind (`trackRoster.kind`).
    pub kind: String,
    /// The filter field of the states (`trackRoster.state`).
    pub state: String,
    /// The sort choice of the name (`trackRoster.name`).
    pub name: String,
    /// The sort choice of the freshness, the freshest first (`trackRoster.freshest`).
    pub freshest: String,
    /// Said with no tracks, or none the search and filters keep (`trackRoster.empty`).
    pub empty: String,
    /// The cards' words, with the affiliations' and kinds' names and the freshness's.
    pub card: TrackCardWords,
    /// The table's own words, such as its count.
    pub table: TableWords,
    /// The filter bar's words; the app's catalog's (`filterBar.*`) when `None`.
    pub filters: Option<FilterBarWords>,
}

impl Default for TrackRosterWords {
    fn default() -> Self {
        Self {
            search: "Search".into(),
            affiliation: "Affiliation".into(),
            kind: "Kind".into(),
            state: "State".into(),
            name: "Name".into(),
            freshest: "Last heard".into(),
            empty: "No tracks.".into(),
            card: TrackCardWords::default(),
            table: TableWords::default(),
            filters: None,
        }
    }
}

/// The orders a roster sorts in, as sokkel-ui's sort columns: by name, A to Z by default; by
/// affiliation and kind in their own orders; by when last heard, the freshest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackRosterSort {
    Name,
    Affiliation,
    Kind,
    Updated,
}

impl TrackRosterSort {
    const ALL: [Self; 4] = [Self::Name, Self::Affiliation, Self::Kind, Self::Updated];

    fn column(self) -> usize {
        Self::ALL.iter().position(|one| *one == self).unwrap_or(0)
    }
}

/// What a roster keeps between frames; the app holds it: the search typed, the filters, the
/// table's state (its sort, its folded groups) and the selection last drawn.
#[derive(Clone, Debug)]
pub struct TrackRosterState {
    pub search: String,
    pub filters: Vec<Filter>,
    pub table: TableState,
    /// The selection as the roster last drew it, so one picked from outside is told apart.
    seen: Option<String>,
    /// The track last pressed in the list, which is in view already.
    pressed: Option<String>,
}

impl Default for TrackRosterState {
    fn default() -> Self {
        Self::sorted(TrackRosterSort::Name, true)
    }
}

impl TrackRosterState {
    /// A roster that starts in `sort`, ascending or not.
    pub fn sorted(sort: TrackRosterSort, ascending: bool) -> Self {
        Self {
            search: String::new(),
            filters: Vec::new(),
            table: TableState::sorted(sort.column(), ascending),
            seen: None,
            pressed: None,
        }
    }

    /// A roster that starts with `filters`, as sokkel-ui's `defaultFilters`.
    pub fn filtered(mut self, filters: impl IntoIterator<Item = Filter>) -> Self {
        self.filters = filters.into_iter().collect();
        self
    }

    /// The order it sorts in, and whether it ascends; `None` for the tracks' own order.
    pub fn sort(&self) -> Option<(TrackRosterSort, bool)> {
        self.table
            .sort
            .and_then(|(column, ascending)| TrackRosterSort::ALL.get(column).map(|sort| (*sort, ascending)))
    }

    pub fn set_sort(&mut self, sort: Option<(TrackRosterSort, bool)>) {
        self.table.sort = sort.map(|(sort, ascending)| (sort.column(), ascending));
    }

    /// Whether the group of `affiliation` is folded under its head.
    pub fn folded(&self, affiliation: TrackAffiliation) -> bool {
        self.table.folded.contains(affiliation_key(affiliation))
    }

    /// Fold the group of `affiliation` under its head, or open it.
    pub fn fold(&mut self, affiliation: TrackAffiliation, folded: bool) {
        let key = affiliation_key(affiliation).to_owned();
        if folded {
            self.table.folded.insert(key);
        } else {
            self.table.folded.remove(&key);
        }
    }
}

/// What a roster did this frame.
pub struct TrackRosterResponse {
    pub response: egui::Response,
    /// The track pressed in the list, or picked with Enter, by its id, as sokkel-ui's `onSelect`.
    pub selected: Option<String>,
    /// A track's affiliation chosen from its card's menu (with
    /// [`TrackRoster::affiliation_menu`]), as sokkel-ui's `onAffiliationChange`.
    pub affiliation: Option<(String, TrackAffiliation)>,
    /// The filters changed this frame.
    pub filters_changed: bool,
}

/// An affiliation's key, as the filters and the group heads hold it.
fn affiliation_key(affiliation: TrackAffiliation) -> &'static str {
    match affiliation {
        TrackAffiliation::Friend => "friend",
        TrackAffiliation::Hostile => "hostile",
        TrackAffiliation::Neutral => "neutral",
        TrackAffiliation::Unknown => "unknown",
        TrackAffiliation::Pending => "pending",
    }
}

/// A kind's key, as the filters hold it.
fn kind_key(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Vessel => "vessel",
        TrackKind::Aircraft => "aircraft",
        TrackKind::Vehicle => "vehicle",
        TrackKind::Sensor => "sensor",
        TrackKind::Satellite => "satellite",
        TrackKind::Other => "other",
    }
}

/// The fields a roster filters on, as sokkel-ui's `trackFilterFields`: the affiliation (each with
/// a dot in its color), the kinds there are (each with its glyph) and, when any track has one,
/// the states, A to Z.
pub fn track_filter_fields<'f>(
    tracks: &[TrackRosterItem],
    words: &TrackRosterWords,
) -> Vec<FilterField<'f, TrackRosterItem>> {
    let names = &words.card.names;
    let mut states: Vec<String> = tracks
        .iter()
        .flat_map(|track| track.states.iter().map(|state| state.label.clone()))
        .collect();
    states.sort();
    states.dedup();
    let kinds: Vec<TrackKind> = TrackKind::ALL
        .into_iter()
        .filter(|kind| tracks.iter().any(|track| track.kind == *kind))
        .collect();
    let mut fields = vec![
        FilterField::new(
            "affiliation",
            &words.affiliation,
            FilterType::Set,
            |track: &TrackRosterItem| FilterValue::Set(vec![affiliation_key(track.affiliation).to_owned()]),
        )
        .options(
            TrackAffiliation::ALL
                .map(|affiliation| (affiliation_key(affiliation), names.affiliation(affiliation).to_owned())),
        )
        .option_mark(|painter, rect, value| {
            // a dot 8 across in the affiliation's color, as a `Dot` of size md
            if let Some(affiliation) = TrackAffiliation::ALL.into_iter().find(|a| affiliation_key(*a) == value) {
                let color = tokens(painter.ctx()).color(affiliation.token());
                painter.circle_filled(rect.center(), 4.0, color);
            }
        }),
        FilterField::new("kind", &words.kind, FilterType::Set, |track: &TrackRosterItem| {
            FilterValue::Set(vec![kind_key(track.kind).to_owned()])
        })
        .options(kinds.iter().map(|kind| (kind_key(*kind), names.kind(*kind).to_owned())))
        .option_mark(|painter, rect, value| {
            // the kind's glyph, small, in the ink around it
            if let Some(kind) = TrackKind::ALL.into_iter().find(|k| kind_key(*k) == value) {
                let ink = tokens(painter.ctx()).color("popover-foreground");
                TrackGlyph::new(kind)
                    .size(TrackGlyphSize::Sm)
                    .paint(painter, rect.center(), ink);
            }
        }),
    ];
    if !states.is_empty() {
        fields.push(
            FilterField::new("state", &words.state, FilterType::Set, |track: &TrackRosterItem| {
                FilterValue::Set(track.states.iter().map(|state| state.label.clone()).collect())
            })
            .options(states.into_iter().map(|state| (state.clone(), state))),
        );
    }
    fields
}

/// The tracks kept by `query`: those whose name and id hold every word of it, without case, as
/// the web's table search.
fn searched<'r>(tracks: Vec<&'r TrackRosterItem>, query: &str) -> Vec<&'r TrackRosterItem> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return tracks;
    }
    tracks
        .into_iter()
        .filter(|track| {
            let said = format!("{} {}", track.name, track.code.as_deref().unwrap_or(&track.id)).to_lowercase();
            words.iter().all(|word| said.contains(word.as_str()))
        })
        .collect()
}

/// The tracks a console watches, as one list, after sokkel-ui's `TrackRoster`: a [`DataTable`]
/// in its list look of unframed [`TrackCard`] rows, each as tall as its card and padded 6 over
/// and under it, gathered under their affiliations' heads (friend, hostile, neutral, unknown,
/// pending), each head a dot in the affiliation's color, its name and its count, a press folding
/// its group. The list has no column heads; its bar holds a search over the names and ids
/// (reached by "/"), the count and a sort menu (Name, Affiliation, Kind, Last heard: the
/// freshest first), and under them a [`FilterBar`] on the affiliation, the kind and the states.
/// The track `selected` is drawn as the table's chosen row; a press, or Enter on the active row,
/// reports another. One picked from outside, as on a map, unfolds its group and scrolls into
/// view, the focus staying where it was. Once a row is pressed or reached by Tab, the arrows
/// move the active row past the heads.
pub struct TrackRoster<'a> {
    id: Id,
    tracks: &'a [TrackRosterItem],
    state: &'a mut TrackRosterState,
    selected: Option<&'a str>,
    menu: bool,
    now: Option<i64>,
    thresholds: FreshnessThresholds,
    framed: bool,
    height: Option<f32>,
    stretch: bool,
    words: TrackRosterWords,
}

impl<'a> TrackRoster<'a> {
    pub fn new(id: impl egui::AsIdSalt, tracks: &'a [TrackRosterItem], state: &'a mut TrackRosterState) -> Self {
        Self {
            id: Id::unique(id),
            tracks,
            state,
            selected: None,
            menu: false,
            now: None,
            thresholds: FreshnessThresholds::default(),
            framed: true,
            height: None,
            stretch: false,
            words: TrackRosterWords::default(),
        }
    }

    /// The id of the track picked, drawn as chosen and brought into view when it changes from
    /// outside, as a press on a map does.
    pub fn selected(mut self, id: Option<&'a str>) -> Self {
        self.selected = id;
        self
    }

    /// Makes each card's affiliation a menu of the five, as sokkel-ui's `onAffiliationChange`; the
    /// one chosen is [`TrackRosterResponse::affiliation`].
    pub fn affiliation_menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }

    /// The moment every card's freshness counts from; without it, the system clock.
    pub fn now(mut self, ms: i64) -> Self {
        self.now = Some(ms);
        self
    }

    /// Where the cards' freshness turns stale and lost.
    pub fn freshness(mut self, thresholds: FreshnessThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// `false` draws the list without its own frame, for a panel or a section that draws one.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// The most the rows take before they scroll.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Stretch the list to the bottom of the room it is given, its rows scrolling inside.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    pub fn words(mut self, words: TrackRosterWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> TrackRosterResponse {
        let t = tokens(ui.ctx());
        let words = &self.words;
        let names = &words.card.names;
        let fields = track_filter_fields(self.tracks, words);
        let kept = filter_rows(self.tracks, &self.state.filters, &fields);
        // the count, as the web's: the filtered tracks before the search while a filter keeps fewer
        let total = (kept.len() != self.tracks.len()).then_some(kept.len());
        let shown = searched(kept, &self.state.search);

        // the columns: the card, then three only the sort menu reads, hidden
        let columns = [
            Column::new(&words.name, 192.0).fill().hideable(false),
            Column::new(&words.affiliation, 0.0).numeric().hideable(false),
            Column::new(&words.kind, 0.0).numeric().hideable(false),
            Column::new(&words.freshest, 0.0).numeric().hideable(false),
        ];
        self.state.table.hidden = (1..columns.len()).collect();
        let rows: Vec<Vec<Cell>> = shown
            .iter()
            .map(|track| {
                let rank = |at: Option<usize>| Cell::Number {
                    value: at.unwrap_or(0) as f64,
                    text: String::new(),
                };
                vec![
                    Cell::Slot {
                        words: track.name.clone(),
                    },
                    rank(TrackAffiliation::ALL.iter().position(|a| *a == track.affiliation)),
                    rank(TrackKind::ALL.iter().position(|k| *k == track.kind)),
                    // the freshest first: the latest time the least; never heard, last
                    Cell::Number {
                        value: track.updated_at.map_or(1e15, |ms| -(ms as f64)),
                        text: String::new(),
                    },
                ]
            })
            .collect();
        let groups: Vec<&str> = shown.iter().map(|track| affiliation_key(track.affiliation)).collect();

        // the selection: one changed from outside, not pressed here, is revealed
        let selected = self.selected.map(str::to_owned);
        let opened = selected
            .as_deref()
            .and_then(|id| shown.iter().position(|track| track.id == id));
        let mut reveal = None;
        if selected != self.state.seen {
            if selected.is_some() && selected != self.state.pressed {
                reveal = opened;
            }
            self.state.pressed = None;
            self.state.seen = selected.clone();
        }

        let chosen_affiliation: RefCell<Option<(String, TrackAffiliation)>> = RefCell::new(None);
        let mut filters_changed = false;
        let filter_id = self.id.with("filters");
        let filters = &mut self.state.filters;
        let filter_words = words.filters.clone();
        let fields_ref = &fields;
        let changed_ref = &mut filters_changed;
        let card = |ui: &mut Ui, index: usize, _column: usize| {
            let Some(track) = shown.get(index) else {
                return;
            };
            let mut card = TrackCard::new(
                self.id.with(("card", &track.id)),
                &track.name,
                track.kind,
                track.affiliation,
            )
            .code(track.code.clone().unwrap_or_else(|| track.id.clone()))
            .states(track.states.iter().cloned())
            .freshness(self.thresholds)
            .affiliation_menu(self.menu)
            .framed(false)
            .words(words.card.clone());
            if let Some(heading) = track.heading {
                card = card.heading(heading);
            }
            if let Some(paint) = &track.thumbnail {
                let paint = paint.clone();
                card = card.thumbnail(move |painter, rect| paint(painter, rect));
            }
            if let Some(detail) = &track.detail {
                card = card.detail(detail);
            }
            if let Some(at) = track.updated_at {
                card = card.updated_at(at);
            }
            if let Some(now) = self.now {
                card = card.now(now);
            }
            // the card padded 6 over and under it, as the web's `py-1.5`
            let room = ui.available_width();
            ui.vertical(|ui| {
                ui.set_width(room);
                ui.add_space(6.0);
                let shown = card.show(ui);
                ui.add_space(6.0);
                if let Some(affiliation) = shown.affiliation {
                    *chosen_affiliation.borrow_mut() = Some((track.id.clone(), affiliation));
                }
            });
        };
        let mut table = DataTable::new(self.id.with("table"), &columns, &rows, &mut self.state.table)
            .variant(TableVariant::List)
            .heads(false)
            .auto_rows()
            .fits(true)
            .footer(false)
            .framed(self.framed)
            .stretch(self.stretch)
            .search(&mut self.state.search)
            .search_placeholder(&words.search)
            .toolbar(move |ui| {
                let mut bar = FilterBar::new(filter_id, fields_ref, filters);
                if let Some(words) = filter_words {
                    bar = bar.words(words);
                }
                *changed_ref = bar.show(ui);
            })
            .groups(groups)
            .group_order(TrackAffiliation::ALL.map(affiliation_key))
            .group_label(
                |key| match TrackAffiliation::ALL.into_iter().find(|a| affiliation_key(*a) == key) {
                    Some(affiliation) => {
                        GroupLabel::new(names.affiliation(affiliation)).dot(t.color(affiliation.token()))
                    }
                    None => GroupLabel::new(key).dot(t.color("faint")),
                },
            )
            .keys(shown.iter().map(|track| track.id.clone()))
            .opened(opened)
            .reveal(reveal)
            .row_keys(true)
            .slot(card)
            .words(TableWords {
                empty: words.empty.clone(),
                ..words.table.clone()
            });
        if let Some(height) = self.height {
            table = table.height(height);
        }
        if let Some(total) = total {
            table = table.total(total);
        }
        let out = table.show(ui);
        let pressed = self
            .state
            .table
            .opened
            .take()
            .and_then(|index| shown.get(index))
            .map(|track| track.id.clone());
        if let Some(id) = &pressed {
            self.state.pressed = Some(id.clone());
        }
        if filters_changed {
            ui.ctx().request_repaint();
        }
        TrackRosterResponse {
            response: out.response,
            selected: pressed,
            affiliation: chosen_affiliation.into_inner(),
            filters_changed,
        }
    }
}
