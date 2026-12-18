//! An editor's workspace, after sokkel-ui's `Patterns/Pane tabs` and `Patterns/Dock layout`
//! stories: a pane's own tab strip, and the panes docked around the documents, on Tidevann's pier
//! scene.

use std::collections::{HashMap, HashSet};

use eframe::egui::{self, CornerRadius, Rect, Ui, vec2};
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, DescriptionList, Empty, Icon, LogLevel, LogLine, LogView, MenuItem, PaneAction,
    PaneSide, PaneTab, PaneTabs, PaneTabsSize, Tree, TreeNode, panel_section, tokens,
};
use sokkel_egui_dock::{
    DockBottomSpan, DockLayout, DockLayoutInput, DockLayoutValue, DockPaneInput, DockPanel, DockSide, DockViewer,
    dock_layout,
};

/// What the workspace stories hold between frames.
#[derive(Default)]
pub struct Workspace {
    /// Each pane tabs story's tabs and the one shown.
    tabs: HashMap<&'static str, (Vec<PaneTab>, String)>,
    /// Each dock story's layout.
    docks: HashMap<&'static str, DockLayoutValue>,
    /// The hierarchy's open branches and the object chosen.
    open: HashSet<String>,
    chosen: Option<String>,
    /// The console cleared by its Clear action.
    cleared: bool,
}

/// The harbor's pier scene as an editor's hierarchy holds it.
fn scene_nodes() -> Vec<TreeNode> {
    let leaf = |id: &str, label: &str, icon| TreeNode::new(id, label).icon(icon);
    vec![
        TreeNode::new("pier-scene", "Pier scene")
            .icon(Icon::Boxes)
            .children(vec![
                leaf("camera", "Main camera", Icon::Camera),
                leaf("sun", "Sun light", Icon::Sun),
                leaf("water", "Water", Icon::Waves),
                leaf("pier", "Pier", Icon::Box).children(vec![
                    leaf("planks", "Planks", Icon::Box),
                    leaf("bollards", "Bollards", Icon::Box),
                ]),
                leaf("lighthouse", "Lighthouse", Icon::Box).children(vec![leaf("lamp", "Lamp", Icon::Lamp)]),
                leaf("boats", "Boats", Icon::Box).children(vec![
                    leaf("skiff", "Skiff", Icon::Package),
                    leaf("trawler", "Trawler", Icon::Package),
                ]),
            ]),
    ]
}

/// What the scene's scripts wrote to the console while it played.
fn scene_console() -> Vec<LogLine> {
    let line = |at: &str, level, source: &str, text: &str| {
        let mut line = LogLine::new(text);
        line.at = Some(at.into());
        line.level = Some(level);
        line.source = Some(source.into());
        line
    };
    vec![
        line(
            "20:14:02.118",
            LogLevel::Info,
            "scene",
            "Loaded Pier scene with 12 objects",
        ),
        line(
            "20:14:02.240",
            LogLevel::Debug,
            "beam.lua",
            "Beam turns at 12 degrees a second after dusk",
        ),
        line("20:14:05.002", LogLevel::Info, "foghorn", "Played from Lighthouse"),
        line(
            "20:14:07.510",
            LogLevel::Warning,
            "beam.lua",
            "Fog density 0.24 is above 0.2: the foghorn plays",
        ),
        line("20:14:35.004", LogLevel::Info, "foghorn", "Played from Lighthouse"),
    ]
}

/// What checking a pipeline's step found.
fn problems() -> Vec<LogLine> {
    let line = |level, text: &str| {
        let mut line = LogLine::new(text);
        line.at = Some("02:00:01".into());
        line.level = Some(level);
        line
    };
    vec![
        line(LogLevel::Error, "transform: input \"orders\" is not produced by fetch"),
        line(LogLevel::Warning, "transform: timeout above 30m is clamped"),
        line(
            LogLevel::Warning,
            "upload: target host api.example.org is not reachable from worker",
        ),
    ]
}

