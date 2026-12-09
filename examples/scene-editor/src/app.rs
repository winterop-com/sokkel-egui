//! The scene editor's frame, as the web's `Home.tsx` and `Editor.tsx` lay it out: no rail; the top
//! bar with the trail, play, step and stop in its middle, and undo, redo and settings; the dock of
//! panes around the documents; the status line; and the settings, the palette and the toasts over
//! them.

use eframe::egui::{self, Key, Modifiers, Ui};
use sokkel_egui::{
    Appearance, AppearanceCommandWords, Button, ButtonSize, ButtonVariant, CommandGroup, CommandPalette, DocumentTab,
    DocumentTabs, Empty, Icon, IconButton, MenuItem, Shell, ShellPart, StatusLine, Toaster, TopBar,
    appearance_commands, install, palette_shortcut, run_appearance_command,
};
use sokkel_egui_dock::{DockBottomSpan, DockLayout, DockPanel, DockViewer};

use crate::collections::Backend;
use crate::editor::{Editor, layout};
use crate::play::PlayState;
use crate::settings::CARRIED;
use crate::{inspector, panels};

/// 2026-11-18 09:00 UTC: the moment the app's screenshots are taken at, as the web's are shot.
pub const DEMO_START: i64 = 1_794_992_400_000;

/// The Tidevann mark the top bar heads with.
pub const TIDEVANN_MARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="64" height="64" fill="currentColor"><path d="M12 4c-1 1.8-3 3.5-3 5a3 3 0 0 0 6 0c0-1.5-2-3.2-3-5Z"/><path d="M5 13c2-2 4 2 7 0s5-2 7 0v1a7 7 0 0 1-14 0Z"/></svg>"#;

pub struct SceneApp {
    pub appearance: Appearance,
    pub backend: Backend,
    pub editor: Option<Editor>,
    /// The settings over the editor, and the section they show.
    pub settings: Option<String>,
    /// The palette while it is open: what is typed and the row lit.
    pub palette: Option<(String, usize)>,
    /// The question before the demo's data goes back is open.
    pub resetting: bool,
    started: i64,
    started_at: Option<f64>,
    elapsed: i64,
    held: bool,
    plugged: bool,
    pub desktop: bool,
}

