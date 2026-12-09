//! What the fake server keeps, as the web's `collections.ts`: the scene, the project's scripts and
//! the person's settings. Each is a collection of the shared store: a new row first, a changed one
//! in its place. Every call is answered at once here.

use crate::model::{Prefs, Scene, Script};
use crate::seed::{seed_scenes, seed_scripts};

#[derive(Clone, Debug, PartialEq)]
pub struct Backend {
    pub scenes: Vec<Scene>,
    pub scripts: Vec<Script>,
    pub prefs: Prefs,
}

impl Default for Backend {
    fn default() -> Self {
        Self::seeded()
    }
}

impl Backend {
    /// The rows as the demo starts them, and as Reset puts them back.
    pub fn seeded() -> Self {
        Self {
            scenes: seed_scenes(),
            scripts: seed_scripts(),
            prefs: Prefs::default(),
        }
    }

    pub fn scene(&self) -> Option<&Scene> {
        self.scenes.first()
    }

    pub fn script(&self, id: &str) -> Option<&Script> {
        self.scripts.iter().find(|script| script.id == id)
    }

    pub fn update_scene(&mut self, id: &str, change: impl FnOnce(&mut Scene)) {
        if let Some(scene) = self.scenes.iter_mut().find(|scene| scene.id == id) {
            change(scene);
        }
    }

    /// Keeps a script's new source.
    pub fn update_script(&mut self, id: &str, source: &str) {
        if let Some(script) = self.scripts.iter_mut().find(|script| script.id == id) {
            script.source = source.to_owned();
        }
    }

    /// A new script, kept first under its name as its id, as `scripts.create(fields, name)`.
    pub fn create_script(&mut self, name: &str, source: &str) {
        self.scripts.insert(
            0,
            Script {
                id: name.to_owned(),
                name: name.to_owned(),
                source: source.to_owned(),
            },
        );
    }
}
