//! Portraits of Tidevann's people, as sokkel-ui's stories draw them (`fixtures/portraits`): a
//! fictional head and shoulders on a ground of its own, in flat shapes that still read as a face
//! small, and the same on every render.

use eframe::egui::{ImageSource, load::Bytes};

/// grace's picture.
const GRACE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="4 4 56 56" width="112" height="112"><rect x="4" y="4" width="56" height="56" fill="#f3c8a4"/><g fill="#231814"><circle cx="32" cy="21.5" r="14"/><circle cx="19.5" cy="26" r="8.6"/><circle cx="44.5" cy="26" r="8.6"/><circle cx="20.5" cy="34.5" r="6"/><circle cx="43.5" cy="34.5" r="6"/><circle cx="23.5" cy="13" r="5.6"/><circle cx="32" cy="11" r="6"/><circle cx="40.5" cy="13" r="5.6"/><circle cx="15.5" cy="19.5" r="4.8"/><circle cx="48.5" cy="19.5" r="4.8"/></g><path d="M8 64c0-10 9.5-15.5 24-15.5s24 5.5 24 15.5z" fill="#2a8b82"/><path d="M27.4 40h9.2v8.5l-4.6 5-4.6-5z" fill="#6c3f27"/><ellipse cx="32" cy="31.5" rx="10.6" ry="12.2" fill="#8a5739"/><path d="M21.6 28c.8-6.2 4.8-10 10.4-10s9.6 3.8 10.4 10c-3-2.6-6.4-4-10.4-4s-7.4 1.4-10.4 4z" fill="#231814"/><g fill="#f0c24a"><circle cx="21.2" cy="37" r="1.7"/><circle cx="42.8" cy="37" r="1.7"/></g><g fill="#1b120f"><circle cx="27.6" cy="31.8" r="1.15"/><circle cx="36.4" cy="31.8" r="1.15"/></g><path d="M29.4 37.8q2.6 2.1 5.2 0" fill="none" stroke="#4f2a1d" stroke-width="1.25" stroke-linecap="round"/></svg>"##;

/// linus's picture.
const LINUS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="4 4 56 56" width="112" height="112"><rect x="4" y="4" width="56" height="56" fill="#b6cd9d"/><path d="M7 64c0-10 8-16 16.5-17.6 2 3 5.2 4.6 8.5 4.6s6.5-1.6 8.5-4.6C49 48 57 54 57 64z" fill="#34425f"/><path d="M22.5 46.5c2 4.8 5.6 7.4 9.5 7.4s7.5-2.6 9.5-7.4" fill="none" stroke="#4b5b7e" stroke-width="3"/><path d="M29 54.5v5.5M35 54.5v5.5" stroke="#e8e3d7" stroke-width="1.2" stroke-linecap="round"/><path d="M27.4 40h9.2v7.5c0 3.6-9.2 3.6-9.2 0z" fill="#ddb090"/><g fill="#f2cdb0"><circle cx="21" cy="31" r="2.6"/><circle cx="43" cy="31" r="2.6"/></g><path d="M21 27c0-7.6 4.6-12 11-12s11 4.4 11 12v5c0 7.2-4.6 12-11 12s-11-4.8-11-12z" fill="#f2cdb0"/><path d="M20.4 28c-1-9.4 4.2-15.4 11.6-15.4S44.6 18.6 43.6 28c-1-3.6-2.6-6.2-4.6-7.4-3.4 1.6-10.6 1.6-14 0-2 1.2-3.6 3.8-4.6 7.4z" fill="#b2552b"/><path d="M21 31.5c0 8.2 4.6 12.7 11 12.7s11-4.5 11-12.7c-1.4 2.6-3.6 4.2-6 4.2-1.6-1.6-3-2.2-5-2.2s-3.4.6-5 2.2c-2.4 0-4.6-1.6-6-4.2z" fill="#a24c25"/><path d="M25.4 26.6h4.2M34.4 26.6h4.2" stroke="#a24c25" stroke-width="1.3" stroke-linecap="round"/><g fill="#2a211d"><circle cx="27.6" cy="30" r="1.15"/><circle cx="36.4" cy="30" r="1.15"/></g><path d="M29.4 36q2.6 2.1 5.2 0" fill="none" stroke="#f2cdb0" stroke-width="1.25" stroke-linecap="round"/></svg>"##;

/// The picture a person has set, by their username: grace and linus have one.
pub fn picture_of(name: &str) -> Option<ImageSource<'static>> {
    let (uri, svg) = match name {
        "grace" => ("bytes://portrait-grace.svg", GRACE),
        "linus" => ("bytes://portrait-linus.svg", LINUS),
        _ => return None,
    };
    Some(ImageSource::Bytes {
        uri: uri.into(),
        bytes: Bytes::Static(svg.as_bytes()),
    })
}
