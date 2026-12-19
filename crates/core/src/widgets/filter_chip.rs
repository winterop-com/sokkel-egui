//! One filter in a toolbar, after sokkel-ui's `FilterChip`, and the list of values with a search
//! over it that its popover and the filter bar's menus hold, after sokkel-ui's `OptionList`.

use egui::{
    Align2, Color32, CornerRadius, Id, Key, Modifiers, Popup, PopupCloseBehavior, Rect, RectAlign, Response, Role,
    Sense, Stroke, StrokeKind, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::{OptionMark, OptionRow, choice_row_height, edge, ground, ink, popup_frame};
use crate::words::{Catalog, say};
use crate::{Icon, TextRole, Tokens, icons, tokens};

/// The values a chip offers and the chosen ones, held by the app.
type Choice<'a> = (&'a [(String, String)], &'a mut Vec<String>);

/// The app's editor of a filter, drawn in the chip's popover.
type ChipEditor<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Paints a row's mark into a 16 square, given its value.
pub(crate) type RowMark<'r> = &'r (dyn Fn(&egui::Painter, Rect, &str) + 'r);

/// What a row of a chip's list draws in place of its icon and label: the painter, the room left
/// for it, the value and the row's ink.
pub(crate) type RowPaint<'r> = &'r (dyn Fn(&egui::Painter, Rect, &str, Color32) + 'r);

/// The order of a chip's chosen values, as the web's `order`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterChipOrder {
    /// The options' order.
    #[default]
    Options,
    /// The order they were ticked in: the ones kept stay where they were and a new one goes last.
    Picked,
}

/// More values than this hold a search over them, as the web's `SEARCH_PAST`.
pub const SEARCH_PAST: usize = 8;

/// The words a filter chip says, each looked up by its id (`filterChip.clear`) in the app's
/// [`Catalog`]; a phrase names its arguments in braces.
#[derive(Clone, Debug)]
pub struct FilterChipWords {
    /// The remove button's name, with the facet (`filterChip.clear`): "Clear {facet}".
    pub clear: String,
    /// The single choice's first row, which unsets the filter (`filterChip.any`).
    pub any: String,
    /// Said after the first label when more than two are chosen (`filterChip.more`): "+{count}".
    pub more: String,
    /// The search over a long list of values (`filterChip.search`).
    pub search: String,
    /// Said when the search matches no value (`filterChip.empty`).
    pub empty: String,
}

impl Default for FilterChipWords {
    fn default() -> Self {
        Self {
            clear: "Clear {facet}".into(),
            any: "Any".into(),
            more: "+{count}".into(),
            search: "Search".into(),
            empty: "Nothing matches.".into(),
        }
    }
}

impl FilterChipWords {
    /// The words as `catalog` holds them under `filterChip.*`, English where it lacks one.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        let word = |key: &str, english: &str| catalog.word(&format!("filterChip.{key}"), english);
        Self {
            clear: word("clear", &english.clear),
            any: word("any", &english.any),
            more: word("more", &english.more),
            search: word("search", &english.search),
            empty: word("empty", &english.empty),
        }
    }

    /// The remove button's name for `facet`.
    pub fn clear_for(&self, facet: &str) -> String {
        say(&self.clear, &[("facet", facet)])
    }
}

/// The chosen values said for a chip, in the options' order: one or two labels, or the first and
/// how many more (`more`, naming `{count}`); `None` with nothing chosen.
pub fn said_options(options: &[(String, String)], chosen: &[String], more: &str) -> Option<String> {
    said_options_in(options, chosen, more, FilterChipOrder::Options)
}

/// The chosen values said for a chip in `order`: the options' order, or the order they were
/// picked in (`chosen`'s own).
pub fn said_options_in(
    options: &[(String, String)],
    chosen: &[String],
    more: &str,
    order: FilterChipOrder,
) -> Option<String> {
    let labels: Vec<&str> = match order {
        FilterChipOrder::Options => options
            .iter()
            .filter(|(value, _)| chosen.contains(value))
            .map(|(_, label)| label.as_str())
            .collect(),
        FilterChipOrder::Picked => chosen
            .iter()
            .filter_map(|value| {
                options
                    .iter()
                    .find(|(v, _)| v == value)
                    .map(|(_, label)| label.as_str())
            })
            .collect(),
    };
    match labels.len() {
        0 => None,
        1 | 2 => Some(labels.join(", ")),
        n => Some(format!(
            "{} {}",
            labels[0],
            say(more, &[("count", &crate::numbers::locale_number((n - 1) as f64))])
        )),
    }
}

/// What a filter chip did this frame.
pub struct FilterChipResponse {
    /// The face: the chip but its remove button.
    pub face: Response,
    /// The remove button, drawn while the chip is set and removable.
    pub remove: Option<Response>,
    /// The chosen values changed: picked, ticked or cleared.
    pub changed: bool,
    /// The remove button was pressed.
    pub cleared: bool,
    /// The face was pressed on a chip with neither options nor an editor, as the web's `onOpen`.
    pub pressed: bool,
    /// The menu or editor is open after this frame.
    pub open: bool,
    /// The menu or editor closed this frame, by a pick, a press outside, Escape or the app.
    pub closed: bool,
}

/// One filter in a toolbar, after sokkel-ui's `FilterChip`: the facet it filters on, how it
/// compares and what it is set to. Unset it offers the facet and a chevron on the field's ground;
/// set it says the operator in the quiet ink and the value in the full ink on the accent's wash,
/// ending in a remove button.
///
/// Given [`options`](Self::options) it owns its menu: one value to pick (headed by Any) or, with
/// [`multiple`](Self::multiple), several to tick; past eight values (or with
/// [`search`](Self::search)) a popover with a search over them. Given an
/// [`editor`](Self::editor) instead, a press opens that under the chip; with neither a press is
/// [`FilterChipResponse::pressed`] and the app opens what it likes. It keeps to one line; a long
/// value ends in an ellipsis.
pub struct FilterChip<'a> {
    id: Id,
    facet: String,
    icon: Option<Icon>,
    operator: Option<String>,
    value: Option<String>,
    options: Option<Choice<'a>>,
    option_mark: Option<OptionMark<'a>>,
    option_row: Option<OptionRow<'a>>,
    order: FilterChipOrder,
    multiple: bool,
    search: Option<bool>,
    editor: Option<ChipEditor<'a>>,
    editor_label: Option<String>,
    removable: bool,
    remove_label: Option<String>,
    default_open: bool,
    open: Option<&'a mut bool>,
    words: Option<FilterChipWords>,
}

