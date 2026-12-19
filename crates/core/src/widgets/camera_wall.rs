//! Cameras side by side, as a watch room shows them, after sokkel-ui's `CameraWall`: each feed in a
//! tile of the video's shape with its name, its state, how many things the finder sees in it, and
//! a critical ring on one that calls for a look; the focused camera first and two tiles across.

use egui::{
    Color32, CursorIcon, Id, Mesh, Painter, Rect, RichText, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder,
    WidgetInfo, WidgetText, pos2, vec2,
};

use super::IconButton;
use crate::numbers::locale_number;
use crate::{Icon, Tokens, Weight, icons, tokens};

/// How a camera's feed stands: live, live and kept, gone, on its way, or asleep: a camera on a
/// battery resting until someone asks to see it, its last picture shown meanwhile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraState {
    #[default]
    Live,
    Recording,
    Offline,
    Connecting,
    Asleep,
}

/// A short fact about a camera's health, a chip at its tile's foot after its name, such as its
/// battery or signal.
#[derive(Clone, Debug, Default)]
pub struct CameraFact {
    pub id: String,
    /// What it is, said to a screen reader before the value and shown on hover: Battery, Signal.
    pub label: String,
    /// The value as the app writes it: 84%, -62 dBm, 1.2 s behind.
    pub value: String,
    /// A small mark before the value.
    pub icon: Option<Icon>,
}

impl PartialEq for CameraFact {
    fn eq(&self, other: &Self) -> bool {
        // an icon is known by its glyph
        self.id == other.id
            && self.label == other.label
            && self.value == other.value
            && self.icon.map(char::from) == other.icon.map(char::from)
    }
}

impl CameraFact {
    pub fn new(id: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// One camera on a wall.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Camera {
    pub id: String,
    /// What the camera is called, written on its tile.
    pub name: String,
    pub state: CameraState,
    /// How many things the finder sees in it now; a chip on the tile when more than none.
    pub detections: Option<u64>,
    /// Something on it calls for a look: the tile is ringed in the critical color.
    pub alert: bool,
    /// Its feed takes its own presses (a `VideoPlayer`, say): the tile is then no button, and
    /// carries a small one at its top that takes it large.
    pub own_presses: bool,
    /// Facts about its health, as chips at the tile's foot after its name; they give way whole,
    /// from the end, before the name does.
    pub facts: Vec<CameraFact>,
    /// Its poster, the picture an asleep camera shows in place of its feed, as an image's uri
    /// (egui's image loaders read it); without one an asleep camera shows what its feed draws.
    pub poster: Option<String>,
}

impl Camera {
    pub fn new(id: impl Into<String>, name: impl Into<String>, state: CameraState) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            state,
            ..Self::default()
        }
    }

    pub fn detections(mut self, count: u64) -> Self {
        self.detections = Some(count);
        self
    }

    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }

    pub fn own_presses(mut self, own: bool) -> Self {
        self.own_presses = own;
        self
    }

    pub fn facts(mut self, facts: impl IntoIterator<Item = CameraFact>) -> Self {
        self.facts = facts.into_iter().collect();
        self
    }

    /// The picture it shows while asleep, contained in its tile at 60 percent, as the web's
    /// `poster`: an image's uri, read by egui's image loaders.
    pub fn poster(mut self, uri: impl Into<String>) -> Self {
        self.poster = Some(uri.into());
        self
    }
}

/// The narrowest a tile gets before the wall takes a column away: 120, 160, 224 or 288.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraWallMin {
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
}

impl CameraWallMin {
    fn width(self) -> f32 {
        match self {
            Self::Xs => 120.0,
            Self::Sm => 160.0,
            Self::Md => 224.0,
            Self::Lg => 288.0,
        }
    }
}

/// The words the wall says. `{count}` and `{name}` stand for the count and the camera's name.
#[derive(Clone, Debug)]
pub struct CameraWallWords {
    pub live: String,
    pub recording: String,
    pub offline: String,
    pub connecting: String,
    pub asleep: String,
    /// The button on an asleep camera that wakes it.
    pub wake: String,
    /// The chip of what the finder sees now, for one.
    pub detection: String,
    /// The same for any other count.
    pub detections: String,
    /// A tile as a button that takes it large.
    pub enlarge: String,
}

