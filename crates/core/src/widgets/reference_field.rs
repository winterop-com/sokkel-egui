//! sokkel-ui's `ReferenceField`: a field that points at one object or asset.

use egui::{Align2, Id, Key, Modifiers, Order, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{DragData, FieldSize, carried, carry_target};
use crate::{Catalog, Icon, icons, tokens};

/// One object or asset a reference field points at, as the web's `Reference`.
#[derive(Clone, Debug, Default)]
pub struct Reference {
    pub id: String,
    pub label: String,
    /// What sort of thing it is, such as `texture` or `prefab`, which a field's `accept` is held to.
    pub kind: Option<String>,
    /// Its icon, before its name in the field and in the list, as the web's `renderIcon` draws it.
    pub icon: Option<Icon>,
}

impl PartialEq for Reference {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.label == other.label && self.kind == other.kind
    }
}

impl Reference {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: None,
            icon: None,
        }
    }

    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Whether a field takes a reference: every kind without `accept`, or those it names, as the web's
/// `acceptsReference`.
pub fn accepts_reference(reference: &Reference, accept: Option<&[String]>) -> bool {
    accept.is_none_or(|kinds| reference.kind.as_ref().is_some_and(|kind| kinds.contains(kind)))
}

/// The reference a dragged thing carries, as the web's `referenceOf`: its value as the id, named
/// by its label, of its `item_kind` (an asset's own kind) or else the drag's `kind`. `None` for a
/// drag that carries no id.
pub fn reference_of(drag: &DragData) -> Option<Reference> {
    if drag.value.is_empty() {
        return None;
    }
    Some(Reference {
        id: drag.value.clone(),
        label: drag.label.clone(),
        kind: Some(drag.item_kind.clone().unwrap_or_else(|| drag.kind.clone())),
        icon: None,
    })
}

/// The options whose label holds every word typed, in any case, in their order; all of them for
/// an empty query, as the web's `filterLocal`.
pub fn filter_references<'r>(options: &'r [Reference], query: &str) -> Vec<&'r Reference> {
    let query = query.trim().to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    options
        .iter()
        .filter(|one| {
            let label = one.label.to_lowercase();
            words.iter().all(|word| label.contains(word))
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SearchAnswer {
    #[default]
    Waiting,
    Found,
    Failed,
}

/// A search the app answers for a reference field's list, as the web's `loadOptions`: the field
/// asks once for each query typed (the empty one as the list opens), the app takes the question
/// with [`ReferenceSearch::question`] and answers with [`ReferenceSearch::found`] or
/// [`ReferenceSearch::failed`], now or on a later frame. Held by the app.
#[derive(Clone, Debug, Default)]
pub struct ReferenceSearch {
    asked: Option<String>,
    answer: SearchAnswer,
    items: Vec<Reference>,
    told: bool,
}

impl ReferenceSearch {
    /// The query the field waits on, handed out once: answer it with `found` or `failed`.
    pub fn question(&mut self) -> Option<String> {
        if self.told || self.answer != SearchAnswer::Waiting {
            return None;
        }
        self.told = true;
        self.asked.clone()
    }

    /// The things that answer `query`. An answer to a query no longer asked is dropped.
    pub fn found(&mut self, query: &str, items: Vec<Reference>) {
        if self.asked.as_deref() == Some(query) {
            self.items = items;
            self.answer = SearchAnswer::Found;
        }
    }

    /// The search for `query` did not answer: the list offers to try again.
    pub fn failed(&mut self, query: &str) {
        if self.asked.as_deref() == Some(query) {
            self.answer = SearchAnswer::Failed;
        }
    }

    /// Whether the field waits on an answer to `query`.
    pub fn waiting(&self, query: &str) -> bool {
        self.asked.as_deref() == Some(query) && self.answer == SearchAnswer::Waiting
    }

    fn ask(&mut self, query: &str) {
        self.asked = Some(query.to_owned());
        self.answer = SearchAnswer::Waiting;
        self.items.clear();
        self.told = false;
    }
}

/// The words a reference field says (`referenceField.*`, and its list's `asyncSelect.search`,
/// `.empty`, `.loading`, `.failed` and `.retry`).
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceFieldWords {
    /// Said while it points at nothing.
    pub none: String,
    /// The button that opens the search list.
    pub pick: String,
    /// The button that points it at nothing.
    pub clear: String,
    /// The list's search field.
    pub search: String,
    /// Said in the list when nothing matches the search.
    pub empty: String,
    /// Said while a thing it takes is dragged over it; `{item}` the thing's name.
    pub drop: String,
    /// Said in the list while the app's search answers.
    pub searching: String,
    /// Said in the list when the app's search did not answer.
    pub failed: String,
    /// The button that asks the app's search again.
    pub retry: String,
}

impl Default for ReferenceFieldWords {
    fn default() -> Self {
        Self {
            none: "None".into(),
            pick: "Pick".into(),
            clear: "Clear".into(),
            search: "Search".into(),
            empty: "Nothing matches.".into(),
            drop: "Drop to set {item}".into(),
            searching: "Searching".into(),
            failed: "The search did not answer.".into(),
            retry: "Try again".into(),
        }
    }
}

impl ReferenceFieldWords {
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            none: catalog.word("referenceField.none", &english.none),
            pick: catalog.word("referenceField.pick", &english.pick),
            clear: catalog.word("referenceField.clear", &english.clear),
            search: catalog.word("asyncSelect.search", &english.search),
            empty: catalog.word("asyncSelect.empty", &english.empty),
            drop: catalog.word("referenceField.drop", &english.drop),
            searching: catalog.word("asyncSelect.loading", &english.searching),
            failed: catalog.word("asyncSelect.failed", &english.failed),
            retry: catalog.word("asyncSelect.retry", &english.retry),
        }
    }
}

