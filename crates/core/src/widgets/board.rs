//! A board: columns of cards, after sokkel-ui's `Board`, `BoardColumn`, `BoardCard`, `BoardDrop`,
//! `BoardHeads` and `BoardLane`. A card drags from anywhere on it, and from the keyboard by its
//! grip, to a place in any zone: it fades where it was, a copy follows the pointer, the zone under
//! it washes and a line shows where it lands. On a board that moves its columns a column drags by
//! its head, or by the grip at the head's end. The board holds no order of its own: `Board::show`
//! answers each move and the app moves the card or the column.

use egui::{
    Area, Color32, CornerRadius, Frame, Id, Key, Margin, Order, Rect, Response, Sense, Shadow, Stroke, StrokeKind,
    TextStyle, TextWrapMode, Ui, Vec2, WidgetText, pos2, vec2,
};

use crate::{AvatarSize, Day, DropdownMenu, DueText, Icon, MenuItem, TextRole, icons, tokens};

/// How wide a board's column is, as the web's `columnWidth` default (18rem).
pub const BOARD_COLUMN: f32 = 288.0;

/// A card let go in a place it was not: the card's id, the zone it left and the zone it lands in,
/// the card it lands before (none for the zone's end), and its place among that zone's other cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardMove {
    pub card: String,
    pub from: String,
    pub to: String,
    pub before: Option<String>,
    pub index: usize,
}

/// How tall a board's columns stand, as the web's `align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoardAlign {
    /// Each as tall as the room it is given.
    #[default]
    Stretch,
    /// Each only as tall as its cards, at most the room it is given.
    Start,
}

/// What a board answered this frame: a card moved, or a column moved from one place to another,
/// both counted from 0 in the order the columns are drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardResponse {
    pub moved: Option<BoardMove>,
    pub column_moved: Option<(usize, usize)>,
}

/// A card's due date as written (`boardCard.due`).
pub type BoardDueWord = std::sync::Arc<dyn Fn(Day) -> String + Send + Sync>;

/// A card's due date in full for its tooltip, and whether it has passed (`boardCard.dueTitle`).
pub type BoardDueTitleWord = std::sync::Arc<dyn Fn(Day, bool) -> String + Send + Sync>;

/// The words a board's card says, English by default.
#[derive(Clone)]
pub struct BoardCardWords {
    /// The menu button's name (`boardCard.menu`).
    pub menu: String,
    /// The comment count's tooltip, `{count} comment` for one (`boardCard.comments`).
    pub comment: String,
    pub comments: String,
    /// The checklist's tooltip, `{done}` of `{total}` (`boardCard.checklist`).
    pub checklist: String,
    /// The assignee's avatar's name, `{name}` (`boardCard.assignee`).
    pub assignee: String,
    /// The grip's name, `{card}` the card's code or title (`boardCard.move`).
    pub move_card: String,
    /// The due date as written, `Dec 3` (`boardCard.due`).
    pub due: BoardDueWord,
    /// The due date's tooltip, `Due Thursday, December 3`, or `Overdue, was due ...` once it has
    /// passed (`boardCard.dueTitle`).
    pub due_title: BoardDueTitleWord,
}

impl std::fmt::Debug for BoardCardWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoardCardWords")
            .field("menu", &self.menu)
            .field("comment", &self.comment)
            .field("comments", &self.comments)
            .field("checklist", &self.checklist)
            .field("assignee", &self.assignee)
            .field("move_card", &self.move_card)
            .finish_non_exhaustive()
    }
}

impl Default for BoardCardWords {
    fn default() -> Self {
        Self {
            menu: "More actions".into(),
            comment: "{count} comment".into(),
            comments: "{count} comments".into(),
            checklist: "{done} of {total} checklist items done".into(),
            assignee: "Assigned to {name}".into(),
            move_card: "Move {card}".into(),
            due: std::sync::Arc::new(Day::short),
            due_title: std::sync::Arc::new(|date: Day, overdue| {
                if overdue {
                    format!("Overdue, was due {}", date.full())
                } else {
                    format!("Due {}", date.full())
                }
            }),
        }
    }
}

impl BoardCardWords {
    /// The words from the catalog installed on `ctx` (`boardCard.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        let (comment, comments) = match catalog.get("boardCard.comments") {
            Some(message) => crate::words::plural_forms(message),
            None => (english.comment.clone(), english.comments.clone()),
        };
        Self {
            menu: catalog.word("boardCard.menu", &english.menu),
            comment,
            comments,
            checklist: catalog.word("boardCard.checklist", &english.checklist),
            assignee: catalog.word("boardCard.assignee", &english.assignee),
            move_card: catalog.word("boardCard.move", &english.move_card),
            due: match catalog.get("boardCard.due") {
                Some(message) => {
                    let message = message.to_owned();
                    std::sync::Arc::new(move |date| crate::words::fill_date(&message, "date", date))
                }
                None => english.due,
            },
            due_title: match catalog.get("boardCard.dueTitle") {
                Some(message) => {
                    let message = message.to_owned();
                    std::sync::Arc::new(move |date, overdue| {
                        let picked = crate::words::select_form(&message, if overdue { "true" } else { "false" });
                        crate::words::fill_date(&picked, "date", date)
                    })
                }
                None => english.due_title,
            },
        }
    }
}

/// The words a board's column says, English by default.
#[derive(Clone, Debug)]
pub struct BoardColumnWords {
    /// The count's tooltip under a limit, `{count}` and `{limit}` (`boardColumn.limit`).
    pub limit: String,
    /// The count's tooltip past its limit, `{past}` and `{limit}` (`boardColumn.over`).
    pub over: String,
    /// The grip's name on a board that moves its columns, `{column}` (`boardColumn.move`).
    pub move_column: String,
}

impl Default for BoardColumnWords {
    fn default() -> Self {
        Self {
            limit: "{count} of a limit of {limit}".into(),
            over: "{past} over the limit of {limit}".into(),
            move_column: "Move {column}".into(),
        }
    }
}

impl BoardColumnWords {
    /// The words from the catalog installed on `ctx` (`boardColumn.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            limit: catalog.word("boardColumn.limit", &english.limit),
            over: catalog.word("boardColumn.over", &english.over),
            move_column: catalog.word("boardColumn.move", &english.move_column),
        }
    }
}

/// What a screen reader hears at each step of a carry, English by default, as sokkel-ui's
/// `DragDrop` says them (`dragDrop.*`): `{item}` the card's code or title, or the column's name;
/// `{target}` the column or cell it is over; `{place}` and `{count}` its place there.
#[derive(Clone, Debug)]
pub struct BoardDragWords {
    /// The carry starts (`dragDrop.pickedUp`).
    pub picked_up: String,
    /// Over another column or cell (`dragDrop.over`).
    pub over: String,
    /// At a place among its own column's cards, or among the columns (`dragDrop.place`).
    pub place: String,
    /// Let go in another column or cell (`dragDrop.dropped`).
    pub dropped: String,
    /// Let go at a place among its own column's cards, or among the columns (`dragDrop.placed`).
    pub placed: String,
    /// Let go where it cannot land (`dragDrop.putBack`).
    pub put_back: String,
    /// Escape (`dragDrop.cancelled`).
    pub cancelled: String,
}

impl Default for BoardDragWords {
    fn default() -> Self {
        Self {
            picked_up: "Picked up {item}.".into(),
            over: "{item} is over {target}.".into(),
            place: "{item} is at {place} of {count}.".into(),
            dropped: "{item} was dropped on {target}.".into(),
            placed: "{item} was dropped at {place} of {count}.".into(),
            put_back: "{item} was put back.".into(),
            cancelled: "Moving {item} was cancelled; it is back where it was.".into(),
        }
    }
}

impl BoardDragWords {
    /// The words from the catalog installed on `ctx` (`dragDrop.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            picked_up: catalog.word("dragDrop.pickedUp", &english.picked_up),
            over: catalog.word("dragDrop.over", &english.over),
            place: catalog.word("dragDrop.place", &english.place),
            dropped: catalog.word("dragDrop.dropped", &english.dropped),
            placed: catalog.word("dragDrop.placed", &english.placed),
            put_back: catalog.word("dragDrop.putBack", &english.put_back),
            cancelled: catalog.word("dragDrop.cancelled", &english.cancelled),
        }
    }

    fn at(message: &str, item: &str, place: usize, count: usize) -> String {
        crate::words::say(
            message,
            &[
                ("item", item),
                ("place", &place.to_string()),
                ("count", &count.to_string()),
            ],
        )
    }

    fn on(message: &str, item: &str, target: &str) -> String {
        crate::words::say(message, &[("item", item), ("target", target)])
    }
}

/// The words a board's lane says, English by default.
#[derive(Clone, Debug)]
pub struct BoardLaneWords {
    /// The fold button's name while the lane is open (`boardLane.collapse`).
    pub collapse: String,
    /// The fold button's name while the lane is folded (`boardLane.expand`).
    pub expand: String,
}

impl Default for BoardLaneWords {
    fn default() -> Self {
        Self {
            collapse: "Fold the lane".into(),
            expand: "Unfold the lane".into(),
        }
    }
}

impl BoardLaneWords {
    /// The words from the catalog installed on `ctx` (`boardLane.*`), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            collapse: catalog.word("boardLane.collapse", &english.collapse),
            expand: catalog.word("boardLane.expand", &english.expand),
        }
    }
}

/// A count written grouped, as the web's `writeCount`.
fn count_words(count: usize) -> String {
    super::table::thousands(count)
}

/// What is carried: a card, or a column; by the pointer, or from the keyboard by its grip.
#[derive(Clone)]
enum Held {
    Card {
        card: Box<BoardCard>,
        from: String,
        grab: Vec2,
        size: Vec2,
        keyboard: bool,
        grip: Id,
    },
    Column {
        id: String,
        label: String,
        keyboard: bool,
        grip: Id,
    },
}