impl<'a> FilterChip<'a> {
    pub fn new(id: impl egui::AsIdSalt, facet: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            facet: facet.into(),
            icon: None,
            operator: None,
            value: None,
            options: None,
            option_mark: None,
            option_row: None,
            order: FilterChipOrder::Options,
            multiple: false,
            search: None,
            editor: None,
            editor_label: None,
            removable: false,
            remove_label: None,
            default_open: false,
            open: None,
            words: None,
        }
    }

    /// The facet's values, each a value and its label, and the chosen ones (at most one without
    /// [`multiple`](Self::multiple)): the chip's own menu, its remove clearing the choice.
    pub fn options(mut self, options: &'a [(String, String)], selected: &'a mut Vec<String>) -> Self {
        self.options = Some((options, selected));
        self
    }

    /// Several values can be chosen at once: check rows, the menu staying open.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// A search over the values; on past eight values when not set.
    pub fn search(mut self, search: bool) -> Self {
        self.search = Some(search);
        self
    }

    /// What each value's row in the menu draws in place of its label, as the web's option `row`,
    /// such as a colored label: painted into the row's room after its tick or check, given the
    /// value and the row's ink. The label still names the row to a screen reader.
    pub fn option_row(mut self, paint: impl Fn(&egui::Painter, Rect, &str, egui::Color32) + 'a) -> Self {
        self.option_row = Some(Box::new(paint));
        self
    }

    /// The order of the chosen values, in the vector the chip holds and on the chip, as the web's
    /// `order`: the options' order (the default) or the order they were ticked in.
    pub fn order(mut self, order: FilterChipOrder) -> Self {
        self.order = order;
        self
    }

    /// A mark before each value's label in the menu, painted into a 16 square for its value: a
    /// status dot, a person's picture.
    pub fn option_mark(mut self, paint: impl Fn(&egui::Painter, Rect, &str) + 'a) -> Self {
        self.option_mark = Some(Box::new(paint));
        self
    }

    /// The app's icon before the facet, 14 square in the quiet ink.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// How the filter compares, said in the quiet ink between the facet and the value: is, at least.
    pub fn operator(mut self, operator: impl Into<String>) -> Self {
        let operator = operator.into();
        self.operator = (!operator.is_empty()).then_some(operator);
        self
    }

    /// What the chip says it is set to, in place of the chosen labels; unset when empty and
    /// nothing is chosen.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.value = (!value.is_empty()).then_some(value);
        self
    }

    /// What a press opens in a popover under the chip, 320 wide, in place of a menu of options:
    /// the app's own editor of the filter.
    pub fn editor(mut self, editor: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.editor = Some(Box::new(editor));
        self
    }

    /// The editor's name for a screen reader; the facet when not given.
    pub fn editor_label(mut self, label: impl Into<String>) -> Self {
        self.editor_label = Some(label.into());
        self
    }

    /// A set chip without options ends in a remove button, as the web's `onClear` given:
    /// [`FilterChipResponse::cleared`] says it was pressed.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// The remove button's name, in place of the words' `clear` with the facet.
    pub fn remove_label(mut self, label: impl Into<String>) -> Self {
        self.remove_label = Some(label.into());
        self
    }

    /// Opens the menu or the editor at first.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The menu or the editor open or shut, held by the app: set it to open or close it, and it
    /// says so as the chip closes itself.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The chip's words, over the catalog's.
    pub fn words(mut self, words: FilterChipWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The id of the popup holding the menu or the editor of the chip made with `id`.
    pub fn popup_id(id: impl egui::AsIdSalt) -> Id {
        Id::unique(id).with("popup")
    }

    /// Whether a picker of the editor's own is open over it after this frame (a date's calendar),
    /// told by the editor: a press on it, outside the popover's own layer, then closes the picker
    /// and leaves the editor open, as a press elsewhere closes only the picker.
    pub(crate) fn hold_editor(ctx: &egui::Context, popup_id: Id, held: bool) {
        ctx.data_mut(|d| d.insert_temp(popup_id.with("held"), held));
    }

    pub fn show(self, ui: &mut Ui) -> FilterChipResponse {
        let FilterChip {
            id,
            facet,
            icon,
            operator,
            value,
            mut options,
            option_mark,
            option_row,
            order,
            multiple,
            search,
            editor,
            editor_label,
            removable,
            remove_label,
            default_open,
            open: held_open,
            words,
        } = self;
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let words = words.unwrap_or_else(|| FilterChipWords::from_catalog(&Catalog::of(&ctx)));
        let shown = value.or_else(|| {
            options
                .as_ref()
                .and_then(|(options, chosen)| said_options_in(options, chosen, &words.more, order))
        });
        let set = shown.is_some();
        let removable = set && (options.is_some() || removable);
        let searched = options
            .as_ref()
            .is_some_and(|(options, _)| search.unwrap_or(options.len() > SEARCH_PAST));
        let variant = if set { "set" } else { "unset" };

        // the face's pieces: its icon, the facet, the operator and the value, or the chevron
        let quiet = ink(&t, "filter-chip.base.rest.facet", "muted-foreground");
        let lay = |ui: &Ui, rich: egui::RichText, room: f32| {
            WidgetText::from(rich).into_galley(ui, Some(TextWrapMode::Truncate), room, TextRole::Body.font(&t))
        };
        let facet_galley = lay(ui, TextRole::Body.rich(&t, &facet), f32::INFINITY);
        let operator_galley = operator
            .as_ref()
            .filter(|_| set)
            .map(|o| lay(ui, TextRole::Body.rich(&t, o), f32::INFINITY));
        let value_galley = shown.as_ref().map(|v| lay(ui, TextRole::Label.rich(&t, v), 192.0));
        let (pad, gap, glyph) = (10.0, 6.0, 14.0);
        let mut face_width = pad + facet_galley.size().x + pad;
        if icon.is_some() {
            face_width += glyph + gap;
        }
        if let Some(g) = &operator_galley {
            face_width += gap + g.size().x;
        }
        match &value_galley {
            Some(g) => face_width += gap + g.size().x,
            None => face_width += gap + glyph,
        }
        let remove_width = if removable { 1.0 + 6.0 + glyph + 6.0 } else { 0.0 };
        let height = super::finger_tall(&ctx, &t, t.density("control"));
        let (chip, _) = ui.allocate_exact_size(vec2(face_width + remove_width, height), Sense::hover());
        let face_rect = Rect::from_min_size(chip.min, vec2(face_width, height));
        let mut face = ui.interact(face_rect, id.with("face"), Sense::click());
        let said = [
            Some(facet.as_str()),
            operator.as_deref().filter(|_| set),
            shown.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        face.widget_info(|| WidgetInfo::labeled(Role::Button, true, &said));
        if value_galley.as_ref().is_some_and(|g| g.elided)
            && let Some(whole) = &shown
        {
            face = face.on_hover_text(whole.clone());
        }

        // open or shut: at first, as the app holds it, on a press, or ArrowDown on a menu's face
        let popup_id = id.with("popup");
        let has_popup = options.is_some() || editor.is_some();
        let seen_id = id.with("seen");
        if default_open && has_popup && !ctx.data(|d| d.get_temp::<bool>(seen_id).unwrap_or(false)) {
            Popup::open_id(&ctx, popup_id);
        }
        ctx.data_mut(|d| d.insert_temp(seen_id, true));
        if let Some(open) = held_open.as_deref()
            && *open != Popup::is_id_open(&ctx, popup_id)
        {
            if *open {
                Popup::open_id(&ctx, popup_id);
            } else {
                Popup::close_id(&ctx, popup_id);
            }
        }
        let was_open = Popup::is_id_open(&ctx, popup_id);
        let mut pressed = false;
        if face.clicked() {
            if has_popup {
                Popup::toggle_id(&ctx, popup_id);
            } else {
                pressed = true;
            }
        }
        if face.has_focus()
            && options.is_some()
            && !searched
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown))
        {
            Popup::open_id(&ctx, popup_id);
        }
        let opened = Popup::is_id_open(&ctx, popup_id);

        // the chip: the variant's ground and edge, the face washed under the pointer or while open
        let container = format!("filter-chip.{variant}.rest.container");
        let (rest_ground, rest_edge) = if set { ("accent", "primary") } else { ("field", "input") };
        let radius = t.radius("control");
        let painter = ui.painter().clone();
        painter.rect(
            chip,
            radius,
            ground(&t, &container, rest_ground),
            Stroke::new(1.0, edge(&t, &container, rest_edge)),
            StrokeKind::Inside,
        );
        let inner = chip.shrink(1.0);
        let inner_radius = radius.nw.saturating_sub(1);
        // the face's state: keyboard focus joins open and hover (`focus+open`, `focus+hover`), and
        // focus alone keeps the rest ground
        let focused = face.has_focus();
        let face_state = match (focused, opened, face.hovered()) {
            (true, true, _) => "focus+open",
            (true, false, true) => "focus+hover",
            (true, false, false) => "focus",
            (false, true, _) => "open",
            (false, false, true) => "hover",
            (false, false, false) => "rest",
        };
        let face_paint = format!("filter-chip.{variant}.{face_state}.face");
        let washed = face_state != "rest" && face_state != "focus";
        if washed {
            let wash = Rect::from_min_max(inner.min, pos2(face_rect.right().min(inner.right()), inner.bottom()));
            let corners = CornerRadius {
                nw: inner_radius,
                sw: inner_radius,
                ne: if removable { 0 } else { inner_radius },
                se: if removable { 0 } else { inner_radius },
            };
            painter.rect_filled(wash, corners, ground(&t, &face_paint, "hover"));
        }
        let full = ink(&t, &face_paint, "foreground");
        let mut x = chip.left() + pad;
        let y = chip.center().y;
        if let Some(icon) = icon {
            icons::paint(&painter, pos2(x + glyph / 2.0, y), icon, glyph, quiet);
            x += glyph + gap;
        }
        let place = |galley: std::sync::Arc<egui::Galley>, x: f32, color: Color32| {
            let width = galley.size().x;
            painter.galley(pos2(x, y - galley.size().y / 2.0), galley, color);
            x + width
        };
        x = place(facet_galley, x, if set { quiet } else { full });
        if let Some(g) = operator_galley {
            x = place(
                g,
                x + gap,
                ink(&t, "filter-chip.base.rest.operator", "muted-foreground"),
            );
        }
        match value_galley {
            Some(g) => {
                place(g, x + gap, ink(&t, "filter-chip.base.rest.value", "foreground"));
            }
            None => icons::paint(
                &painter,
                pos2(x + gap + glyph / 2.0, y),
                Icon::ChevronDown,
                glyph,
                ink(&t, "filter-chip.base.rest.chevron", "muted-foreground"),
            ),
        }

        // the remove button, ruled from the face
        let mut changed = false;
        let mut cleared = false;
        let remove = removable.then(|| {
            let rect = Rect::from_min_max(pos2(face_rect.right(), chip.top()), chip.max);
            let response = ui.interact(rect, id.with("remove"), Sense::click());
            let name = remove_label.clone().unwrap_or_else(|| words.clear_for(&facet));
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
            let state = if response.hovered() { "hover" } else { "rest" };
            let paint = format!("filter-chip.base.{state}.remove");
            let focus_paint = "filter-chip.base.focus.remove";
            if response.hovered() {
                let wash = Rect::from_min_max(pos2(rect.left() + 1.0, inner.top()), inner.max);
                let corners = CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: inner_radius,
                    se: inner_radius,
                };
                painter.rect_filled(wash, corners, ground(&t, &paint, "hover"));
            }
            let rule = t
                .paint(&paint)
                .and_then(|p| p.rule)
                .unwrap_or_else(|| t.color_at("primary", 0.3));
            painter.vline(rect.left() + 0.5, inner.y_range(), Stroke::new(1.0, rule));
            let x_ink = if response.hovered() {
                ink(&t, &paint, "foreground")
            } else {
                ink(&t, &paint, "muted-foreground")
            };
            icons::paint(
                &painter,
                pos2(rect.left() + 1.0 + 6.0 + glyph / 2.0, y),
                Icon::X,
                glyph,
                x_ink,
            );
            // keyboard focus rings the button inside itself, as `filter-chip.base.focus.remove` says
            if response.has_focus() {
                outline(&painter, &t, focus_paint, rect.shrink(1.0), inner_radius);
            }
            if response.clicked() {
                cleared = true;
                if let Some((_, chosen)) = options.as_mut()
                    && !chosen.is_empty()
                {
                    chosen.clear();
                    changed = true;
                }
            }
            response
        });
        // keyboard focus on the face rings the whole chip outside its edge, as
        // `filter-chip.<variant>.focus.container` says, so the chip's clip cannot cut it
        if focused {
            outline(
                &painter,
                &t,
                &format!("filter-chip.{variant}.focus.container"),
                chip,
                radius.nw,
            );
        }

        // the menu, the popover with a search, or the editor, under the chip from its start
        let label = editor_label.unwrap_or_else(|| facet.clone());
        // a picker open over the editor last frame takes the presses that would close it
        let held = ctx.data(|d| d.get_temp::<bool>(popup_id.with("held")).unwrap_or(false));
        let close_behavior = if held {
            PopupCloseBehavior::IgnoreClicks
        } else {
            PopupCloseBehavior::CloseOnClickOutside
        };
        let popup = |width: Option<f32>, margin: i8| {
            let popup = Popup::new(popup_id, ctx.clone(), chip, ui.layer_id())
                .open_memory(None)
                .align(RectAlign::BOTTOM_START)
                .frame(popup_frame(&t).inner_margin(margin))
                .gap(4.0)
                .accessible_name(label.clone())
                .close_behavior(close_behavior);
            match width {
                Some(width) => popup.width(width),
                None => popup,
            }
        };
        let fresh = opened && !ctx.data(|d| d.get_temp::<bool>(id.with("shown")).unwrap_or(false));
        let mut close = false;
        if let Some(editor) = editor {
            popup(Some(320.0), 0).show(|ui| {
                ui.set_width(320.0);
                editor(ui);
            });
        } else if let Some((options, chosen)) = options.as_mut() {
            let mark = option_mark.as_deref();
            let paint_row = option_row.as_deref();
            if searched {
                let any = [(String::new(), words.any.clone())];
                let rows: Vec<ListRow<'_>> = if multiple { &[][..] } else { &any[..] }
                    .iter()
                    .chain(options.iter())
                    .map(|(value, label)| ListRow {
                        value,
                        label,
                        icon: None,
                        mark: mark.filter(|_| !value.is_empty()),
                        row: paint_row.filter(|_| !value.is_empty()),
                    })
                    .collect();
                popup(Some(288.0), 0).show(|ui| {
                    ui.set_width(288.0);
                    let marked: Vec<String> = if multiple || !chosen.is_empty() {
                        chosen.to_vec()
                    } else {
                        vec![String::new()]
                    };
                    let list = OptionList {
                        id: popup_id.with("list"),
                        rows: &rows,
                        chosen: &marked,
                        marks: if multiple { Marks::Tick } else { Marks::Check },
                        search: Some((&words.search, &words.empty)),
                        width: 288.0,
                        fresh,
                    };
                    if let Some(picked) = list.show(ui) {
                        changed = true;
                        if multiple {
                            toggle(chosen, options, &picked, order);
                        } else {
                            **chosen = if picked.is_empty() { Vec::new() } else { vec![picked] };
                            close = true;
                        }
                    }
                });
            } else {
                popup(None, 4).show(|ui| {
                    let width = (chip.width() - 8.0).max(menu_width(ui, &t, options, &words.any, mark.is_some()));
                    ui.set_width(width.min(320.0 - 8.0));
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let row_height = choice_row_height(ui.ctx(), &t);
                    let row = |ui: &mut Ui, value: &str, label: &str, on: bool, radio: bool| {
                        let (rect, hit) =
                            ui.allocate_exact_size(vec2(ui.available_width(), row_height), Sense::click());
                        hit.widget_info(|| {
                            WidgetInfo::selected(
                                if radio { Role::RadioButton } else { Role::CheckBox },
                                true,
                                on,
                                label,
                            )
                        });
                        let hot = hit.hovered() || hit.has_focus();
                        let key = if hot {
                            "dropdown-menu.base.highlighted.checkItem"
                        } else {
                            "dropdown-menu.base.rest.checkItem"
                        };
                        if hot {
                            ui.painter()
                                .rect_filled(rect, t.radius("md"), ground(&t, key, "accent"));
                        }
                        let color = ink(&t, key, if hot { "accent-foreground" } else { "popover-foreground" });
                        if on {
                            icons::paint(
                                ui.painter(),
                                pos2(rect.left() + 6.0 + 8.0, rect.center().y),
                                Icon::Check,
                                16.0,
                                color,
                            );
                        }
                        let mut at = rect.left() + 28.0;
                        if let Some(paint) = paint_row.filter(|_| !value.is_empty()) {
                            // the app's row in place of the mark and the label
                            paint(
                                ui.painter(),
                                Rect::from_min_max(pos2(at, rect.top()), pos2(rect.right() - 6.0, rect.bottom())),
                                value,
                                color,
                            );
                            return hit.clicked();
                        }
                        if let Some(paint) = mark.filter(|_| !value.is_empty()) {
                            paint(
                                ui.painter(),
                                Rect::from_center_size(pos2(at + 8.0, rect.center().y), vec2(16.0, 16.0)),
                                value,
                            );
                            at += 16.0 + 6.0;
                        }
                        ui.painter().text(
                            pos2(at, rect.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            TextRole::Body.font(&t),
                            color,
                        );
                        hit.clicked()
                    };
                    if multiple {
                        for (value, label) in options.iter() {
                            if row(ui, value, label, chosen.contains(value), false) {
                                toggle(chosen, options, value, order);
                                changed = true;
                            }
                        }
                    } else {
                        if row(ui, "", &words.any, chosen.is_empty(), true) {
                            changed = !chosen.is_empty();
                            chosen.clear();
                            close = true;
                        }
                        let (rule, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
                        ui.painter().hline(
                            rule.x_range().expand(4.0),
                            rule.center().y,
                            Stroke::new(1.0, ground(&t, "dropdown-menu.base.rest.separator", "border")),
                        );
                        for (value, label) in options.iter() {
                            if row(ui, value, label, chosen.first() == Some(value), true) {
                                changed = chosen.first() != Some(value);
                                **chosen = vec![value.clone()];
                                close = true;
                            }
                        }
                    }
                });
            }
        }
        if close {
            Popup::close_id(&ctx, popup_id);
        }
        let open = Popup::is_id_open(&ctx, popup_id);
        ctx.data_mut(|d| d.insert_temp(id.with("shown"), open));
        let closed = was_open && !open;
        // Escape puts focus back on the face
        if closed && ui.input(|i| i.key_pressed(Key::Escape)) {
            face.request_focus();
        }
        if let Some(held) = held_open {
            *held = open;
        }
        FilterChipResponse {
            face,
            remove,
            changed,
            cleared,
            pressed,
            open,
            closed,
        }
    }
}

