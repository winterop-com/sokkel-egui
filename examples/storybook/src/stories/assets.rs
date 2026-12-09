//! A scene's assets and hierarchy, as sokkel-ui's `Patterns/Asset grid` and `Patterns/Tree`
//! `Hierarchy` stories draw them: the harbor scene's materials, clips, scripts, prefabs and sky.

use std::collections::HashSet;

use eframe::egui::{ImageSource, Ui, load::Bytes};
use sokkel_egui::{
    ASSET_DRAG_KIND, AssetGrid, AssetGridState, AssetItem, AssetTile, AssetView, Columns, DragData, FileKind, Icon,
    Section, Segmented, SliderField, SplitPane, TextRole, Tree, TreeNode, TreeRowToggle, TreeSelectionBehavior,
    rename_tree_node, tokens,
};

use super::State;

/// The dusk sky's picture: a gradient from night to the sun's last band over the sea.
const DUSK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="128" height="128"><defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2b2f5c"/><stop offset="0.55" stop-color="#b8607a"/><stop offset="0.7" stop-color="#f2a65a"/><stop offset="0.7" stop-color="#3d4f74"/><stop offset="1" stop-color="#1d2b44"/></linearGradient></defs><rect width="64" height="64" fill="url(#s)"/><circle cx="40" cy="43" r="6" fill="#ffd28a"/><rect y="44.8" width="64" height="20" fill="#2f3f60"/><path d="M0 50h64M8 55h48" stroke="#5b6f96" stroke-width="0.8"/></svg>"##;

/// The lighthouse beam's cookie: a soft white cone on black.
const BEAM_COOKIE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="128" height="128"><defs><radialGradient id="b" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#ffffff"/><stop offset="0.45" stop-color="#bdbdbd"/><stop offset="1" stop-color="#000000"/></radialGradient></defs><rect width="64" height="64" fill="#000"/><circle cx="32" cy="32" r="26" fill="url(#b)"/></svg>"##;

/// The pier's planks: wood grain in bands.
const WOOD_ALBEDO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="128" height="128"><rect width="64" height="64" fill="#9a6a3f"/><g fill="#7e5330"><rect y="0" width="64" height="3"/><rect y="16" width="64" height="3"/><rect y="32" width="64" height="3"/><rect y="48" width="64" height="3"/></g><g fill="none" stroke="#b07e4e" stroke-width="0.8"><path d="M0 8q16-3 32 0t32 0M0 24q16 3 32 0t32 0M0 40q16-3 32 0t32 0M0 56q16 3 32 0t32 0"/></g></svg>"##;

fn picture(uri: &'static str, svg: &'static str) -> ImageSource<'static> {
    ImageSource::Bytes {
        uri: uri.into(),
        bytes: Bytes::Static(svg.as_bytes()),
    }
}

/// The harbor scene's assets: a scene, materials, clips, scripts, prefabs, a sky and textures, the
/// sky and two textures with a picture.
pub fn harbor_assets() -> Vec<AssetItem> {
    vec![
        AssetItem::new("pier-scene", "Pier scene", FileKind::Scene),
        AssetItem::new("planks", "Planks", FileKind::Material),
        AssetItem::new("water", "Water", FileKind::Material),
        AssetItem::new("rust", "Rust", FileKind::Material),
        AssetItem::new("foghorn", "foghorn", FileKind::Audio),
        AssetItem::new("gulls", "gulls", FileKind::Audio),
        AssetItem::new("beam", "beam.lua", FileKind::Script),
        AssetItem::new("buoy-bob", "buoy_bob.lua", FileKind::Script),
        AssetItem::new("skiff", "Skiff", FileKind::Prefab),
        AssetItem::new("trawler", "Trawler", FileKind::Prefab),
        AssetItem::new("buoy", "Buoy", FileKind::Prefab),
        AssetItem::new("dusk", "Dusk", FileKind::Sky).thumbnail(picture("bytes://sky-dusk.svg", DUSK)),
        AssetItem::new("beam-cookie", "beam_cookie", FileKind::Image)
            .thumbnail(picture("bytes://texture-beam-cookie.svg", BEAM_COOKIE)),
        AssetItem::new("wood-albedo", "wood_albedo", FileKind::Image)
            .thumbnail(picture("bytes://texture-wood-albedo.svg", WOOD_ALBEDO)),
        AssetItem::new("ripple", "ripple", FileKind::Image),
    ]
}

