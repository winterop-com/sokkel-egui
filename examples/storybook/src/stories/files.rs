//! Files taken by a field and listed as cards.

use eframe::egui::Ui;
use sokkel_egui::{
    AttachmentFile, AttachmentList, FileField, FileFieldState, FileLimits, FileRefusal, PickedFile, RefusalReason,
};

use super::{State, section};

fn picked(name: &str, size: u64) -> PickedFile {
    PickedFile {
        name: name.into(),
        size,
        path: None,
        bytes: None,
    }
}

pub fn file_field(_state: &mut State, ui: &mut Ui) {
    let limits = FileLimits {
        accept: [".csv", ".tsv", ".json"].map(String::from).to_vec(),
        types: Some("CSV, TSV or JSON".into()),
        max_size: Some(5_000_000),
        max_files: Some(1),
    };
    let id = ui.scope_id().with("file-field-story");
    let mut held: FileFieldState = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| FileFieldState {
        files: vec![picked("harbor-arrivals.csv", 48_200)],
        refused: vec![FileRefusal {
            file: picked("fjord-depths.xlsx", 12_400),
            reason: RefusalReason::Type,
        }],
    });
    section(ui, "One file, a refused one said under the zone");
    ui.set_max_width(480.0);
    FileField::new("story-file", "File", &limits, &mut held)
        .description("The first row names the columns.")
        .show(ui);
    ui.data_mut(|d| d.insert_temp(id, held));
}

pub fn attachment_list(_state: &mut State, ui: &mut Ui) {
    section(ui, "The files a message holds");
    let files = [
        AttachmentFile::new("nightly-export.log").detail("14.2 KB"),
        AttachmentFile::new("sync-inventory.csv").detail("3.1 MB"),
        AttachmentFile::new("harbor-schema.json").detail("812 B"),
    ];
    AttachmentList::new(&files).show(ui);
    section(ui, "Removable, as a field holds them");
    AttachmentList::new(&files[..1]).removable(true).show(ui);
    section(ui, "Small, against the end, as a question sent with files");
    AttachmentList::new(&files[..2]).small(true).end(true).show(ui);
}