/// A value ticked or unticked, the chosen kept in the options' order, or with
/// [`FilterChipOrder::Picked`] in the order they were ticked in.
fn toggle(chosen: &mut Vec<String>, options: &[(String, String)], value: &str, order: FilterChipOrder) {
    if chosen.iter().any(|v| v == value) {
        chosen.retain(|v| v != value);
    } else if order == FilterChipOrder::Picked {
        chosen.push(value.to_owned());
    } else {
        let mut next: Vec<String> = options
            .iter()
            .map(|(v, _)| v.clone())
            .filter(|v| v == value || chosen.contains(v))
            .collect();
        // values the options do not list stay at the end
        next.extend(chosen.iter().filter(|v| !options.iter().any(|(o, _)| o == *v)).cloned());
        *chosen = next;
    }
}

/// How wide a chip's menu draws its rows: the widest label after the check's room, 6 at its end.
fn menu_width(ui: &Ui, t: &Tokens, options: &[(String, String)], any: &str, marked: bool) -> f32 {
    let font = TextRole::Body.font(t);
    let widest = options
        .iter()
        .map(|(_, l)| l.as_str())
        .chain([any])
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    28.0 + if marked { 22.0 } else { 0.0 } + widest + 6.0
}

/// One row of an [`OptionList`]: its value, its label, and what is drawn before the label.
pub(crate) struct ListRow<'r> {
    pub value: &'r str,
    pub label: &'r str,
    pub icon: Option<Icon>,
    pub mark: Option<RowMark<'r>>,
    /// The app's row, drawn in place of the icon, the mark and the label.
    pub row: Option<RowPaint<'r>>,
}