/// A key a carrying grip heard, for the board to steer the carried thing by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Steer {
    Up,
    Down,
    Left,
    Right,
    Drop,
    Cancel,
}

/// Where a carried thing would land, kept from one frame to the next: the zone it would land in
/// and the card it would land before (none for the zone's end), or nowhere; for a column, the
/// place among the columns it would take.
#[derive(Clone, Debug, Default)]
struct Aim {
    zone: Option<String>,
    before: Option<String>,
    /// From the keyboard: the zone stepped to and the place in it, among its other cards.
    key: Option<(String, usize)>,
    /// A column's landing place among the columns, counted from 0.
    column_to: Option<usize>,
}

/// One zone as drawn this frame: its cards in order.
#[derive(Clone, Debug)]
struct ZonePlace {
    id: String,
    /// What the zone is called to a screen reader: its column's name, or the cell's label.
    label: String,
    rect: Rect,
    locked: bool,
    cards: Vec<(String, Rect)>,
}

/// One column as drawn this frame.
#[derive(Clone, Debug)]
struct ColumnPlace {
    id: String,
    rect: Rect,
    locked: bool,
}

/// Where the zones, their cards and the columns were drawn this frame, for a drop to find its
/// place.
#[derive(Clone, Debug, Default)]
struct Places {
    zones: Vec<ZonePlace>,
    columns: Vec<ColumnPlace>,
}

/// What a board's parts read while the board draws them: the board, its look, and the zone the
/// cards being drawn lie in.
#[derive(Clone, Debug)]
struct Scope {
    board: Id,
    width: f32,
    align: BoardAlign,
    column_moves: bool,
    zone: Option<(String, bool)>,
}

fn scope_key() -> Id {
    Id::unique("sokkel-egui/board")
}

fn scope(ctx: &egui::Context) -> Option<Scope> {
    ctx.data(|d| d.get_temp::<Scope>(scope_key()))
}

fn held(ctx: &egui::Context, board: Id) -> Option<Held> {
    ctx.data(|d| d.get_temp::<Held>(board.with("held")))
}

fn aim(ctx: &egui::Context, board: Id) -> Aim {
    ctx.data(|d| d.get_temp::<Aim>(board.with("aim"))).unwrap_or_default()
}

/// Whether a card may land where a move would put it.
type CanDrop<'a> = Box<dyn Fn(&BoardMove) -> bool + 'a>;

/// What the app draws in a part of a column.
type Draw<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// One column's head as the board's heads row draws it over lanes, as the web's `BoardColumnHead`
/// in `BoardHeads`.
#[derive(Clone)]
pub struct BoardHead {
    title: String,
    count: usize,
    limit: Option<usize>,
    icon: Option<(Icon, Color32)>,
}

impl BoardHead {
    pub fn new(title: impl Into<String>, count: usize) -> Self {
        Self {
            title: title.into(),
            count,
            limit: None,
            icon: None,
        }
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn icon(mut self, icon: Icon, color: Color32) -> Self {
        self.icon = Some((icon, color));
        self
    }
}

/// A board: its columns side by side 12 apart, drawn by `columns`, or with `lanes` the columns'
/// heads in a row over the lanes; it scrolls when they are wider than the room. It answers each
/// card let go in a new place, and each column moved.
pub struct Board<'a> {
    id: Id,
    width: f32,
    align: BoardAlign,
    can_drop: Option<CanDrop<'a>>,
    column_moves: bool,
    heads: Option<Vec<BoardHead>>,
    drag_words: Option<BoardDragWords>,
}

impl<'a> Board<'a> {
    pub fn new(id: impl egui::AsIdSalt) -> Self {
        Self {
            id: Id::unique(id),
            width: BOARD_COLUMN,
            align: BoardAlign::Stretch,
            can_drop: None,
            column_moves: false,
            heads: None,
            drag_words: None,
        }
    }

    /// What a screen reader hears at each step of a carry, over the catalog's `dragDrop.*`.
    pub fn drag_words(mut self, words: BoardDragWords) -> Self {
        self.drag_words = Some(words);
        self
    }

    /// The width of a column, and of a lane's cell; 288 by default.
    pub fn column_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How tall the columns stand.
    pub fn align(mut self, align: BoardAlign) -> Self {
        self.align = align;
        self
    }

    /// Whether a card may land where a move would put it: a refused place shows no line, and a
    /// card let go there goes back. A locked zone refuses every card without it.
    pub fn can_drop(mut self, can_drop: impl Fn(&BoardMove) -> bool + 'a) -> Self {
        self.can_drop = Some(Box::new(can_drop));
        self
    }

    /// The columns move too: each drags by its head, and from the keyboard by the grip at its
    /// head's end, the arrows carrying it beside the next; a locked column keeps its place and no
    /// column crosses it. `BoardResponse::column_moved` says where one went.
    pub fn column_moves(mut self, on: bool) -> Self {
        self.column_moves = on;
        self
    }

    /// Lays the board out in lanes: these heads in a row over them that stays in view as the board
    /// scrolls down, then the `BoardLane`s that `show` draws, 4 apart.
    pub fn lanes(mut self, heads: Vec<BoardHead>) -> Self {
        self.heads = Some(heads);
        self
    }

    /// Says a step of a carry to a screen reader, in a polite live region at the board's start that
    /// keeps the last step said, as the web's drag engine does.
    fn tell(&self, ui: &Ui, said: Option<String>) {
        let id = self.id.with("said");
        if let Some(said) = said {
            ui.ctx().data_mut(|d| d.insert_temp(id, said));
        }
        if let Some(words) = ui.ctx().data(|d| d.get_temp::<String>(id)) {
            super::announce(
                ui,
                id,
                Rect::from_min_size(ui.min_rect().min, Vec2::ZERO),
                false,
                &words,
            );
        }
    }

