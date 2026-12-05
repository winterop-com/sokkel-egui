//! Reacting: the full list of emoji, with its search and its groups, inline and in a popover from a
//! toolbar, and the short bar of quick reactions that opens it.

use eframe::egui::{self, Stroke, Ui, vec2};
use sokkel_egui::{
    Card, EmojiPicker, EmojiPickerPopover, Icon, PopoverSide, ReactionBar, ReactionBarSize, TextRole, composer_action,
    tokens,
};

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

pub fn reaction_bar(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(
        ui,
        "The quick reactions and the more button; two already given, drawn pressed: a press takes one back",
    );
    if let Some((emoji, name)) = ReactionBar::new("story-bar").selected(&state.reactions_given).show(ui) {
        if let Some(at) = state.reactions_given.iter().position(|one| *one == emoji) {
            state.reactions_given.remove(at);
        } else {
            state.reactions_given.push(emoji.clone());
        }
        state.reaction_said = format!("Gave {emoji} {name}");
    }
    ui.label(
        TextRole::Help
            .rich(&t, state.reaction_said.clone())
            .color(t.color("muted-foreground")),
    );
    section(
        ui,
        "An app's own short list, small, in a toolbar with no frame of its own",
    );
    let own = [
        ("\u{2705}", "check mark button"),
        ("\u{1F440}", "eyes"),
        ("\u{1F680}", "rocket"),
        ("\u{1F525}", "fire"),
    ];
    let _ = ReactionBar::new("story-toolbar")
        .reactions(&own)
        .size(ReactionBarSize::Sm)
        .framed(false)
        .more(false)
        .show(ui);
}

pub fn emoji_picker_popover(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let recent: Vec<String> = RECENT.iter().map(|emoji| (*emoji).to_owned()).collect();
    section(
        ui,
        "A toolbar's emoji button opens the picker under it, lined up at its start; a pick goes in and closes it, Escape closes it with the focus back on the button",
    );
    ui.add_space(8.0);
    let popover = EmojiPickerPopover::new("story-popover")
        .recent(&recent)
        .side(PopoverSide::Bottom)
        .default_open(true);
    let open = popover.is_open(ui.ctx());
    let trigger = egui::Frame::new()
        .stroke(Stroke::new(1.0, t.color("border")))
        .corner_radius(t.radius("md"))
        .inner_margin(4)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let _ = composer_action(ui, Icon::Bold, "Bold", false, true);
                let _ = composer_action(ui, Icon::Italic, "Italic", false, true);
                let _ = composer_action(ui, Icon::Link, "Link", false, true);
                composer_action(ui, Icon::Smile, "Emoji", open, true)
            })
            .inner
        })
        .inner;
    if let Some((emoji, name)) = popover.show(ui, &trigger).picked {
        state.emoji_picked = Some(format!("{emoji} {name}"));
    }
    ui.add_space(8.0);
    let said = state
        .emoji_picked
        .as_ref()
        .map_or_else(|| "Nothing picked yet".to_owned(), |picked| format!("Picked {picked}"));
    ui.label(TextRole::Body.rich(&t, said).color(t.color("muted-foreground")));
}
