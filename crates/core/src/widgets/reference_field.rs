//! sokkel-ui's `ReferenceField`: a field that points at one object or asset.

use egui::{Align2, Id, Key, Modifiers, Order, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::FieldSize;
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

/// The words a reference field says (`referenceField.*`, and its list's `asyncSelect.search` and
/// `asyncSelect.empty`).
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
}

impl Default for ReferenceFieldWords {
    fn default() -> Self {
        Self {
            none: "None".into(),
            pick: "Pick".into(),
            clear: "Clear".into(),
            search: "Search".into(),
            empty: "Nothing matches.".into(),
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
/// at under the field, narrowed to the kinds it `accept`s and to what is typed in the list's search.
/// In the list the arrows move, Enter chooses and Escape closes.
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
        }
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
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ReferenceFieldWords::from_catalog(&Catalog::of(ui.ctx())));
        let height = self.size.height(ui.ctx(), &t);
        let (rect, mut response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::TextInput,
                self.enabled,
                format!(
                    "{}: {}",
                    self.label,
                    self.value.as_ref().map_or(words.none.as_str(), |r| r.label.as_str())
                ),
            )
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
        painter.rect(
            rect,
            t.radius("control"),
            ground,
            Stroke::new(1.0, edge),
            StrokeKind::Inside,
        );
        let enabled = self.enabled;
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
        let clear_rect = (self.value.is_some() && self.enabled).then(|| {
            let r = Rect::from_center_size(pos2(right - gap - button / 2.0, rect.center().y), vec2(button, button));
            right = r.left();
            r
        });
        let mut x = rect.left() + if self.size == FieldSize::Xs { 6.0 } else { 8.0 };
        if let Some(icon) = self.value.as_ref().and_then(|r| r.icon) {
            icons::paint(
                &painter,
                pos2(x + icon_size / 2.0, rect.center().y),
                icon,
                icon_size,
                faded(t.color("muted-foreground")),
            );
            x += icon_size + gap;
        }
        let (text, ink) = match self.value.as_ref() {
            Some(r) => (r.label.clone(), t.color("foreground")),
            None => (words.none.clone(), t.color("muted-foreground")),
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
        let mut changed = false;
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
            let shown: Vec<&Reference> = self
                .options
                .iter()
                .filter(|r| accepts_reference(r, self.accept))
                .filter(|r| {
                    state.query.trim().is_empty() || r.label.to_lowercase().contains(&state.query.trim().to_lowercase())
                })
                .collect();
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
                        if shown.is_empty() {
                            let (place, _) = ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::hover());
                            ui.painter().text(
                                pos2(place.left() + 8.0, place.center().y),
                                Align2::LEFT_CENTER,
                                &words.empty,
                                self.size.text(&t).font(),
                                t.color("muted-foreground"),
                            );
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
