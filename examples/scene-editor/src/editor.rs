//! The editor's state and what it does, as the web's `Editor.tsx` keeps and does it: the scene's
//! history, the selection, the tool and snapping, the documents open, the console's lines, the
//! chat's turns and the scene at play. The panes (`panels`) draw it and say what was asked; the
//! frame (`app`) draws them.

use std::collections::HashSet;

use sokkel_egui::{AssetGridState, LogLevel, LogLine, Toast};
use sokkel_egui_dock::{DockLayoutInput, DockPaneInput};
use sokkel_egui_scene::{SceneTool, SceneTransform};

use crate::assistant::{Answer, answer_all};
use crate::collections::Backend;
use crate::console::{line, stamp};
use crate::history::{SceneHistory, Sources, patch_thing};
use crate::model::{Ids, PrefabId, Thing, copy_of, round_vector, thing_of};
use crate::play::{PlayState, Player};

/// How long the scene waits after the last change before it is saved, in milliseconds.
pub const SAVE_AFTER: i64 = 600;

/// The source a new script starts with.
pub const NEW_SCRIPT: &str = r#"-- Runs on every object that has this script while the scene plays.
local speed = 30 -- degrees a second

function update(dt)
  self.rotation.y = self.rotation.y + speed * dt
end
"#;

/// The panes the editor starts with: the hierarchy and the chat on the left, the inspector on the
/// right, the project and the console under it all.
pub fn layout() -> DockLayoutInput {
    DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "chat"]).active("hierarchy")),
        right: Some(DockPaneInput::with(["inspector"]).size(340.0)),
        bottom: Some(DockPaneInput::with(["project", "console"]).active("console")),
        ..Default::default()
    }
}

/// One turn of the chat.
#[derive(Clone, Debug, PartialEq)]
pub enum Turn {
    Person { id: String, text: String },
    Assistant { id: String, text: String, time: String },
}

/// The editor of one scene.
pub struct Editor {
    pub scene: String,
    pub history: SceneHistory,
    pub ids: Ids,
    pub selected: Option<String>,
    pub tool: SceneTool,
    pub snap: bool,
    /// The scripts open as documents, in the order opened.
    pub open: Vec<String>,
    /// The document shown: `scene`, a script's id, or none.
    pub active: Option<String>,
    pub scene_open: bool,
    pub lines: Vec<LogLine>,
    pub turns: Vec<Turn>,
    pub player: Player,
    /// The objects last kept on the backend, and when the next save is due.
    saved: Vec<Thing>,
    save_at: Option<i64>,
    /// The panes' own state between frames.
    pub tree_open: HashSet<String>,
    pub assets: AssetGridState,
    pub log_query: String,
    pub log_levels: Vec<LogLevel>,
    pub log_collapse: bool,
    pub draft: String,
    /// The object the person took out of the chat's context; choosing another puts it back.
    pub dropped: Option<String>,
    /// Asks the canvas to frame the selection on the next frame.
    pub frame_asked: bool,
    /// Toasts to show, as the web's `toast.add`.
    pub toasts: Vec<Toast>,
}

impl Editor {
    pub fn new(backend: &Backend, now: i64) -> Option<Self> {
        let scene = backend.scene()?;
        Some(Self {
            scene: scene.id.clone(),
            history: SceneHistory::new(scene.things.clone()),
            ids: Ids::new(now),
            selected: Some("lighthouse".into()),
            tool: SceneTool::Move,
            snap: false,
            open: Vec::new(),
            active: Some("scene".into()),
            scene_open: true,
            lines: vec![line(
                LogLevel::Info,
                "scene",
                format!("Loaded {} with {} objects", scene.name, scene.things.len()),
                now,
            )],
            turns: Vec::new(),
            player: Player::default(),
            saved: scene.things.clone(),
            save_at: None,
            tree_open: HashSet::from(["scene".to_owned()]),
            assets: AssetGridState::default(),
            log_query: String::new(),
            log_levels: vec![LogLevel::Info, LogLevel::Warning, LogLevel::Error],
            log_collapse: true,
            draft: String::new(),
            dropped: None,
            frame_asked: false,
            toasts: Vec::new(),
        })
    }

    pub fn things(&self) -> &[Thing] {
        self.history.things()
    }

    /// The objects as shown: as play has moved them, or as edited.
    pub fn shown(&self) -> &[Thing] {
        self.player.posed.as_deref().unwrap_or(self.history.things())
    }

    pub fn playing(&self) -> bool {
        self.player.playing()
    }

    /// Lines for the console, the newest 2000 kept.
    pub fn log(&mut self, more: Vec<LogLine>) {
        self.lines.extend(more);
        if self.lines.len() > 2000 {
            let over = self.lines.len() - 2000;
            self.lines.drain(..over);
        }
    }

