//! The editor's panes, as the web's `panels/*.tsx`: the hierarchy, the chat, the inspector, the
//! project's assets, the console, the script editor and the viewport. Each draws from the editor
//! and makes the change asked of it at once.

use eframe::egui::{self, Ui};
use sokkel_egui::{
    AssetGrid, AssetItem, AssistantReply, AssistantState, Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant,
    CodeEditor, CodeLanguage, CodeMark, CodeVariant, Composer, ComposerContext, Conversation, Empty, FileKind, Icon,
    IconButton, LogView, LogViewWords, MarkTone, MenuItem, Tree, TreeNode, TreeRowToggle,
};
use sokkel_egui_scene::{
    AxisGizmo, SceneCamera, SceneCanvas, SceneSnap, SceneTool, TransformSpace, TransformTools, ViewportOverlay,
    ViewportPlacement,
};

use crate::collections::Backend;
use crate::editor::{Editor, Turn};
use crate::lua::problem_of;
use crate::lua_language::LUA;
use crate::model::{PrefabId, scene_objects};
use crate::play::PlayState;

/// Each prefab's icon in the hierarchy.
pub fn prefab_icon(prefab: PrefabId) -> Icon {
    match prefab {
        PrefabId::Lighthouse => Icon::Lamp,
        PrefabId::Pier => Icon::Waypoints,
        PrefabId::Buoy => Icon::Anchor,
        PrefabId::Trawler => Icon::Ship,
        PrefabId::Skiff => Icon::Sailboat,
        PrefabId::Rock => Icon::Mountain,
    }
}

/// The scene's objects under the scene, the selected one picked; F2 or a double-click renames, the
/// eye hides.
pub fn hierarchy(ui: &mut Ui, ed: &mut Editor, backend: &mut Backend, now: i64) {
    let scene_name = backend.scene().map(|scene| scene.name.clone()).unwrap_or_default();
    let things = ed.things().to_vec();
    let nodes = vec![
        TreeNode::new("scene", &scene_name).icon(Icon::Boxes).children(
            things
                .iter()
                .map(|thing| {
                    let node = TreeNode::new(&thing.id, &thing.name).icon(prefab_icon(thing.prefab));
                    match &thing.script {
                        Some(script) => node.meta_icon(Icon::FileCode, script),
                        None => node,
                    }
                })
                .collect(),
        ),
    ];
    let hidden = |node: &TreeNode| {
        if node.id == "scene" {
            !things.is_empty() && things.iter().all(|thing| !thing.visible)
        } else {
            things.iter().any(|thing| thing.id == node.id && !thing.visible)
        }
    };
    let toggles = [TreeRowToggle {
        id: "hidden",
        icon: Icon::EyeOff,
        icon_off: Some(Icon::Eye),
        label: "Hide",
        value: &hidden,
    }];
    let actions = |node: &TreeNode| {
        (node.id != "scene").then(|| {
            vec![
                MenuItem::action("Frame in view").icon(Icon::Focus),
                MenuItem::action("Duplicate").icon(Icon::Copy),
                MenuItem::Separator,
                MenuItem::action("Delete").icon(Icon::Trash2).destructive(),
            ]
        })
    };
    let mut selected = ed.selected.clone();
    let out = Tree::new("hierarchy", &nodes, &mut selected, &mut ed.tree_open)
        .rename(&|_, _| None)
        .row_toggles(&toggles)
        .actions(&actions)
        .show(ui);
    if out.chosen.is_some() || selected != ed.selected {
        ed.selected = selected.filter(|id| id != "scene");
    }
    if let Some((id, name)) = out.renamed {
        let name = name.trim().to_owned();
        if !name.is_empty() {
            if id == "scene" {
                let scene = ed.scene.clone();
                backend.update_scene(&scene, |scene| scene.name = name);
            } else {
                ed.patch(backend, &id, |thing| thing.name = name.clone(), None, now);
            }
        }
    }
    if let Some((id, _, hide)) = out.toggled {
        if id == "scene" {
            ed.show_all(backend, !hide, now);
        } else {
            ed.patch(backend, &id, |thing| thing.visible = !hide, None, now);
        }
    }
    match out.action {
        Some((id, 0)) => ed.frame_on(&id),
        Some((id, 1)) => ed.duplicate(backend, &id, now),
        Some((id, 3)) => ed.remove(backend, &id, now),
        _ => {}
    }
}