    /// Draw the columns or the lanes with `columns`; what moved this frame.
    pub fn show(self, ui: &mut Ui, columns: impl FnOnce(&mut Ui)) -> BoardResponse {
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let held_id = self.id.with("held");
        let places_id = self.id.with("places");
        ctx.data_mut(|d| {
            d.insert_temp(
                scope_key(),
                Scope {
                    board: self.id,
                    width: self.width,
                    align: self.align,
                    column_moves: self.column_moves && self.heads.is_none(),
                    zone: None,
                },
            );
            d.insert_temp(places_id, Places::default());
        });
        let pointer_drag = matches!(
            held(&ctx, self.id),
            Some(Held::Card { keyboard: false, .. } | Held::Column { keyboard: false, .. })
        );
        let heads = self.heads.clone();
        let width = self.width;
        let scroll = if heads.is_some() {
            egui::ScrollArea::both().auto_shrink([false, false])
        } else {
            egui::ScrollArea::horizontal()
        };
        scroll.id_salt(self.id.with("scroll")).show(ui, |ui| {
            if let Some(heads) = &heads {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    // the heads' row, kept for the heads drawn over the lanes once they are drawn
                    let row_width = heads.len() as f32 * (width + 12.0) - 12.0;
                    let (row, _) = ui.allocate_exact_size(vec2(row_width.max(0.0), 37.0), Sense::hover());
                    columns(ui);
                    // the heads stay in view as the board scrolls down, on the background
                    let top = row.top().max(ui.clip_rect().top());
                    let row = Rect::from_min_size(pos2(row.left(), top), row.size());
                    ui.painter().rect_filled(row, CornerRadius::ZERO, t.color("background"));
                    for (at, head) in heads.iter().enumerate() {
                        let cell = Rect::from_min_size(
                            pos2(row.left() + at as f32 * (width + 12.0), row.top()),
                            vec2(width, 37.0),
                        );
                        ui.painter()
                            .hline(cell.x_range(), cell.bottom() - 0.5, Stroke::new(1.0, t.color("border")));
                        let place = Rect::from_min_size(cell.min, vec2(width, 36.0));
                        paint_head(ui, &t, place, head, &BoardColumnWords::from_catalog(&ctx), None);
                    }
                });
            } else {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    columns(ui);
                });
            }
            // a card carried near an edge scrolls the board that way
            if pointer_drag && let Some(pointer) = ctx.pointer_latest_pos() {
                let view = ui.clip_rect();
                let edge = 32.0;
                let mut by = Vec2::ZERO;
                if pointer.x < view.left() + edge {
                    by.x = 8.0;
                } else if pointer.x > view.right() - edge {
                    by.x = -8.0;
                }
                if heads.is_some() {
                    if pointer.y < view.top() + edge {
                        by.y = 8.0;
                    } else if pointer.y > view.bottom() - edge {
                        by.y = -8.0;
                    }
                }
                if by != Vec2::ZERO {
                    ui.scroll_with_delta(by);
                    ctx.request_repaint();
                }
            }
        });
        ctx.data_mut(|d| d.remove::<Scope>(scope_key()));
        let places: Places = ctx.data(|d| d.get_temp(places_id)).unwrap_or_default();
        ctx.data_mut(|d| d.insert_temp(self.id.with("last-places"), places.clone()));
        let steer: Option<Steer> = ctx.data_mut(|d| {
            let steer = d.get_temp::<Steer>(self.id.with("steer"));
            d.remove::<Steer>(self.id.with("steer"));
            steer
        });
        let mut out = BoardResponse::default();
        let told_id = self.id.with("told");
        let Some(carried) = held(&ctx, self.id) else {
            ctx.data_mut(|d| {
                d.remove::<Aim>(self.id.with("aim"));
                d.remove::<(String, f32)>(self.id.with("reveal"));
                d.remove::<String>(told_id);
            });
            self.tell(ui, None);
            return out;
        };
        let words = self
            .drag_words
            .clone()
            .unwrap_or_else(|| BoardDragWords::from_catalog(&ctx));
        // what the carry last said it was over, so each step is said once
        let told: Option<String> = ctx.data(|d| d.get_temp(told_id));
        let step = |now: Option<String>, picked: &str| -> Option<String> {
            match &told {
                None => {
                    ctx.data_mut(|d| d.insert_temp(told_id, now.unwrap_or_default()));
                    Some(picked.to_owned())
                }
                Some(last) => {
                    let now = now.filter(|now| now != last)?;
                    ctx.data_mut(|d| d.insert_temp(told_id, now.clone()));
                    Some(now)
                }
            }
        };
        let line_painter = ui
            .painter()
            .clone()
            .with_layer_id(egui::LayerId::new(Order::Foreground, self.id.with("line")));
        let line = Stroke::new(2.0, t.color("primary"));
        let mut aim = aim(&ctx, self.id);
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        match carried {
            Held::Card {
                card,
                from,
                grab,
                size,
                keyboard,
                ..
            } => {
                let home = places.zones.iter().find(|z| z.id == from);
                let start = home.and_then(|z| z.cards.iter().position(|(id, _)| *id == card.id));
                if keyboard {
                    let key = aim.key.clone().or_else(|| start.map(|at| (from.clone(), at)));
                    aim.key = key.map(|key| steer_card(&places, &card.id, key, steer));
                } else if let Some(pointer) = ctx.pointer_latest_pos() {
                    aim.key = places
                        .zones
                        .iter()
                        .find(|zone| !zone.locked && zone.rect.contains(pointer))
                        .map(|zone| {
                            let index = zone
                                .cards
                                .iter()
                                .filter(|(id, _)| *id != card.id)
                                .take_while(|(_, r)| r.center().y < pointer.y)
                                .count();
                            (zone.id.clone(), index)
                        });
                }
                // the move the place makes, unless it is the card's own place or refused
                let landing = aim.key.as_ref().and_then(|(zone_id, index)| {
                    let zone = places.zones.iter().find(|z| z.id == *zone_id)?;
                    let others: Vec<&(String, Rect)> = zone.cards.iter().filter(|(id, _)| *id != card.id).collect();
                    let index = (*index).min(others.len());
                    let before = others.get(index).map(|(id, _)| id.clone());
                    if *zone_id == from && start == Some(index) {
                        return None;
                    }
                    let shift = BoardMove {
                        card: card.id.clone(),
                        from: from.clone(),
                        to: zone_id.clone(),
                        before,
                        index,
                    };
                    if self.can_drop.as_ref().is_some_and(|can| !can(&shift)) {
                        return None;
                    }
                    let y = match (index.checked_sub(1).and_then(|i| others.get(i)), others.get(index)) {
                        (_, Some((_, next))) => next.top() - 4.0,
                        (Some((_, last)), None) => last.bottom() + 4.0,
                        (None, None) => zone.rect.top() + 2.0,
                    };
                    Some((shift, zone.rect.left() + 8.0, zone.rect.right() - 8.0, y))
                });
                // each step said to a screen reader: picked up, over a column, at a place in its own
                let item = card.code.clone().unwrap_or_else(|| card.title.clone());
                let own_count = home.map_or(1, |z| z.cards.len());
                let own = aim
                    .key
                    .as_ref()
                    .is_some_and(|(zone, index)| *zone == from && Some(*index) == start);
                let target = |zone: &str| {
                    places
                        .zones
                        .iter()
                        .find(|z| z.id == zone)
                        .map_or_else(|| zone.to_owned(), |z| z.label.clone())
                };
                let now = match &landing {
                    Some((shift, ..)) if shift.to == from => {
                        Some(BoardDragWords::at(&words.place, &item, shift.index + 1, own_count))
                    }
                    Some((shift, ..)) => Some(BoardDragWords::on(&words.over, &item, &target(&shift.to))),
                    None if own => start.map(|at| BoardDragWords::at(&words.place, &item, at + 1, own_count)),
                    None => None,
                };
                let mut said = step(now, &crate::words::say(&words.picked_up, &[("item", &item)]));
                aim.zone = landing.as_ref().map(|(m, ..)| m.to.clone());
                aim.before = landing.as_ref().and_then(|(m, ..)| m.before.clone());
                if let Some((shift, left, right, y)) = &landing {
                    let view = places.zones.iter().find(|z| z.id == shift.to).map(|z| z.rect);
                    if view.is_none_or(|view| view.expand(4.0).y_range().contains(*y)) {
                        line_painter.hline(*left..=*right, *y, line);
                    }
                    // a place past a scrolling zone's view is scrolled to on the next frame
                    if keyboard {
                        ctx.data_mut(|d| d.insert_temp(self.id.with("reveal"), (shift.to.clone(), *y)));
                    }
                } else {
                    ctx.data_mut(|d| d.remove::<(String, f32)>(self.id.with("reveal")));
                }
                if !keyboard && let Some(pointer) = ctx.pointer_latest_pos() {
                    // the copy that follows the pointer
                    Area::new(self.id.with("overlay"))
                        .order(Order::Tooltip)
                        .fixed_pos(pointer - grab)
                        .interactable(false)
                        .show(&ctx, |ui| {
                            ui.set_width(size.x);
                            card.clone().face(ui, size.x, true, false, false);
                        });
                }
                let let_go = if keyboard {
                    matches!(steer, Some(Steer::Drop | Steer::Cancel))
                } else {
                    escape || ctx.input(|i| i.pointer.any_released())
                };
                let landed = if keyboard { steer == Some(Steer::Drop) } else { !escape };
                if let_go {
                    said = Some(match &landing {
                        _ if !landed => crate::words::say(&words.cancelled, &[("item", &item)]),
                        Some((shift, ..)) if shift.to == from => {
                            BoardDragWords::at(&words.placed, &item, shift.index + 1, own_count)
                        }
                        Some((shift, ..)) => BoardDragWords::on(&words.dropped, &item, &target(&shift.to)),
                        None if own && start.is_some() => {
                            BoardDragWords::at(&words.placed, &item, start.unwrap_or(0) + 1, own_count)
                        }
                        None => crate::words::say(&words.put_back, &[("item", &item)]),
                    });
                    ctx.data_mut(|d| {
                        d.remove::<Held>(held_id);
                        d.remove::<Aim>(self.id.with("aim"));
                        d.remove::<String>(told_id);
                    });
                    if landed {
                        out.moved = landing.map(|(m, ..)| m);
                    }
                    self.tell(ui, said);
                    return out;
                }
                self.tell(ui, said);
            }
            Held::Column {
                id, label, keyboard, ..
            } => {
                let order: Vec<&str> = places.columns.iter().map(|c| c.id.as_str()).collect();
                let locked: Vec<&str> = places
                    .columns
                    .iter()
                    .filter(|c| c.locked)
                    .map(|c| c.id.as_str())
                    .collect();
                let from = order.iter().position(|c| *c == id);
                if keyboard {
                    if let Some(from) = from {
                        let count = order.len();
                        let mut to = aim.column_to.unwrap_or(from);
                        let step: isize = match steer {
                            Some(Steer::Left | Steer::Up) => -1,
                            Some(Steer::Right | Steer::Down) => 1,
                            _ => 0,
                        };
                        if step != 0 {
                            // the next place that way the column may take, past those it cannot
                            let mut next = to as isize + step;
                            while next >= 0 && (next as usize) < count {
                                if next as usize == from || column_landing(&order, &locked, from, next as usize) {
                                    to = next as usize;
                                    break;
                                }
                                next += step;
                            }
                        }
                        aim.column_to = Some(to);
                    }
                } else if let Some(pointer) = ctx.pointer_latest_pos() {
                    aim.column_to = from.and_then(|from| {
                        let others: Vec<&ColumnPlace> = places.columns.iter().filter(|c| c.id != id).collect();
                        let at = others.iter().position(|c| c.rect.x_range().contains(pointer.x))?;
                        let after = pointer.x > others[at].rect.center().x;
                        Some(at + usize::from(after))
                            .filter(|to| *to == from || column_landing(&order, &locked, from, *to))
                    });
                }
                let count = order.len();
                let now = aim
                    .column_to
                    .filter(|_| from.is_some())
                    .map(|to| BoardDragWords::at(&words.place, &label, to + 1, count));
                let mut said = step(now, &crate::words::say(&words.picked_up, &[("item", &label)]));
                let to = aim.column_to.filter(|to| Some(*to) != from && from.is_some());
                if let (Some(from), Some(to)) = (from, to) {
                    // the line 6 beside the column it lands by
                    let others: Vec<&ColumnPlace> = places.columns.iter().filter(|c| c.id != id).collect();
                    let x = if to < others.len() && (to <= from || to == 0) {
                        others[to].rect.left() - 5.0
                    } else {
                        others[to - 1].rect.right() + 5.0
                    };
                    let beside = if to < others.len() && to <= from {
                        others[to].rect
                    } else {
                        others[to - 1].rect
                    };
                    line_painter.vline(x, beside.y_range(), line);
                }
                if !keyboard && let Some(pointer) = ctx.pointer_latest_pos() {
                    // a compact copy, the column's name, just below and after the pointer
                    Area::new(self.id.with("overlay"))
                        .order(Order::Tooltip)
                        .fixed_pos(pointer + vec2(12.0, 12.0))
                        .interactable(false)
                        .show(&ctx, |ui| {
                            let galley = WidgetText::from(TextRole::Body.rich(&t, &label)).into_galley(
                                ui,
                                Some(TextWrapMode::Truncate),
                                320.0 - 26.0,
                                TextRole::Body.font(&t),
                            );
                            let (rect, _) = ui.allocate_exact_size(galley.size() + vec2(26.0, 14.0), Sense::hover());
                            for shadow in t.shadows("elevation-pop") {
                                ui.painter().add(shadow.as_shape(rect, t.radius("surface")));
                            }
                            ui.painter().rect(
                                rect,
                                t.radius("surface"),
                                t.color("card"),
                                Stroke::new(1.0, t.color("border-strong")),
                                StrokeKind::Inside,
                            );
                            ui.painter()
                                .galley(rect.min + vec2(13.0, 7.0), galley, t.color("card-foreground"));
                        });
                }
                let let_go = if keyboard {
                    matches!(steer, Some(Steer::Drop | Steer::Cancel))
                } else {
                    escape || ctx.input(|i| i.pointer.any_released())
                };
                let landed = if keyboard { steer == Some(Steer::Drop) } else { !escape };
                if let_go {
                    let at = to.or(aim.column_to.filter(|_| from.is_some()));
                    said = Some(match at {
                        _ if !landed => crate::words::say(&words.cancelled, &[("item", &label)]),
                        Some(at) => BoardDragWords::at(&words.placed, &label, at + 1, count),
                        None => crate::words::say(&words.put_back, &[("item", &label)]),
                    });
                    ctx.data_mut(|d| {
                        d.remove::<Held>(held_id);
                        d.remove::<Aim>(self.id.with("aim"));
                        d.remove::<String>(told_id);
                    });
                    if landed && let (Some(from), Some(to)) = (from, to) {
                        out.column_moved = Some((from, to));
                    }
                    self.tell(ui, said);
                    return out;
                }
                self.tell(ui, said);
            }
        }
        // the zone under a new place washes on the next frame
        let was = self::aim(&ctx, self.id);
        if was.zone != aim.zone || was.column_to != aim.column_to {
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(self.id.with("aim"), aim));
        out
    }
}

