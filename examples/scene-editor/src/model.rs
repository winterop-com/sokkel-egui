//! The scene as the editor keeps it, as the web's `model.ts`: objects made from prefabs, each placed,
//! tinted and maybe scripted.

use serde::{Deserialize, Serialize};
use sokkel_egui_scene::{SceneObject, SceneShape, SceneTransform, ShapeKind};

use crate::js::{base36, round as js_round};

/// The kinds of object the project's prefabs make, in the order the web lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrefabId {
    Lighthouse,
    Pier,
    Buoy,
    Trawler,
    Skiff,
    Rock,
}

impl PrefabId {
    /// Every prefab, as `Object.keys(PREFABS)` lists them.
    pub const ALL: [PrefabId; 6] = [
        Self::Lighthouse,
        Self::Pier,
        Self::Buoy,
        Self::Trawler,
        Self::Skiff,
        Self::Rock,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Lighthouse => "lighthouse",
            Self::Pier => "pier",
            Self::Buoy => "buoy",
            Self::Trawler => "trawler",
            Self::Skiff => "skiff",
            Self::Rock => "rock",
        }
    }

    pub fn of(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.id() == id)
    }

    /// The prefab's name and the tint a new one has.
    pub fn prefab(self) -> Prefab {
        let (name, color) = match self {
            Self::Lighthouse => ("Lighthouse", "#b22222"),
            Self::Pier => ("Pier", "#cd853f"),
            Self::Buoy => ("Buoy", "#b22222"),
            Self::Trawler => ("Trawler", "#4682b4"),
            Self::Skiff => ("Skiff", "#2e8b57"),
            Self::Rock => ("Rock", "#696969"),
        };
        Prefab { id: self, name, color }
    }
}

pub type Vector3 = [f64; 3];

/// One object of the scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub prefab: PrefabId,
    pub position: Vector3,
    pub rotation: Vector3,
    pub scale: Vector3,
    /// The tint of its body, as `#rrggbb`.
    pub color: String,
    /// Drawn in the viewport.
    pub visible: bool,
    /// The id of the script that plays it, if one does.
    pub script: Option<String>,
}

/// The scene document the backend keeps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub things: Vec<Thing>,
}

/// A Lua script of the project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Script {
    pub id: String,
    pub name: String,
    pub source: String,
}

/// The person's settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prefs {
    pub id: String,
    pub grid: bool,
    pub snap_move: f64,
    pub snap_rotate: f64,
    pub snap_scale: f64,
    /// How fast time runs while the scene plays.
    pub time_scale: f64,
}

impl Default for Prefs {
    /// `DEFAULT_PREFS`, kept under the id `prefs`.
    fn default() -> Self {
        Self {
            id: "prefs".into(),
            grid: true,
            snap_move: 0.5,
            snap_rotate: 15.0,
            snap_scale: 0.1,
            time_scale: 1.0,
        }
    }
}

/// A prefab: its name, the tint a new one has, and the shapes it is drawn as.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefab {
    pub id: PrefabId,
    pub name: &'static str,
    pub color: &'static str,
}

/// One shape of a prefab, as the web's `SceneShape`, its numbers as the web gives them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shape {
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh: Option<Mesh>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Vector3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<Vector3>,
    pub scale: Vector3,
    pub color: String,
}

/// A mesh given as triangles.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Mesh {
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
}

fn shape(kind: &'static str, position: Vector3, scale: Vector3, color: &str) -> Shape {
    Shape {
        kind,
        mesh: None,
        position: Some(position),
        rotation: None,
        scale,
        color: color.to_owned(),
    }
}

fn turned(mut shape: Shape, rotation: Vector3) -> Shape {
    shape.rotation = Some(rotation);
    shape
}

/// A low pyramid of rock, given as triangles.
fn rock_mesh() -> Mesh {
    Mesh {
        positions: vec![
            -1.0, 0.0, -0.8, 1.0, 0.0, -0.9, 1.1, 0.0, 0.8, -0.9, 0.0, 1.0, 0.1, 0.9, 0.0,
        ],
        indices: vec![0, 1, 2, 0, 2, 3, 0, 4, 1, 1, 4, 2, 2, 4, 3, 3, 4, 0],
    }
}