/// A panel's content by its id: the chat, the hierarchy, the tweaks, the scene's settings, the
/// console, a step's settings and its problems.
fn panel(workspace: &mut Workspace, id: &str, ui: &mut Ui) {
    match id {
        "chat" => panel_section(ui, "Chat", |ui| {
            DescriptionList::new()
                .text("Asked", "Make the beam sweep slower at night")
                .text("Done", "12 degrees a second after dusk")
                .show(ui);
        }),
        "hierarchy" => {
            let nodes = scene_nodes();
            ui.add_space(4.0);
            Tree::new(
                ("workspace-hierarchy", ui.scope_id()),
                &nodes,
                &mut workspace.chosen,
                &mut workspace.open,
            )
            .show(ui);
        }
        "tweaks" => panel_section(ui, "Tweaks", |ui| {
            DescriptionList::new()
                .numeric("Beam speed", "12 deg/s")
                .numeric("Foghorn interval", "30 s")
                .numeric("Wave height", "0.4 m")
                .show(ui);
        }),
        "scene" => panel_section(ui, "Pier scene", |ui| {
            DescriptionList::new()
                .text("Sky", "Dusk")
                .numeric("Fog density", "0.24")
                .text("Ambient", "Harbor evening")
                .show(ui);
        }),
        "console" => {
            let lines = if workspace.cleared { Vec::new() } else { scene_console() };
            LogView::new(("workspace-console", ui.scope_id()), &lines)
                .numbered(false)
                .framed(false)
                .height(ui.available_height().max(120.0))
                .show(ui);
        }
        "step" => panel_section(ui, "Step", |ui| {
            DescriptionList::new()
                .text("Step", "transform")
                .text("Job", "nightly-export")
                .text("Runs on", "worker")
                .show(ui);
        }),
        "problems" => {
            let lines = problems();
            LogView::new(("workspace-problems", ui.scope_id()), &lines)
                .numbered(false)
                .framed(false)
                .height(ui.available_height().max(120.0))
                .show(ui);
        }
        _ => {}
    }
}

/// The scene editor's left pane: Chat, Hierarchy and Tweaks.
fn left_tabs() -> Vec<PaneTab> {
    vec![
        PaneTab::new("chat", "Chat").icon(Icon::MessageSquare),
        PaneTab::new("hierarchy", "Hierarchy").icon(Icon::ListTree),
        PaneTab::new("tweaks", "Tweaks").icon(Icon::SlidersHorizontal),
    ]
}

fn pane_menu() -> Vec<MenuItem> {
    vec![MenuItem::action("Fold the pane"), MenuItem::action("Reset the pane")]
}

/// A box `width` by `height` on the sidebar's ground, for a pane to stand in.
fn pane_box(ui: &mut Ui, width: f32, height: f32, add: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, t.color("sidebar"));
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    inner.set_clip_rect(rect);
    add(&mut inner);
}

fn held(
    workspace: &mut Workspace,
    key: &'static str,
    start: impl FnOnce() -> (Vec<PaneTab>, String),
) -> (Vec<PaneTab>, String) {
    workspace.tabs.entry(key).or_insert_with(start).clone()
}

/// The tabs over their content, Hierarchy shown, with the pane's add and more buttons.
pub fn tabs(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    let (tabs, mut shown) = held(workspace, "tabs", || (left_tabs(), "hierarchy".into()));
    let menu = pane_menu();
    pane_box(ui, 320.0, 560.0, |ui| {
        PaneTabs::new("story-pane-tabs", &tabs, &mut shown)
            .add_button(true)
            .menu(&menu)
            .show_with(ui, |_| {}, |id, ui| panel(workspace, id, ui));
    });
    workspace.tabs.insert("tabs", (tabs, shown));
}