/// The project's folders.
fn folders() -> Vec<TreeNode> {
    let folder = |id: &str, label: &str| TreeNode::new(id, label).icon(Icon::Folder).open_icon(Icon::FolderOpen);
    vec![
        folder("assets", "Assets").children(vec![
            folder("harbor", "Harbor").children(vec![
                folder("materials", "Materials"),
                folder("audio", "Audio"),
                folder("scripts", "Scripts"),
            ]),
            folder("skies", "Skies"),
            folder("prefabs", "Prefabs"),
        ]),
        folder("packages", "Packages"),
    ]
}

/// A scene's objects, as an editor's hierarchy lists them.
pub fn scene_nodes() -> Vec<TreeNode> {
    let node = |id: &str, label: &str, icon: Icon| TreeNode::new(id, label).icon(icon);
    vec![node("pier-scene", "Pier scene", Icon::Boxes).children(vec![
        node("camera", "Main camera", Icon::Camera),
        node("sun", "Sun light", Icon::Sun),
        node("water", "Water", Icon::Waves),
        node("pier", "Pier", Icon::Box).children(vec![
            node("planks", "Planks", Icon::Box),
            node("bollards", "Bollards", Icon::Box),
        ]),
        node("lighthouse", "Lighthouse", Icon::Box).children(vec![node("lamp", "Lamp", Icon::Lamp)]),
        node("buoys", "Buoys", Icon::Box).children(vec![
            node("buoy-red", "Buoy red", Icon::Box),
            node("buoy-green", "Buoy green", Icon::Box),
        ]),
        node("boats", "Boats", Icon::Box).children(vec![
            node("skiff", "Skiff", Icon::Package),
            node("trawler", "Trawler", Icon::Package),
        ]),
    ])]
}

/// What the asset and hierarchy stories hold between frames.
pub struct AssetStories {
    pub items: Vec<AssetItem>,
    pub grid: AssetGridState,
    pub list: AssetGridState,
    pub project: AssetGridState,
    pub folder: Option<String>,
    pub folders_open: HashSet<String>,
    pub kind: usize,
    pub tile_size: f64,
    pub opened: Option<String>,
    pub scene: Vec<TreeNode>,
    pub chosen: Vec<String>,
    pub hierarchy_open: HashSet<String>,
    pub boxes_open: HashSet<String>,
    pub hidden: HashSet<String>,
    pub locked: HashSet<String>,
}

impl Default for AssetStories {
    fn default() -> Self {
        let set = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<HashSet<_>>();
        Self {
            items: harbor_assets(),
            grid: AssetGridState::with(["beam"], AssetView::Grid),
            list: AssetGridState::with(["planks"], AssetView::List),
            project: AssetGridState::with(["beam"], AssetView::Grid),
            folder: Some("harbor".into()),
            folders_open: set(&["assets", "harbor"]),
            kind: 0,
            tile_size: 88.0,
            opened: None,
            scene: scene_nodes(),
            chosen: vec!["lighthouse".into()],
            hierarchy_open: set(&["pier-scene", "lighthouse", "buoys", "boats"]),
            boxes_open: set(&["pier-scene", "lighthouse"]),
            hidden: set(&["buoy-green"]),
            locked: set(&["trawler"]),
        }
    }
}