impl Prefab {
    /// The shapes it is drawn as, its body in `color`.
    pub fn shapes(&self, color: &str) -> Vec<Shape> {
        match self.id {
            PrefabId::Lighthouse => vec![
                shape("sphere", [0.0, -0.1, 0.0], [4.6, 1.2, 4.0], "#708090"),
                shape("cylinder", [0.0, 2.4, 0.0], [1.3, 4.2, 1.3], "#fffff0"),
                shape("cylinder", [0.0, 1.4, 0.0], [1.5, 0.7, 1.5], color),
                shape("cylinder", [0.0, 3.2, 0.0], [1.4, 0.6, 1.4], color),
                shape("cylinder", [0.0, 4.55, 0.0], [1.56, 0.15, 1.56], "#2f4f4f"),
                shape("cylinder", [0.0, 5.0, 0.0], [0.9, 0.7, 0.9], "#ffd700"),
                shape("box", [0.0, 5.0, 0.0], [6.0, 0.12, 0.12], "#ffd700"),
                shape("cone", [0.0, 5.7, 0.0], [1.24, 0.7, 1.24], "#2f4f4f"),
            ],
            PrefabId::Pier => {
                let mut shapes = vec![shape("box", [0.0, 0.8, 0.0], [1.6, 0.25, 9.0], color)];
                for z in [-4.0, -2.0, 0.0, 2.0, 4.0] {
                    for x in [-0.65, 0.65] {
                        shapes.push(shape("cylinder", [x, 0.2, z], [0.18, 1.2, 0.18], "#8b4513"));
                    }
                }
                for z in [-3.0, 0.0, 3.0] {
                    shapes.push(shape("cylinder", [0.6, 1.1, z], [0.26, 0.35, 0.26], "#2f4f4f"));
                }
                shapes
            }
            PrefabId::Buoy => vec![
                shape("cylinder", [0.0, 0.15, 0.0], [1.0, 0.3, 1.0], "#f5f5f5"),
                shape("cone", [0.0, 0.8, 0.0], [0.64, 1.0, 0.64], color),
                turned(
                    shape("torus", [0.0, 0.3, 0.0], [1.3, 1.3, 1.3], "#2f4f4f"),
                    [90.0, 0.0, 0.0],
                ),
            ],
            PrefabId::Trawler => vec![
                shape("box", [0.0, 0.35, 0.0], [4.2, 0.9, 1.6], color),
                shape("box", [0.0, 0.85, 0.0], [4.3, 0.15, 1.7], "#f5f5f5"),
                shape("box", [0.5, 1.35, 0.0], [1.3, 0.9, 1.2], "#d3d3d3"),
                shape("cylinder", [-1.2, 2.0, 0.0], [0.1, 2.4, 0.1], "#2f4f4f"),
            ],
            PrefabId::Skiff => vec![
                shape("box", [0.0, 0.25, 0.0], [2.2, 0.5, 0.9], color),
                turned(
                    shape("cone", [1.3, 0.25, 0.0], [0.9, 0.5, 0.9], color),
                    [0.0, 0.0, -90.0],
                ),
                shape("box", [-0.3, 0.55, 0.0], [0.25, 0.1, 0.85], "#deb887"),
            ],
            PrefabId::Rock => vec![Shape {
                kind: "mesh",
                mesh: Some(rock_mesh()),
                position: None,
                rotation: None,
                scale: [1.4, 1.0, 1.2],
                color: color.to_owned(),
            }],
        }
    }
}

fn v32(vector: Vector3) -> [f32; 3] {
    [vector[0] as f32, vector[1] as f32, vector[2] as f32]
}

impl Shape {
    /// The shape as the scene add-on draws it.
    pub fn to_scene(&self) -> SceneShape {
        let mut out = match &self.mesh {
            Some(mesh) => SceneShape::mesh(
                mesh.positions.iter().map(|&n| n as f32).collect::<Vec<f32>>(),
                Some(mesh.indices.clone()),
            ),
            None => SceneShape::new(ShapeKind::from_name(self.kind)),
        };
        if let Some(position) = self.position {
            out = out.position(v32(position));
        }
        if let Some(rotation) = self.rotation {
            out = out.rotation(v32(rotation));
        }
        out.scale(v32(self.scale)).color(self.color.clone())
    }
}

