//! A call's parts, after sokkel-ui's `Patterns/Call tile`, `Call stage` and `Call bar` stories.

use eframe::egui::{self, Ui, vec2};
use sokkel_egui::{
    CallBar, CallBarItem, CallBarMenu, CallBarPlacement, CallBarResponse, CallBarShortcuts, CallDevice, CallDeviceList,
    CallStage, CallTile, Columns, Icon, KindColor, TextRole, tokens,
};

use super::portraits::picture_of;
use super::wall::harbor_dusk;
use super::{State, section};

/// A tile for a person, their picture when they have set one.
fn tile(name: &str, username: &str) -> CallTile<'static> {
    let tile = CallTile::new(name);
    match picture_of(username) {
        Some(picture) => tile.image(picture),
        None => tile,
    }
}

/// Tiles in `count` columns at least `min` wide, 8 apart, as the web's `Columns gap="sm"`.
fn grid(ui: &mut Ui, count: usize, min: f32, tiles: Vec<CallTile<'static>>) {
    let mut tiles: Vec<Option<CallTile<'static>>> = tiles.into_iter().map(Some).collect();
    Columns::new(count)
        .min(min)
        .gap(8.0)
        .show(ui, tiles.len(), |ui, index, _| {
            if let Some(tile) = tiles[index].take() {
                ui.add(tile);
            }
        });
}

pub fn picture(_: &mut State, ui: &mut Ui) {
    grid(ui, 2, 160.0, vec![tile("Grace Holm", "grace")]);
}

pub fn marks(_: &mut State, ui: &mut Ui) {
    grid(
        ui,
        2,
        160.0,
        vec![
            tile("Linus Dahl", "linus").muted(true),
            tile("Margaret Lund", "margaret").hand_raised(true).muted(true),
        ],
    );
}

pub fn colors(_: &mut State, ui: &mut Ui) {
    grid(
        ui,
        4,
        120.0,
        vec![
            tile("Ada Berg", "ada").color(KindColor::Blue),
            tile("Grace Holm", "grace").color(KindColor::Violet),
            tile("Linus Dahl", "nobody").color(KindColor::Green).muted(true),
            tile("Margaret Lund", "margaret").color(KindColor::Pink),
        ],
    );
}

pub fn speaking(_: &mut State, ui: &mut Ui) {
    grid(
        ui,
        2,
        160.0,
        vec![
            tile("Grace Holm", "grace").color(KindColor::Violet).speaking(true),
            CallTile::new("Linus Dahl").speaking(true).video(harbor_dusk),
        ],
    );
}

pub fn sizes(_: &mut State, ui: &mut Ui) {
    grid(
        ui,
        4,
        120.0,
        vec![
            tile("Ada", "ada"),
            tile("Grace Holm", "grace"),
            tile("Linus Dahl", "linus"),
            tile("Margaret Lund", "margaret"),
        ],
    );
}

pub fn video(_: &mut State, ui: &mut Ui) {
    grid(ui, 2, 160.0, vec![CallTile::new("Grace Holm").video(harbor_dusk)]);
}

/// A call in Tidevann, as the web's `fixtures/call`: the state a call bar toggles, held as a call
/// app would hold it.
#[derive(Clone, Debug)]
pub struct CallState {
    pub muted: bool,
    pub camera_off: bool,
    pub sharing: bool,
    pub hand_raised: bool,
    pub captions: bool,
    pub grid: bool,
    pub microphone: String,
    pub speaker: String,
    pub camera: String,
    /// The reactions given, oldest first.
    pub given: Vec<String>,
    pub left: bool,
    pub menu: Option<CallBarMenu>,
}

impl Default for CallState {
    fn default() -> Self {
        Self {
            muted: false,
            camera_off: false,
            sharing: false,
            hand_raised: false,
            captions: false,
            grid: true,
            microphone: "mic-built-in".into(),
            speaker: "out-built-in".into(),
            camera: "cam-built-in".into(),
            given: Vec::new(),
            left: false,
            menu: None,
        }
    }
}

impl CallState {
    fn microphones(&self) -> Vec<CallDeviceList> {
        vec![
            CallDeviceList {
                id: "microphones".into(),
                label: "Microphone".into(),
                devices: vec![
                    CallDevice::new("mic-built-in", "Built-in microphone"),
                    CallDevice::new("mic-desk", "Desk microphone (USB)"),
                    CallDevice::new("mic-headset", "Headset microphone"),
                ],
                selected: Some(self.microphone.clone()),
            },
            CallDeviceList {
                id: "speakers".into(),
                label: "Speaker".into(),
                devices: vec![
                    CallDevice::new("out-built-in", "Built-in speakers"),
                    CallDevice::new("out-headset", "Headset"),
                ],
                selected: Some(self.speaker.clone()),
            },
        ]
    }