/// Whether the column at `from` may move to `to` (counted among the columns without it): it is not
/// locked and crosses no locked column, as the web's `columnLanding`.
fn column_landing(order: &[&str], locked: &[&str], from: usize, to: usize) -> bool {
    if locked.contains(&order[from]) || to == from {
        return false;
    }
    let crossed = if from < to {
        &order[from + 1..=to.min(order.len() - 1)]
    } else {
        &order[to..from]
    };
    !crossed.iter().any(|id| locked.contains(id))
}

/// The keyboard's next place for a carried card: Up and Down along its zone's places, past the
/// first to the open zone above and past the last to the zone below; Left and Right to the
/// nearest zone that way, at the place level with where it stands. Locked zones are passed by.
fn steer_card(places: &Places, card: &str, (zone_id, index): (String, usize), steer: Option<Steer>) -> (String, usize) {
    let Some(zone) = places.zones.iter().find(|z| z.id == zone_id) else {
        return (zone_id, index);
    };
    let others: Vec<&(String, Rect)> = zone.cards.iter().filter(|(id, _)| id != card).collect();
    let index = index.min(others.len());
    // where the line stands now: at the carried card's own top where it stands in its place
    let at = others
        .get(index)
        .and_then(|(next, _)| zone.cards.iter().position(|(id, _)| id == next))
        .unwrap_or(zone.cards.len());
    let y = match (at.checked_sub(1).and_then(|i| zone.cards.get(i)), zone.cards.get(at)) {
        (Some((id, own)), _) if id == card => own.top(),
        (_, Some((_, next))) => next.top(),
        (Some((_, last)), None) => last.bottom(),
        (None, None) => zone.rect.top(),
    };
    let open = |z: &&ZonePlace| !z.locked && z.id != zone.id;
    let place_at = |z: &ZonePlace, y: f32| {
        z.cards
            .iter()
            .filter(|(id, _)| id != card)
            .take_while(|(_, r)| r.center().y < y)
            .count()
    };
    let count_in = |z: &ZonePlace| z.cards.iter().filter(|(id, _)| id != card).count();
    let overlaps_y = |z: &ZonePlace| z.rect.y_range().intersects(zone.rect.y_range());
    let overlaps_x = |z: &ZonePlace| z.rect.x_range().intersects(zone.rect.x_range());
    match steer {
        Some(Steer::Up) if index > 0 => (zone_id, index - 1),
        Some(Steer::Down) if index < others.len() => (zone_id, index + 1),
        Some(Steer::Up) => places
            .zones
            .iter()
            .filter(open)
            .filter(|z| overlaps_x(z) && z.rect.bottom() <= zone.rect.top())
            .max_by(|a, b| a.rect.bottom().total_cmp(&b.rect.bottom()))
            .map_or((zone_id.clone(), index), |z| (z.id.clone(), count_in(z))),
        Some(Steer::Down) => places
            .zones
            .iter()
            .filter(open)
            .filter(|z| overlaps_x(z) && z.rect.top() >= zone.rect.bottom())
            .min_by(|a, b| a.rect.top().total_cmp(&b.rect.top()))
            .map_or((zone_id.clone(), index), |z| (z.id.clone(), 0)),
        Some(Steer::Left) => places
            .zones
            .iter()
            .filter(open)
            .filter(|z| overlaps_y(z) && z.rect.center().x < zone.rect.center().x)
            .max_by(|a, b| a.rect.center().x.total_cmp(&b.rect.center().x))
            .map_or((zone_id.clone(), index), |z| (z.id.clone(), place_at(z, y))),
        Some(Steer::Right) => places
            .zones
            .iter()
            .filter(open)
            .filter(|z| overlaps_y(z) && z.rect.center().x > zone.rect.center().x)
            .min_by(|a, b| a.rect.center().x.total_cmp(&b.rect.center().x))
            .map_or((zone_id.clone(), index), |z| (z.id.clone(), place_at(z, y))),
        _ => (zone_id, index),
    }
}

/// While a grip carries, it keeps the focus, the arrows and Escape, and hands the keys it hears to
/// the board.
fn steer_from(ui: &Ui, board: Id, grip: &Response) {
    ui.memory_mut(|m| {
        m.request_focus(grip.id);
        m.set_focus_lock_filter(
            grip.id,
            egui::EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        );
    });
    let none = egui::Modifiers::NONE;
    let heard = ui.input_mut(|i| {
        if i.consume_key(none, Key::ArrowUp) {
            Some(Steer::Up)
        } else if i.consume_key(none, Key::ArrowDown) {
            Some(Steer::Down)
        } else if i.consume_key(none, Key::ArrowLeft) {
            Some(Steer::Left)
        } else if i.consume_key(none, Key::ArrowRight) {
            Some(Steer::Right)
        } else if i.consume_key(none, Key::Space) || i.consume_key(none, Key::Enter) {
            Some(Steer::Drop)
        } else if i.consume_key(none, Key::Escape) {
            Some(Steer::Cancel)
        } else {
            None
        }
    });
    if let Some(steer) = heard {
        ui.data_mut(|d| d.insert_temp(board.with("steer"), steer));
    }
}

/// Whether Space or Enter was pressed on a focused grip: it picks its thing up.
fn picked_up(ui: &Ui, grip: &Response) -> bool {
    grip.has_focus()
        && ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, Key::Space) || i.consume_key(egui::Modifiers::NONE, Key::Enter)
        })
}

/// A grip 24 square with `grip-vertical` 12 in it: `muted-foreground`, under the pointer on the
/// `hover` ground in the foreground ink; ringed while it has the focus. Drawn only while `shown`.
fn paint_grip(ui: &Ui, t: &crate::Tokens, rect: Rect, grip: &Response, shown: bool) {
    if !(shown || grip.has_focus() || grip.dragged()) {
        return;
    }
    let radius = CornerRadius::same(t.length("radius-control").min(10.0).floor() as u8);
    let hot = grip.hovered() || grip.dragged();
    if hot {
        ui.painter().rect_filled(rect, radius, t.color("hover"));
    }
    let ink = if hot { "foreground" } else { "muted-foreground" };
    icons::paint(ui.painter(), rect.center(), Icon::GripVertical, 12.0, t.color(ink));
    super::focus_ring(ui.painter(), t, rect, radius, grip);
    if hot {
        ui.ctx().set_cursor_icon(if grip.dragged() {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        });
    }
}

/// A column's head in `head`: its icon, title (one line, cut short) and count, with a limit
/// `count / limit` and past it in the warning tone, the count's tooltip saying which. Leaves `end`
/// free at the head's end for the app's actions and the grip.
fn paint_head(
    ui: &mut Ui,
    t: &crate::Tokens,
    head: Rect,
    spec: &BoardHead,
    words: &BoardColumnWords,
    end: Option<f32>,
) {
    let mut x = head.left() + 12.0;
    if let Some((icon, color)) = spec.icon {
        icons::paint(ui.painter(), pos2(x + 8.0, head.center().y), icon, 16.0, color);
        x += 24.0;
    }
    let said = match spec.limit {
        Some(limit) => format!("{} / {}", count_words(spec.count), count_words(limit)),
        None => count_words(spec.count),
    };
    let over = spec.limit.is_some_and(|limit| spec.count > limit);
    let count_rich = if over {
        TextRole::Help
            .rich(t, &said)
            .variation("wght", t.weight(crate::Weight::Medium))
    } else {
        TextRole::Help.rich(t, &said)
    };
    let count =
        WidgetText::from(count_rich).into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Help.font(t));
    let room = end.unwrap_or(head.right() - 12.0) - x - 8.0 - count.size().x - 12.0;
    let title = WidgetText::from(TextRole::Action.rich(t, &spec.title)).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        room.min(head.width() - 80.0).max(1.0),
        TextRole::Action.font(t),
    );
    let title_w = title.size().x;
    ui.painter().galley(
        pos2(x, head.center().y - title.size().y / 2.0),
        title,
        t.color("foreground"),
    );
    x += title_w + 8.0;
    let chip = Rect::from_min_size(pos2(x, head.center().y - 10.0), vec2(count.size().x + 12.0, 20.0));
    let (ground, ink) = if over {
        (t.color_at("warning", 0.15), t.color("warning-ink"))
    } else {
        (t.color("secondary"), t.color("muted-foreground"))
    };
    ui.painter().rect_filled(chip, t.radius("chip"), ground);
    ui.painter().galley(
        pos2(chip.left() + 6.0, chip.center().y - count.size().y / 2.0),
        count,
        ink,
    );
    if let Some(limit) = spec.limit {
        let tip = if over {
            crate::words::say(
                &words.over,
                &[
                    ("past", &count_words(spec.count - limit)),
                    ("limit", &count_words(limit)),
                ],
            )
        } else {
            crate::words::say(
                &words.limit,
                &[("count", &count_words(spec.count)), ("limit", &count_words(limit))],
            )
        };
        let hover = ui.interact(chip, ui.scope_id().with(("count", &spec.title)), Sense::hover());
        let _ = super::tooltip(hover, tip);
    }
}