    /// Each frame: the save a moment after the last change, and a selection whose object went is
    /// dropped.
    pub fn tick(&mut self, backend: &mut Backend, now: i64) {
        if self.history.things() != self.saved.as_slice() {
            match self.save_at {
                None => self.save_at = Some(now + SAVE_AFTER),
                Some(at) if now >= at => {
                    let things = self.history.things().to_vec();
                    backend.update_scene(&self.scene, |scene| scene.things = things.clone());
                    self.saved = things;
                    self.save_at = None;
                }
                Some(_) => {}
            }
        }
        if let Some(id) = &self.selected
            && !self.things().iter().any(|thing| &thing.id == id)
        {
            self.selected = None;
        }
    }

    /// Whether a save waits on the clock.
    pub fn waiting(&self) -> bool {
        self.save_at.is_some()
    }

    /// The scripts a step changed, kept where the scripts are.
    fn keep_sources(backend: &mut Backend, changed: Sources) {
        for (id, source) in changed {
            backend.update_script(&id, &source);
        }
    }

    /// Makes a change, restarting the save's wait.
    fn apply(&mut self, backend: &mut Backend, next: Option<Vec<Thing>>, merge: Option<&str>, now: i64) {
        let changed = self.history.apply(next, merge, now);
        Self::keep_sources(backend, changed);
        self.save_at = None;
    }

    pub fn patch(
        &mut self,
        backend: &mut Backend,
        id: &str,
        change: impl Fn(&mut Thing),
        merge: Option<&str>,
        now: i64,
    ) {
        if self.playing() {
            return;
        }
        let next = patch_thing(self.things(), id, change);
        self.apply(backend, Some(next), merge, now);
    }

    pub fn add(&mut self, backend: &mut Backend, prefab: PrefabId, now: i64) {
        if self.playing() {
            return;
        }
        self.ids.now = now;
        let made = thing_of(prefab, self.history.things(), [0.0; 3], &mut self.ids);
        let mut next = self.things().to_vec();
        next.push(made.clone());
        self.apply(backend, Some(next), None, now);
        self.selected = Some(made.id.clone());
        self.open_scene();
        self.log(vec![line(
            LogLevel::Info,
            "editor",
            format!("Added {}", made.name),
            now,
        )]);
    }

    pub fn duplicate(&mut self, backend: &mut Backend, id: &str, now: i64) {
        let Some(thing) = self.things().iter().find(|one| one.id == id).cloned() else {
            return;
        };
        if self.playing() {
            return;
        }
        self.ids.now = now;
        let copy = copy_of(&thing, self.history.things(), &mut self.ids);
        let mut next = self.things().to_vec();
        next.push(copy.clone());
        self.apply(backend, Some(next), None, now);
        self.selected = Some(copy.id);
    }

    pub fn remove(&mut self, backend: &mut Backend, id: &str, now: i64) {
        let Some(thing) = self.things().iter().find(|one| one.id == id).cloned() else {
            return;
        };
        if self.playing() {
            return;
        }
        let next = self.things().iter().filter(|one| one.id != id).cloned().collect();
        self.apply(backend, Some(next), None, now);
        self.toasts
            .push(Toast::new(format!("Deleted {}", thing.name)).description("Undo brings it back."));
    }

    /// Shows or hides every object, from the scene's eye in the hierarchy.
    pub fn show_all(&mut self, backend: &mut Backend, visible: bool, now: i64) {
        if self.playing() {
            return;
        }
        let next = self
            .things()
            .iter()
            .map(|thing| Thing {
                visible,
                ..thing.clone()
            })
            .collect();
        self.apply(backend, Some(next), None, now);
    }

    pub fn frame_on(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
        self.frame_asked = true;
    }

    pub fn open_scene(&mut self) {
        self.scene_open = true;
        self.active = Some("scene".into());
    }

    // Play and step show the scene, so what they move is seen.
    pub fn play(&mut self, backend: &Backend, now: i64) {
        self.open_scene();
        let lines = self.player.play(self.history.things(), &backend.scripts, now);
        self.log(lines);
    }

    pub fn pause(&mut self) {
        self.player.pause();
    }

    pub fn play_or_pause(&mut self, backend: &Backend, now: i64) {
        if self.player.state == PlayState::Playing {
            self.pause();
        } else {
            self.play(backend, now);
        }
    }

    pub fn step(&mut self, backend: &Backend, now: i64) {
        self.open_scene();
        let lines = self
            .player
            .step(self.history.things(), &backend.scripts, backend.prefs.time_scale, now);
        self.log(lines);
    }

    pub fn stop(&mut self, now: i64) {
        let lines = self.player.stop(now);
        self.log(lines);
    }