impl SceneApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let now = crate::js::now_ms();
        let appearance = cc
            .storage
            .and_then(|s| eframe::get_value(s, "appearance"))
            .unwrap_or_default();
        let mut app = Self::at(now, appearance);
        app.held = false;
        app.desktop = true;
        app
    }

    /// The app at a moment, its clock held there, as the tests and the screenshots take it.
    pub fn at(now: i64, appearance: Appearance) -> Self {
        let backend = Backend::seeded();
        let editor = Editor::new(&backend, now);
        Self {
            appearance,
            backend,
            editor,
            settings: None,
            palette: None,
            resetting: false,
            started: now,
            started_at: None,
            elapsed: 0,
            held: true,
            plugged: false,
            desktop: false,
        }
    }

    pub fn now(&self) -> i64 {
        self.started + self.elapsed
    }

    /// Moves a held clock on, as the tests watch an edit saved.
    pub fn wait(&mut self, ms: i64) {
        self.elapsed += ms;
    }

    /// Goes to an address: `settings` (or `settings/<section>`) opens the settings over the
    /// editor; anything else closes them.
    pub fn go(&mut self, path: &str) {
        let path = path.trim_matches('/');
        match path.strip_prefix("settings") {
            Some(rest) => {
                let section = rest.trim_start_matches('/');
                self.settings = Some(if section.is_empty() { "editing" } else { section }.to_owned());
            }
            None => self.settings = None,
        }
    }

    /// The scene, its scripts and the preferences as they started, the editor opened anew.
    pub fn reset_demo(&mut self) {
        let now = self.now();
        self.backend = Backend::seeded();
        self.editor = Editor::new(&self.backend, now);
        self.resetting = false;
        self.settings = None;
    }

    pub fn show(&mut self, ui: &mut Ui) {
        install(ui.ctx(), &self.appearance);
        let ctx = ui.ctx().clone();
        if !self.plugged {
            // the script editor's Lua, installed once: installed again, every editor reads anew
            sokkel_egui::plugins::register_plugins(&ctx, [crate::lua_language::lua_plugin()]);
            self.plugged = true;
        }
        if !self.held {
            let time = ctx.input(|i| i.time);
            let since = *self.started_at.get_or_insert(time);
            self.elapsed = ((time - since) * 1000.0) as i64;
        }
        let now = self.now();
        let Some(ed) = &mut self.editor else {
            return;
        };
        ed.tick(&mut self.backend, now);
        if ed.waiting() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        let scene_name = self.backend.scene().map(|scene| scene.name.clone()).unwrap_or_default();
        let trail = ["harbor", scene_name.as_str()];
        let state = ed.player.state;
        let playing = ed.playing();
        let can_undo = ed.history.can_undo();
        let can_redo = ed.history.can_redo();
        let mut searched = palette_shortcut(&ctx);
        let mut asked = Asked::default();
        let things = ed.things().len();
        let selected_name = ed
            .shown()
            .iter()
            .find(|thing| Some(&thing.id) == ed.selected.as_ref())
            .map(|thing| thing.name.clone());
        let time = ed.player.time;

        let mut shell = Shell::new().rail(false);
        if self.desktop {
            shell = shell.desktop(sokkel_egui::DesktopWindow::native());
        }
        let backend = &mut self.backend;
        shell.show_window(ui, |part, ui| match part {
            ShellPart::Top => {
                let center = |ui: &mut Ui| {
                    let (icon, label) = if state == PlayState::Playing {
                        (Icon::Pause, "Pause")
                    } else {
                        (Icon::Play, "Play")
                    };
                    let play = IconButton::new(icon, label)
                        .pressed(state == PlayState::Playing)
                        .tip(BOTTOM)
                        .shortcut(shortcut_label("P"));
                    asked.play = ui.add(play).clicked();
                    let step = IconButton::new(Icon::StepForward, "Step")
                        .tip(BOTTOM)
                        .reason((state == PlayState::Playing).then_some("Pause first to step a frame"));
                    asked.step = ui.add(step).clicked();
                    let stop = IconButton::new(Icon::Square, "Stop")
                        .tip(BOTTOM)
                        .reason((!playing).then_some("The scene is not playing"));
                    asked.stop = ui.add(stop).clicked();
                };
                let out = TopBar::new(&trail)
                    .mark(TIDEVANN_MARK)
                    .linked(true)
                    .center(center)
                    .search("Search", "⌘K")
                    .show(ui, |ui| {
                        // laid from the end: settings, redo, then undo, 2 apart, as the web's row
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let settings = IconButton::new(Icon::Settings2, "Settings").tip(BOTTOM);
                        asked.settings = ui.add(settings).clicked();
                        let redo = IconButton::new(Icon::Redo2, "Redo")
                            .tip(BOTTOM)
                            .shortcut(format!("Shift {}", shortcut_label("Z")))
                            .reason((!can_redo).then_some("Nothing to redo"));
                        asked.redo = ui.add(redo).clicked();
                        let undo = IconButton::new(Icon::Undo2, "Undo")
                            .tip(BOTTOM)
                            .shortcut(shortcut_label("Z"))
                            .reason((!can_undo).then_some("Nothing to undo"));
                        asked.undo = ui.add(undo).clicked();
                    });
                searched |= out.search;
            }
            ShellPart::Page => {
                let panels = [
                    DockPanel::new("hierarchy", "Hierarchy").icon(Icon::ListTree),
                    DockPanel::new("chat", "Chat").icon(Icon::MessageSquare),
                    DockPanel::new("inspector", "Inspector").icon(Icon::SquareStack),
                    DockPanel::new("project", "Project").icon(Icon::FolderOpen),
                    DockPanel::new("console", "Console").icon(Icon::ScrollText),
                ];
                let mut viewer = Viewer {
                    ed: &mut *ed,
                    backend: &mut *backend,
                    now,
                };
                DockLayout::own("scene-editor", &panels)
                    .default_value(layout())
                    .bottom_span(DockBottomSpan::Full)
                    .show(ui, &mut viewer);
            }
            ShellPart::Foot => {
                let mut line =
                    StatusLine::new("All changes saved").item(if things == 1 { "object" } else { "objects" }, things);
                if let Some(name) = &selected_name {
                    line = line.item("selected", name);
                }
                if playing {
                    let label = if state == PlayState::Paused {
                        "paused at"
                    } else {
                        "playing"
                    };
                    line = line.item(label, format!("{} s", crate::js::to_fixed(time, 2)));
                }
                ui.add(line);
            }
            _ => {}
        });

        let overlay = self.palette.is_some() || self.settings.is_some() || self.resetting;
        if !overlay {
            asked.keys(&ctx);
        }
        self.run(&ctx, asked, now);
        if searched {
            self.palette = Some(Default::default());
        }
        self.search_palette(&ctx, now);
        if let Some(ed) = &mut self.editor {
            for toast in ed.toasts.drain(..) {
                toast.show(&ctx);
            }
            if ed.playing() {
                ctx.request_repaint();
            }
        }
        self.settings_dialog(&ctx);
        Toaster::new().show(&ctx);
    }

    /// Does what the frame's buttons, keys and palette asked.
    fn run(&mut self, ctx: &egui::Context, asked: Asked, now: i64) {
        if asked.settings {
            self.go("settings");
        }
        let Some(ed) = &mut self.editor else {
            return;
        };
        let backend = &mut self.backend;
        if asked.play {
            ed.play_or_pause(backend, now);
        }
        if asked.step && ed.player.state != PlayState::Playing {
            ed.step(backend, now);
        }
        if asked.stop {
            ed.stop(now);
        }
        if asked.undo {
            ed.undo(backend);
        }
        if asked.redo {
            ed.redo(backend);
        }
        if asked.duplicate
            && let Some(id) = ed.selected.clone()
        {
            ed.duplicate(backend, &id, now);
        }
        if asked.delete
            && let Some(id) = ed.selected.clone()
        {
            ed.remove(backend, &id, now);
        }
        ctx.request_repaint();
    }

    /// The palette while it is open: the scene's commands, the look and the demo's data.
    fn search_palette(&mut self, ctx: &egui::Context, now: i64) {
        let Some((mut query, mut highlight)) = self.palette.take() else {
            return;
        };
        let state = self.editor.as_ref().map_or(PlayState::Stopped, |ed| ed.player.state);
        let mut scene = vec![if state == PlayState::Playing {
            MenuItem::action("Pause").icon(Icon::Pause).id("play")
        } else {
            MenuItem::action("Play").icon(Icon::Play).id("play")
        }];
        if state != PlayState::Stopped {
            scene.push(MenuItem::action("Stop").icon(Icon::Square).id("stop"));
        }
        scene.push(MenuItem::action("Undo").icon(Icon::Undo2).id("undo"));
        scene.push(MenuItem::action("Redo").icon(Icon::Redo2).id("redo"));
        scene.push(MenuItem::action("New script").icon(Icon::FileCode).id("new-script"));
        for prefab in crate::model::PrefabId::ALL {
            scene.push(
                MenuItem::action(format!("Add {}", prefab.prefab().name.to_lowercase()))
                    .icon(Icon::Plus)
                    .id(format!("add-{}", prefab.id())),
            );
        }
        scene.push(MenuItem::action("Settings").icon(Icon::Settings2).id("settings"));
        let mut groups = vec![CommandGroup::new("Scene", scene)];
        let themes: Vec<_> = sokkel_egui::themes()
            .filter(|theme| CARRIED.contains(&theme.name.as_str()))
            .collect();
        groups.extend(appearance_commands(
            &self.appearance,
            &themes,
            &AppearanceCommandWords::default(),
        ));
        groups.push(CommandGroup::new(
            "Demo",
            [MenuItem::action("Reset demo data")
                .icon(Icon::RotateCcw)
                .id("demo-reset")],
        ));
        let outcome = CommandPalette::new("palette", &groups, &mut query, &mut highlight).show(ctx);
        let command = outcome
            .run
            .and_then(|(g, i)| groups[g].items[i].command_id().map(str::to_owned));
        if let Some(command) = command.as_deref() {
            let backend = &mut self.backend;
            match (command, self.editor.as_mut()) {
                ("play", Some(ed)) => ed.play_or_pause(backend, now),
                ("stop", Some(ed)) => ed.stop(now),
                ("undo", Some(ed)) => ed.undo(backend),
                ("redo", Some(ed)) => ed.redo(backend),
                ("new-script", Some(ed)) => ed.new_script(backend),
                ("settings", _) => self.go("settings"),
                ("demo-reset", _) => self.resetting = true,
                (other, ed) => match (other.strip_prefix("add-").and_then(crate::model::PrefabId::of), ed) {
                    (Some(prefab), Some(ed)) => ed.add(backend, prefab, now),
                    _ => {
                        run_appearance_command(&mut self.appearance, other);
                    }
                },
            }
        }
        if !outcome.close {
            self.palette = Some((query, highlight));
        }
    }
}

