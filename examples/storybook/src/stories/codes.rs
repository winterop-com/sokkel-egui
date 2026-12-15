//! Codes, times and numbers a person reads or types: the one-time code field, the phone number,
//! the code readout and the countdown, after sokkel-ui's stories of the same names.

use eframe::egui::{Ui, vec2};
use sokkel_egui::{
    CodeCharacters, CodeReadout, CodeReadoutSize, CodeReadoutVariant, Countdown, CountdownShape, DescriptionList,
    OneTimeCodeField, PhoneNumber,
};

use super::{State, section};

/// The one-time code field stories' codes: plain, grouped, refused below, refused behind the mark,
/// letters, and shut.
pub fn one_time_codes() -> [String; 6] {
    [
        String::new(),
        "481".into(),
        "481226".into(),
        "481226".into(),
        "H4RB".into(),
        String::new(),
    ]
}

/// The column a field story stands in, as the web's `frame: 'column'`.
fn column<R>(ui: &mut Ui, show: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui(vec2(480.0, 0.0), show).inner
}

pub fn one_time_code_field(state: &mut State, ui: &mut Ui) {
    let [plain, groups, below, mark, letters, shut] = &mut state.one_time_codes;
    column(ui, |ui| {
        section(ui, "Six places, with where the code was sent beside the label");
        OneTimeCodeField::new("plain-code", "Sign-in code", plain)
            .hint(Some("sent to ada@example.org"))
            .help(Some("The code works for 10 minutes."))
            .show(ui);
        section(ui, "Two groups of three with a dash between, half typed");
        OneTimeCodeField::new("groups-code", "Sign-in code", groups)
            .groups([3, 3])
            .show(ui);
        section(ui, "Refused: said under the places, and behind the issue mark");
        OneTimeCodeField::new("refused-below", "Sign-in code", below)
            .groups([3, 3])
            .error(Some("That code has expired. Ask for a new one."))
            .show(ui);
        ui.add_space(16.0);
        OneTimeCodeField::new("refused-mark", "Sign-in code", mark)
            .error(Some("That code is not right. Check it and try again."))
            .issues_marked(true)
            .show(ui);
        section(ui, "Letters and digits, eight of them, as a recovery code is written");
        OneTimeCodeField::new("letters-code", "Recovery code", letters)
            .length(8)
            .groups([4, 4])
            .characters(CodeCharacters::Alphanumeric)
            .show(ui);
        section(ui, "Shut while a new code is on its way");
        OneTimeCodeField::new("shut-code", "Sign-in code", shut)
            .reason(Some("A new code is on its way to ada@example.org."))
            .show(ui);
    });
}

pub fn phone_number(_: &mut State, ui: &mut Ui) {
    section(ui, "As countries write them, and one drawn plain");
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.add(PhoneNumber::new("+47 22 33 44 55"));
    ui.add(PhoneNumber::new("+1 (555) 010-0199"));
    ui.add(PhoneNumber::new("020 7946 0018"));
    ui.add(PhoneNumber::new("+47 22 33 44 55").plain(true));
    section(ui, "The harbor project's on-call contacts as facts");
    ui.allocate_ui(vec2(448.0, 0.0), |ui| {
        DescriptionList::new()
            .text("On call", "ada")
            .item("Phone", |ui| {
                ui.add(PhoneNumber::new("+47 22 33 44 55"));
            })
            .text("Backup", "grace")
            .item("Backup phone", |ui| {
                ui.add(PhoneNumber::new("+47 915 55 012"));
            })
            .show(ui);
    });
}

pub fn code_readout(_: &mut State, ui: &mut Ui) {
    section(ui, "A code with its label and a line under it");
    ui.add(
        CodeReadout::new("481226", "Pairing code")
            .group(3)
            .note("Type it on the sensor at site 4 to pair it with harbor."),
    );
    section(ui, "The one thing to read out, at the hero size on a tile");
    ui.allocate_ui(vec2(384.0, 0.0), |ui| {
        ui.add(
            CodeReadout::new("H4RB7Q", "Desk code")
                .variant(CodeReadoutVariant::Tile)
                .size(CodeReadoutSize::Lg)
                .group(3)
                .note("Read it out to the person at the desk. It works until 18:00."),
        );
    });
    section(ui, "A fresh code beside the one it replaced, which no longer works");
    ui.columns(2, |columns| {
        columns[0].add(
            CodeReadout::new("902114", "Pairing code")
                .variant(CodeReadoutVariant::Tile)
                .group(3)
                .note("Works for 10 minutes."),
        );
        columns[1].add(
            CodeReadout::new("481226", "Pairing code")
                .variant(CodeReadoutVariant::Tile)
                .group(3)
                .expired(true)
                .note("Replaced by a new code."),
        );
    });
    section(ui, "Longer codes, in groups of four and as one run");
    ui.add(CodeReadout::new("H4RB7Q2XLARK", "Recovery code").group(4));
    ui.add_space(16.0);
    ui.add(CodeReadout::new("IMPORT4812", "Order reference"));
}

/// Two minutes to confirm a run, from 2026-11-02 09:00 UTC, in milliseconds.
const START: f64 = 1_793_610_000_000.0;
const END: f64 = START + 120_000.0;

pub fn countdown(_: &mut State, ui: &mut Ui) {
    column(ui, |ui| {
        for (title, at, id) in [
            ("82 seconds of two minutes left", 38.0, "bar"),
            ("The last seconds, in the critical tone", 113.0, "last"),
            ("Once the time is up", 150.0, "ended"),
        ] {
            section(ui, title);
            let _ = Countdown::new(("countdown", id), START, END)
                .label("Confirm the run within")
                .now(START + at * 1000.0)
                .show(ui);
        }
        section(ui, "A small ring before the time, in each of its three states");
        ui.spacing_mut().item_spacing.y = 8.0;
        for (at, id) in [(38.0, "ring"), (113.0, "ring-last"), (150.0, "ring-ended")] {
            let _ = Countdown::new(("countdown", id), START, END)
                .shape(CountdownShape::Ring)
                .label("Pairing code")
                .now(START + at * 1000.0)
                .show(ui);
        }
    });
}