/// `AssetTile` alone, as the grid draws each asset: its kind's icon on a wash where it has no
/// picture, its picture where it has one, and chosen.
pub fn tile(state: &mut State, ui: &mut Ui) {
    let items = &state.assets.items;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for (label, item, chosen) in [
            ("icon", &items[1], false),
            ("picture", &items[12], false),
            ("selected", &items[11], true),
        ] {
            ui.vertical(|ui| {
                let t = tokens(ui.ctx());
                ui.label(TextRole::Help.rich(&t, label).color(t.color("muted-foreground")));
                ui.add_space(6.0);
                ui.add(AssetTile::new(item).selected(chosen).width(88.0));
            });
        }
    });
}

/// A project's assets as tiles: pictures where they have one, kind icons where not; a press
/// chooses a tile alone, Cmd (Ctrl) adds one, Shift the run.
pub fn grid(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.assets;
    AssetGrid::new("story-assets", &stories.items, "Harbor", &mut stories.grid).show(ui);
}

/// The assets as a list, each with its picture or its kind's icon and its kind, and the switch
/// back to tiles.
pub fn list(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.assets;
    // the assets with a picture first, each drawn 16 across in its row
    let mut items = stories.items.clone();
    items.sort_by_key(|item| item.thumbnail.is_none());
    AssetGrid::new("story-assets-list", &items, "Harbor", &mut stories.list)
        .switchable(true)
        .show(ui);
}

/// A project browser: the folders in a tree beside the assets; the bar holds kind filters as
/// icons, a tile size and the view switch; a double-click or Enter opens an asset, and a tile drags
/// out as an asset.
pub fn project(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.assets;
    let kinds = [
        None,
        Some(FileKind::Material),
        Some(FileKind::Audio),
        Some(FileKind::Script),
        Some(FileKind::Prefab),
        Some(FileKind::Sky),
    ];
    let shown: Vec<AssetItem> = match kinds[stories.kind] {
        None => stories.items.clone(),
        Some(kind) => stories.items.iter().filter(|item| item.kind == kind).cloned().collect(),
    };
    let nodes = folders();
    let meta = stories.opened.clone();
    let mut section = Section::new("Project").flush(true);
    if let Some(meta) = meta {
        section = section.meta(meta);
    }
    let mut moved = None;
    section.show(ui, |ui| {
        ui.set_min_height(560.0);
        SplitPane::new("story-project")
            .default_share(0.28)
            .min_share(0.18)
            .max_share(0.45)
            .show(
                ui,
                |ui| {
                    egui_pad(ui, 4.0, |ui| {
                        // an asset dragged, or carried from the keyboard by its grip, onto a folder
                        let takes = |data: &DragData| data.kind == ASSET_DRAG_KIND;
                        let answer = Tree::new("story-folders", &nodes, &mut stories.folder, &mut stories.folders_open)
                            .open_on_choose(true)
                            .drops(Some(&takes), None)
                            .show(ui);
                        if let Some((data, into, _)) = answer.dropped {
                            let folder = into
                                .and_then(|id| sokkel_egui::tree_node(&nodes, &id).map(|n| n.label.clone()))
                                .unwrap_or_else(|| "the project".into());
                            moved = Some(format!("Moved {} to {folder}", data.label));
                        }
                    });
                },
                |ui| {
                    egui_pad(ui, 8.0, |ui| {
                        let kind = &mut stories.kind;
                        let size = &mut stories.tile_size;
                        let answer = AssetGrid::new("story-project-assets", &shown, "Harbor", &mut stories.project)
                            .tile_size(*size as f32)
                            .switchable(true)
                            .draggable(true)
                            .toolbar(|ui| {
                                ui.add(
                                    Segmented::new(kind, ["All", "Materials", "Audio", "Scripts", "Prefabs", "Skies"])
                                        .icons([
                                            None,
                                            Some(Icon::Blend),
                                            Some(Icon::FileMusic),
                                            Some(Icon::FileTerminal),
                                            Some(Icon::Package),
                                            Some(Icon::CloudSun),
                                        ])
                                        .icon_only(true),
                                );
                                ui.add(
                                    SliderField::new("Tile size", size, 128.0)
                                        .min(64.0)
                                        .step(8.0)
                                        .unit("px")
                                        .inline(true),
                                );
                            })
                            .show(ui);
                        if let Some(id) = answer.opened {
                            stories.opened = shown
                                .iter()
                                .find(|item| item.id == id)
                                .map(|item| format!("Opened {}", item.name));
                        }
                    });
                },
            );
    });
    if moved.is_some() {
        stories.opened = moved;
    }
}