/// Where cards lie and land: the cards 8 apart, 6 under its top, 8 in from its sides and 8 over its
/// bottom, at least 80 tall; washed in `primary/5` while a card is carried over it; an empty one
/// says `empty` in a dashed box. `fill` stretches it to that height; `most` is the most it stands,
/// its cards scrolling on their own past it (a column's zone), a card carried near its top or foot
/// scrolling it that way. A locked zone neither gives nor takes a card.
fn zone(
    ui: &mut Ui,
    t: &crate::Tokens,
    (id, label): (&str, &str),
    locked: bool,
    empty: Option<&str>,
    (width, fill, most): (f32, Option<f32>, Option<f32>),
    cards: impl FnOnce(&mut Ui),
) -> Rect {
    let board = scope(ui.ctx());
    let washed = board
        .as_ref()
        .is_some_and(|s| held(ui.ctx(), s.board).is_some() && aim(ui.ctx(), s.board).zone.as_deref() == Some(id));
    let wash = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().min;
    let max = Rect::from_min_size(top, vec2(width, fill.unwrap_or(f32::INFINITY).max(80.0)));
    if let Some(s) = &board {
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                scope_key(),
                Scope {
                    zone: Some((id.to_owned(), locked)),
                    ..s.clone()
                },
            );
            d.get_temp_mut_or_default::<Places>(s.board.with("places"))
                .zones
                .push(ZonePlace {
                    id: id.to_owned(),
                    label: label.to_owned(),
                    rect: max,
                    locked,
                    cards: Vec::new(),
                });
        });
    }
    // the cards, then the empty zone's words where there are none
    let content = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        cards(ui);
        let has_cards = ui.min_rect().height() > 0.5;
        if !has_cards
            && !washed
            && let Some(empty) = empty
        {
            // the empty zone's words, centered in a dashed box 24 over and under them
            let words = WidgetText::from(TextRole::Help.rich(t, empty)).into_galley(
                ui,
                Some(TextWrapMode::Wrap),
                (width - 16.0 - 24.0).max(1.0),
                TextRole::Help.font(t),
            );
            let (rect, _) = ui.allocate_exact_size(vec2(width - 16.0, words.size().y + 48.0), Sense::hover());
            let edge = rect.shrink(0.5);
            let dashes = egui::Shape::dashed_line(
                &[
                    edge.left_top(),
                    edge.right_top(),
                    edge.right_bottom(),
                    edge.left_bottom(),
                    edge.left_top(),
                ],
                Stroke::new(1.0, t.color("border")),
                4.0,
                3.0,
            );
            ui.painter().extend(dashes);
            ui.painter()
                .galley(rect.center() - words.size() / 2.0, words, t.color("muted-foreground"));
        }
    };
    let bottom = match most {
        Some(most) => {
            let room = Rect::from_min_size(top, vec2(width, most.max(80.0)));
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::top_down(egui::Align::Min))
                    .id_salt(("zone", id)),
            );
            child.set_clip_rect(room.intersect(ui.clip_rect()));
            let reveal: Option<(String, f32)> = board
                .as_ref()
                .and_then(|s| ui.ctx().data(|d| d.get_temp(s.board.with("reveal"))));
            let carried = board
                .as_ref()
                .and_then(|s| held(ui.ctx(), s.board))
                .is_some_and(|h| matches!(h, Held::Card { keyboard: false, .. }));
            let pointer = ui.ctx().pointer_latest_pos();
            let shown = egui::ScrollArea::vertical()
                .id_salt(("zone-scroll", id))
                .max_height(room.height())
                .auto_shrink([false, true])
                .scroll_source(
                    egui::scroll_area::ScrollSource::SCROLL_BAR | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
                )
                .show(&mut child, |ui| {
                    egui::Frame::NONE
                        .inner_margin(egui::Margin {
                            left: 8,
                            right: 8,
                            top: 6,
                            bottom: 8,
                        })
                        .show(ui, |ui| {
                            ui.set_width(width - 16.0);
                            content(ui);
                        });
                    let view = ui.clip_rect();
                    let mut by = 0.0;
                    // a card carried near the zone's top or foot scrolls it that way
                    if carried
                        && let Some(pointer) = pointer
                        && view.x_range().contains(pointer.x)
                        && view.y_range().contains(pointer.y)
                    {
                        if pointer.y < view.top() + 24.0 {
                            by = 8.0;
                        } else if pointer.y > view.bottom() - 24.0 {
                            by = -8.0;
                        }
                    }
                    // the place a card carried from the keyboard would land, brought into view
                    if let Some((zone, y)) = &reveal
                        && zone == id
                    {
                        if *y < view.top() + 8.0 {
                            by = view.top() + 24.0 - y;
                        } else if *y > view.bottom() - 8.0 {
                            by = view.bottom() - 24.0 - y;
                        }
                    }
                    if by != 0.0 {
                        ui.scroll_with_delta(vec2(0.0, by));
                        ui.ctx().request_repaint();
                    }
                });
            shown.inner_rect.bottom()
        }
        None => {
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(max.shrink2(vec2(8.0, 0.0)).with_min_y(top.y + 6.0))
                    .layout(egui::Layout::top_down(egui::Align::Min))
                    .id_salt(("zone", id)),
            );
            // the cards cut 4 short of the zone's 8 at its foot where it fills a column
            let clip = match fill {
                Some(_) => max.expand(4.0).with_max_y(max.bottom() - 4.0),
                None => max.expand(4.0),
            };
            child.set_clip_rect(clip.intersect(ui.clip_rect()));
            content(&mut child);
            child.min_rect().bottom() + 8.0
        }
    };
    let bottom = bottom.max(top.y + 80.0);
    let rect = Rect::from_min_max(
        top,
        pos2(top.x + width, fill.map_or(bottom, |h| (top.y + h).max(bottom))),
    );
    if let Some(s) = &board {
        ui.ctx().data_mut(|d| {
            if let Some(zone) = d
                .get_temp_mut_or_default::<Places>(s.board.with("places"))
                .zones
                .iter_mut()
                .rev()
                .find(|z| z.id == id)
            {
                zone.rect = rect;
            }
            d.insert_temp(scope_key(), s.clone());
        });
    }
    if washed {
        ui.painter().set(
            wash,
            egui::Shape::rect_filled(rect, t.radius("surface"), t.color_at("primary", 0.05)),
        );
    }
    ui.allocate_rect(rect, Sense::hover());
    rect
}

/// One zone of a board outside a column: a lane's cell, as the web's `BoardDrop`. Its `id` is what
/// a move names; a board with lanes gives each cell an id that says both its lane and its column.
pub struct BoardZone<'a> {
    id: &'a str,
    label: Option<String>,
    empty: Option<String>,
    locked: bool,
}

impl<'a> BoardZone<'a> {
    pub fn new(id: &'a str) -> Self {
        Self {
            id,
            label: None,
            empty: None,
            locked: false,
        }
    }

    /// What a screen reader calls the cell while a card is carried over it, such as its lane and
    /// column (`harbor, Ready`); its id by default.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What the zone says with no cards, such as "No items".
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    /// Neither gives nor takes a card.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// Draw the zone, the board's column width wide, its cards drawn by `cards`.
    pub fn show(self, ui: &mut Ui, cards: impl FnOnce(&mut Ui)) -> Response {
        let t = tokens(ui.ctx());
        let width = scope(ui.ctx()).map_or(BOARD_COLUMN, |s| s.width);
        let rect = zone(
            ui,
            &t,
            (self.id, self.label.as_deref().unwrap_or(self.id)),
            self.locked,
            self.empty.as_deref(),
            (width, None, None),
            cards,
        );
        ui.interact(rect, ui.scope_id().with(("zone", self.id)), Sense::hover())
    }
}

/// What a lane answered: whether its fold button was pressed this frame.
pub struct LaneResponse {
    pub response: Response,
    /// The fold button pressed: the lane wants to be folded (true) or unfolded (false).
    pub collapsed: Option<bool>,
}

/// One lane of a board with lanes: a head across the board with its fold button, title and count,
/// staying in view as the board scrolls sideways, then its cells (a `BoardZone` per column) 12
/// apart under the columns' heads.
pub struct BoardLane {
    title: String,
    count: Option<usize>,
    collapsed: bool,
    words: Option<BoardLaneWords>,
}