    fn cameras(&self) -> Vec<CallDeviceList> {
        vec![CallDeviceList {
            id: "cameras".into(),
            label: "Camera".into(),
            devices: vec![
                CallDevice::new("cam-built-in", "Built-in camera"),
                CallDevice::new("cam-desk", "Desk camera (USB)"),
            ],
            selected: Some(self.camera.clone()),
        }]
    }

    fn more(&self) -> Vec<CallBarItem> {
        vec![
            CallBarItem::new("captions", "Captions")
                .icon(Icon::Captions)
                .checked(self.captions),
            CallBarItem::new("grid", "Show everyone")
                .icon(Icon::LayoutGrid)
                .checked(self.grid),
        ]
    }

    /// The bar that changes this call: every control offered.
    fn bar(&mut self, ui: &mut Ui, id: &str, placement: CallBarPlacement, shortcuts: bool) {
        let microphones = self.microphones();
        let cameras = self.cameras();
        let more = self.more();
        let mut menu = self.menu;
        let mut bar = CallBar::new(("story-call-bar", id))
            .microphone(self.muted)
            .microphones(&microphones)
            .camera(self.camera_off)
            .cameras(&cameras)
            .share(self.sharing)
            .react(true)
            .hand(self.hand_raised)
            .more(&more)
            .leave(true)
            .placement(placement)
            .open_menu(&mut menu);
        if shortcuts {
            bar = bar.shortcuts(CallBarShortcuts::default());
        }
        let asked = bar.show(ui);
        self.menu = menu;
        self.take(asked);
    }

    fn take(&mut self, asked: CallBarResponse) {
        if let Some(muted) = asked.muted {
            self.muted = muted;
        }
        if let Some(off) = asked.camera_off {
            self.camera_off = off;
        }
        if let Some(sharing) = asked.sharing {
            self.sharing = sharing;
        }
        if let Some(raised) = asked.hand_raised {
            self.hand_raised = raised;
        }
        if let Some((emoji, _)) = asked.reaction {
            self.given.push(emoji);
        }
        if let Some((list, device)) = asked.device {
            match list.as_str() {
                "microphones" => self.microphone = device,
                "speakers" => self.speaker = device,
                _ => self.camera = device,
            }
        }
        match asked.more.as_deref() {
            Some("captions") => self.captions = !self.captions,
            Some("grid") => self.grid = !self.grid,
            _ => {}
        }
        if asked.leave {
            self.left = true;
        }
    }

    /// What the call is now, said under the bar.
    fn said(&self) -> String {
        if self.left {
            return "Left the call".into();
        }
        let mut said = format!(
            "{}, camera {}",
            if self.muted { "Muted" } else { "Speaking" },
            if self.camera_off { "off" } else { "on" }
        );
        if !self.given.is_empty() {
            said.push_str(&format!(", gave {}", self.given.join(" ")));
        }
        said
    }
}

/// The story's call, started as `start` leaves it the first time.
fn call<'s>(state: &'s mut State, key: &'static str, start: impl FnOnce(&mut CallState)) -> &'s mut CallState {
    state.calls.entry(key).or_insert_with(|| {
        let mut call = CallState::default();
        start(&mut call);
        call
    })
}

/// A bar whose every control changes the call it shows, `room` above it for a menu it opens, and
/// the call said under it.
fn live(ui: &mut Ui, call: &mut CallState, key: &str, room: f32, placement: CallBarPlacement) {
    let t = tokens(ui.ctx());
    ui.add_space(room);
    call.bar(ui, key, placement, false);
    ui.add_space(8.0);
    ui.vertical_centered(|ui| {
        ui.label(TextRole::Help.rich(&t, call.said()).color(t.color("muted-foreground")));
    });
}

pub fn bar_plain(state: &mut State, ui: &mut Ui) {
    let call = call(state, "plain", |_| {});
    live(ui, call, "plain", 56.0, CallBarPlacement::Floating);
}

pub fn bar_off(state: &mut State, ui: &mut Ui) {
    let call = call(state, "off", |call| {
        call.muted = true;
        call.camera_off = true;
        call.sharing = true;
        call.hand_raised = true;
    });
    live(ui, call, "off", 56.0, CallBarPlacement::Floating);
}

pub fn bar_devices(state: &mut State, ui: &mut Ui) {
    let call = call(state, "devices", |call| call.menu = Some(CallBarMenu::Microphone));
    live(ui, call, "devices", 288.0, CallBarPlacement::Floating);
}

pub fn bar_reactions(state: &mut State, ui: &mut Ui) {
    let call = call(state, "reactions", |call| call.menu = Some(CallBarMenu::Reactions));
    live(ui, call, "reactions", 56.0, CallBarPlacement::Floating);
}

pub fn bar_more(state: &mut State, ui: &mut Ui) {
    let call = call(state, "more", |call| {
        call.menu = Some(CallBarMenu::More);
        call.captions = true;
    });
    live(ui, call, "more", 160.0, CallBarPlacement::Floating);
}

