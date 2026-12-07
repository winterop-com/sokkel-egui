//! One person on a call, after sokkel-ui's `CallTile`.

use egui::{
    Color32, CornerRadius, Painter, Rect, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, Widget,
    WidgetInfo, WidgetText, pos2, vec2,
};

use super::{KindColor, PersonAvatar};
use crate::{Icon, TextRole, Tokens, icons, tokens};

/// The words a call tile says, English by default, as the web's `CALL_TILE_WORDS`.
#[derive(Clone, Debug)]
pub struct CallTileWords {
    /// The muted mark's name, beside the person's name.
    pub muted: String,
    /// The raised hand's name, beside the person's name.
    pub hand_raised: String,
    /// The ring's name while they speak.
    pub speaking: String,
}

impl Default for CallTileWords {
    fn default() -> Self {
        Self {
            muted: "Muted".into(),
            hand_raised: "Hand raised".into(),
            speaking: "Speaking".into(),
        }
    }
}

/// The picture's width in a tile `width` wide: 16 percent of it, never under 64 nor over 160, as
/// the web's `clamp(4rem, 16cqw, 10rem)`.
pub fn call_tile_picture(width: f32) -> f32 {
    (width * 0.16).clamp(64.0, 160.0)
}

/// The tile's height for its width: sixteen by nine.
pub fn call_tile_height(width: f32) -> f32 {
    width * 9.0 / 16.0
}

/// The name chip's distance from the tile's start and foot.
const NAME_INSET: f32 = 8.0;
/// The name chip's padding across.
const NAME_PAD: f32 = 6.0;
/// A mark's icon before the name, and the room between the chip's pieces.
const MARK: f32 = 14.0;
const MARK_GAP: f32 = 4.0;
/// The speaking ring's width.
const RING: f32 = 3.0;

type Video<'a> = Box<dyn Fn(&Painter, Rect) + 'a>;

/// One person on a call, after sokkel-ui's `CallTile`: a 16:9 tile rounded by radius-surface on
/// the call's ground (`terminal-foreground/10`), or with `color` on the person's kind color at 25
/// percent, their video (`video`) filling it, cropped to it, or their picture (or their initials on
/// their color, as [`PersonAvatar`] draws them) round in the middle, 16 percent of the tile's width
/// between 64 and 160, the initials growing with it from the page size to the display size. At its
/// foot, 8 in from its start and foot, their name on a `terminal/70` chip in the help role, cut
/// short with an ellipsis, a struck microphone while `muted` and a hand while `hand_raised` before
/// it; while `speaking` a ring 3 wide in `good` inside its edge, over the video too. It is as wide
/// as its room; nothing in it takes a press or focus, and nothing in it is selectable.
#[must_use = "add it with `ui.add(...)`"]
pub struct CallTile<'a> {
    name: String,
    image: Option<egui::ImageSource<'static>>,
    color: Option<KindColor>,
    muted: bool,
    hand_raised: bool,
    speaking: bool,
    video: Option<Video<'a>>,
    ground: Option<Color32>,
    words: CallTileWords,
}