/// Asks the scene's assistant about the selected object, which stands in the composer as its
/// context.
pub fn chat(ui: &mut Ui, ed: &mut Editor, backend: &mut Backend, now: i64) {
    let context = ed
        .shown()
        .iter()
        .find(|thing| Some(&thing.id) == ed.selected.as_ref())
        .map(|thing| (thing.id.clone(), thing.name.clone()));
    // the person can take the object out of the context; picking another puts the context back
    let with_context = context.as_ref().is_some_and(|(id, _)| ed.dropped.as_ref() != Some(id));
    let items: Vec<ComposerContext> = match (&context, with_context) {
        (Some((id, name)), true) => vec![ComposerContext {
            id: id.clone(),
            label: name.clone(),
            icon: Some(Icon::Box),
        }],
        _ => Vec::new(),
    };
    let note = match (&context, with_context) {
        (Some((_, name)), true) => format!("Changes apply to {name}; undo takes them back."),
        _ => "Select an object to ask about it.".to_owned(),
    };
    let turns = ed.turns.clone();
    let mut sent = None;
    let mut dropped = None;
    let draft = &mut ed.draft;
    Conversation::new("chat").show(
        ui,
        |_| {},
        |ui| {
            if turns.is_empty() {
                Empty::new("Ask for a change")
                    .description("Try “move it up 2”, “turn 45”, “make it red” or “add a buoy”.")
                    .show(ui, |_| {});
                return;
            }
            ui.spacing_mut().item_spacing.y = 16.0;
            for turn in &turns {
                match turn {
                    Turn::Person { text, .. } => {
                        ui.add(Bubble::new(text).variant(BubbleVariant::Secondary).end(true));
                    }
                    Turn::Assistant { id, text, time } => {
                        AssistantReply::new(id, text)
                            .mark(Icon::Bot)
                            .name("Scene assistant")
                            .time(time)
                            .state(AssistantState::Done)
                            .show(ui, |_| {});
                    }
                }
            }
        },
        |ui| {
            let out = Composer::new("chat-composer", draft)
                .context(&items, true)
                .note(&note)
                .show(ui, |_| {});
            if let Some(id) = out.removed_context {
                dropped = Some(id);
            }
            if out.send {
                let text = draft.trim().to_owned();
                if !text.is_empty() {
                    sent = Some(text);
                    draft.clear();
                }
            }
        },
    );
    if let Some(id) = dropped {
        ed.dropped = Some(id);
    }
    if let Some(text) = sent {
        ed.ask(backend, &text, with_context, now);
    }
}

/// The project's assets: the scene, the prefabs to add to it and the scripts. A double-click or
/// Enter opens one.
pub fn assets(ui: &mut Ui, ed: &mut Editor, backend: &mut Backend, now: i64) {
    let scene_name = backend.scene().map(|scene| scene.name.clone()).unwrap_or_default();
    let mut items = vec![AssetItem::new("scene:pier-scene", scene_name, FileKind::Scene)];
    items.extend(
        PrefabId::ALL
            .iter()
            .map(|id| AssetItem::new(format!("prefab:{}", id.id()), id.prefab().name, FileKind::Prefab)),
    );
    items.extend(
        backend
            .scripts
            .iter()
            .map(|script| AssetItem::new(format!("script:{}", script.id), &script.name, FileKind::Script)),
    );
    let mut new_script = false;
    let out = AssetGrid::new("assets", &items, "Assets", &mut ed.assets)
        .toolbar(|ui| {
            let button = Button::new("New script")
                .icon(Icon::Plus)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs);
            new_script = ui.add(button).clicked();
        })
        .show(ui);
    if let Some(opened) = out.opened {
        let (kind, id) = opened.split_once(':').unwrap_or(("", ""));
        match kind {
            "prefab" => {
                if let Some(prefab) = PrefabId::of(id) {
                    ed.add(backend, prefab, now);
                }
            }
            "script" => ed.open_script(id),
            _ => ed.open_scene(),
        }
    }
    if new_script {
        ed.new_script(backend);
    }
}

/// What the scene, its scripts and the editor said, filtered by level, repeats folded; set edge to
/// edge in its pane and filling it.
pub fn console(ui: &mut Ui, ed: &mut Editor) {
    let height = ui.available_height();
    let words = LogViewWords {
        empty: "Play the scene to see what its scripts print.".into(),
        ..LogViewWords::default()
    };
    let out = LogView::new("console", &ed.lines)
        .follow(true)
        .filter(true)
        .levels(&mut ed.log_levels)
        .collapse(&mut ed.log_collapse)
        .clear(true)
        .numbered(false)
        .framed(false)
        .height(height)
        .words(words)
        .show(ui);
    if out.cleared {
        ed.lines.clear();
    }
}