/// What an [`OptionList`]'s rows draw for the chosen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Marks {
    /// A tick box before each row, filled for the chosen: several to tick.
    Tick,
    /// A check at the chosen row's end: one to pick.
    Check,
    /// Nothing: a list of things to do, such as the filter bar's fields.
    None,
}

/// A list of values drawn in whatever popup holds it, after sokkel-ui's `OptionList`: with a
/// search, a box 36 tall over the rows that narrows them by their labels, its words said when none
/// is left. The arrows move the highlight and Enter picks it; a press picks a row. The ticked
/// values lead a list of ticks as it opens.
pub(crate) struct OptionList<'r> {
    pub id: Id,
    pub rows: &'r [ListRow<'r>],
    pub chosen: &'r [String],
    pub marks: Marks,
    /// The search's placeholder and what is said when it matches nothing.
    pub search: Option<(&'r str, &'r str)>,
    pub width: f32,
    /// The popup opened this frame: the search takes focus and the ticked lead.
    pub fresh: bool,
}

impl OptionList<'_> {
    /// Draws the list; the value of the row picked this frame.
    pub fn show(self, ui: &mut Ui) -> Option<String> {
        let t = tokens(ui.ctx());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let query_id = self.id.with("query");
        let lead_id = self.id.with("leading");
        let high_id = self.id.with("highlight");
        if self.fresh {
            ui.data_mut(|d| {
                d.insert_temp(query_id, String::new());
                d.insert_temp(high_id, 0usize);
                let leading: Vec<String> = if self.marks == Marks::Tick {
                    self.chosen.to_vec()
                } else {
                    Vec::new()
                };
                d.insert_temp(lead_id, leading);
            });
        }
        let mut query: String = ui.data(|d| d.get_temp(query_id)).unwrap_or_default();
        let leading: Vec<String> = ui.data(|d| d.get_temp(lead_id)).unwrap_or_default();
        let mut highlight: usize = ui.data(|d| d.get_temp(high_id)).unwrap_or(0);
        // the arrows and Enter belong to the list while it is shown, the search keeping its focus
        let (down, up, enter) = ui.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        if let Some((placeholder, _)) = self.search {
            let (rect, _) = ui.allocate_exact_size(vec2(self.width, 36.0), Sense::hover());
            icons::paint(
                ui.painter(),
                pos2(rect.left() + 10.0 + 8.0, rect.center().y),
                Icon::Search,
                16.0,
                t.color("faint"),
            );
            // the text's line centered in the row
            let line = ui.fonts_mut(|f| f.row_height(&TextRole::Body.font(&t)));
            let field = Rect::from_min_max(
                pos2(rect.left() + 10.0 + 16.0 + 8.0, rect.center().y - line / 2.0),
                pos2(rect.right() - 10.0, rect.center().y + line / 2.0),
            );
            let before = query.clone();
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field));
            let response = child.add(
                egui::TextEdit::singleline(&mut query)
                    .id(self.id.with("search"))
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .font(TextRole::Body.font(&t))
                    .text_color(t.color("popover-foreground"))
                    .hint_text(TextRole::Body.rich(&t, placeholder).color(t.color("muted-foreground")))
                    .desired_width(field.width()),
            );
            if self.fresh {
                response.request_focus();
            }
            if query != before {
                highlight = 0;
            }
            ui.painter()
                .hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, t.color("border")));
        }
        let needle = query.trim().to_lowercase();
        let mut order: Vec<&ListRow<'_>> = self
            .rows
            .iter()
            .filter(|row| leading.iter().any(|v| v == row.value))
            .chain(self.rows.iter().filter(|row| !leading.iter().any(|v| v == row.value)))
            .filter(|row| needle.is_empty() || row.label.to_lowercase().contains(&needle))
            .collect();
        if self.search.is_none() {
            order = self.rows.iter().collect();
        }
        let mut picked = None;
        if order.is_empty() {
            if let Some((_, empty)) = self.search {
                let galley = WidgetText::from(TextRole::Body.rich(&t, empty).color(t.color("muted-foreground")))
                    .into_galley(ui, Some(TextWrapMode::Wrap), self.width - 24.0, TextRole::Body.font(&t));
                let (rect, _) = ui.allocate_exact_size(vec2(self.width, galley.size().y + 16.0), Sense::hover());
                ui.painter().galley(
                    pos2(rect.left() + 12.0, rect.top() + 8.0),
                    galley,
                    t.color("muted-foreground"),
                );
            }
            ui.data_mut(|d| {
                d.insert_temp(query_id, query);
                d.insert_temp(high_id, 0usize);
            });
            return None;
        }
        let last = order.len() - 1;
        highlight = highlight.min(last);
        if down {
            highlight = (highlight + 1).min(last);
        }
        if up {
            highlight = highlight.saturating_sub(1);
        }
        if enter {
            picked = Some(order[highlight].value.to_owned());
        }
        let row_height = choice_row_height(ui.ctx(), &t);
        let moved = down || up;
        egui::Frame::new().inner_margin(4).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(self.id.with("scroll"))
                .max_height(288.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    for (index, row) in order.iter().enumerate() {
                        let on = self.chosen.iter().any(|v| v == row.value);
                        let (rect, hit) = ui.allocate_exact_size(vec2(self.width - 8.0, row_height), Sense::CLICK);
                        let role = match self.marks {
                            Marks::Tick => Role::CheckBox,
                            Marks::Check => Role::RadioButton,
                            Marks::None => Role::MenuItem,
                        };
                        hit.widget_info(|| match self.marks {
                            Marks::None => WidgetInfo::labeled(role, true, row.label),
                            _ => WidgetInfo::selected(role, true, on, row.label),
                        });
                        if hit.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                            highlight = index;
                        }
                        if moved && index == highlight {
                            ui.scroll_to_rect(rect, None);
                        }
                        let hot = index == highlight;
                        let key = "dropdown-menu.base.highlighted.item";
                        if hot {
                            ui.painter()
                                .rect_filled(rect, t.radius("md"), ground(&t, key, "accent"));
                        }
                        let color = if hot {
                            ink(&t, key, "accent-foreground")
                        } else {
                            t.color("popover-foreground")
                        };
                        let mut x = rect.left() + 8.0;
                        let y = rect.center().y;
                        if self.marks == Marks::Tick {
                            tick_box(
                                ui.painter(),
                                &t,
                                Rect::from_min_size(pos2(x, y - 8.0), vec2(16.0, 16.0)),
                                on,
                            );
                            x += 16.0 + 8.0;
                        }
                        let end = if self.marks == Marks::Check {
                            rect.right() - 32.0
                        } else {
                            rect.right() - 8.0
                        };
                        if let Some(paint) = row.row {
                            // the app's row in place of the icon, the mark and the label
                            paint(
                                ui.painter(),
                                Rect::from_min_max(pos2(x, rect.top()), pos2(end, rect.bottom())),
                                row.value,
                                color,
                            );
                        } else if let Some(icon) = row.icon {
                            icons::paint(ui.painter(), pos2(x + 7.0, y), icon, 14.0, t.color("muted-foreground"));
                            x += 14.0 + 8.0;
                        }
                        if row.row.is_none() {
                            if let Some(paint) = row.mark {
                                paint(
                                    ui.painter(),
                                    Rect::from_min_size(pos2(x, y - 8.0), vec2(16.0, 16.0)),
                                    row.value,
                                );
                                x += 16.0 + 8.0;
                            }
                            let galley = WidgetText::from(TextRole::Body.rich(&t, row.label)).into_galley(
                                ui,
                                Some(TextWrapMode::Truncate),
                                (end - x).max(0.0),
                                TextRole::Body.font(&t),
                            );
                            ui.painter().galley(pos2(x, y - galley.size().y / 2.0), galley, color);
                        }
                        if self.marks == Marks::Check && on {
                            icons::paint(
                                ui.painter(),
                                pos2(rect.right() - 8.0 - 8.0, y),
                                Icon::Check,
                                16.0,
                                color,
                            );
                        }
                        if hit.clicked() {
                            picked = Some(row.value.to_owned());
                        }
                    }
                });
        });
        ui.data_mut(|d| {
            d.insert_temp(query_id, query);
            d.insert_temp(high_id, highlight);
        });
        picked
    }
}

