//! Patterns/Board: the board's cards, its columns with their counts and limits, lanes, and locked
//! and chosen cards, after sokkel-ui's Board stories.

use eframe::egui::{Id, Ui};
use sokkel_egui::{
    Board, BoardCard, BoardColumn, BoardHead, BoardLabel, BoardLane, BoardMove, BoardZone, Button, ButtonSize,
    ButtonVariant, Day, Icon, MenuItem, tokens,
};

use super::{State, section};

fn now() -> Day {
    Day::from_ymd(2026, 11, 5)
}

/// A card's place on a board: its id, the zone it lies in, its title and the person on it.
#[derive(Clone)]
struct Item {
    id: &'static str,
    zone: String,
    title: &'static str,
    person: &'static str,
}

fn items(start: &[(&'static str, &str, &'static str, &'static str)]) -> Vec<Item> {
    start
        .iter()
        .map(|(id, zone, title, person)| Item {
            id,
            zone: (*zone).to_owned(),
            title,
            person,
        })
        .collect()
}

/// The items after a move, as the app moves them: out of their place, in before the card named or
/// at the zone's end.
fn moved(mut items: Vec<Item>, shift: &BoardMove) -> Vec<Item> {
    let Some(at) = items.iter().position(|item| item.id == shift.card) else {
        return items;
    };
    let mut item = items.remove(at);
    item.zone = shift.to.clone();
    let place = match &shift.before {
        Some(before) => items.iter().position(|other| other.id == before).unwrap_or(items.len()),
        None => items
            .iter()
            .rposition(|other| other.zone == shift.to)
            .map_or(items.len(), |last| last + 1),
    };
    items.insert(place, item);
    items
}

/// Cards from the barest to the fullest: a title alone; a code, labels and comments; one overdue
/// with its checklist and menu; one due today; one finished, whose date is never overdue; and the
/// chosen one.
pub fn board_cards(_: &mut State, ui: &mut Ui) {
    section(ui, "Cards, from a title alone to the chosen one");
    let now = now();
    ui.scope(|ui| {
        ui.set_max_width(288.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        BoardCard::new("Rename the scheduler's queue metrics").show(ui);
        BoardCard::new("Show the last five runs on a job's page")
            .code("JNP-88")
            .labels(vec![
                BoardLabel::new("feature"),
                BoardLabel::new("design").color("violet"),
            ])
            .assignee("margaret")
            .comments(4)
            .show(ui);
        BoardCard::new("nightly-export fails when the orders feed is empty")
            .code("HRB-142")
            .labels(vec![BoardLabel::new("bug").color("pink")])
            .assignee("ada")
            .due(Some(Day::from_ymd(2026, 11, 3)), now)
            .comments(7)
            .checklist(3, 5)
            .menu(vec![MenuItem::action("Move to Review")])
            .show(ui);
        BoardCard::new("Rebuild the search index without downtime")
            .code("JNP-86")
            .labels(vec![BoardLabel::new("feature").color("blue")])
            .assignee("linus")
            .due(Some(now), now)
            .checklist(2, 6)
            .show(ui);
        BoardCard::new("Upgrade the worker base image")
            .code("JNP-84")
            .labels(vec![BoardLabel::new("chore").color("teal")])
            .assignee("grace")
            .due(Some(Day::from_ymd(2026, 11, 2)), now)
            .done(true)
            .checklist(3, 3)
            .show(ui);
        BoardCard::new("A dark palette for the run graph")
            .code("LRK-31")
            .assignee("margaret")
            .selected(true)
            .show(ui);
    });
}

/// Columns on a board, the cards dragged between them by the pointer or carried by their grips
/// from the keyboard: an empty one, one under its limit, and In progress past its limit of two,
/// its count turned to a warning; each with Add item under its cards. The columns move too.
pub fn board_columns(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let id = Id::unique("story-board-columns");
    let start = [
        ("LRK-40", "ready", "Rename the scheduler's queue metrics", "grace"),
        ("HRB-146", "ready", "Retry upload when the bucket times out", "linus"),
        (
            "HRB-142",
            "progress",
            "nightly-export fails when the orders feed is empty",
            "ada",
        ),
        (
            "JNP-86",
            "progress",
            "Rebuild the search index without downtime",
            "linus",
        ),
        ("HRB-144", "progress", "Validate amounts before upload", "margaret"),
    ];
    let mut cards: Vec<Item> = ui.data(|d| d.get_temp::<Vec<(String, String)>>(id)).map_or_else(
        || items(&start),
        |order| {
            order
                .iter()
                .filter_map(|(card, zone)| {
                    start.iter().find(|s| s.0 == card).map(|s| Item {
                        id: s.0,
                        zone: zone.clone(),
                        title: s.2,
                        person: s.3,
                    })
                })
                .collect()
        },
    );
    let mut columns: Vec<(&str, &str, Icon, &str, Option<usize>)> = vec![
        ("backlog", "Backlog", Icon::CircleDashed, "faint", None),
        ("ready", "Ready", Icon::CircleDashed, "muted-foreground", None),
        ("progress", "In progress", Icon::CircleDot, "status-running", Some(2)),
    ];
    if let Some(order) = ui.data(|d| d.get_temp::<Vec<String>>(id.with("columns"))) {
        columns.sort_by_key(|c| order.iter().position(|o| o == c.0));
    }
    section(ui, "Three columns, one empty and one past its limit");
    let answer = Board::new("story-board-columns").column_moves(true).show(ui, |ui| {
        for (zone, title, icon, ink, limit) in &columns {
            let here: Vec<&Item> = cards.iter().filter(|c| c.zone == *zone).collect();
            let mut column = BoardColumn::new(*title, here.len())
                .id(*zone)
                .icon(*icon, t.color(ink))
                .empty("No items")
                .foot(|ui| {
                    ui.add(
                        Button::new("Add item")
                            .icon(Icon::Plus)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm),
                    );
                });
            if let Some(limit) = limit {
                column = column.limit(*limit);
            }
            column.show(ui, 460.0, |ui| {
                for item in &here {
                    BoardCard::new(item.title)
                        .id(item.id)
                        .code(item.id)
                        .assignee(item.person)
                        .show(ui);
                }
            });
        }
    });
    if let Some(shift) = &answer.moved {
        cards = moved(cards, shift);
    }
    if let Some((from, to)) = answer.column_moved {
        let column = columns.remove(from);
        columns.insert(to, column);
    }
    ui.data_mut(|d| {
        d.insert_temp(
            id,
            cards
                .iter()
                .map(|c| (c.id.to_owned(), c.zone.clone()))
                .collect::<Vec<_>>(),
        );
        d.insert_temp(
            id.with("columns"),
            columns.iter().map(|c| c.0.to_owned()).collect::<Vec<_>>(),
        );
    });
}

/// A board in lanes, one per project: the columns' heads in a row over them, each lane's head with
/// its fold button, title and count, and a cell per column; larkspur folded.
pub fn board_lanes(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let id = Id::unique("story-board-lanes");
    let start = [
        (
            "HRB-146",
            "harbor/ready",
            "Retry upload when the bucket times out",
            "linus",
        ),
        (
            "HRB-142",
            "harbor/progress",
            "nightly-export fails when the orders feed is empty",
            "ada",
        ),
        (
            "JNP-86",
            "juniper/progress",
            "Rebuild the search index without downtime",
            "linus",
        ),
        (
            "JNP-88",
            "juniper/ready",
            "Show the last five runs on a job's page",
            "margaret",
        ),
        ("LRK-31", "larkspur/ready", "A dark palette for the run graph", "grace"),
    ];
    let mut cards = ui.data(|d| d.get_temp::<Vec<(String, String)>>(id)).map_or_else(
        || items(&start),
        |order| {
            order
                .iter()
                .filter_map(|(card, zone)| {
                    start.iter().find(|s| s.0 == card).map(|s| Item {
                        id: s.0,
                        zone: zone.clone(),
                        title: s.2,
                        person: s.3,
                    })
                })
                .collect()
        },
    );
    let mut folded: Vec<String> = ui
        .data(|d| d.get_temp(id.with("folded")))
        .unwrap_or_else(|| vec!["larkspur".to_owned()]);
    let columns = [("ready", "Ready"), ("progress", "In progress")];
    let heads = vec![
        BoardHead::new("Ready", cards.iter().filter(|c| c.zone.ends_with("/ready")).count())
            .icon(Icon::CircleDashed, t.color("muted-foreground")),
        BoardHead::new(
            "In progress",
            cards.iter().filter(|c| c.zone.ends_with("/progress")).count(),
        )
        .icon(Icon::CircleDot, t.color("status-running"))
        .limit(2),
    ];
    section(ui, "Lanes by project, larkspur folded");
    let mut toggled = None;
    let answer = Board::new("story-board-lanes").lanes(heads).show(ui, |ui| {
        for project in ["harbor", "juniper", "larkspur"] {
            let count = cards.iter().filter(|c| c.zone.starts_with(project)).count();
            let lane = BoardLane::new(project)
                .count(count)
                .collapsed(folded.iter().any(|f| f == project))
                .show(ui, |ui| {
                    for (column, _) in columns {
                        let zone = format!("{project}/{column}");
                        BoardZone::new(&zone).empty("No items").show(ui, |ui| {
                            for item in cards.iter().filter(|c| c.zone == zone) {
                                BoardCard::new(item.title)
                                    .id(item.id)
                                    .code(item.id)
                                    .assignee(item.person)
                                    .show(ui);
                            }
                        });
                    }
                });
            if let Some(collapsed) = lane.collapsed {
                toggled = Some((project, collapsed));
            }
        }
    });
    if let Some(shift) = &answer.moved {
        cards = moved(cards, shift);
    }
    if let Some((project, collapsed)) = toggled {
        folded.retain(|f| f != project);
        if collapsed {
            folded.push(project.to_owned());
        }
    }
    ui.data_mut(|d| {
        d.insert_temp(
            id,
            cards
                .iter()
                .map(|c| (c.id.to_owned(), c.zone.clone()))
                .collect::<Vec<_>>(),
        );
        d.insert_temp(id.with("folded"), folded);
    });
}

/// A locked column that neither gives nor takes a card, a locked card that stays where it is, and
/// the chosen card, its item open, ringed in primary.
pub fn board_locked(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "Done locked, a card locked in place, and the chosen card");
    let _ = Board::new("story-board-locked").show(ui, |ui| {
        BoardColumn::new("In progress", 2)
            .id("progress")
            .icon(Icon::CircleDot, t.color("status-running"))
            .show(ui, 300.0, |ui| {
                BoardCard::new("nightly-export fails when the orders feed is empty")
                    .code("HRB-142")
                    .assignee("ada")
                    .selected(true)
                    .show(ui);
                BoardCard::new("Freeze the sync-inventory schema for the audit")
                    .code("HRB-139")
                    .assignee("margaret")
                    .locked(true)
                    .show(ui);
            });
        BoardColumn::new("Done", 1)
            .id("done")
            .icon(Icon::CircleCheck, t.color("status-succeeded"))
            .locked(true)
            .show(ui, 300.0, |ui| {
                BoardCard::new("Upgrade the worker base image")
                    .code("JNP-84")
                    .assignee("grace")
                    .show(ui);
            });
    });
}