/// A script in the editor: Lua, its first problem marked where it is as it is typed, saved as it
/// changes.
pub fn script_editor(ui: &mut Ui, ed: &mut Editor, backend: &mut Backend, id: &str, now: i64) {
    let Some(script) = backend.script(id).cloned() else {
        return;
    };
    let mut text = ed
        .history
        .state
        .present
        .source(id)
        .map_or_else(|| script.source.clone(), str::to_owned);
    let lines = text.split('\n').count();
    let marks: Vec<CodeMark> = problem_of(&text)
        .map(|problem| CodeMark {
            line: Some(problem.line.clamp(1, lines)),
            range: None,
            path: None,
            tone: MarkTone::Error,
            message: Some(problem.message),
        })
        .into_iter()
        .collect();
    let out = CodeEditor::new(("script", id), &mut text)
        .label(&script.name)
        .language(CodeLanguage::Plugin(LUA))
        .variant(CodeVariant::Pane)
        .marks(&marks)
        .height(ui.available_height())
        .show(ui);
    if out.value_change {
        let merge = format!("script:{id}");
        ed.save_script(backend, id, &text, Some(&merge), now);
    }
}

/// Where the camera starts: over the harbor from the south east.
pub fn camera() -> SceneCamera {
    SceneCamera {
        position: [16.0, 11.0, 18.0],
        target: [1.5, 1.0, 0.0],
        ..SceneCamera::default()
    }
}

/// The canvas's id, for asking it to frame the selection.
pub const CANVAS: &str = "viewport";

/// The scene's viewport: the handles' tools, the axes, and a bar for the space, snapping, the grid
/// and framing. While the scene plays the handles are put away: what play moves goes back on Stop.
pub fn viewport(ui: &mut Ui, ed: &mut Editor, backend: &mut Backend, now: i64) {
    let objects = scene_objects(ed.shown());
    let locked = ed.playing();
    let prefs = backend.prefs.clone();
    let steps = SceneSnap {
        move_by: prefs.snap_move as f32,
        rotate_by: prefs.snap_rotate as f32,
        scale_by: prefs.snap_scale as f32,
    };
    let mut snap = ed.snap;
    let mut grid = prefs.grid;
    let mut frame = false;
    let out = SceneCanvas::new(CANVAS, &objects)
        .default_camera(camera())
        .selected(ed.selected.as_deref())
        .tool(if locked { SceneTool::Select } else { ed.tool })
        .snap(ed.snap)
        .snap_steps(steps)
        .grid(prefs.grid)
        .playing(ed.player.state == PlayState::Playing)
        .show_with(ui, |ui| {
            ViewportOverlay::new("tools", ViewportPlacement::TopLeft)
                .bar(true)
                .show(ui, |ui| {
                    let mut tools = TransformTools::new("tools");
                    if locked {
                        tools = tools.tools([SceneTool::Select]);
                    }
                    tools.show(ui)
                });
            ViewportOverlay::new("gizmo", ViewportPlacement::TopRight).show(ui, |ui| AxisGizmo::new("gizmo").show(ui));
            ViewportOverlay::new("view", ViewportPlacement::Bottom)
                .bar(true)
                .label("View")
                .show(ui, |ui| {
                    let _ = TransformSpace::new("space").show(ui);
                    if ui.add(IconButton::new(Icon::Magnet, "Snap").pressed(snap)).clicked() {
                        snap = !snap;
                    }
                    if ui.add(IconButton::new(Icon::Grid3x3, "Grid").pressed(grid)).clicked() {
                        grid = !grid;
                    }
                    frame = ui
                        .add(IconButton::new(Icon::Focus, "Frame selection").shortcut("F"))
                        .clicked();
                });
        });
    if let Some(selected) = out.selected_change {
        ed.selected = selected;
    }
    if let Some(tool) = out.tool_change
        && !locked
    {
        ed.tool = tool;
    }
    if let Some((id, transform)) = out.transform_change.as_ref().or(out.transform_commit.as_ref()) {
        ed.transform(backend, id, transform, now);
    }
    if let Some(seconds) = out.frame {
        ed.frame(f64::from(seconds), prefs.time_scale, now);
    }
    ed.snap = snap;
    if grid != prefs.grid {
        backend.prefs.grid = grid;
    }
    if frame || std::mem::take(&mut ed.frame_asked) {
        SceneCanvas::frame(ui.ctx(), CANVAS);
    }
}

/// Said in the inspector's place while nothing is selected.
pub fn nothing_selected(ui: &mut Ui) {
    centered(ui, |ui| {
        Empty::new("Nothing selected")
            .description("Pick an object in the viewport or the hierarchy to see its fields here.")
            .show(ui, |_| {});
    });
}

/// Something in the middle of the room left, as the web's `Empty` fills its pane.
pub fn centered(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let room = ui.available_rect_before_wrap();
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)),
    );
    inner.vertical_centered(add);
}
