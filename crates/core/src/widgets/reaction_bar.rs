//! A row of quick reactions, after sokkel-ui's `ReactionBar`: each emoji in a circle, and a more
//! button that opens the full list of emoji above it.

use egui::{Align2, CursorIcon, Id, Key, Modifiers, Sense, Stroke, Ui, WidgetInfo, vec2};

use super::{EmojiPickerPopover, EmojiPickerWords, PopoverAlign, PopoverSide, QUICK_REACTIONS};
use crate::{Icon, icons, tokens};

/// How big a bar's reactions are: circles 36 across with the emoji at `text.emoji`, or 28 at
/// `text.base`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReactionBarSize {
    #[default]
    Md,
    Sm,
}

/// The words the bar says.
#[derive(Clone, Debug)]
pub struct ReactionBarWords {
    /// What the bar is called to a screen reader.
    pub label: String,
    /// The more button, which opens the full list.
    pub more: String,
    /// The full list's words.
    pub picker: EmojiPickerWords,
}

impl Default for ReactionBarWords {
    fn default() -> Self {
        Self {
            label: "Reactions".into(),
            more: "More reactions".into(),
            picker: EmojiPickerWords::default(),
        }
    }
}

/// A row of quick reactions, 2 apart: each emoji in a circle, named by its name, a given one on
/// primary/12 ringed in primary/60; Left and Right move between them, stopping at the ends. With
/// `more` (on by default) a smile-plus at the end opens the full list of emoji above it, and a pick
/// there is a reaction too. `framed` (on by default) puts it on a popup's ground, padded 4.
pub struct ReactionBar<'a> {
    id_salt: Id,
    reactions: Vec<(String, String)>,
    selected: &'a [String],
    more: bool,
    recent: &'a [String],
    size: ReactionBarSize,
    framed: bool,
    picker_offset: f32,
    picker_corners: Option<f32>,
    focus_first: bool,
    words: ReactionBarWords,
}