/// A 16 tick box, as a checkbox draws one: filled in primary with a check when on.
fn tick_box(painter: &egui::Painter, t: &Tokens, rect: Rect, on: bool) {
    let (fill, edge) = if on {
        (t.color("primary"), t.color("primary"))
    } else if t.dark {
        (t.color_at("input", 0.3), t.color("input"))
    } else {
        (Color32::TRANSPARENT, t.color("input"))
    };
    painter.rect(rect, t.radius("sm"), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    if on {
        icons::paint(painter, rect.center(), Icon::Check, 14.0, t.color("primary-foreground"));
    }
}

/// A focus paint's outline: `focus-ring-width` in `ring`, `focus-ring-offset` outside the rect, or
/// inside it when the paint says `inset` (a negative offset).
fn outline(painter: &egui::Painter, t: &Tokens, key: &str, rect: Rect, radius: u8) {
    let (color, width, offset) = t.paint(key).and_then(|p| p.outline).unwrap_or((
        t.color("ring"),
        t.length("focus-ring-width"),
        t.length("focus-ring-offset"),
    ));
    let (rect, radius) = if offset >= 0.0 {
        (rect.expand(offset), radius.saturating_add(offset as u8))
    } else {
        let inset = -offset + width;
        (rect.shrink(inset), radius.saturating_sub(inset as u8))
    };
    painter.rect_stroke(rect, radius, Stroke::new(width, color), StrokeKind::Outside);
}
