//! sokkel-ui's cameras example in egui, its data layer one to one: Tidevann's camera watch on a
//! simulated backend. The cameras and what moves through their scenes (`sim::world`), what the
//! zones see (`sim::zones`), what the watch keeps on the backend and the alerts the zones raise
//! (`data`), how times are written (`format`) and what is kept between visits (`settings`).
//!
//! `tests/web.rs` holds each against the web's own modules, run under bun.

pub mod data;
pub mod format;
pub mod settings;
pub mod sim;