/// The add button adds a closable Scene tab and shows it; its close button, a middle click,
/// Delete or Backspace closes it.
pub fn add_and_close(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    let (mut tabs, mut shown) = held(workspace, "add", || {
        let mut tabs: Vec<PaneTab> = left_tabs().into_iter().take(2).collect();
        tabs.push(PaneTab::new("scene-3", "Scene").icon(Icon::Boxes).closable(true));
        (tabs, "scene-3".into())
    });
    let mut response = None;
    pane_box(ui, 320.0, 560.0, |ui| {
        response = Some(
            PaneTabs::new("story-pane-tabs-add", &tabs, &mut shown)
                .add_button(true)
                .removable(true)
                .show_with(
                    ui,
                    |_| {},
                    |id, ui| panel(workspace, if id.starts_with("scene") { "scene" } else { id }, ui),
                ),
        );
    });
    if let Some(response) = response {
        if response.add {
            let id = format!("scene-{}", tabs.len() + 1);
            tabs.push(PaneTab::new(&id, "Scene").icon(Icon::Boxes).closable(true));
            shown = id;
        }
        if let Some(gone) = response.remove {
            tabs.retain(|tab| tab.id != gone);
            if shown == gone {
                shown = tabs.last().map(|tab| tab.id.clone()).unwrap_or_default();
            }
        }
    }
    workspace.tabs.insert("add", (tabs, shown));
}

/// The three sizes, `xs`, `sm` and `md`, each a pane over its content.
pub fn sizes(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    let menu = pane_menu();
    let labeled: Vec<PaneTab> = left_tabs()
        .into_iter()
        .map(|tab| PaneTab::new(tab.id, tab.label))
        .collect();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for (key, size, name) in [
            ("size-xs", PaneTabsSize::Xs, "Pane, xs"),
            ("size-sm", PaneTabsSize::Sm, "Pane, sm"),
            ("size-md", PaneTabsSize::Md, "Pane, md"),
        ] {
            let (tabs, mut shown) = held(workspace, key, || (labeled.clone(), "hierarchy".into()));
            pane_box(ui, 300.0, 420.0, |ui| {
                PaneTabs::new(key, &tabs, &mut shown)
                    .size(size)
                    .add_button(true)
                    .menu(&menu)
                    .label(name)
                    .show_with(
                        ui,
                        |_| {},
                        |id, ui| {
                            ui.push_id(key, |ui| panel(workspace, id, ui));
                        },
                    );
            });
            workspace.tabs.insert(key, (tabs, shown));
        }
    });
}

/// The tabs of a pane of findings: a count after a label in figures, and a disabled tab whose hint
/// says why.
pub fn counts(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    let (tabs, mut shown) = held(workspace, "counts", || {
        (
            vec![
                PaneTab::new("step", "Step"),
                PaneTab::new("problems", "Problems").count(3),
                PaneTab::new("log", "Log").disabled(true).hint("Not run yet"),
            ],
            "problems".into(),
        )
    });
    pane_box(ui, 480.0, 320.0, |ui| {
        PaneTabs::new("story-pane-tabs-counts", &tabs, &mut shown).show_with(
            ui,
            |_| {},
            |id, ui| panel(workspace, id, ui),
        );
    });
    workspace.tabs.insert("counts", (tabs, shown));
}

/// A bottom pane under the content: its menu and tooltips open upward, and its end holds the
/// pane's own control, Open run, after the more button.
pub fn bottom(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    let (tabs, mut shown) = held(workspace, "bottom", || {
        (
            vec![
                PaneTab::new("step", "Step"),
                PaneTab::new("problems", "Problems").count(3),
                PaneTab::new("log", "Log").disabled(true).hint("Not run yet"),
            ],
            "step".into(),
        )
    });
    let menu = pane_menu();
    let t = tokens(ui.ctx());
    let width = ui.available_width();
    ui.add_space(300.0);
    let top = ui.cursor().top();
    ui.painter().hline(
        ui.max_rect().x_range(),
        top - 0.5,
        egui::Stroke::new(1.0, t.color("border")),
    );
    pane_box(ui, width, 256.0, |ui| {
        PaneTabs::new("story-pane-tabs-bottom", &tabs, &mut shown)
            .side(PaneSide::Bottom)
            .size(PaneTabsSize::Sm)
            .menu(&menu)
            .label("Bottom pane")
            .show_with(
                ui,
                |ui| {
                    let _ = ui.add(
                        Button::new("Open run")
                            .icon(Icon::ExternalLink)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs),
                    );
                },
                |id, ui| panel(workspace, id, ui),
            );
    });
    workspace.tabs.insert("bottom", (tabs, shown));
}