/// A frame of `inset` around what `add` draws.
fn egui_pad(ui: &mut Ui, inset: f32, add: impl FnOnce(&mut Ui)) {
    eframe::egui::Frame::NONE.inner_margin(inset).show(ui, |ui| add(ui));
}

/// A scene's hierarchy choosing as an editor does: a press chooses a row alone, Cmd (Ctrl) adds
/// one, Shift the run; a double-click or F2 renames a row in place, and each row's hide and lock
/// toggles show on hover and stay while set. Beside it, the same choice with checkboxes.
pub fn hierarchy(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.assets;
    ui.set_max_width(780.0);
    let hidden = stories.hidden.clone();
    let locked = stories.locked.clone();
    let is_hidden = move |node: &TreeNode| hidden.contains(&node.id);
    let is_locked = move |node: &TreeNode| locked.contains(&node.id);
    let toggles = [
        TreeRowToggle {
            id: "hidden",
            icon: Icon::EyeOff,
            icon_off: Some(Icon::Eye),
            label: "Hide",
            value: &is_hidden,
        },
        TreeRowToggle {
            id: "locked",
            icon: Icon::Lock,
            icon_off: Some(Icon::LockOpen),
            label: "Lock",
            value: &is_locked,
        },
    ];
    // a name another object has is refused
    let scene = stories.scene.clone();
    let taken = move |id: &str, name: &str| {
        let mut all = Vec::new();
        let mut stack: Vec<&TreeNode> = scene.iter().collect();
        while let Some(node) = stack.pop() {
            all.push(node);
            stack.extend(node.children.iter());
        }
        all.iter()
            .any(|node| node.id != id && node.label == name)
            .then(|| format!("{name} is already in the scene"))
    };
    let count = stories.chosen.len();
    let mut renamed = None;
    let mut toggled = None;
    Columns::new(2).min(320.0).show(ui, 2, |ui, column, _| {
        if column == 0 {
            Section::new("Hierarchy")
                .meta(format!("{count} selected"))
                .flush(true)
                .show(ui, |ui| {
                    egui_pad(ui, 4.0, |ui| {
                        let answer = Tree::multiple(
                            "story-hierarchy",
                            &stories.scene,
                            &mut stories.chosen,
                            &mut stories.hierarchy_open,
                        )
                        .behavior(TreeSelectionBehavior::Replace)
                        .rename(&taken)
                        .row_toggles(&toggles)
                        .show(ui);
                        renamed = answer.renamed;
                        toggled = answer.toggled;
                    });
                });
        } else {
            Section::new("Choose several with checkboxes")
                .meta(format!("{count}"))
                .flush(true)
                .show(ui, |ui| {
                    egui_pad(ui, 4.0, |ui| {
                        Tree::multiple(
                            "story-hierarchy-boxes",
                            &stories.scene,
                            &mut stories.chosen,
                            &mut stories.boxes_open,
                        )
                        .show(ui);
                    });
                });
        }
    });
    if let Some((id, name)) = renamed {
        stories.scene = rename_tree_node(&stories.scene, &id, &name);
    }
    if let Some((id, toggle, on)) = toggled {
        let set = if toggle == "hidden" {
            &mut stories.hidden
        } else {
            &mut stories.locked
        };
        if on {
            set.insert(id);
        } else {
            set.remove(&id);
        }
    }
}