/// The list while it is open: what is typed and the row lit.
#[derive(Clone, Debug, Default)]
struct Open {
    query: String,
    lit: usize,
    /// Where the list stood last frame, so a press outside it closes it.
    list: Option<Rect>,
    fresh: bool,
}

/// Points at one object or asset, such as a texture, a clip or a prefab, after sokkel-ui's
/// `ReferenceField`: its icon and name in a field (`None` in `muted-foreground` while it points at
/// nothing), a button that clears it, and a pick button that opens a list of the things it can point
/// at under the field, narrowed to the kinds it `accept`s and to every word typed in the list's
/// search, or answered by the app's own search ([`ReferenceField::search`]). In the list the arrows
/// move, Enter chooses and Escape closes.
///
/// It also takes a thing dropped on it, by the pointer (an egui drag whose payload is a
/// [`DragData`], such as an asset grid's tile) or carried from the keyboard: one that carries an id
/// ([`reference_of`]) of a kind it takes. While one is over it, its edge is dashed in `primary` on
/// the `accent` ground and it says what dropping sets.
///
/// `size` draws it as the other fields of a row: `Md` in a form, `Sm` and `Xs` in a dense row such
/// as an inspector's property row.
#[must_use = "draw it with `show`"]
pub struct ReferenceField<'a> {
    id: Id,
    label: String,
    value: &'a mut Option<Reference>,
    options: &'a [Reference],
    accept: Option<&'a [String]>,
    size: FieldSize,
    enabled: bool,
    invalid: bool,
    words: Option<ReferenceFieldWords>,
    search: Option<&'a mut ReferenceSearch>,
}