/// The frame's buttons' tooltips open under them, as the web's `side="bottom"`.
const BOTTOM: egui::RectAlign = egui::RectAlign::BOTTOM;

/// A key with the platform's command key, as the web's `shortcutLabel`: `⌘P` on a Mac, `Ctrl P`
/// elsewhere.
pub fn shortcut_label(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{key}")
    } else {
        format!("Ctrl {key}")
    }
}

/// What the frame's buttons and keys asked this frame.
#[derive(Default)]
struct Asked {
    play: bool,
    step: bool,
    stop: bool,
    undo: bool,
    redo: bool,
    settings: bool,
    duplicate: bool,
    delete: bool,
}

impl Asked {
    /// The editor's keys, as the web's `useShortcuts`: quiet while a field is typed in.
    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let command = Modifiers::COMMAND;
        let shift = Modifiers::SHIFT;
        ctx.input_mut(|i| {
            self.redo |= i.consume_key(command | shift, Key::Z);
            self.undo |= i.consume_key(command, Key::Z);
            self.duplicate |= i.consume_key(command, Key::D);
            self.delete |= i.consume_key(Modifiers::NONE, Key::Delete);
            let stop = i.consume_key(command | shift, Key::P);
            self.stop |= stop;
            self.play |= i.consume_key(command, Key::P);
        });
    }
}