impl<'a> ReactionBar<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            reactions: QUICK_REACTIONS
                .iter()
                .map(|(emoji, name)| ((*emoji).to_owned(), (*name).to_owned()))
                .collect(),
            selected: &[],
            more: true,
            recent: &[],
            size: ReactionBarSize::Md,
            framed: true,
            picker_offset: 8.0,
            picker_corners: None,
            focus_first: false,
            words: ReactionBarWords::default(),
        }
    }

    /// The quick reactions, each an emoji and its name; `QUICK_REACTIONS` by default.
    pub fn reactions(mut self, reactions: &[(&str, &str)]) -> Self {
        self.reactions = reactions
            .iter()
            .map(|(emoji, name)| ((*emoji).to_owned(), (*name).to_owned()))
            .collect();
        self
    }

    /// The reactions the viewer gave, drawn pressed.
    pub fn selected(mut self, selected: &'a [String]) -> Self {
        self.selected = selected;
        self
    }

    /// Offers the full list behind a more button.
    pub fn more(mut self, more: bool) -> Self {
        self.more = more;
        self
    }

    /// The emoji picked lately, heading the full list.
    pub fn recent(mut self, recent: &'a [String]) -> Self {
        self.recent = recent;
        self
    }

    pub fn size(mut self, size: ReactionBarSize) -> Self {
        self.size = size;
        self
    }

    /// On a popup's ground (on by default); off, as inside a popover of its own.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// How far the full list stands above the more button (8 by default), as the web's
    /// `pickerPopup.sideOffset`.
    pub fn picker_offset(mut self, offset: f32) -> Self {
        self.picker_offset = offset;
        self
    }

    /// The full list's corners in place of `radius-surface`, as a call bar's tray corners its own.
    pub fn picker_corners(mut self, radius: f32) -> Self {
        self.picker_corners = Some(radius);
        self
    }

    /// Give the first reaction the focus this frame, as a call bar's tray does as it opens. Its
    /// ring shows only under keyboard focus.
    pub fn focus_first(mut self, focus: bool) -> Self {
        self.focus_first = focus;
        self
    }

    pub fn words(mut self, words: ReactionBarWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the bar; a reaction given or picked: its emoji and its name.
    pub fn show(self, ui: &mut Ui) -> Option<(String, String)> {
        let t = tokens(ui.ctx());
        if self.framed {
            super::popup_frame(&t).inner_margin(4).show(ui, |ui| self.row(ui)).inner
        } else {
            self.row(ui)
        }
    }

    fn row(&self, ui: &mut Ui) -> Option<(String, String)> {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        // the full list above the more button, its end at the button's end
        let popover = EmojiPickerPopover::new(id.with("full"))
            .recent(self.recent)
            .side(PopoverSide::Top)
            .align(PopoverAlign::End)
            .side_offset(self.picker_offset)
            .words(self.words.picker.clone());
        let popover = match self.picker_corners {
            Some(radius) => popover.corners(radius),
            None => popover,
        };
        let open = popover.is_open(ui.ctx());
        let (side, text) = match self.size {
            ReactionBarSize::Md => (36.0, t.text("emoji").size),
            ReactionBarSize::Sm => (28.0, t.text("base").size),
        };
        let mut given = None;
        let mut buttons: Vec<egui::Response> = Vec::new();
        let mut more = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let focus = t.length("focus-ring-width");
            let inset = t.length("focus-ring-offset");
            for (emoji, name) in &self.reactions {
                let (rect, press) = ui.allocate_exact_size(vec2(side, side), Sense::click());
                let pressed = self.selected.iter().any(|one| one == emoji);
                press.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, pressed, name));
                let center = rect.center();
                if pressed {
                    ui.painter().circle(
                        center,
                        side / 2.0 - 0.5,
                        t.color_at("primary", 0.12),
                        Stroke::new(1.0, t.color_at("primary", 0.6)),
                    );
                } else if press.hovered() {
                    ui.painter().circle_filled(center, side / 2.0, t.color("hover"));
                }
                if press.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if super::focus_visible(ui.ctx(), &press) {
                    ui.painter().circle_stroke(
                        center,
                        side / 2.0 - inset - focus / 2.0,
                        Stroke::new(focus, t.color("ring")),
                    );
                }
                ui.painter().text(
                    center,
                    Align2::CENTER_CENTER,
                    emoji.trim_end_matches('\u{fe0f}'),
                    egui::FontId::proportional(text),
                    t.color("foreground"),
                );
                if press.clicked() {
                    given = Some((emoji.clone(), name.clone()));
                }
                buttons.push(press.clone().on_hover_text(name));
            }
            if self.more {
                let (rect, press) = ui.allocate_exact_size(vec2(side, side), Sense::click());
                press.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &self.words.more));
                if press.hovered() || open {
                    ui.painter().circle_filled(rect.center(), side / 2.0, t.color("hover"));
                }
                let ink = if press.hovered() {
                    t.color("foreground")
                } else {
                    t.color("muted-foreground")
                };
                icons::paint(ui.painter(), rect.center(), Icon::SmilePlus, 20.0, ink);
                if super::focus_visible(ui.ctx(), &press) {
                    ui.painter().circle_stroke(
                        rect.center(),
                        side / 2.0 - inset - focus / 2.0,
                        Stroke::new(focus, t.color("ring")),
                    );
                }
                more = Some(press.clone());
                buttons.push(press.on_hover_text(&self.words.more));
            }
        });

        if self.focus_first
            && let Some(first) = buttons.first()
        {
            first.request_focus();
        }
        // Left and Right between the buttons, stopping at the first and the last
        if let Some(at) = buttons.iter().position(egui::Response::has_focus) {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    buttons[at].id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let step = ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                    1
                } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                    -1
                } else {
                    0
                }
            });
            if step != 0 {
                let to = (at as i32 + step).clamp(0, buttons.len() as i32 - 1) as usize;
                buttons[to].request_focus();
            }
        }

        if let Some(trigger) = more
            && let Some(picked) = popover.show(ui, &trigger).select
        {
            given = Some(picked);
        }
        given
    }
}
