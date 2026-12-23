//! The column beside a page and the range a dashboard covers, as sokkel-ui's `Patterns/Sub nav`
//! and `Patterns/Dashboard` stories draw them: a sub nav with its title and actions or its search,
//! and the time range picker held to the days an app can show, with and without times.

use std::collections::HashSet;

use eframe::egui::{self, Id, Ui, vec2};
use sokkel_egui::{
    Day, Icon, IconButton, RangePreset, RangeTimes, SearchField, SubNav, SubNavFrom, TextRole, TimeRangePicker, Tree,
    TreeNode, tokens,
};

use super::State;

/// What a story keeps between frames, in the context's memory under its own id.
fn kept<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, first: impl FnOnce() -> T) -> T {
    ui.data(|d| d.get_temp::<T>(Id::unique(("dashboard-controls", key))))
        .unwrap_or_else(first)
}

fn keep<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, value: T) {
    ui.data_mut(|d| d.insert_temp(Id::unique(("dashboard-controls", key)), value));
}

/// The projects and their jobs, as the column's tree.
fn projects() -> Vec<TreeNode> {
    let job = |project: &str, name: &str| TreeNode::new(format!("{project}/{name}"), name).icon(Icon::Play);
    vec![
        TreeNode::new("harbor", "harbor")
            .icon(Icon::Folder)
            .children(vec![job("harbor", "nightly-export"), job("harbor", "sync-inventory")]),
        TreeNode::new("juniper", "juniper")
            .icon(Icon::Folder)
            .children(vec![job("juniper", "rebuild-index")]),
        TreeNode::new("larkspur", "larkspur")
            .icon(Icon::Folder)
            .children(vec![job("larkspur", "send-digest"), job("larkspur", "import-orders")]),
    ]
}

/// The page beside a column: its title and a line under it.
fn page_beside(ui: &mut Ui, title: &str) {
    let t = tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.label(TextRole::PageTitle.rich(&t, title));
                ui.label(
                    TextRole::Body
                        .rich(&t, "Runs of the job over the last week.")
                        .color(t.color("muted-foreground")),
                );
            });
        });
    });
}

/// A column beside a page: its title, an action at its end, and the projects' tree under them. Its
/// edge drags it, steps it with the arrows and folds it a step past the narrowest.
pub fn sub_nav(_: &mut State, ui: &mut Ui) {
    let nodes = projects();
    let mut width = kept(ui, "width", || 240.0_f32);
    let mut open = kept(ui, "open", || true);
    let mut shown: HashSet<String> = kept(ui, "tree-open", || HashSet::from(["harbor".to_owned()]));
    let mut picked = kept(ui, "picked", || Some("harbor/nightly-export".to_owned()));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 420.0), egui::Sense::hover());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    row.spacing_mut().item_spacing.x = 0.0;
    SubNav::new("story-sub-nav", &mut width)
        .title("Projects")
        .actions(|ui| {
            ui.add(IconButton::new(Icon::Plus, "New project").xs());
        })
        .open(&mut open)
        .from(SubNavFrom::Md)
        .show_content(&mut row, |ui| {
            Tree::new("story-sub-nav-tree", &nodes, &mut picked, &mut shown).show(ui);
        });
    page_beside(&mut row, "nightly-export");
    keep(ui, "width", width);
    keep(ui, "open", open);
    keep(ui, "tree-open", shown);
    keep(ui, "picked", picked);
}

/// A column with a search at its top in place of a title, named for a screen reader by its label.
pub fn sub_nav_search(_: &mut State, ui: &mut Ui) {
    let nodes = projects();
    let mut width = kept(ui, "search-width", || 280.0_f32);
    let mut query = kept(ui, "query", || "export".to_owned());
    let mut shown: HashSet<String> = kept(ui, "search-tree-open", HashSet::new);
    let mut picked = kept(ui, "search-picked", || None::<String>);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 360.0), egui::Sense::hover());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    row.spacing_mut().item_spacing.x = 0.0;
    let shown_query = query.clone();
    SubNav::new("story-sub-nav-search", &mut width)
        .label("Projects")
        .from(SubNavFrom::Always)
        .actions(|ui| {
            ui.add(IconButton::new(Icon::Plus, "New project").xs());
        })
        .show(
            &mut row,
            |ui| {
                SearchField::new("story-sub-nav-query", &mut query).show(ui);
            },
            |ui| {
                Tree::new("story-sub-nav-search-tree", &nodes, &mut picked, &mut shown)
                    .query(&shown_query)
                    .show(ui);
            },
        );
    page_beside(&mut row, "Projects");
    keep(ui, "search-width", width);
    keep(ui, "query", query);
    keep(ui, "search-tree-open", shown);
    keep(ui, "search-picked", picked);
}

/// The day the stories stand on: Nov 17, 2026.
fn story_today() -> Day {
    Day::from_ymd(2026, 11, 17)
}

/// The picker held to the days a server keeps: none before Oct 1 or after today, at most 14 days.
/// The presets reaching further are turned off, the longest span is said beside the heading, and a
/// span is picked from Nov 3.
pub fn time_range_limits(_: &mut State, ui: &mut Ui) {
    let today = story_today();
    let mut chosen = kept(ui, "range-chosen", || "7d".to_owned());
    let mut span = kept(ui, "range-span", || None::<(Day, Day)>);
    let mut open = kept(ui, "range-open", || true);
    let mut presets = RangePreset::defaults();
    presets
        .push(RangePreset::new("october", "October").between(Day::from_ymd(2026, 10, 1), Day::from_ymd(2026, 10, 31)));
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 32.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            TimeRangePicker::with_presets(&mut chosen, presets)
                .custom(&mut span, today)
                .min(Day::from_ymd(2026, 10, 1))
                .max(today)
                .max_days(14)
                .open(&mut open)
                .show(ui);
        },
    );
    keep(ui, "range-chosen", chosen);
    keep(ui, "range-span", span);
    keep(ui, "range-open", open);
}

/// A custom span with times on the 12-hour clock: the trigger writes both ends with their times,
/// and the fields under the calendar hold them.
pub fn time_range_times(_: &mut State, ui: &mut Ui) {
    let today = story_today();
    let mut chosen = kept(ui, "times-chosen", String::new);
    let mut span = kept(ui, "times-span", || {
        Some((Day::from_ymd(2026, 11, 9), Day::from_ymd(2026, 11, 13)))
    });
    let mut times = kept(ui, "times", || RangeTimes {
        start: "09:00".into(),
        end: "17:30".into(),
    });
    let mut open = kept(ui, "times-open", || true);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 32.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            TimeRangePicker::with_presets(&mut chosen, RangePreset::defaults())
                .custom(&mut span, today)
                .times(&mut times)
                .clock(12)
                .open(&mut open)
                .show(ui);
        },
    );
    keep(ui, "times-chosen", chosen);
    keep(ui, "times-span", span);
    keep(ui, "times", times);
    keep(ui, "times-open", open);
}