pub fn bar_narrow(state: &mut State, ui: &mut Ui) {
    for (key, width, title) in [
        ("mid", 480.0, "Under 576: share and raise hand in more"),
        ("narrow", 360.0, "Under 416: the device lists in more too, Leave round"),
    ] {
        section(ui, title);
        let call = call(state, key, |call| call.sharing = true);
        ui.allocate_ui(vec2(width, 120.0), |ui| {
            ui.vertical(|ui| live(ui, call, key, 8.0, CallBarPlacement::Floating));
        });
    }
}

pub fn bar_docked(state: &mut State, ui: &mut Ui) {
    let call = call(state, "docked", |_| {});
    live(ui, call, "docked", 56.0, CallBarPlacement::Docked);
}

/// A tile for each person on the call, the person calling first as You.
fn people(call: &CallState) -> Vec<CallTile<'static>> {
    let mut you = CallTile::new("You").muted(call.muted).hand_raised(call.hand_raised);
    if !call.camera_off
        && let Some(picture) = picture_of("grace")
    {
        you = you.image(picture);
    }
    let others = [
        ("Ada Berg", "ada", false),
        ("Linus Dahl", "linus", false),
        ("Margaret Lund", "margaret", true),
    ];
    let shown = if call.grid { &others[..] } else { &others[..1] };
    std::iter::once(you)
        .chain(shown.iter().map(|(name, user, muted)| tile(name, user).muted(*muted)))
        .collect()
}

/// The last reaction given, at the stage's top end, and captions at its foot when on.
fn call_overlay(call: &CallState) -> impl FnOnce(&mut Ui) + 'static {
    let last = call.given.last().cloned();
    let captions = call.captions;
    move |ui: &mut Ui| {
        let t = tokens(ui.ctx());
        let stage = ui.max_rect();
        if let Some(emoji) = last {
            ui.painter().text(
                egui::pos2(stage.right() - 20.0, stage.top() + 16.0),
                egui::Align2::RIGHT_TOP,
                emoji.trim_end_matches('\u{fe0f}'),
                egui::FontId::proportional(t.text("emoji").size),
                t.color("foreground"),
            );
        }
        if captions {
            let line = egui::WidgetText::from(
                TextRole::Body.rich(&t, "grace: the nightly-export run is back to green since this morning."),
            )
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                stage.width() - 64.0,
                TextRole::Body.font(&t),
            );
            let at = egui::Rect::from_center_size(
                egui::pos2(stage.center().x, stage.bottom() - 72.0 - line.size().y / 2.0),
                line.size() + vec2(16.0, 4.0),
            );
            ui.painter()
                .rect_filled(at, t.radius("control"), t.color_at("terminal", 0.8));
            ui.painter()
                .galley(at.min + vec2(8.0, 2.0), line, t.color("terminal-foreground"));
        }
    }
}

pub fn bar_over_a_call(state: &mut State, ui: &mut Ui) {
    let call = call(state, "over", |call| {
        call.captions = true;
        call.given.push("\u{1f44d}".into());
    });
    let tiles = people(call);
    let overlay = call_overlay(call);
    CallStage::new("story-over-a-call", tiles)
        .overlay(overlay)
        .show_with_bar(ui, |ui| call.bar(ui, "over", CallBarPlacement::Floating, true));
}

pub fn stage_two(_: &mut State, ui: &mut Ui) {
    CallStage::new(
        "story-stage-two",
        vec![tile("Ada Berg", "ada"), tile("Grace Holm", "grace").muted(true)],
    )
    .show(ui);
}

pub fn stage_with_bar(state: &mut State, ui: &mut Ui) {
    let tiles = vec![
        tile("Ada Berg", "ada"),
        tile("Grace Holm", "grace").muted(true),
        tile("Linus Dahl", "linus").hand_raised(true),
        tile("Margaret Lund", "margaret").muted(true),
    ];
    let call = call(state, "stage", |_| {});
    CallStage::new("story-stage-bar", tiles).show_with_bar(ui, |ui| {
        let asked = CallBar::new("story-stage-bar")
            .microphone(call.muted)
            .leave(true)
            .show(ui);
        call.take(asked);
    });
}

pub fn stage_filled(state: &mut State, ui: &mut Ui) {
    let names = [
        ("Ada Berg", "ada"),
        ("Grace Holm", "grace"),
        ("Linus Dahl", "linus"),
        ("Margaret Lund", "margaret"),
    ];
    let tiles: Vec<CallTile<'static>> = (0..10)
        .map(|at| {
            let (name, user) = names[at % names.len()];
            let tile = tile(name, user).muted(at % 3 == 1);
            if at % 4 == 3 { tile.color(KindColor::Teal) } else { tile }
        })
        .collect();
    let call = call(state, "filled", |call| call.captions = true);
    let overlay = call_overlay(call);
    ui.allocate_ui(vec2(ui.available_width(), 400.0), |ui| {
        CallStage::new("story-stage-filled", tiles)
            .fill(true)
            .overlay(overlay)
            .show_with_bar(ui, |ui| call.bar(ui, "filled", CallBarPlacement::Floating, false));
    });
}