impl Default for CameraWallWords {
    fn default() -> Self {
        Self {
            live: "Live".into(),
            recording: "Recording".into(),
            offline: "Offline".into(),
            connecting: "Connecting".into(),
            asleep: "Asleep".into(),
            wake: "View {name} live".into(),
            detection: "{count} detection".into(),
            detections: "{count} detections".into(),
            enlarge: "Show {name} large".into(),
        }
    }
}

impl CameraWallWords {
    fn state(&self, state: CameraState) -> &str {
        match state {
            CameraState::Live => &self.live,
            CameraState::Recording => &self.recording,
            CameraState::Offline => &self.offline,
            CameraState::Connecting => &self.connecting,
            CameraState::Asleep => &self.asleep,
        }
    }
}

/// What a press on the wall asked: `Some(Some(id))` takes that camera large, `Some(None)` puts the
/// large one back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraWallResponse {
    pub focus: Option<Option<String>>,
    /// An asleep camera to wake, by its id, with [`CameraWall::wakeable`].
    pub wake: Option<String>,
}

/// The gap between tiles, across and down.
const GAP: f32 = 8.0;
/// How wide the wall is before the focused camera spans two columns and two rows (42rem).
const ROOM_FOR_LARGE: f32 = 672.0;

/// Cameras side by side: as many columns as fit with no tile narrower than `min`, 8 apart; the
/// focused camera first, two columns wide and two rows tall once the wall is 672 wide, the rest
/// packed around it. Each tile is 16:9 on `terminal`, its feed drawn by the app (`show`'s `feed`),
/// its state at the top start (a dot, or a spinner while connecting), the count of what the finder
/// sees at the top end, its name at the foot on a fade with the camera's facts after it. Offline,
/// it draws no feed but a camera-off icon; asleep, its poster (or else the picture its feed draws)
/// at 60 percent under a button that wakes it (`wakeable`), or a moon. A player in a tile's feed
/// leaves out its own controls, since the tile names and states the feed itself. With `focusable`
/// each tile is a button that takes it large, or puts the large one back; a tile whose feed takes
/// its own presses carries a small button instead.
pub struct CameraWall<'a> {
    id_salt: Id,
    cameras: &'a [Camera],
    focused: Option<&'a str>,
    focusable: bool,
    wakeable: bool,
    min: CameraWallMin,
    words: CameraWallWords,
}