/// A narrow pane whose labels do not fit: every tab has an icon, so each stands as it, its label
/// in its tooltip.
pub fn icons(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    let (tabs, mut shown) = held(workspace, "icons", || (left_tabs(), "hierarchy".into()));
    let menu = pane_menu();
    pane_box(ui, 200.0, 420.0, |ui| {
        PaneTabs::new("story-pane-tabs-icons", &tabs, &mut shown)
            .add_button(true)
            .menu(&menu)
            .show_with(ui, |_| {}, |id, ui| panel(workspace, id, ui));
    });
    workspace.tabs.insert("icons", (tabs, shown));
}

/// The hierarchy's own action: folds every branch.
fn collapse_all() -> PaneAction {
    PaneAction::new("collapse", "Collapse all", Icon::ChevronsDownUp)
}

/// A pane whose tabs carry actions of their own, at the strip's end while each is shown, before
/// the add and more buttons: Hierarchy folds every branch.
pub fn actions(state: &mut super::State, ui: &mut Ui) {
    let workspace = &mut state.workspace;
    if !workspace.tabs.contains_key("actions") {
        workspace.open.insert("pier-scene".into());
    }
    let (tabs, mut shown) = held(workspace, "actions", || {
        let tabs = left_tabs()
            .into_iter()
            .map(|tab| {
                if tab.id == "hierarchy" {
                    tab.actions(vec![collapse_all()])
                } else {
                    tab
                }
            })
            .collect();
        (tabs, "hierarchy".into())
    });
    let menu = pane_menu();
    let mut action = None;
    pane_box(ui, 320.0, 560.0, |ui| {
        action = PaneTabs::new("story-pane-tabs-actions", &tabs, &mut shown)
            .add_button(true)
            .menu(&menu)
            .show_with(ui, |_| {}, |id, ui| panel(workspace, id, ui))
            .action;
    });
    if action.as_deref() == Some("collapse") {
        workspace.open.clear();
    }
    workspace.tabs.insert("actions", (tabs, shown));
}

/// The panels the dock stories hold, one or two for each pane.
fn dock_panels() -> Vec<DockPanel> {
    vec![
        DockPanel::new("hierarchy", "Hierarchy").icon(Icon::ListTree),
        DockPanel::new("tweaks", "Tweaks").icon(Icon::SlidersHorizontal),
        DockPanel::new("scene", "Scene").icon(Icon::Sun),
        DockPanel::new("console", "Console").icon(Icon::ScrollText),
    ]
}

fn simple_layout() -> DockLayoutInput {
    DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        right: Some(DockPaneInput::with(["scene"])),
        bottom: Some(DockPaneInput::with(["console"])),
        ..Default::default()
    }
}

/// The documents the panes stand around, here a viewport waiting for its scene.
struct Viewer<'w> {
    workspace: &'w mut Workspace,
}

impl DockViewer for Viewer<'_> {
    fn documents(&mut self, ui: &mut Ui) {
        let room = ui.available_rect_before_wrap();
        let mut inner = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_center_size(
                    room.center(),
                    vec2(room.width().min(360.0), 120.0),
                ))
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        Empty::new("Viewport")
            .description("The pier scene draws here.")
            .show(&mut inner, |_| {});
    }

    fn panel(&mut self, panel_id: &str, ui: &mut Ui) {
        panel(self.workspace, panel_id, ui);
    }
}

fn dock(state: &mut super::State, ui: &mut Ui, key: &'static str, start: impl FnOnce() -> DockLayoutInput) {
    dock_with(state, ui, key, DockBottomSpan::Documents, dock_panels(), start);
}

fn dock_with(
    state: &mut super::State,
    ui: &mut Ui,
    key: &'static str,
    span: DockBottomSpan,
    panels: Vec<DockPanel>,
    start: impl FnOnce() -> DockLayoutInput,
) {
    let ids: Vec<&str> = panels.iter().map(|p| p.id.as_str()).collect();
    let workspace = &mut state.workspace;
    let mut value = workspace
        .docks
        .remove(key)
        .unwrap_or_else(|| dock_layout(Some(&start()), &ids));
    let height = ui.available_height().min(640.0);
    let width = ui.available_width();
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        egui::Stroke::new(1.0, t.color("border")),
        egui::StrokeKind::Outside,
    );
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    inner.set_clip_rect(rect);
    let response = DockLayout::new(("story-dock", key), &panels, &mut value)
        .bottom_span(span)
        .show(&mut inner, &mut Viewer { workspace });
    match response.action {
        Some((_, action)) if action == "collapse" => workspace.open.clear(),
        Some((_, action)) if action == "clear" => workspace.cleared = true,
        _ => {}
    }
    workspace.docks.insert(key, value);
}

