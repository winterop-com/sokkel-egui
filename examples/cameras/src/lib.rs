//! sokkel-ui's cameras example in egui, its data layer one to one: Tidevann's camera watch on a
//! simulated backend. The cameras and what moves through their scenes (`sim::world`), what the
//! zones see (`sim::zones`), what the watch keeps on the backend and the alerts the zones raise
//! (`data`), how times are written (`format`) and what is kept between visits (`settings`).
//!
//! `tests/web.rs` holds each against the web's own modules, run under bun.
//!
//! The UI over it is being ported in stages: the frame (`app`), the wall (`wall`) and each camera's
//! page with its panel (`camera`) and its review (`review`), the sightings (`sightings`), the alerts (`alerts`) and the zones (`zones`) so far, each
//! camera's picture painted from its scene (`sim::picture`).

pub mod alerts;
pub mod app;
pub mod camera;
pub mod data;
pub mod facts;
pub mod format;
pub mod palette;
pub mod preferences;
pub mod review;
pub mod settings;
pub mod sightings;
pub mod sim;
pub mod wall;
pub mod zones;

pub use app::CamerasApp;