impl<'a> ReferenceField<'a> {
    /// A field over `value`, which a choice or a clear writes, offering `options`.
    pub fn new(
        id: impl egui::AsIdSalt,
        label: impl Into<String>,
        value: &'a mut Option<Reference>,
        options: &'a [Reference],
    ) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            value,
            options,
            accept: None,
            size: FieldSize::Md,
            enabled: true,
            invalid: false,
            words: None,
            search: None,
        }
    }

    /// The list answered by the app's own search in place of `options`, as the web's
    /// `loadOptions`; narrowed to the kinds it takes.
    pub fn search(mut self, search: &'a mut ReferenceSearch) -> Self {
        self.search = Some(search);
        self
    }

    /// The kinds it takes; every kind without it.
    pub fn accept(mut self, kinds: &'a [String]) -> Self {
        self.accept = Some(kinds);
        self
    }

    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Edged in `critical`, as a field with an issue.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn words(mut self, words: ReferenceFieldWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The field filling the row's width; the response is marked changed when the value changed.
    pub fn show(mut self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ReferenceFieldWords::from_catalog(&Catalog::of(ui.ctx())));
        let height = self.size.height(ui.ctx(), &t);
        let (rect, mut response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        // a thing it takes dragged over it, by the pointer or carried from the keyboard
        let (enabled, accept, options) = (self.enabled, self.accept, self.options);
        let takes = move |data: &DragData| enabled && reference_of(data).is_some_and(|r| accepts_reference(&r, accept));
        let known = move |r: Reference| options.iter().find(|one| one.id == r.id).cloned().unwrap_or(r);
        let mut landed: Option<Reference> = None;
        let mut coming: Option<Reference> = None;
        if let Some(data) = egui::DragAndDrop::payload::<DragData>(ui.ctx())
            && takes(&data)
            && response.contains_pointer()
        {
            if ui.input(|i| i.pointer.any_released()) {
                egui::DragAndDrop::clear_payload(ui.ctx());
                landed = reference_of(&data).map(known);
            } else {
                coming = reference_of(&data).map(known);
            }
        }
        let carry = carry_target(ui.ctx(), self.id.with("drop"), takes);
        if let Some(data) = &carry.dropped {
            landed = reference_of(data).map(known);
        } else if carry.over {
            coming = carried(ui.ctx()).and_then(|data| reference_of(&data)).map(known);
        }
        let mut changed = false;
        if let Some(next) = landed {
            if self.value.as_ref() != Some(&next) {
                changed = true;
            }
            *self.value = Some(next);
        }
        // named by what it points at, or by what dropping sets while a thing is over it
        let said = match (&coming, self.value.as_ref()) {
            (Some(r), _) => words.drop.replace("{item}", &r.label),
            (None, Some(r)) => r.label.clone(),
            (None, None) => words.none.clone(),
        };
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::TextInput, enabled, format!("{}: {said}", self.label))
        });
        let painter = ui.painter_at(rect.expand(4.0));
        let edge = if self.invalid {
            t.color("critical")
        } else {
            t.color("input")
        };
        let ground = if self.enabled {
            t.color("field")
        } else {
            t.color_at("input", 0.5)
        };
        if coming.is_some() {
            painter.rect_filled(rect, t.radius("control"), t.color("accent"));
            super::arrange::dashed_rect(&painter, rect, Stroke::new(1.0, t.color("primary")));
        } else {
            painter.rect(
                rect,
                t.radius("control"),
                ground,
                Stroke::new(1.0, edge),
                StrokeKind::Inside,
            );
        }
        let faded = move |c: egui::Color32| if enabled { c } else { c.gamma_multiply(0.5) };

        let (button, glyph, gap) = match self.size {
            FieldSize::Xs => (16.0, 12.0, 4.0),
            FieldSize::Sm => (t.density("control-xs"), 14.0, 4.0),
            FieldSize::Md => (t.density("control-xs"), 14.0, 6.0),
        };
        let icon_size = if self.size == FieldSize::Xs { 14.0 } else { 16.0 };
        let font = self.size.text(&t).font();
        let mut right = rect.right() - if self.size == FieldSize::Xs { 1.0 } else { 2.0 };
        // from the end: the pick button, then the clear button while it points at something
        let pick_rect = Rect::from_center_size(pos2(right - button / 2.0, rect.center().y), vec2(button, button));
        right = pick_rect.left();
        let clear_rect = (self.value.is_some() && self.enabled && coming.is_none()).then(|| {
            let r = Rect::from_center_size(pos2(right - gap - button / 2.0, rect.center().y), vec2(button, button));
            right = r.left();
            r
        });
        let mut x = rect.left() + if self.size == FieldSize::Xs { 6.0 } else { 8.0 };
        let shown = coming.as_ref().or(self.value.as_ref());
        if let Some(icon) = shown.and_then(|r| r.icon) {
            icons::paint(
                &painter,
                pos2(x + icon_size / 2.0, rect.center().y),
                icon,
                icon_size,
                faded(t.color("muted-foreground")),
            );
            x += icon_size + gap;
        }
        let (text, ink) = match (&coming, self.value.as_ref()) {
            (Some(r), _) => (words.drop.replace("{item}", &r.label), t.color("accent-foreground")),
            (None, Some(r)) => (r.label.clone(), t.color("foreground")),
            (None, None) => (words.none.clone(), t.color("muted-foreground")),
        };
        let room = (right - gap - x).max(1.0);
        let galley = ui.fonts_mut(|f| {
            let mut job = egui::text::LayoutJob::simple_singleline(text, font.clone(), faded(ink));
            job.wrap = egui::text::TextWrapping::truncate_at_width(room);
            f.layout_job(job)
        });
        painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, faded(ink));

        let quiet = |ui: &mut Ui, place: Rect, id: Id, icon: Icon, size: f32, said: &str| {
            let sense = if enabled { Sense::click() } else { Sense::hover() };
            let hit = ui.interact(place, id, sense);
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, said));
            let hot = hit.hovered() && enabled;
            if hot {
                ui.painter().rect_filled(place, t.radius("sm"), t.color("hover"));
            }
            let ink = if hot {
                t.color("foreground")
            } else {
                faded(t.color("muted-foreground"))
            };
            icons::paint(ui.painter(), place.center(), icon, size, ink);
            super::focus_ring(ui.painter(), &t, place, t.radius("sm"), &hit);
            hit.on_hover_text(said)
        };
        if let Some(place) = clear_rect
            && quiet(ui, place, self.id.with("clear"), Icon::X, glyph, &words.clear).clicked()
        {
            *self.value = None;
            changed = true;
        }
        let open_id = self.id.with("open");
        let mut open: Option<Open> = ui.data(|d| d.get_temp(open_id));
        let pick = quiet(
            ui,
            pick_rect,
            self.id.with("pick"),
            Icon::Crosshair,
            icon_size,
            &words.pick,
        );
        if pick.clicked() {
            open = match open {
                Some(_) => None,
                None => Some(Open {
                    lit: 0,
                    fresh: true,
                    ..Open::default()
                }),
            };
        }
        if self.enabled
            && let Some(mut state) = open.take()
        {
            // the app's search asked once for each query, the empty one as the list opens
            let query = state.query.trim().to_owned();
            let mut search = self.search.take();
            if let Some(search) = search.as_deref_mut()
                && search.asked.as_deref() != Some(query.as_str())
            {
                search.ask(&query);
            }
            let answered: Vec<Reference> = search
                .as_deref()
                .filter(|s| s.answer == SearchAnswer::Found)
                .map(|s| s.items.clone())
                .unwrap_or_default();
            let pool: Vec<&Reference> = match &search {
                Some(_) => answered.iter().collect(),
                None => filter_references(self.options, &query),
            };
            let shown: Vec<&Reference> = pool.into_iter().filter(|r| accepts_reference(r, self.accept)).collect();
            let note = match search.as_deref().map(|s| s.answer) {
                Some(SearchAnswer::Waiting) => Some(words.searching.clone()),
                Some(SearchAnswer::Failed) => Some(words.failed.clone()),
                _ => shown.is_empty().then(|| words.empty.clone()),
            };
            let failed = search.as_deref().is_some_and(|s| s.answer == SearchAnswer::Failed);
            let mut retry = false;
            let (down, up, enter, escape) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            if down && !shown.is_empty() {
                state.lit = (state.lit + 1).min(shown.len() - 1);
            }
            if up {
                state.lit = state.lit.saturating_sub(1);
            }
            state.lit = state.lit.min(shown.len().saturating_sub(1));
            let mut chosen: Option<Reference> = None;
            let mut close = escape;
            if enter && let Some(one) = shown.get(state.lit) {
                chosen = Some((*one).clone());
            }
            let width = rect.width().max(224.0);
            let row = t.density("control-sm");
            let area = egui::Area::new(self.id.with("list"))
                .order(Order::Foreground)
                .fixed_pos(pos2(rect.left(), rect.bottom() + 4.0))
                .show(ui.ctx(), |ui| {
                    super::menu::popover_frame(&t).show(ui, |ui| {
                        ui.set_width(width - 10.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let search = ui.add(
                            super::Input::new(&mut state.query)
                                .size(FieldSize::Sm)
                                .placeholder(&words.search)
                                .name(&words.search),
                        );
                        if state.fresh {
                            search.request_focus();
                            state.fresh = false;
                        }
                        if search.changed() {
                            state.lit = 0;
                        }
                        if let Some(note) = &note {
                            let (place, said) = ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::hover());
                            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, note));
                            ui.painter().text(
                                pos2(place.left() + 8.0, place.center().y),
                                Align2::LEFT_CENTER,
                                note,
                                self.size.text(&t).font(),
                                t.color("muted-foreground"),
                            );
                        }
                        if failed {
                            retry = ui
                                .add(
                                    super::Button::new(&words.retry)
                                        .variant(super::ButtonVariant::Outline)
                                        .size(super::ButtonSize::Xs),
                                )
                                .clicked();
                        }
                        for (index, one) in shown.iter().enumerate() {
                            let (place, hit) = ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::click());
                            let current = self.value.as_ref().is_some_and(|v| v.id == one.id);
                            hit.widget_info(|| {
                                egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, current, &one.label)
                            });
                            if hit.hovered() {
                                state.lit = index;
                            }
                            if index == state.lit {
                                ui.painter().rect_filled(place, t.radius("sm"), t.color("accent"));
                            }
                            let ink = if index == state.lit {
                                t.color("accent-foreground")
                            } else {
                                t.color("popover-foreground")
                            };
                            let mut x = place.left() + 8.0;
                            if let Some(icon) = one.icon {
                                icons::paint(
                                    ui.painter(),
                                    pos2(x + 8.0, place.center().y),
                                    icon,
                                    16.0,
                                    t.color("muted-foreground"),
                                );
                                x += 16.0 + 8.0;
                            }
                            ui.painter().text(
                                pos2(x, place.center().y),
                                Align2::LEFT_CENTER,
                                &one.label,
                                self.size.text(&t).font(),
                                ink,
                            );
                            if current {
                                icons::paint(
                                    ui.painter(),
                                    pos2(place.right() - 16.0, place.center().y),
                                    Icon::Check,
                                    16.0,
                                    ink,
                                );
                            }
                            if hit.clicked() {
                                chosen = Some((*one).clone());
                            }
                        }
                    });
                });
            // a press outside the list and the field closes it
            let pressed_outside = ui.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|at| !area.response.rect.contains(at) && !rect.contains(at))
            });
            if pressed_outside {
                close = true;
            }
            state.list = Some(area.response.rect);
            if retry && let Some(search) = search {
                search.ask(&query);
            }
            if let Some(next) = chosen {
                if self.value.as_ref() != Some(&next) {
                    *self.value = Some(next);
                    changed = true;
                }
                close = true;
            }
            if !close {
                open = Some(state);
            }
        }
        ui.data_mut(|d| match open {
            Some(state) => {
                d.insert_temp(open_id, state);
            }
            None => {
                d.remove::<Open>(open_id);
            }
        });
        if changed {
            response.mark_changed();
        }
        response
    }
}