/// Panes on three sides: Hierarchy and Tweaks on the left, Scene on the right and Console under
/// the viewport.
pub fn dock_panes(state: &mut super::State, ui: &mut Ui) {
    dock(state, ui, "panes", simple_layout);
}

/// The left and the bottom pane folded to strips of their panels' icons; a press on one opens the
/// pane at it.
pub fn dock_folded(state: &mut super::State, ui: &mut Ui) {
    dock(state, ui, "folded", || DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"]).folded(true)),
        bottom: Some(DockPaneInput::with(["console"]).folded(true)),
        ..simple_layout()
    });
}

/// The bottom pane maximized, given the whole workspace; Escape or the restore button gives the
/// room back.
pub fn dock_maximized(state: &mut super::State, ui: &mut Ui) {
    dock(state, ui, "maximized", || DockLayoutInput {
        maximized: Some(DockSide::Bottom),
        ..simple_layout()
    });
}

/// Scene and Console closed, the right and the bottom pane empty: the add button on the left
/// brings them back.
pub fn dock_closed(state: &mut super::State, ui: &mut Ui) {
    dock(state, ui, "closed", || DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        closed: vec!["scene".into(), "console".into()],
        ..Default::default()
    });
}

/// The bottom pane across the whole workspace, under the side panes too, as a video editor's
/// timeline.
pub fn dock_full_width(state: &mut super::State, ui: &mut Ui) {
    dock_with(state, ui, "full", DockBottomSpan::Full, dock_panels(), simple_layout);
}

/// A full-width bottom pane with the left pane folded: the strip stands beside the documents, over
/// the bottom pane.
pub fn dock_full_width_folded(state: &mut super::State, ui: &mut Ui) {
    dock_with(state, ui, "full-folded", DockBottomSpan::Full, dock_panels(), || {
        DockLayoutInput {
            left: Some(DockPaneInput::with(["hierarchy", "tweaks"]).folded(true)),
            ..simple_layout()
        }
    });
}

/// Panels with buttons of their own in their pane's header while they are shown, before the
/// pane's add, more and fold buttons: Console clears its lines, Hierarchy folds every branch.
pub fn dock_actions(state: &mut super::State, ui: &mut Ui) {
    if !state.workspace.docks.contains_key("actions") {
        state.workspace.open.insert("pier-scene".into());
    }
    let cleared = state.workspace.cleared;
    let panels = dock_panels()
        .into_iter()
        .map(|panel| match panel.id.as_str() {
            "hierarchy" => panel.actions(vec![collapse_all()]),
            "console" => panel.actions(vec![PaneAction::new("clear", "Clear", Icon::ListX).disabled(cleared)]),
            _ => panel,
        })
        .collect();
    dock_with(state, ui, "actions", DockBottomSpan::Documents, panels, simple_layout);
}

/// A left pane 160 wide: its titles do not fit beside its buttons, so its tabs stand as their
/// icons, each title in a tooltip.
pub fn dock_narrow(state: &mut super::State, ui: &mut Ui) {
    dock(state, ui, "narrow", || DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"]).size(160.0)),
        ..simple_layout()
    });
}

/// The dock holding its layout itself, remembered under the name scene-editor in the storybook's
/// storage, so a change outlasts a restart.
pub fn dock_remembered(state: &mut super::State, ui: &mut Ui) {
    let panels = dock_panels();
    let workspace = &mut state.workspace;
    let height = ui.available_height().min(640.0);
    let width = ui.available_width();
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        egui::Stroke::new(1.0, t.color("border")),
        egui::StrokeKind::Outside,
    );
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    inner.set_clip_rect(rect);
    let _ = DockLayout::own("story-dock-remembered", &panels)
        .default_value(simple_layout())
        .remember("scene-editor")
        .show(&mut inner, &mut Viewer { workspace });
}