impl<'a> CallTile<'a> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            image: None,
            color: None,
            muted: false,
            hand_raised: false,
            speaking: false,
            video: None,
            ground: None,
            words: CallTileWords::default(),
        }
    }

    /// Their picture, centered while there is no video; their initials until it has loaded.
    pub fn image(mut self, image: impl Into<egui::ImageSource<'static>>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Their color: the tile's ground at 25 percent and their initials' wash. Without it the ground
    /// is the call's own and the initials wear the color their name picks.
    pub fn color(mut self, color: KindColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Their microphone is off: a struck microphone before the name.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Their hand is raised: a hand before the name.
    pub fn hand_raised(mut self, raised: bool) -> Self {
        self.hand_raised = raised;
        self
    }

    /// They are speaking now: a ring inside the tile's edge.
    pub fn speaking(mut self, speaking: bool) -> Self {
        self.speaking = speaking;
        self
    }

    /// Their video, as the web's `children`: painted into the whole tile in place of the picture,
    /// cropped to it, its square corners cut to the tile's round ones.
    pub fn video(mut self, paint: impl Fn(&Painter, Rect) + 'a) -> Self {
        self.video = Some(Box::new(paint));
        self
    }

    /// The ground the tile stands on, which the video's square corners are cut back to: the page's
    /// `background` by default; a call's stage gives its own `terminal`.
    pub fn ground(mut self, ground: Color32) -> Self {
        self.ground = Some(ground);
        self
    }

    pub fn words(mut self, words: CallTileWords) -> Self {
        self.words = words;
        self
    }

    /// The chip at the tile's foot: the marks, then the name cut short to the room left.
    fn name_chip(&self, ui: &mut Ui, t: &Tokens, tile: Rect, id: egui::Id) {
        let marks: Vec<(Icon, &str)> = [
            (self.muted, Icon::MicOff, self.words.muted.as_str()),
            (self.hand_raised, Icon::Hand, self.words.hand_raised.as_str()),
        ]
        .into_iter()
        .filter(|(on, _, _)| *on)
        .map(|(_, icon, word)| (icon, word))
        .collect();
        let marks_width = marks.len() as f32 * (MARK + MARK_GAP);
        let most = tile.width() - 2.0 * NAME_INSET - 2.0 * NAME_PAD - marks_width;
        let galley = WidgetText::from(TextRole::Help.rich(t, &self.name)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            most.max(0.0),
            TextRole::Help.font(t),
        );
        let height = galley.size().y.max(MARK);
        let chip = Rect::from_min_size(
            pos2(tile.left() + NAME_INSET, tile.bottom() - NAME_INSET - height),
            vec2(NAME_PAD + marks_width + galley.size().x + NAME_PAD, height),
        );
        let painter = ui.painter_at(tile);
        painter.rect_filled(chip, t.radius("control"), t.color_at("terminal", 0.7));
        let ink = t.color("terminal-foreground");
        let mut x = chip.left() + NAME_PAD;
        for (index, (icon, word)) in marks.into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(x, chip.center().y - MARK / 2.0), vec2(MARK, MARK));
            icons::paint(&painter, rect.center(), icon, MARK, ink);
            let mark = ui.interact(rect, id.with(("mark", index)), Sense::hover());
            mark.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, word));
            x += MARK + MARK_GAP;
        }
        painter.galley(pos2(x, chip.center().y - galley.size().y / 2.0), galley, ink);
    }
}

impl Widget for CallTile<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let width = ui.available_width();
        let (tile, response) = ui.allocate_exact_size(vec2(width, call_tile_height(width)), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &self.name));
        if !ui.is_rect_visible(tile) {
            return response;
        }
        let radius: CornerRadius = t.radius("surface");
        let ground = match self.color {
            Some(color) => t.color_at(&format!("kind-{}", color.key()), 0.25),
            None => t.color_at("terminal-foreground", 0.1),
        };
        let painter = ui.painter_at(tile);
        if let Some(video) = &self.video {
            video(&painter, tile);
            // the square corners the video drew go back to the ground under the tile, as
            // `overflow-hidden` rounds them
            let under = self.ground.unwrap_or_else(|| t.color("background"));
            super::video_player::cut_corners(&painter, tile, radius, under);
        } else {
            painter.rect_filled(tile, radius, ground);
            let side = call_tile_picture(tile.width());
            // the initials grow with the tile: 5 percent of its width, from text.page to text.display
            let letters = (tile.width() * 0.05).clamp(t.text("page").size, t.text("display").size);
            let mut avatar = PersonAvatar::new(&self.name).fit(side, letters);
            if let Some(color) = self.color {
                avatar = avatar.color(color.key());
            }
            if let Some(image) = &self.image {
                avatar = avatar.image(image.clone());
            }
            let at = Rect::from_center_size(tile.center(), vec2(side, side));
            ui.scope_builder(UiBuilder::new().max_rect(at), |ui| ui.add(avatar));
        }
        if self.speaking {
            painter.rect_stroke(tile, radius, Stroke::new(RING, t.color("good")), StrokeKind::Inside);
            let ring = ui.interact(tile, response.id.with("speaking"), Sense::hover());
            ring.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, &self.words.speaking));
        }
        self.name_chip(ui, &t, tile, response.id);
        response
    }
}