    /// What the canvas calls each frame while playing.
    pub fn frame(&mut self, seconds: f64, time_scale: f64, now: i64) {
        let lines = self.player.frame(seconds, time_scale, now);
        self.log(lines);
    }

    pub fn open_script(&mut self, id: &str) {
        if !self.open.iter().any(|one| one == id) {
            self.open.push(id.to_owned());
        }
        self.active = Some(id.to_owned());
    }

    /// A new script, `script_<n>.lua` after the names taken, opened.
    pub fn new_script(&mut self, backend: &mut Backend) {
        let taken = |name: &str| backend.scripts.iter().any(|script| script.name == name);
        let mut n = 1;
        while taken(&format!("script_{n}.lua")) {
            n += 1;
        }
        let name = format!("script_{n}.lua");
        backend.create_script(&name, NEW_SCRIPT);
        self.open_script(&name);
    }

    /// A script's new source, as one step of undo; typing in it is one step until it pauses.
    pub fn save_script(&mut self, backend: &mut Backend, id: &str, source: &str, merge: Option<&str>, now: i64) {
        let Some(script) = backend.script(id).cloned() else {
            return;
        };
        let changed = self.history.apply_source(id, &script.source, source, merge, now);
        Self::keep_sources(backend, changed);
    }

    /// A handle moved an object: its frames and its end one step of undo.
    pub fn transform(&mut self, backend: &mut Backend, id: &str, next: &SceneTransform, now: i64) {
        let v = |a: [f32; 3]| round_vector([f64::from(a[0]), f64::from(a[1]), f64::from(a[2])]);
        let (position, rotation, scale) = (v(next.position), v(next.rotation), v(next.scale));
        let merge = format!("drag:{id}");
        self.patch(
            backend,
            id,
            |thing| {
                thing.position = position;
                thing.rotation = rotation;
                thing.scale = scale;
            },
            Some(&merge),
            now,
        );
    }

    pub fn undo(&mut self, backend: &mut Backend) {
        let changed = self.history.undo();
        Self::keep_sources(backend, changed);
        self.save_at = None;
    }

    pub fn redo(&mut self, backend: &mut Backend) {
        let changed = self.history.redo();
        Self::keep_sources(backend, changed);
        self.save_at = None;
    }

    /// The chat's request: answered about the selection when it stands in the context.
    pub fn ask(&mut self, backend: &mut Backend, text: &str, with_context: bool, now: i64) {
        self.ids.now = now;
        let about = if with_context {
            self.things()
                .iter()
                .find(|thing| Some(&thing.id) == self.selected.as_ref())
                .cloned()
        } else {
            None
        };
        let reply = if self.playing() {
            Answer {
                text: "The scene is playing. Stop it first, so the change stays.".into(),
                ..Answer::default()
            }
        } else {
            let things = self.things().to_vec();
            answer_all(text, about.as_ref(), &things, &backend.scripts, &mut self.ids)
        };
        if let Some(things) = reply.things {
            self.apply(backend, Some(things), None, now);
        }
        if let Some(script) = &reply.script {
            self.save_script(backend, &script.id, &script.source, None, now);
        }
        if let Some(select) = reply.select {
            self.selected = select;
        }
        let ask = self.ids.next("ask");
        let answer = self.ids.next("reply");
        self.turns.push(Turn::Person {
            id: ask,
            text: text.to_owned(),
        });
        self.turns.push(Turn::Assistant {
            id: answer,
            text: reply.text,
            time: stamp(now)[..5].to_owned(),
        });
    }

    /// The documents open: the scene while it is, then each script open that is still there.
    pub fn documents(&self, backend: &Backend) -> Vec<(String, String, bool)> {
        let mut out = Vec::new();
        if self.scene_open
            && let Some(scene) = backend.scene()
        {
            out.push(("scene".to_owned(), scene.name.clone(), true));
        }
        for id in &self.open {
            if let Some(script) = backend.script(id) {
                out.push((id.clone(), script.name.clone(), false));
            }
        }
        out
    }

    /// Closes a document; the scene stops playing as it closes.
    pub fn close(&mut self, backend: &Backend, id: &str, now: i64) {
        let rest: Vec<String> = self
            .documents(backend)
            .into_iter()
            .map(|(one, _, _)| one)
            .filter(|one| one != id)
            .collect();
        if id == "scene" {
            self.stop(now);
            self.scene_open = false;
        } else {
            self.open.retain(|one| one != id);
        }
        if self.active.as_deref() == Some(id) {
            self.active = rest.last().cloned();
        }
    }

    /// The script shown, when a script's tab is.
    pub fn shown_script(&self) -> Option<&str> {
        match self.active.as_deref() {
            None | Some("scene") => None,
            Some(id) => Some(id),
        }
    }
}