impl BoardLane {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            count: None,
            collapsed: false,
            words: None,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Folded away, its cells hidden; the fold button answers in `LaneResponse::collapsed`.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn words(mut self, words: BoardLaneWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Draw the lane, its cells drawn by `cells`.
    pub fn show(self, ui: &mut Ui, cells: impl FnOnce(&mut Ui)) -> LaneResponse {
        let t = tokens(ui.ctx());
        let words = self.words.unwrap_or_else(|| BoardLaneWords::from_catalog(ui.ctx()));
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // the head: 8 over and under the 24 fold button, its title and count, kept in view
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width().min(1.0), 40.0), Sense::hover());
            let left = line.left().max(ui.clip_rect().left());
            let button = Rect::from_min_size(pos2(left, line.top() + 8.0), vec2(24.0, 24.0));
            let name = if self.collapsed { &words.expand } else { &words.collapse };
            let fold = ui.interact(button, ui.scope_id().with(("fold", &self.title)), Sense::click());
            fold.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, !self.collapsed, name));
            let hot = fold.hovered();
            if hot {
                ui.painter().rect_filled(button, t.radius("md"), t.color("hover"));
            }
            icons::paint(
                ui.painter(),
                button.center(),
                if self.collapsed {
                    Icon::ChevronRight
                } else {
                    Icon::ChevronDown
                },
                16.0,
                t.color(if hot { "foreground" } else { "muted-foreground" }),
            );
            super::focus_ring(ui.painter(), &t, button, t.radius("md"), &fold);
            let toggled = fold.clicked();
            let _ = super::tooltip(fold, name.clone());
            let title = WidgetText::from(TextRole::Action.rich(&t, &self.title)).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Action.font(&t),
            );
            let mut x = button.right() + 8.0;
            let title_w = title.size().x;
            ui.painter().galley(
                pos2(x, button.center().y - title.size().y / 2.0),
                title,
                t.color("foreground"),
            );
            x += title_w + 8.0;
            if let Some(count) = self.count {
                let figures = WidgetText::from(TextRole::Help.rich(&t, count_words(count))).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Help.font(&t),
                );
                ui.painter().galley(
                    pos2(x, button.center().y - figures.size().y / 2.0),
                    figures,
                    t.color("muted-foreground"),
                );
            }
            if !self.collapsed {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    cells(ui);
                });
            }
            toggled
        });
        LaneResponse {
            collapsed: inner.inner.then_some(!self.collapsed),
            response: inner.response,
        }
    }
}

/// One column of a board: a head with its icon, title and count, then its zone of cards, then an
/// optional foot, on the muted ground. On a board that moves its columns it drags by its head and
/// by the grip at the head's end.
pub struct BoardColumn<'a> {
    id: String,
    title: String,
    label: Option<String>,
    icon: Option<(Icon, Color32)>,
    count: usize,
    limit: Option<usize>,
    empty: Option<String>,
    locked: bool,
    actions: Option<Draw<'a>>,
    foot: Option<Draw<'a>>,
    words: Option<BoardColumnWords>,
}

impl<'a> BoardColumn<'a> {
    pub fn new(title: impl Into<String>, count: usize) -> Self {
        let title = title.into();
        Self {
            id: title.clone(),
            title,
            label: None,
            icon: None,
            count,
            limit: None,
            empty: None,
            locked: false,
            actions: None,
            foot: None,
            words: None,
        }
    }

    /// The id a move into this column answers with; its title by default.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    /// What the grip and a screen reader call the column; its title by default.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: Icon, color: Color32) -> Self {
        self.icon = Some((icon, color));
        self
    }

    /// The most cards the column should hold: the count reads `count / limit`, and warns past it.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// What an empty column says, in a dashed box.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    /// Keeps its cards and its place: no card leaves or lands in it, and no column moves across it.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// The app's actions at the head's end, before the grip.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Under the column's cards, such as an Add item button.
    pub fn foot(mut self, foot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.foot = Some(Box::new(foot));
        self
    }

    pub fn words(mut self, words: BoardColumnWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Draw the column at most `height` tall (as tall on a stretched board); `cards` draws its
    /// cards one under another.
    pub fn show(self, ui: &mut Ui, height: f32, cards: impl FnOnce(&mut Ui)) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| BoardColumnWords::from_catalog(ui.ctx()));
        let board = scope(ui.ctx());
        let width = board.as_ref().map_or(BOARD_COLUMN, |s| s.width);
        let align = board.as_ref().map_or(BoardAlign::Stretch, |s| s.align);
        let movable = board.as_ref().is_some_and(|s| s.column_moves) && !self.locked;
        let label = self.label.clone().unwrap_or_else(|| self.title.clone());
        let dragged = board
            .as_ref()
            .and_then(|s| held(ui.ctx(), s.board))
            .is_some_and(|h| matches!(&h, Held::Column { id, .. } if *id == self.id));
        let top = ui.cursor().min;
        let room = Rect::from_min_size(top, vec2(width, height));
        let mut column = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::top_down(egui::Align::Min))
                .id_salt(("board-column", &self.id)),
        );
        if dragged {
            column.multiply_opacity(0.4);
        }
        let ground = column.painter().add(egui::Shape::Noop);
        // the head: icon, title, count; the app's actions, then the grip
        let head = Rect::from_min_size(top + vec2(0.0, 4.0), vec2(width, 36.0));
        let pressed_head = movable.then(|| column.interact(head, column.scope_id().with("head"), Sense::DRAG));
        let mut end = head.right() - 12.0;
        let grip_rect = movable.then(|| {
            end += 6.0;
            let rect = Rect::from_min_size(pos2(end - 24.0, head.center().y - 12.0), vec2(24.0, 24.0));
            end -= 24.0 + 8.0;
            rect
        });
        if let Some(actions) = self.actions {
            // the actions laid from the head's end back, as many as they draw
            let id = column.scope_id().with("actions");
            let wide: f32 = column.ctx().data(|d| d.get_temp(id)).unwrap_or(0.0);
            let place = Rect::from_min_max(pos2(end - wide, head.top()), pos2(end, head.bottom()));
            let mut row = column.new_child(
                egui::UiBuilder::new()
                    .max_rect(place.with_min_x(head.left()))
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            row.spacing_mut().item_spacing.x = 2.0;
            actions(&mut row);
            let drawn = row.min_rect().width();
            if (drawn - wide).abs() > 0.5 {
                column.ctx().data_mut(|d| d.insert_temp(id, drawn));
                column.ctx().request_repaint();
            }
            end -= drawn + 8.0;
        }
        let spec = BoardHead {
            title: self.title.clone(),
            count: self.count,
            limit: self.limit,
            icon: self.icon,
        };
        paint_head(&mut column, &t, head, &spec, &words, Some(end));
        if let (Some(rect), Some(s)) = (grip_rect, &board) {
            let name = crate::words::say(&words.move_column, &[("column", &label)]);
            let grip = column.interact(rect, column.scope_id().with("grip"), Sense::drag());
            grip.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            let shown = column.rect_contains_pointer(head) && !super::is_phone(column.ctx());
            paint_grip(&column, &t, rect, &grip, shown);
            let carrying = matches!(
                held(column.ctx(), s.board),
                Some(Held::Column { grip: g, keyboard: true, .. }) if g == grip.id
            );
            if carrying {
                steer_from(&column, s.board, &grip);
            } else if picked_up(&column, &grip) {
                column.ctx().data_mut(|d| {
                    d.insert_temp(
                        s.board.with("held"),
                        Held::Column {
                            id: self.id.clone(),
                            label: label.clone(),
                            keyboard: true,
                            grip: grip.id,
                        },
                    );
                    d.remove::<Aim>(s.board.with("aim"));
                });
            }
            let head_drag = pressed_head.as_ref().is_some_and(Response::drag_started);
            if (grip.drag_started() || head_drag) && held(column.ctx(), s.board).is_none() {
                column.ctx().data_mut(|d| {
                    d.insert_temp(
                        s.board.with("held"),
                        Held::Column {
                            id: self.id.clone(),
                            label: label.clone(),
                            keyboard: false,
                            grip: grip.id,
                        },
                    );
                    d.remove::<Aim>(s.board.with("aim"));
                });
            }
            if let Some(head) = &pressed_head
                && (head.hovered() || head.dragged())
            {
                column.ctx().set_cursor_icon(if head.dragged() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                });
            }
        }
        column.spacing_mut().item_spacing.y = 0.0;
        column.allocate_rect(Rect::from_min_size(top, vec2(width, 36.0)), Sense::hover());
        // the zone, then the foot under it
        let foot_height: f32 = column
            .ctx()
            .data(|d| d.get_temp(column.scope_id().with("foot")))
            .unwrap_or(0.0);
        // the column is as tall as its cards up to its room, and past it the zone scrolls
        let most = (height - 36.0 - foot_height).max(80.0);
        let fill = match align {
            BoardAlign::Stretch => Some(most),
            BoardAlign::Start => None,
        };
        column.spacing_mut().item_spacing.y = 0.0;
        let id = self.id.clone();
        let zone_rect = column
            .push_id(&id, |ui| {
                zone(
                    ui,
                    &t,
                    (&id, &label),
                    self.locked,
                    self.empty.as_deref(),
                    (width, fill, Some(most)),
                    cards,
                )
            })
            .inner;
        let mut bottom = zone_rect.bottom();
        if let Some(foot) = self.foot {
            let place = Rect::from_min_max(
                pos2(top.x + 8.0, bottom),
                pos2(top.x + width - 8.0, room.bottom().max(bottom + 1.0)),
            );
            let mut under = column.new_child(
                egui::UiBuilder::new()
                    .max_rect(place)
                    .layout(egui::Layout::top_down_justified(egui::Align::Min)),
            );
            foot(&mut under);
            let drawn = under.min_rect().height() + 8.0;
            if (drawn - foot_height).abs() > 0.5 {
                column
                    .ctx()
                    .data_mut(|d| d.insert_temp(column.scope_id().with("foot"), drawn));
                column.ctx().request_repaint();
            }
            bottom += drawn;
        }
        let rect = match align {
            BoardAlign::Stretch => room,
            BoardAlign::Start => Rect::from_min_max(top, pos2(top.x + width, bottom.min(room.bottom()))),
        };
        let wash = t.color_at("muted", if t.dark { 0.3 } else { 0.5 });
        column
            .painter()
            .set(ground, egui::Shape::rect_filled(rect, t.radius("surface"), wash));
        if let Some(s) = &board {
            ui.ctx().data_mut(|d| {
                d.get_temp_mut_or_default::<Places>(s.board.with("places"))
                    .columns
                    .push(ColumnPlace {
                        id: self.id.clone(),
                        rect,
                        locked: self.locked,
                    });
            });
        }
        ui.allocate_rect(rect, Sense::hover())
    }
}

