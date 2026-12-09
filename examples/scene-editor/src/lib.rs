//! sokkel-ui's scene-editor example in egui, one to one: Tidevann's 3D scene editor on a simulated
//! backend. The scene's objects made from prefabs (`model`), the scene and scripts it starts from
//! (`seed`), what the backend keeps (`collections`), scene and script edits in one undo history
//! (`history`), the scene played (`play`) by its Lua scripts (`lua`, the web's own small
//! interpreter), what the console is told (`console`), and the simulated assistant (`assistant`).
//! The editor's state (`editor`), its panes (`panels`, `inspector`), the script editor's Lua
//! (`lua_language`), the frame (`app`) and the settings (`settings`) draw it.
//!
//! `tests/web.rs` holds the data against the web's own modules, run under bun.

pub mod app;
pub mod assistant;
pub mod collections;
pub mod console;
pub mod editor;
pub mod history;
pub mod inspector;
pub use tidevann_shared::js;
pub mod lua;
pub mod lua_language;
pub mod model;
pub mod panels;
pub mod play;
pub mod seed;
pub mod settings;

pub use app::SceneApp;