impl<'a> CameraWall<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, cameras: &'a [Camera]) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            cameras,
            focused: None,
            focusable: false,
            wakeable: false,
            min: CameraWallMin::Sm,
            words: CameraWallWords::default(),
        }
    }

    /// The camera taken large.
    pub fn focused(mut self, focused: Option<&'a str>) -> Self {
        self.focused = focused;
        self
    }

    /// Makes each tile a button: a press takes it large, a press on the large one puts it back.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// An asleep camera's tile shows a button over its last picture that wakes it, answered in
    /// the response's `wake`, as the web's `onWake`; without, a moon alone.
    pub fn wakeable(mut self, wakeable: bool) -> Self {
        self.wakeable = wakeable;
        self
    }

    pub fn min(mut self, min: CameraWallMin) -> Self {
        self.min = min;
        self
    }

    pub fn words(mut self, words: CameraWallWords) -> Self {
        self.words = words;
        self
    }

    /// Lays the wall out in the room's width; `feed(ui, camera, rect)` draws each camera's picture
    /// into its tile (not called while it is offline).
    pub fn show(self, ui: &mut Ui, mut feed: impl FnMut(&mut Ui, &Camera, Rect)) -> CameraWallResponse {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let room = ui.available_width();
        let min = self.min.width().min(room);
        let columns = (((room + GAP) / (min + GAP)).floor() as usize).max(1);
        let width = (room - GAP * (columns - 1) as f32) / columns as f32;
        let height = width * 9.0 / 16.0;

        // the focused camera first, then the rest in their order
        let mut order: Vec<usize> = (0..self.cameras.len()).collect();
        if let Some(at) = order
            .iter()
            .position(|&index| Some(self.cameras[index].id.as_str()) == self.focused)
        {
            let first = order.remove(at);
            order.insert(0, first);
        }
        let large = self
            .focused
            .is_some_and(|focused| self.cameras.iter().any(|c| c.id == focused))
            && room >= ROOM_FOR_LARGE
            && columns >= 2;

        // pack the cells: the large tile takes two by two at the start, the rest fill the gaps
        let mut taken: Vec<Vec<bool>> = Vec::new();
        let mut places = Vec::with_capacity(order.len());
        for (place, _) in order.iter().enumerate() {
            let span = if place == 0 && large { 2 } else { 1 };
            let (row, column) = first_free(&mut taken, columns, span);
            for cells in taken.iter_mut().skip(row).take(span) {
                cells[column..column + span].fill(true);
            }
            places.push((row, column, span));
        }
        let rows = taken.len();
        let total = if rows == 0 {
            0.0
        } else {
            rows as f32 * (height + GAP) - GAP
        };
        let (wall, _) = ui.allocate_exact_size(vec2(room, total), Sense::hover());

        let mut out = CameraWallResponse::default();
        for (&index, &(row, column, span)) in order.iter().zip(&places) {
            let camera = &self.cameras[index];
            let min = wall.min + vec2(column as f32 * (width + GAP), row as f32 * (height + GAP));
            let tile_width = width * span as f32 + GAP * (span - 1) as f32;
            let tile = Rect::from_min_size(min, vec2(tile_width, tile_width * 9.0 / 16.0));
            let is_focused = Some(camera.id.as_str()) == self.focused;
            let (pressed, woke) = self.tile(ui, &t, id, tile, camera, is_focused, &mut feed);
            if woke {
                out.wake = Some(camera.id.clone());
            }
            if pressed {
                out.focus = Some(if Some(camera.id.as_str()) == self.focused {
                    None
                } else {
                    Some(camera.id.clone())
                });
            }
        }
        out
    }

    /// One tile: whether it was pressed to take it large or put it back, and whether its wake
    /// button was pressed.
    #[allow(clippy::too_many_arguments)]
    fn tile(
        &self,
        ui: &mut Ui,
        t: &Tokens,
        id: Id,
        tile: Rect,
        camera: &Camera,
        is_focused: bool,
        feed: &mut impl FnMut(&mut Ui, &Camera, Rect),
    ) -> (bool, bool) {
        let radius = t.radius("surface");
        let ink = t.color("terminal-foreground");
        let painter = ui.painter_at(tile);
        painter.rect_filled(tile, radius, t.color("terminal"));
        let away = camera.state == CameraState::Offline;
        let asleep = camera.state == CameraState::Asleep;
        if away {
            icons::paint(&painter, tile.center(), Icon::VideoOff, 24.0, ink.gamma_multiply(0.5));
        } else {
            let mut child = ui.new_child(UiBuilder::new().max_rect(tile).id_salt(("camera-feed", &camera.id)));
            child.set_clip_rect(tile.intersect(ui.clip_rect()));
            match camera.poster.as_deref().filter(|_| asleep) {
                // asleep, its poster contained in the tile
                Some(uri) => {
                    child.put(
                        tile,
                        egui::Image::new(uri.to_owned())
                            .maintain_aspect_ratio(true)
                            .fit_to_exact_size(tile.size()),
                    );
                }
                // the tile names and states the feed itself, so a player in it leaves out its controls
                None => super::with_video_controls(&mut child, false, |ui| feed(ui, camera, tile)),
            }
            if asleep {
                // its poster or last picture at 60 percent over the tile's ground
                painter.rect_filled(tile, radius, t.color_at("terminal", 0.4));
            }
        }
        let mut woke = false;
        if asleep {
            if self.wakeable {
                woke = self.wake_button(ui, t, id, tile, camera);
            } else {
                icons::paint(&painter, tile.center(), Icon::Moon, 24.0, ink.gamma_multiply(0.6));
            }
        }

        let name = self.words.enlarge.replace("{name}", &camera.name);
        let mut pressed = false;
        // the whole tile as the button, for a feed that takes no presses of its own
        if self.focusable && !camera.own_presses && !(asleep && self.wakeable) {
            let press = ui.interact(tile, id.with(("tile", &camera.id)), Sense::click());
            press.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, is_focused, &name));
            if press.hovered() {
                painter.rect_filled(tile, radius, ink.gamma_multiply(0.05));
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if press.has_focus() {
                painter.rect_stroke(
                    tile,
                    radius,
                    Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                    StrokeKind::Inside,
                );
            }
            pressed = press.clicked();
        }

        // the state at the top start: its dot, breathing while recording, or a spinner
        let lead = if camera.state == CameraState::Connecting {
            12.0
        } else {
            6.0
        };
        let state = chip(
            ui,
            t,
            &painter,
            tile.min + vec2(8.0, 8.0),
            lead,
            self.words.state(camera.state),
            false,
        );
        let mark = pos2(state.left() + 6.0 + lead / 2.0, state.center().y);
        match camera.state {
            CameraState::Connecting => super::spinner(ui, &painter, mark, 5.0, ink),
            other => {
                let (key, share) = match other {
                    CameraState::Live => ("good", 1.0),
                    CameraState::Recording => ("critical", breath(ui)),
                    // offline and asleep alike stand quiet
                    _ => ("faint", 1.0),
                };
                painter.circle_filled(mark, 3.0, t.color(key).gamma_multiply(share));
            }
        }

        // at the top end: the small button that takes a feed with its own presses large, then
        // the count of what the finder sees
        let mut end = tile.right() - 8.0;
        if self.focusable && camera.own_presses {
            let side = t.density("control-xs");
            let at = Rect::from_min_size(pos2(end - side, tile.top() + 8.0), vec2(side, side));
            painter.rect_filled(at, t.radius("control").at_most(10), t.color_at("terminal", 0.7));
            let icon = if is_focused { Icon::Minimize2 } else { Icon::Maximize2 };
            let mut child = ui.new_child(UiBuilder::new().max_rect(at).id_salt(("camera-enlarge", &camera.id)));
            let button = child.add(IconButton::new(icon, &name).xs().on_picture(true));
            pressed |= button.clicked();
            end = at.left() - 4.0;
        }
        if let Some(count) = camera.detections.filter(|count| *count > 0 && !away) {
            let phrase = if count == 1 {
                &self.words.detection
            } else {
                &self.words.detections
            };
            let figure = locale_number(count as f64);
            let said = phrase.replace("{count}", &figure);
            // the phrase where it fits beside the state 8 apart, the figure alone where only that
            // does, nothing where neither does
            let room = end - (state.right() + GAP);
            let fitting = [said.as_str(), figure.as_str()]
                .into_iter()
                .find(|words| chip_width(ui, t, 12.0, words) <= room);
            if let Some(words) = fitting {
                let rect = chip(ui, t, &painter, pos2(end, tile.top() + 8.0), 12.0, words, true);
                icons::paint(
                    &painter,
                    pos2(rect.left() + 6.0 + 6.0, rect.center().y),
                    Icon::ScanEye,
                    12.0,
                    ink,
                );
            }
        }

        // the name at the foot, on a fade from terminal/85 up to nothing
        let label = WidgetText::from(
            RichText::new(&camera.name)
                .size(t.text("xs").size)
                .line_height(Some(t.text("xs").line_height))
                .variation("wght", t.weight(Weight::Medium))
                .color(ink),
        );
        let mut job = (*label.into_layout_job(ui.style(), egui::FontSelection::Default, egui::Align::Min)).clone();
        job.wrap.max_width = (tile.width() - 16.0).max(0.0);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        job.wrap.overflow_character = Some('\u{2026}');
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let foot = Rect::from_min_max(
            pos2(tile.left(), tile.bottom() - 6.0 - galley.size().y - 16.0),
            tile.max,
        );
        fade(&painter, foot, t.color_at("terminal", 0.85));
        let name_at = pos2(tile.left() + 8.0, tile.bottom() - 6.0 - galley.size().y);
        let name_end = name_at.x + galley.size().x;
        let line = name_at.y + galley.size().y / 2.0;
        painter.galley(name_at, galley, Color32::PLACEHOLDER);
        self.facts(ui, t, &painter, camera, name_end + 6.0..=tile.right() - 8.0, line);

        // the square corners the feed and the fade drew go back to the page's ground, as
        // `overflow-hidden` rounds them; then the ring outside the edge
        super::video_player::cut_corners(&painter, tile, radius, t.color("background"));
        if camera.alert {
            ui.painter()
                .rect_stroke(tile, radius, Stroke::new(2.0, t.color("critical")), StrokeKind::Outside);
        }
        (pressed, woke)
    }

    /// The button over an asleep camera's picture that wakes it: on terminal/75 (terminal/90 under
    /// the pointer), rounded by radius-control, padded 12 across and 6 down, a moon 16 square and
    /// the words at text.sm, at most 90 percent of the tile wide; true when pressed.
    fn wake_button(&self, ui: &mut Ui, t: &Tokens, id: Id, tile: Rect, camera: &Camera) -> bool {
        let said = self.words.wake.replace("{name}", &camera.name);
        let ink = t.color("terminal-foreground");
        let spec = t.text("sm");
        let most = tile.width() * 0.9 - 12.0 - 16.0 - 8.0 - 12.0;
        let galley = WidgetText::from(
            RichText::new(&said)
                .size(spec.size)
                .line_height(Some(spec.line_height))
                .color(ink),
        )
        .into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            most.max(0.0),
            egui::FontId::proportional(spec.size),
        );
        let size = vec2(
            12.0 + 16.0 + 8.0 + galley.size().x + 12.0,
            galley.size().y.max(16.0) + 12.0,
        );
        let rect = Rect::from_center_size(tile.center(), size);
        let press = ui.interact(rect, id.with(("wake", &camera.id)), Sense::click());
        press.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &said));
        let painter = ui.painter_at(tile);
        let ground = if press.hovered() { 0.9 } else { 0.75 };
        painter.rect_filled(rect, t.radius("control"), t.color_at("terminal", ground));
        if press.has_focus() {
            painter.rect_stroke(
                rect,
                t.radius("control"),
                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                StrokeKind::Outside,
            );
        }
        if press.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        icons::paint(
            &painter,
            pos2(rect.left() + 12.0 + 8.0, rect.center().y),
            Icon::Moon,
            16.0,
            ink,
        );
        painter.galley(
            pos2(rect.left() + 12.0 + 16.0 + 8.0, rect.center().y - galley.size().y / 2.0),
            galley,
            ink,
        );
        press.clicked()
    }

    /// The camera's facts after its name, ending 8 from the tile's edge: each a chip on
    /// terminal/70 padded 6 across and 2 down, rounded by radius-mini, its icon 12 square 4 before
    /// its value at text.2xs 450, 4 apart; as many whole ones from the first as the room holds,
    /// standing at its end. Each says its label and value to a screen reader, its label on hover.
    fn facts(
        &self,
        ui: &mut Ui,
        t: &Tokens,
        painter: &Painter,
        camera: &Camera,
        room: std::ops::RangeInclusive<f32>,
        line: f32,
    ) {
        if camera.facts.is_empty() {
            return;
        }
        let ink = t.color("terminal-foreground");
        let chips: Vec<(&CameraFact, std::sync::Arc<egui::Galley>, f32)> = camera
            .facts
            .iter()
            .map(|fact| {
                let galley = tiny(ui, t, &fact.value, ink);
                let lead = if fact.icon.is_some() { 12.0 + 4.0 } else { 0.0 };
                let width = 6.0 + lead + galley.size().x + 6.0;
                (fact, galley, width)
            })
            .collect();
        let space = room.end() - room.start();
        let mut used = 0.0;
        let mut shown = 0;
        for (i, (_, _, width)) in chips.iter().enumerate() {
            let next = used + width + if i > 0 { 4.0 } else { 0.0 };
            if next > space {
                break;
            }
            used = next;
            shown = i + 1;
        }
        let mut x = room.end() - used;
        for (fact, galley, width) in chips.into_iter().take(shown) {
            let rect = Rect::from_min_size(
                pos2(x, line - (galley.size().y + 4.0) / 2.0),
                vec2(width, galley.size().y + 4.0),
            );
            painter.rect_filled(rect, t.radius("mini"), t.color_at("terminal", 0.7));
            let mut at = rect.left() + 6.0;
            if let Some(icon) = fact.icon {
                icons::paint(painter, pos2(at + 6.0, rect.center().y), icon, 12.0, ink);
                at += 12.0 + 4.0;
            }
            painter.galley(pos2(at, rect.top() + 2.0), galley, Color32::PLACEHOLDER);
            let said = format!("{} {}", fact.label, fact.value);
            let hover = ui.interact(
                rect,
                ui.scope_id().with(("camera-fact", &camera.id, &fact.id)),
                Sense::hover(),
            );
            hover.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &said));
            let _ = hover.on_hover_text(&fact.label);
            x += width + 4.0;
        }
    }
}