/// What a card was asked this frame: its response, the menu entry chosen, and whether it was
/// opened.
pub struct CardResponse {
    pub response: Response,
    /// The index of the entry chosen from the card's menu.
    pub chosen: Option<usize>,
    /// The card's control was pressed (a click, or Enter or Space on it): open its item, as the
    /// web's `onSelect`.
    pub opened: bool,
}

/// A label on a card: its name, and the kind color it wears, which follows from its name unless
/// given (`blue`, `green`, `jade`, `pink`, `teal`, `violet`).
#[derive(Clone, Debug)]
pub struct BoardLabel {
    pub name: String,
    pub color: Option<&'static str>,
}

impl BoardLabel {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
        }
    }

    pub fn color(mut self, kind: &'static str) -> Self {
        self.color = Some(kind);
        self
    }
}

/// What the card's face drew: its frame, whether the title was cut short, and the tips its foot
/// gives where they stand.
struct Face {
    response: Response,
    clamped: bool,
    tips: Vec<(Rect, String)>,
}

/// A card on a board: its code, its title on up to three lines, its labels, then a foot with its
/// due date, comment and checklist counts and its assignee; the grip and a menu at its head's end,
/// shown from md up while the card is hovered or they have the focus. The whole card is one control
/// that opens the item (`CardResponse::opened`); `selected` marks the open one.
#[derive(Clone)]
pub struct BoardCard {
    id: String,
    code: Option<String>,
    title: String,
    labels: Vec<BoardLabel>,
    assignee: Option<String>,
    due: Option<(Option<Day>, Day)>,
    done: bool,
    comments: Option<usize>,
    checklist: Option<(usize, usize)>,
    selected: bool,
    locked: bool,
    title_lines: usize,
    menu: Vec<MenuItem>,
    words: Option<BoardCardWords>,
}

impl BoardCard {
    pub fn new(title: impl Into<String>) -> Self {
        let title = title.into();
        Self {
            id: title.clone(),
            code: None,
            title,
            labels: Vec::new(),
            assignee: None,
            due: None,
            done: false,
            comments: None,
            checklist: None,
            selected: false,
            locked: false,
            title_lines: 3,
            menu: Vec::new(),
            words: None,
        }
    }