/// The objects as the canvas draws them: the visible ones, each a group of its prefab's shapes.
pub fn scene_objects(things: &[Thing]) -> Vec<SceneObject> {
    things
        .iter()
        .filter(|thing| thing.visible)
        .map(|thing| {
            let shapes = thing.prefab.prefab().shapes(&thing.color);
            SceneObject::new(
                &thing.id,
                &thing.name,
                SceneShape::group(shapes.iter().map(Shape::to_scene)),
            )
            .with_transform(transform_of(thing))
        })
        .collect()
}

/// Where an object stands, as the canvas reads it.
pub fn transform_of(thing: &Thing) -> SceneTransform {
    SceneTransform {
        position: v32(thing.position),
        rotation: v32(thing.rotation),
        scale: v32(thing.scale),
    }
}

/// A name not taken yet in the scene: the name itself, or with the next free number after it.
pub fn free_name(name: &str, things: &[Thing]) -> String {
    let taken = |candidate: &str| things.iter().any(|thing| thing.name == candidate);
    if !taken(name) {
        return name.to_owned();
    }
    (2..)
        .map(|n| format!("{name} {n}"))
        .find(|candidate| !taken(candidate))
        .expect("a free name")
}

/// What makes new ids, as the web's `newId`: the prefix, the clock in base 36 and a count over the
/// visit.
#[derive(Clone, Debug)]
pub struct Ids {
    /// The clock, in milliseconds since 1970.
    pub now: i64,
    made: u64,
}

impl Ids {
    pub fn new(now: i64) -> Self {
        Self { now, made: 0 }
    }

    /// A new object's id.
    pub fn next(&mut self, prefix: &str) -> String {
        self.made += 1;
        format!("{prefix}-{}-{}", base36(self.now), self.made)
    }
}

/// A new object made from a prefab, standing at `at`.
pub fn thing_of(prefab: PrefabId, things: &[Thing], at: Vector3, ids: &mut Ids) -> Thing {
    let one = prefab.prefab();
    Thing {
        id: ids.next(prefab.id()),
        name: free_name(one.name, things),
        prefab,
        position: at,
        rotation: [0.0; 3],
        scale: [1.0; 3],
        color: one.color.to_owned(),
        visible: true,
        script: None,
    }
}

/// Rounds a number for show and for keeping, to three places.
pub fn round(value: f64) -> f64 {
    js_round(value * 1000.0) / 1000.0
}

pub fn round_vector(vector: Vector3) -> Vector3 {
    [round(vector[0]), round(vector[1]), round(vector[2])]
}

/// The name without a trailing ` <digits>`, as `name.replace(/ \d+$/, '')`.
fn stem(name: &str) -> &str {
    let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 {
        return name;
    }
    let before = &name[..name.len() - digits];
    before.strip_suffix(' ').unwrap_or(name)
}

/// A copy of an object a step to the side, named with the next free number after its name.
pub fn copy_of(thing: &Thing, things: &[Thing], ids: &mut Ids) -> Thing {
    let stem = stem(&thing.name);
    let taken = |candidate: &str| things.iter().any(|one| one.name == candidate);
    let mut n = 2;
    while taken(&format!("{stem} {n}")) {
        n += 1;
    }
    Thing {
        id: ids.next(thing.prefab.id()),
        name: format!("{stem} {n}"),
        position: round_vector([thing.position[0] + 1.5, thing.position[1], thing.position[2] + 1.5]),
        ..thing.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stem_drops_only_a_spaced_number() {
        assert_eq!(stem("Buoy red 2"), "Buoy red");
        assert_eq!(stem("Buoy"), "Buoy");
        assert_eq!(stem("Buoy2"), "Buoy2");
        assert_eq!(stem("12"), "12");
        assert_eq!(stem(" 12"), "");
    }
}
