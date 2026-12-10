//! The files the chat's composer takes, as the web's `Chat.tsx` reads them: the system's dialog
//! picks them (`rfd`, as the web's file input with its `accept`), each read as the chat keeps it,
//! and an image's picture held as a texture for its card.

use std::path::Path;

use eframe::egui;

use crate::data::format::bytes;
use crate::data::model::{Attachment, AttachmentKind};
use crate::data::seed::Ids;
use crate::js::locale_count;

/// What the composer takes, as the web's `accept`: text, data and code files, and images.
pub const TEXT: [&str; 10] = ["txt", "md", "csv", "json", "yaml", "yml", "log", "py", "ts", "sql"];
pub const IMAGES: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "svg"];

/// What the web reads as text beyond `text/*`, as its pattern.
const READ_AS_TEXT: [&str; 13] = [
    "csv", "json", "yaml", "yml", "md", "log", "txt", "py", "ts", "tsx", "js", "sql", "toml",
];

/// The files picked in the system's dialog, filtered as the web's `accept`.
pub fn pick() -> Vec<std::path::PathBuf> {
    let mut all: Vec<&str> = TEXT.to_vec();
    all.extend(IMAGES);
    rfd::FileDialog::new()
        .add_filter("Text, data, code or images", &all)
        .pick_files()
        .unwrap_or_default()
}

/// A picked file as the chat keeps it, as the web's `readFile`: a text file's text and its lines
/// counted, an image by its kind and size with its picture, any other by its name and size.
pub fn read_file(path: &Path, ids: &mut Ids, now: i64) -> (Attachment, Option<egui::ColorImage>) {
    let id = ids.next("a", now);
    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    // the web's `file.name.split('.').pop()`: the whole name when it has no dot
    let kind = name.rsplit('.').next().unwrap_or("file").to_uppercase();
    let read = std::fs::read(path);
    let size = read.as_ref().map_or(0, Vec::len) as f64;
    let Ok(content) = read else {
        return (
            Attachment {
                id,
                name,
                kind: AttachmentKind::File,
                size,
                detail: bytes(size),
                text: None,
                url: None,
            },
            None,
        );
    };
    let plain = |detail: String| Attachment {
        id: id.clone(),
        name: name.clone(),
        kind: AttachmentKind::File,
        size,
        detail,
        text: None,
        url: None,
    };
    if IMAGES.contains(&extension.as_str()) {
        let attachment = Attachment {
            kind: AttachmentKind::Image,
            ..plain(format!("{kind}, {}", bytes(size)))
        };
        // the web keeps the picture of an image under 400 KB
        let picture = (size < 400_000.0).then(|| picture_of(&content)).flatten();
        return (attachment, picture);
    }
    if READ_AS_TEXT.contains(&extension.as_str()) {
        let text = String::from_utf8_lossy(&content).into_owned();
        let lines = text.split('\n').filter(|line| !line.trim().is_empty()).count();
        let kept: String = text.chars().take(200_000).collect();
        return (
            Attachment {
                text: Some(kept),
                ..plain(format!("{kind}, {} lines", locale_count(lines)))
            },
            None,
        );
    }
    (plain(format!("{kind}, {}", bytes(size))), None)
}

/// An image's pixels, when its format is one the app reads.
fn picture_of(content: &[u8]) -> Option<egui::ColorImage> {
    if content.trim_ascii_start().starts_with(b"<") {
        return egui_extras::image::load_svg_bytes(content, &Default::default()).ok();
    }
    let image = image::load_from_memory(content).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

fn picture_id(attachment: &str) -> egui::Id {
    egui::Id::unique(("models-attachment-picture", attachment))
}

/// Keeps an attachment's picture for its card.
pub fn keep_picture(ctx: &egui::Context, attachment: &str, picture: egui::ColorImage) {
    let texture = ctx.load_texture(
        format!("attachment-{attachment}"),
        picture,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(picture_id(attachment), texture));
}

/// An attachment's picture, when one was kept.
pub fn picture(ctx: &egui::Context, attachment: &str) -> Option<egui::TextureHandle> {
    ctx.data(|d| d.get_temp::<egui::TextureHandle>(picture_id(attachment)))
}