/// The first place a `span` by `span` tile fits, row by row, growing the rows as it goes.
fn first_free(taken: &mut Vec<Vec<bool>>, columns: usize, span: usize) -> (usize, usize) {
    let span = span.min(columns);
    let mut row = 0;
    loop {
        while taken.len() < row + span {
            taken.push(vec![false; columns]);
        }
        for column in 0..=columns - span {
            if (row..row + span).all(|r| (column..column + span).all(|c| !taken[r][c])) {
                return (row, column);
            }
        }
        row += 1;
    }
}

/// A chip at the tile's top on terminal/70, padded 6 across and 2 down: `lead` wide of room for
/// its dot or icon, then its words; standing from `at` to the end with `end`.
#[allow(clippy::too_many_arguments)]
fn chip(ui: &Ui, t: &Tokens, painter: &Painter, at: egui::Pos2, lead: f32, words: &str, end: bool) -> Rect {
    let galley = tiny(ui, t, words, t.color("terminal-foreground"));
    let size = vec2(6.0 + lead + 6.0 + galley.size().x + 6.0, galley.size().y + 4.0);
    let rect = if end {
        Rect::from_min_size(pos2(at.x - size.x, at.y), size)
    } else {
        Rect::from_min_size(at, size)
    };
    painter.rect_filled(rect, t.radius("mini"), t.color_at("terminal", 0.7));
    painter.galley(
        pos2(rect.left() + 6.0 + lead + 6.0, rect.top() + 2.0),
        galley,
        Color32::PLACEHOLDER,
    );
    rect
}