/// The dock's documents and panes, drawn from the editor.
struct Viewer<'a> {
    ed: &'a mut Editor,
    backend: &'a mut Backend,
    now: i64,
}

impl DockViewer for Viewer<'_> {
    fn documents(&mut self, ui: &mut Ui) {
        let (ed, backend, now) = (&mut *self.ed, &mut *self.backend, self.now);
        let documents = ed.documents(backend);
        let tabs: Vec<DocumentTab> = documents
            .iter()
            .map(|(id, label, scene)| {
                DocumentTab::new(id, label).icon(if *scene { Icon::Boxes } else { Icon::FileCode })
            })
            .collect();
        let active = ed.active.clone();
        ui.spacing_mut().item_spacing.y = 0.0;
        let out = DocumentTabs::new("documents", &tabs, active.as_deref())
            .closable(true)
            .show(ui, |_| {});
        if let Some(id) = out.chosen {
            ed.active = Some(id);
        }
        if let Some(id) = out.closed {
            ed.close(backend, &id, now);
        }
        if documents.is_empty() || (ed.active.is_none() && !ed.scene_open) {
            let name = backend.scene().map(|scene| scene.name.clone()).unwrap_or_default();
            let mut open = false;
            panels::centered(ui, |ui| {
                Empty::new("Nothing open")
                    .description("Open the scene, or a script from the project.")
                    .show(ui, |ui| {
                        let button = Button::new(format!("Open {name}"))
                            .icon(Icon::Boxes)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm);
                        open = ui.add(button).clicked();
                    });
            });
            if open {
                ed.open_scene();
            }
            return;
        }
        match ed.shown_script().map(str::to_owned) {
            Some(id) => panels::script_editor(ui, ed, backend, &id, now),
            None if ed.scene_open => panels::viewport(ui, ed, backend, now),
            None => {}
        }
    }

    fn panel(&mut self, panel: &str, ui: &mut Ui) {
        let (ed, backend, now) = (&mut *self.ed, &mut *self.backend, self.now);
        match panel {
            "hierarchy" => panels::hierarchy(ui, ed, backend, now),
            "chat" => panels::chat(ui, ed, backend, now),
            "inspector" => inspector::inspector(ui, ed, backend, now),
            "project" => panels::assets(ui, ed, backend, now),
            "console" => panels::console(ui, ed),
            _ => {}
        }
    }
}

impl eframe::App for SceneApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.show(ui));
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "appearance", &self.appearance);
    }
}