    /// The id a move of this card answers with; its title by default.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    /// The item's code above its title, in the code face, cut short on one line.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn labels(mut self, labels: Vec<BoardLabel>) -> Self {
        self.labels = labels;
        self
    }

    pub fn assignee(mut self, name: impl Into<String>) -> Self {
        self.assignee = Some(name.into());
        self
    }

    pub fn due(mut self, date: Option<Day>, now: Day) -> Self {
        self.due = Some((date, now));
        self
    }

    /// A finished item's due date is never overdue.
    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    /// How many comments it has; none drawn at 0.
    pub fn comments(mut self, count: usize) -> Self {
        self.comments = Some(count);
        self
    }

    /// Its checklist's done and total; none drawn with no items, in the good ink once all are done.
    pub fn checklist(mut self, done: usize, total: usize) -> Self {
        self.checklist = Some((done, total));
        self
    }

    /// Marks the card whose item is open: a primary edge with a 1 ring of primary.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Stays where it is: it does not drag and draws no grip.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// How many lines the title may take before it is cut short, 1 to 4; 3 by default.
    pub fn title_lines(mut self, lines: usize) -> Self {
        self.title_lines = lines.clamp(1, 4);
        self
    }

    /// The entries behind the card's menu button.
    pub fn menu(mut self, items: Vec<MenuItem>) -> Self {
        self.menu = items;
        self
    }

    /// The menu button's name, "More actions" by default.
    pub fn menu_label(mut self, label: impl Into<String>) -> Self {
        let mut words = self.words.take().unwrap_or_default();
        words.menu = label.into();
        self.words = Some(words);
        self
    }

    pub fn words(mut self, words: BoardCardWords) -> Self {
        self.words = Some(words);
        self
    }

    /// What the card is called: its code, else its title.
    fn label(&self) -> &str {
        self.code.as_deref().unwrap_or(&self.title)
    }

    /// The card's face, `width` wide: frame, head, labels and foot. `lifted` for the copy in hand;
    /// `grip` and `menu` say what stands at the head's end, which the title leaves room for.
    fn face(self, ui: &mut Ui, width: f32, lifted: bool, grip: bool, menu: bool) -> Face {
        let t = tokens(ui.ctx());
        let words = self.words.clone().unwrap_or_default();
        let frame = Frame::new()
            .fill(t.color("card"))
            .stroke(Stroke::new(1.0, t.color("border-strong")))
            .corner_radius(t.radius("surface"))
            .inner_margin(Margin::same(12))
            .shadow(Shadow {
                offset: [0, if lifted { 8 } else { 1 }],
                blur: if lifted { 24 } else { 2 },
                spread: 0,
                color: Color32::from_black_alpha(if t.dark { 40 } else { 14 } + if lifted { 30 } else { 0 }),
            });
        let inner = width - 26.0;
        // the room the head's end takes: the grip 24 and the menu 28, 8 apart, the menu 6 past the
        // padding
        let tools = match (grip, menu) {
            (true, true) => 64.0,
            (true, false) => 24.0 + 8.0 - 6.0,
            (false, true) => 28.0 + 8.0 - 6.0,
            (false, false) => 0.0,
        };
        let mut clamped = false;
        let mut tips = Vec::new();
        let response = frame
            .show(ui, |ui| {
                ui.set_width(inner);
                ui.spacing_mut().item_spacing.y = 8.0;
                if let Some(code) = &self.code {
                    // the code in the code face at the small size, cut short, 4 over the title
                    let mono = crate::mono_font(
                        ui.ctx(),
                        crate::mono_small_size(&t, TextRole::Help.font(&t).size),
                        400.0,
                    );
                    let galley = WidgetText::from(egui::RichText::new(code).font(mono.clone())).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        (inner - tools).max(1.0),
                        mono,
                    );
                    let (line, _) = ui.allocate_exact_size(vec2(inner, 16.0), Sense::hover());
                    ui.painter().galley(
                        pos2(line.left(), line.center().y - galley.size().y / 2.0),
                        galley,
                        t.color("muted-foreground"),
                    );
                    // the title 4 under the code
                    ui.spacing_mut().item_spacing.y = 4.0;
                }
                // the title at the section title's size, on lines 20 tall, at most `title_lines`
                let spec = t.text("section-title");
                let rich = |text: &str| {
                    egui::RichText::new(text)
                        .size(spec.size)
                        .line_height(Some(20.0))
                        .variation("wght", spec.weight)
                        .color(t.color("card-foreground"))
                };
                let room = inner - tools;
                let galley = if self.title_lines == 1 {
                    WidgetText::from(rich(&self.title)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        room,
                        TextStyle::Body,
                    )
                } else {
                    let broken = break_like_web(&self.title, room, |text| {
                        WidgetText::from(rich(text))
                            .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextStyle::Body)
                            .size()
                            .x
                    });
                    let mut job = egui::text::LayoutJob::default();
                    rich(&broken).append_to(
                        &mut job,
                        ui.style(),
                        egui::FontSelection::Style(TextStyle::Body),
                        egui::Align::Min,
                    );
                    job.wrap = egui::text::TextWrapping {
                        max_width: room,
                        max_rows: self.title_lines,
                        break_anywhere: false,
                        overflow_character: Some('…'),
                    };
                    ui.fonts_mut(|f| f.layout_job(job))
                };
                clamped = galley.elided;
                let lines = galley.rows.len().clamp(1, self.title_lines);
                let (title, _) = ui.allocate_exact_size(vec2(inner, 20.0 * lines as f32), Sense::hover());
                ui.painter()
                    .with_clip_rect(title)
                    .galley(title.min, galley, t.color("card-foreground"));
                ui.spacing_mut().item_spacing.y = 8.0;
                // the labels: small chips 4 apart, wrapping, each in its kind's wash and ink
                if !self.labels.is_empty() {
                    let galleys: Vec<_> = self
                        .labels
                        .iter()
                        .map(|label| {
                            let kind = label.color.unwrap_or_else(|| super::person::kind_of(&label.name));
                            let galley = WidgetText::from(TextRole::Badge.rich(&t, &label.name)).into_galley(
                                ui,
                                Some(TextWrapMode::Extend),
                                f32::INFINITY,
                                TextRole::Badge.font(&t),
                            );
                            (kind, galley)
                        })
                        .collect();
                    let height = galleys.first().map_or(16.0, |(_, g)| g.size().y) + 2.0;
                    let mut rows = 1;
                    let mut x = 0.0;
                    for (_, galley) in &galleys {
                        let w = galley.size().x + 12.0;
                        if x > 0.0 && x + w > inner {
                            rows += 1;
                            x = 0.0;
                        }
                        x += w + 4.0;
                    }
                    let (area, _) = ui.allocate_exact_size(
                        vec2(inner, rows as f32 * height + (rows - 1) as f32 * 4.0),
                        Sense::hover(),
                    );
                    let mut at = area.min;
                    for (kind, galley) in galleys {
                        let w = galley.size().x + 12.0;
                        if at.x > area.left() && at.x + w > area.right() {
                            at = pos2(area.left(), at.y + height + 4.0);
                        }
                        let chip = Rect::from_min_size(at, vec2(w, height));
                        ui.painter()
                            .rect_filled(chip, t.radius("chip"), t.color_at(&format!("kind-{kind}"), 0.15));
                        ui.painter().galley(
                            pos2(chip.left() + 6.0, chip.center().y - galley.size().y / 2.0),
                            galley,
                            t.color(&format!("kind-{kind}-ink")),
                        );
                        at.x += w + 4.0;
                    }
                }
                // the foot: one line 20 tall, its parts 12 apart, the avatar at the end
                let counts =
                    self.comments.filter(|c| *c > 0).is_some() || self.checklist.is_some_and(|(_, total)| total > 0);
                if self.due.is_some() || counts || self.assignee.is_some() {
                    let (foot, _) = ui.allocate_exact_size(vec2(inner, 20.0), Sense::hover());
                    let mut row = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(foot)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    row.spacing_mut().item_spacing.x = 12.0;
                    if let Some((date, now)) = self.due {
                        let mut due = DueText::new(date, now).done(self.done).icon(true).role(TextRole::Help);
                        if let Some(date) = date {
                            let overdue = due.overdue();
                            due = due.text((words.due)(date)).title((words.due_title)(date, overdue));
                        }
                        row.add(due);
                    }
                    let mut count = |row: &mut Ui, icon: Icon, figures: String, ink: Color32, tip: String| {
                        let galley = WidgetText::from(TextRole::Help.rich(&t, figures)).into_galley(
                            row,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextRole::Help.font(&t),
                        );
                        let (rect, _) =
                            row.allocate_exact_size(vec2(14.0 + 4.0 + galley.size().x, 20.0), Sense::hover());
                        icons::paint(row.painter(), pos2(rect.left() + 7.0, rect.center().y), icon, 14.0, ink);
                        row.painter().galley(
                            pos2(rect.left() + 18.0, rect.center().y - galley.size().y / 2.0),
                            galley,
                            ink,
                        );
                        tips.push((rect, tip));
                    };
                    let muted = t.color("muted-foreground");
                    if let Some(comments) = self.comments.filter(|c| *c > 0) {
                        let tip = if comments == 1 { &words.comment } else { &words.comments }
                            .replace("{count}", &count_words(comments));
                        count(&mut row, Icon::MessageSquare, count_words(comments), muted, tip);
                    }
                    if let Some((done, total)) = self.checklist.filter(|(_, total)| *total > 0) {
                        let ink = if done == total { t.color("good-ink") } else { muted };
                        let tip = crate::words::say(
                            &words.checklist,
                            &[("done", &count_words(done)), ("total", &count_words(total))],
                        );
                        count(
                            &mut row,
                            Icon::ListChecks,
                            format!("{}/{}", count_words(done), count_words(total)),
                            ink,
                            tip,
                        );
                    }
                    if let Some(name) = &self.assignee {
                        let avatar = Rect::from_min_size(pos2(foot.right() - 20.0, foot.top()), vec2(20.0, 20.0));
                        super::person::paint_avatar(ui, &t, avatar, name, AvatarSize::Xs, false);
                        tips.push((avatar, crate::words::say(&words.assignee, &[("name", name)])));
                    }
                }
            })
            .response;
        Face {
            response,
            clamped,
            tips,
        }
    }

    pub fn show(mut self, ui: &mut Ui) -> CardResponse {
        let t = tokens(ui.ctx());
        if self.words.is_none() {
            self.words = Some(BoardCardWords::from_catalog(ui.ctx()));
        }
        let words = self.words.clone().unwrap_or_default();
        let width = ui.available_width();
        let board = scope(ui.ctx());
        let zone = board.as_ref().and_then(|s| s.zone.clone());
        let fixed = self.locked || zone.as_ref().is_none_or(|(_, locked)| *locked);
        let grips = board.is_some() && !fixed;
        let in_hand = board
            .as_ref()
            .and_then(|s| held(ui.ctx(), s.board))
            .is_some_and(|held| matches!(&held, Held::Card { card, .. } if card.id == self.id));
        let has_menu = !self.menu.is_empty();
        // where it was, faded while it is in hand
        let face = ui
            .scope(|ui| {
                if in_hand {
                    ui.multiply_opacity(0.4);
                }
                self.clone().face(ui, width, false, grips, has_menu)
            })
            .inner;
        let rect = face.response.rect;
        let sense = if fixed { Sense::click() } else { Sense::click_and_drag() };
        let mut response = ui.interact(rect, ui.scope_id().with(("card", &self.id)), sense);
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, self.selected, self.label()));
        let hovered = ui.rect_contains_pointer(rect);
        let edge = if self.selected {
            Some(t.color("primary"))
        } else if hovered && !in_hand {
            Some(t.color_at("foreground", 0.25))
        } else {
            None
        };
        if let Some(edge) = edge {
            ui.painter()
                .rect_stroke(rect, t.radius("surface"), Stroke::new(1.0, edge), StrokeKind::Inside);
        }
        if self.selected {
            ui.painter().rect_stroke(
                rect,
                t.radius("surface"),
                Stroke::new(1.0, t.color("primary")),
                StrokeKind::Outside,
            );
        }
        super::focus_ring(ui.painter(), &t, rect, t.radius("surface"), &response);
        if face.clamped {
            response = super::tooltip(response, self.title.clone());
        }
        let opened = response.clicked();
        // from md up the tools show while the card is pointed at or they have the focus
        let tools = super::is_phone(ui.ctx()) || hovered;
        let menu_button = Rect::from_min_size(pos2(rect.right() - 34.0, rect.top() + 8.0), vec2(28.0, 28.0));
        if let Some(s) = board.as_ref().filter(|_| grips) {
            let from = zone.clone().map(|(id, _)| id).unwrap_or_default();
            ui.ctx().data_mut(|d| {
                let places = d.get_temp_mut_or_default::<Places>(s.board.with("places"));
                if let Some(zone) = places.zones.iter_mut().rev().find(|z| z.id == from) {
                    zone.cards.push((self.id.clone(), rect));
                }
            });
            let right = if has_menu {
                menu_button.left() - 8.0
            } else {
                rect.right() - 6.0
            };
            let grip_rect = Rect::from_min_size(pos2(right - 24.0, rect.top() + 8.0), vec2(24.0, 24.0));
            let grip = ui.interact(grip_rect, ui.scope_id().with(("card-grip", &self.id)), Sense::drag());
            let name = crate::words::say(&words.move_card, &[("card", self.label())]);
            grip.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            if !in_hand {
                paint_grip(ui, &t, grip_rect, &grip, tools);
            }
            let carrying = matches!(
                held(ui.ctx(), s.board),
                Some(Held::Card { grip: g, keyboard: true, .. }) if g == grip.id
            );
            let lift = |keyboard: bool, grab: Vec2| Held::Card {
                card: Box::new(self.clone()),
                from: from.clone(),
                grab,
                size: rect.size(),
                keyboard,
                grip: grip.id,
            };
            if carrying {
                steer_from(ui, s.board, &grip);
            } else if picked_up(ui, &grip) {
                let held = lift(true, Vec2::ZERO);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(s.board.with("held"), held);
                    d.remove::<Aim>(s.board.with("aim"));
                });
            }
            let started = if response.drag_started() {
                Some(&response)
            } else if grip.drag_started() {
                Some(&grip)
            } else {
                None
            };
            if let Some(started) = started
                && let Some(pointer) = started.interact_pointer_pos()
                && held(ui.ctx(), s.board).is_none()
            {
                let held = lift(false, pointer - rect.min);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(s.board.with("held"), held);
                    d.remove::<Aim>(s.board.with("aim"));
                });
            }
            if response.dragged() || response.hovered() {
                ui.ctx().set_cursor_icon(if response.dragged() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                });
            }
        }
        // the menu: a button 28 square, 6 in from the card's end and 8 down
        let mut chosen = None;
        if has_menu && !in_hand {
            let trigger = super::finger_hit(
                ui,
                menu_button,
                ui.scope_id().with(("card-menu", &self.id)),
                Sense::click(),
            );
            trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words.menu));
            let open = egui::Popup::is_id_open(ui.ctx(), trigger.id.with("menu"));
            if open || tools || trigger.has_focus() {
                if open || trigger.hovered() {
                    ui.painter().rect_filled(menu_button, t.radius("md"), t.color("hover"));
                }
                let ink = if open || trigger.hovered() {
                    t.color("foreground")
                } else {
                    t.color("muted-foreground")
                };
                icons::paint(ui.painter(), menu_button.center(), Icon::Ellipsis, 16.0, ink);
                super::focus_ring(ui.painter(), &t, menu_button, t.radius("md"), &trigger);
            }
            chosen = DropdownMenu::new(&self.menu).width(192.0).end(true).show(&trigger);
        }
        // the foot's tips, over the card's control
        for (at, (place, tip)) in face.tips.into_iter().enumerate() {
            let hover = ui.interact(place, ui.scope_id().with(("card-tip", &self.id, at)), Sense::hover());
            let _ = super::tooltip(hover, tip);
        }
        CardResponse {
            response,
            chosen,
            opened,
        }
    }
}

/// `text` with a line break wherever a browser would wrap it at `width`: after a space or a hyphen,
/// at the last one that keeps the line within `width`. egui breaks after a hyphen only where a line
/// has no space, so "send-digest" stays whole where the web puts "send-" at a line's end.
fn break_like_web(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> String {
    // the pieces a line may end after: each word with its space, or up to and with its hyphen
    let mut pieces: Vec<&str> = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c == ' ' || c == '-' {
            pieces.push(&text[start..i + c.len_utf8()]);
            start = i + c.len_utf8();
        }
    }
    if start < text.len() {
        pieces.push(&text[start..]);
    }
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for piece in pieces {
        let tried = format!("{line}{piece}");
        if !line.is_empty() && measure(tried.trim_end()) > width {
            lines.push(line.trim_end().to_owned());
            line = piece.to_owned();
        } else {
            line = tried;
        }
    }
    if !line.is_empty() {
        lines.push(line.trim_end().to_owned());
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_moves_past_no_locked_column() {
        let order = ["a", "b", "c", "d"];
        assert!(column_landing(&order, &[], 0, 2));
        assert!(!column_landing(&order, &["b"], 0, 2), "b is locked between");
        assert!(!column_landing(&order, &["a"], 0, 1), "a locked keeps its place");
        assert!(column_landing(&order, &["d"], 2, 0));
        assert!(!column_landing(&order, &[], 1, 1), "where it was is no move");
    }
}