/// How wide `chip` draws `words` with `lead` of room before them.
fn chip_width(ui: &Ui, t: &Tokens, lead: f32, words: &str) -> f32 {
    6.0 + lead + 6.0 + tiny(ui, t, words, Color32::PLACEHOLDER).size().x + 6.0
}

/// Words at text.2xs 450, laid out on one line.
fn tiny(ui: &Ui, t: &Tokens, words: &str, ink: Color32) -> std::sync::Arc<egui::Galley> {
    let spec = t.text("2xs");
    WidgetText::from(
        RichText::new(words)
            .size(spec.size)
            .line_height(Some(spec.line_height))
            .variation("wght", t.weight(Weight::Medium))
            .color(ink),
    )
    .into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        egui::FontId::proportional(spec.size),
    )
}

/// The recording dot's breath: 1 to 0.5 and back over two seconds, as `animate-pulse`; held at 1
/// while motion is off.
fn breath(ui: &Ui) -> f32 {
    if super::sign_in_art::still(ui) {
        return 1.0;
    }
    ui.ctx().request_repaint();
    let phase = (ui.input(|i| i.time) as f32 * std::f32::consts::PI).cos() * 0.5 + 0.5;
    0.5 + 0.5 * phase
}

/// A fade from nothing at the top of `rect` to `color` at its foot.
fn fade(painter: &Painter, rect: Rect, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(rect.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(rect.right_bottom(), color);
    mesh.colored_vertex(rect.left_bottom(), color);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}
