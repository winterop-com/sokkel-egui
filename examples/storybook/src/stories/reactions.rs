//! Reacting: the full list of emoji, with its search and its groups, and the short bar of quick
//! reactions that opens it.

use eframe::egui::{Ui, vec2};
use sokkel_egui::{Card, EmojiPicker, TextRole, tokens};

use super::{State, section};

/// The recent emoji the stories hand in, so each draws the same every time.
const RECENT: [&str; 10] = [
    "\u{1f44d}",
    "\u{2764}",
    "\u{1f389}",
    "\u{1f680}",
    "\u{2705}",
    "\u{1f440}",
    "\u{1f64f}",
    "\u{1f525}",
    "\u{1f602}",
    "\u{1f914}",
];

pub fn emoji_picker(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let recent: Vec<String> = RECENT.iter().map(|emoji| (*emoji).to_owned()).collect();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for (key, title, query) in [
            (
                "inline",
                "On a card: Recent first, then every group, the tabs saying which is in view",
                None,
            ),
            ("search", "A search for heart: those named for it first", Some("heart")),
        ] {
            ui.allocate_ui(vec2(380.0, 520.0), |ui| {
                ui.vertical(|ui| {
                    section(ui, title);
                    Card::new().show(ui, |ui| {
                        let mut picker = EmojiPicker::new(("story-picker", key))
                            .recent(&recent)
                            .auto_focus(false);
                        if let Some(query) = query {
                            picker = picker.default_query(query);
                        }
                        if let Some((emoji, name)) = picker.show(ui).picked {
                            state.emoji_picked = Some(format!("{emoji} {name}"));
                        }
                    });
                });
            });
        }
    });
    let said = state
        .emoji_picked
        .as_ref()
        .map_or_else(|| "Nothing picked yet".to_owned(), |picked| format!("Picked {picked}"));
    ui.label(TextRole::Body.rich(&t, said).color(t.color("muted-foreground")));
}
