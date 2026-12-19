//! The controls of a call, after sokkel-ui's `CallBar`.

use egui::{
    Color32, CornerRadius, Id, Key, KeyboardShortcut, Modifiers, Popup, PopupCloseBehavior, Rect, RectAlign, Response,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use super::{KeyBinding, QUICK_REACTIONS, ReactionBar, ReactionBarWords};
use crate::{Icon, TextRole, Tokens, icons, tokens};

/// One input or output a call can use: a microphone, a camera, a speaker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallDevice {
    pub id: String,
    pub label: String,
}

impl CallDevice {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// A list of devices of one kind under its heading, the chosen one checked: the microphones, or
/// the speakers. A choice comes back in [`CallBarResponse::device`] with the list's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallDeviceList {
    pub id: String,
    /// The list's heading in the menu, such as Microphone or Speaker.
    pub label: String,
    pub devices: Vec<CallDevice>,
    /// The id of the device in use.
    pub selected: Option<String>,
}

/// A row the app adds to the bar's more menu: captions, a layout, settings. Pressed, its id comes
/// back in [`CallBarResponse::more`].
#[derive(Clone, Debug)]
pub struct CallBarItem {
    pub id: String,
    pub label: String,
    pub icon: Option<Icon>,
    /// On or off, for a row that toggles, drawn with a check.
    pub checked: Option<bool>,
    pub disabled: bool,
}

impl CallBarItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            checked: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A row that toggles, checked while on.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The bar's menus and its reactions, one open at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallBarMenu {
    Microphone,
    Camera,
    Reactions,
    More,
}

/// Where the bar stands: a round bar on a popup's look over the call's picture, or a strip docked
/// across its foot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CallBarPlacement {
    #[default]
    Floating,
    Docked,
}

/// The keys that turn the microphone and the camera on and off; `None` leaves one unbound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallBarShortcuts {
    pub microphone: Option<KeyboardShortcut>,
    pub camera: Option<KeyboardShortcut>,
}

/// Mod+D for the microphone and Mod+E for the camera, Mod being Cmd on a Mac and Ctrl elsewhere,
/// as the web's `CALL_BAR_SHORTCUTS`.
pub const CALL_BAR_SHORTCUTS: CallBarShortcuts = CallBarShortcuts {
    microphone: Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::D)),
    camera: Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::E)),
};

impl Default for CallBarShortcuts {
    fn default() -> Self {
        CALL_BAR_SHORTCUTS
    }
}

/// The words a call bar says, English by default, as the web's `CALL_BAR_WORDS`.
#[derive(Clone, Debug)]
pub struct CallBarWords {
    /// The bar's name.
    pub label: String,
    pub mute: String,
    pub unmute: String,
    /// The name of the microphone's chevron, which opens its devices.
    pub microphone_devices: String,
    pub camera_off: String,
    pub camera_on: String,
    /// The name of the camera's chevron, which opens its devices.
    pub camera_devices: String,
    /// The microphone's and the camera's rows in the more menu, in a narrow room.
    pub microphone: String,
    pub camera: String,
    pub share: String,
    pub reactions: String,
    pub raise_hand: String,
    pub more: String,
    pub leave: String,
    /// The shortcuts dialog's heading and rows for the bound keys (`offer_bindings`).
    pub shortcut_group: String,
    pub shortcut_microphone: String,
    pub shortcut_camera: String,
    /// The reaction bar's words; its label is `reactions` unless given.
    pub reaction_bar: Option<ReactionBarWords>,
}

impl Default for CallBarWords {
    fn default() -> Self {
        Self {
            label: "Call controls".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            microphone_devices: "Microphone settings".into(),
            camera_off: "Turn off camera".into(),
            camera_on: "Turn on camera".into(),
            camera_devices: "Camera settings".into(),
            microphone: "Microphone".into(),
            camera: "Camera".into(),
            share: "Share screen".into(),
            reactions: "Reactions".into(),
            raise_hand: "Raise hand".into(),
            more: "More options".into(),
            leave: "Leave".into(),
            shortcut_group: "Call".into(),
            shortcut_microphone: "Mute or unmute".into(),
            shortcut_camera: "Turn the camera on or off".into(),
            reaction_bar: None,
        }
    }
}

/// What the bar was asked this frame: each the state a press (or a key) asks for, as the web's
/// callbacks are called with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CallBarResponse {
    pub muted: Option<bool>,
    pub camera_off: Option<bool>,
    pub sharing: Option<bool>,
    pub hand_raised: Option<bool>,
    /// A reaction given: its emoji and its English name.
    pub reaction: Option<(String, String)>,
    /// A device chosen: its list's id and its own.
    pub device: Option<(String, String)>,
    /// An app's row in more pressed: its id.
    pub more: Option<String>,
    pub leave: bool,
    /// The menu open after this frame.
    pub open_menu: Option<CallBarMenu>,
}

/// How much the room holds: everything; share and raise hand moved into more; the device lists
/// moved there too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Room {
    Wide,
    Mid,
    Narrow,
}

/// The room's widths below which the bar moves controls into more (36rem and 26rem).
pub const CALL_BAR_MID_ROOM: f32 = 576.0;
pub const CALL_BAR_NARROW_ROOM: f32 = 416.0;
/// The bar's menus stand this far from their trigger, clear of the bar's pad and edge.
const MENU_OFFSET: f32 = 12.0;
/// The floating bar's pad, and the room between its tray and its controls.
const PAD: f32 = 6.0;
/// Between the controls.
const GAP: f32 = 8.0;
/// The docked strip's pad across and down.
const DOCK_X: f32 = 12.0;
const DOCK_Y: f32 = 8.0;
/// The devices chevron's width, and below md.
const CHEVRON: f32 = 24.0;
const CHEVRON_PHONE: f32 = 32.0;
/// Leave's pad across in a wide room, and between its icon and its word.
const LEAVE_PAD: f32 = 16.0;
const LEAVE_GAP: f32 = 6.0;
/// A reaction's circle in the tray, and the room between them.
const REACTION: f32 = 36.0;
const REACTION_GAP: f32 = 2.0;

/// A shortcut as this device writes it: ⌘D on a Mac, Ctrl D elsewhere.
pub fn call_bar_keys(ctx: &egui::Context, shortcut: &KeyboardShortcut) -> String {
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    let m = shortcut.modifiers;
    let mut parts: Vec<&str> = Vec::new();
    if m.command || m.ctrl || m.mac_cmd {
        parts.push(if mac { "⌘" } else { "Ctrl" });
    }
    if m.alt {
        parts.push(if mac { "⌥" } else { "Alt" });
    }
    if m.shift {
        parts.push(if mac { "⇧" } else { "Shift" });
    }
    let key = shortcut.logical_key.symbol_or_name();
    parts.push(key);
    parts.join(if mac { "" } else { " " })
}

/// A key as the shortcuts dialog lists it: the letter or the key's name, with what is held.
fn key_binding(id: &str, shortcut: &KeyboardShortcut) -> KeyBinding {
    let name = shortcut.logical_key.name();
    let key = if name.chars().count() == 1 {
        name.to_lowercase()
    } else {
        name.to_owned()
    };
    let m = shortcut.modifiers;
    let mut binding = KeyBinding::new(id, key);
    binding.command = m.command || m.mac_cmd || m.ctrl;
    binding.shift = m.shift;
    binding.alt = m.alt;
    binding
}

/// A shortcut as `aria-keyshortcuts` names it: Meta on a Mac and Control elsewhere for the command
/// key, then Alt and Shift, then the key, joined by plus signs.
fn aria_keys(ctx: &egui::Context, shortcut: &KeyboardShortcut) -> String {
    let m = shortcut.modifiers;
    let mut held: Vec<String> = Vec::new();
    if m.command || m.mac_cmd || m.ctrl {
        held.push(
            if super::shortcuts::apple(ctx) {
                "Meta"
            } else {
                "Control"
            }
            .into(),
        );
    }
    if m.alt {
        held.push("Alt".into());
    }
    if m.shift {
        held.push("Shift".into());
    }
    let name = shortcut.logical_key.name();
    held.push(if name.chars().count() == 1 {
        name.to_uppercase()
    } else {
        name.to_owned()
    });
    held.join("+")
}

/// How a control looks: its paint's piece and state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Rest,
    Pressed,
    Open,
    Off,
}

/// The controls of a video or audio call, after sokkel-ui's `CallBar`: the microphone and the
/// camera, each a toggle with a chevron beside it opening the app's device lists with the chosen
/// one checked; share; reactions, a toggle that opens the [`ReactionBar`] in the bar's own surface
/// above its controls; raise hand; more, the app's own rows; and Leave. Each control is offered
/// only when its builder is called, and what a press asks for comes back in [`CallBarResponse`].
///
/// Every control is a circle `control-lg` across on the `muted` ground (a finger on a phone): a
/// muted microphone and a camera turned off on `critical/15` in `critical-ink`; sharing, a raised
/// hand and open reactions on `primary/12` in `primary-ink` ringed in `primary/60`; each named by
/// its word, said in the library's tooltip above it, with its keys for the microphone and the
/// camera while `shortcuts` are bound. Floating, the bar is on the popup's look, padded 6 and
/// fully round, its corners half a control and the pad while the tray is open; docked, a strip on
/// the background with a `border` rule along its top, padded 12 across and 8 down.
///
/// The bar measures its room: under 576 share and raise hand move into more as check items, and
/// under 416 the device lists follow as submenus and Leave is round with its icon alone. One menu
/// is open at a time, 12 above its trigger. Left and Right move between the controls, stopping at
/// the ends; the tray gives its first reaction the focus as it opens; Escape closes the open menu or
/// the tray with the focus back on its trigger.
#[must_use = "show it with `.show(ui)`"]
pub struct CallBar<'a> {
    id_salt: Id,
    muted: Option<bool>,
    microphones: &'a [CallDeviceList],
    camera_off: Option<bool>,
    cameras: &'a [CallDeviceList],
    sharing: Option<bool>,
    react: bool,
    reactions: Option<&'a [(&'a str, &'a str)]>,
    recent: &'a [String],
    hand_raised: Option<bool>,
    more: &'a [CallBarItem],
    leave: bool,
    open_menu: Option<&'a mut Option<CallBarMenu>>,
    default_open_menu: Option<CallBarMenu>,
    placement: CallBarPlacement,
    shortcuts: Option<CallBarShortcuts>,
    words: CallBarWords,
}

impl<'a> CallBar<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            muted: None,
            microphones: &[],
            camera_off: None,
            cameras: &[],
            sharing: None,
            react: false,
            reactions: None,
            recent: &[],
            hand_raised: None,
            more: &[],
            leave: false,
            open_menu: None,
            default_open_menu: None,
            placement: CallBarPlacement::Floating,
            shortcuts: None,
            words: CallBarWords::default(),
        }
    }

    /// Offers the microphone, muted or not, as the web's `muted` with `onMutedChange`.
    pub fn microphone(mut self, muted: bool) -> Self {
        self.muted = Some(muted);
        self
    }

    /// The microphone's device lists (the microphones, the speakers), from the chevron beside it.
    pub fn microphones(mut self, lists: &'a [CallDeviceList]) -> Self {
        self.microphones = lists;
        self
    }

    /// Offers the camera, off or not, as the web's `cameraOff` with `onCameraOffChange`.
    pub fn camera(mut self, off: bool) -> Self {
        self.camera_off = Some(off);
        self
    }

    /// The camera's device lists, from the chevron beside it.
    pub fn cameras(mut self, lists: &'a [CallDeviceList]) -> Self {
        self.cameras = lists;
        self
    }

    /// Offers share, sharing or not.
    pub fn share(mut self, sharing: bool) -> Self {
        self.sharing = Some(sharing);
        self
    }

    /// Offers the reactions toggle, as the web's `onReact`.
    pub fn react(mut self, react: bool) -> Self {
        self.react = react;
        self
    }

    /// The quick reactions the tray offers, each an emoji and its name; `QUICK_REACTIONS` by default.
    pub fn reactions(mut self, reactions: &'a [(&'a str, &'a str)]) -> Self {
        self.reactions = Some(reactions);
        self
    }

    /// The emoji picked lately, heading the reactions' full list.
    pub fn recent(mut self, recent: &'a [String]) -> Self {
        self.recent = recent;
        self
    }

    /// Offers raise hand, raised or not.
    pub fn hand(mut self, raised: bool) -> Self {
        self.hand_raised = Some(raised);
        self
    }

    /// The app's rows in more.
    pub fn more(mut self, items: &'a [CallBarItem]) -> Self {
        self.more = items;
        self
    }

    /// Offers Leave.
    pub fn leave(mut self, leave: bool) -> Self {
        self.leave = leave;
        self
    }

    /// Which menu is open, held by the app, as the web's `openMenu` with `onOpenMenuChange`.
    pub fn open_menu(mut self, menu: &'a mut Option<CallBarMenu>) -> Self {
        self.open_menu = Some(menu);
        self
    }

    /// The menu open the first time the bar is drawn, while the bar holds it.
    pub fn default_open_menu(mut self, menu: Option<CallBarMenu>) -> Self {
        self.default_open_menu = menu;
        self
    }

    pub fn placement(mut self, placement: CallBarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the microphone's and the camera's keys while the bar is drawn: `CallBarShortcuts::default()`
    /// for Mod+D and Mod+E, or the app's own. A bound key is said in its control's tooltip and to a
    /// screen reader, listed in the shortcuts dialog under `words.shortcut_group`, and heard in a text
    /// field too.
    pub fn shortcuts(mut self, shortcuts: CallBarShortcuts) -> Self {
        self.shortcuts = Some(shortcuts);
        self
    }

    pub fn words(mut self, words: CallBarWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> CallBarResponse {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(self.id_salt);
        let mut out = CallBarResponse::default();
        // whether the last press was a key's or the pointer's, heard every pass, so the first
        // reaction the tray focuses wears a ring only when the tray was opened from the keys
        super::keyboard_last(&ctx);

        // the menu open: the app's, or the bar's own
        let own_id = id.with("menu");
        let first = id.with("drawn");
        let mut menu = match &self.open_menu {
            Some(held) => **held,
            None => {
                if ctx.data(|d| d.get_temp::<bool>(first)).is_none() {
                    ctx.data_mut(|d| d.insert_temp(own_id, self.default_open_menu));
                }
                ctx.data(|d| d.get_temp::<Option<CallBarMenu>>(own_id)).flatten()
            }
        };
        ctx.data_mut(|d| d.insert_temp(first, true));
        let was_menu = menu;

        // the keys, heard in a text field too
        let keys = self.shortcuts.unwrap_or(CallBarShortcuts {
            microphone: None,
            camera: None,
        });
        let mic_key = keys.microphone.filter(|_| self.shortcuts.is_some());
        let camera_key = keys.camera.filter(|_| self.shortcuts.is_some());
        // listed in the shortcuts dialog under the call's group, as the web's useShortcuts
        let offered: Vec<KeyBinding> = [
            (
                mic_key.filter(|_| self.muted.is_some()),
                "call-microphone",
                &self.words.shortcut_microphone,
            ),
            (
                camera_key.filter(|_| self.camera_off.is_some()),
                "call-camera",
                &self.words.shortcut_camera,
            ),
        ]
        .into_iter()
        .filter_map(|(key, binding, label)| {
            key.map(|key| {
                key_binding(binding, &key)
                    .label(label)
                    .group(&self.words.shortcut_group)
                    .in_fields(true)
            })
        })
        .collect();
        if !offered.is_empty() {
            super::shortcuts::offer_bindings(&ctx, offered);
        }
        if let (Some(key), Some(muted)) = (mic_key, self.muted)
            && ctx.input_mut(|i| i.consume_shortcut(&key))
        {
            out.muted = Some(!muted);
        }
        if let (Some(key), Some(off)) = (camera_key, self.camera_off)
            && ctx.input_mut(|i| i.consume_shortcut(&key))
        {
            out.camera_off = Some(!off);
        }

        let frame_width = ui.available_width();
        let room = if frame_width < CALL_BAR_NARROW_ROOM {
            Room::Narrow
        } else if frame_width < CALL_BAR_MID_ROOM {
            Room::Mid
        } else {
            Room::Wide
        };
        let inline = room == Room::Wide;
        let devices_inline = room != Room::Narrow;
        let moved_share = !inline && self.sharing.is_some();
        let moved_hand = !inline && self.hand_raised.is_some();
        let moved_mics = !devices_inline && self.muted.is_some() && !self.microphones.is_empty();
        let moved_cameras = !devices_inline && self.camera_off.is_some() && !self.cameras.is_empty();
        let moved_any = moved_share || moved_hand || moved_mics || moved_cameras;
        let has_more = !self.more.is_empty() || moved_any;
        let reacting = self.react && menu == Some(CallBarMenu::Reactions);

        // the controls' widths, in order
        let phone = super::is_phone(&ctx);
        let side = super::finger_tall(&ctx, &t, t.density("control-lg"));
        let chevron = if phone { CHEVRON_PHONE } else { CHEVRON };
        let mic_devices = devices_inline && !self.microphones.is_empty();
        let camera_devices = devices_inline && !self.cameras.is_empty();
        let leave_words = (self.leave && inline).then(|| {
            egui::WidgetText::from(TextRole::Action.rich(&t, &self.words.leave)).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Action.font(&t),
            )
        });
        let mut widths: Vec<f32> = Vec::new();
        if self.muted.is_some() {
            widths.push(side + if mic_devices { chevron } else { 0.0 });
        }
        if self.camera_off.is_some() {
            widths.push(side + if camera_devices { chevron } else { 0.0 });
        }
        if inline && self.sharing.is_some() {
            widths.push(side);
        }
        if self.react {
            widths.push(side);
        }
        if inline && self.hand_raised.is_some() {
            widths.push(side);
        }
        if has_more {
            widths.push(side);
        }
        if self.leave {
            widths.push(match &leave_words {
                Some(words) => (LEAVE_PAD * 2.0 + 16.0 + LEAVE_GAP + words.size().x).max(side),
                None => side,
            });
        }
        // the controls in rows 8 apart, wrapping only where the room cannot hold them in one
        let floating = self.placement == CallBarPlacement::Floating;
        let inset = if floating { PAD + 1.0 } else { 0.0 };
        let frame_pad_x = if floating { 0.0 } else { DOCK_X };
        let room_for_row = frame_width - 2.0 * frame_pad_x - 2.0 * inset;
        let mut lines: Vec<(usize, f32)> = Vec::new();
        for (i, width) in widths.iter().enumerate() {
            match lines.last_mut() {
                Some((_, line)) if *line + GAP + width <= room_for_row + 0.5 => *line += GAP + width,
                _ => lines.push((i, *width)),
            }
        }
        let row_width = lines.iter().map(|(_, w)| *w).fold(0.0, f32::max);
        let rows = lines.len().max(1) as f32;
        let rows_height = rows * side + (rows - 1.0) * GAP;
        let quick: Vec<(&str, &str)> = self.reactions.map_or_else(|| QUICK_REACTIONS.to_vec(), <[_]>::to_vec);
        let tray_width = (quick.len() + 1) as f32 * REACTION + quick.len() as f32 * REACTION_GAP;

        // the frame, the bar's surface and the rows in it
        let content_width = if reacting { row_width.max(tray_width) } else { row_width };
        let content_height = rows_height + if reacting { REACTION + PAD } else { 0.0 };
        let bar_size = vec2(content_width + 2.0 * inset, content_height + 2.0 * inset);
        let frame_pad_y = if floating { 0.0 } else { DOCK_Y };
        let rule = if floating { 0.0 } else { 1.0 };
        let (frame, _) =
            ui.allocate_exact_size(vec2(frame_width, bar_size.y + 2.0 * frame_pad_y + rule), Sense::hover());
        let painter = ui.painter().clone();
        if !floating {
            let paint = t.paint("call-bar.base.rest.frame");
            painter.rect_filled(frame, 0.0, super::ground(&t, "call-bar.base.rest.frame", "background"));
            let line = paint.and_then(|p| p.rule).unwrap_or_else(|| t.color("border"));
            painter.hline(frame.x_range(), frame.top() + 0.5, Stroke::new(1.0, line));
        }
        let room_rect = Rect::from_min_max(
            pos2(frame.left() + frame_pad_x, frame.top() + rule + frame_pad_y),
            pos2(frame.right() - frame_pad_x, frame.bottom() - frame_pad_y),
        );
        let bar = Rect::from_center_size(room_rect.center(), bar_size);
        let tray_corners = side / 2.0 + PAD;
        let bar_radius = if reacting { tray_corners } else { bar.height() / 2.0 };
        if floating {
            let radius = CornerRadius::same(bar_radius.round() as u8);
            painter.add(t.shadow("elevation-pop").as_shape(bar, radius));
            painter.rect(
                bar,
                radius,
                super::ground(&t, "call-bar.base.rest.bar", "popover"),
                Stroke::new(1.0, super::edge(&t, "call-bar.base.rest.bar", "border-strong")),
                StrokeKind::Inside,
            );
        }
        let toolbar = ui.interact(bar, id.with("toolbar"), Sense::hover());
        toolbar.widget_info(|| WidgetInfo::labeled(egui::Role::Toolbar, true, &self.words.label));

        // the tray: the reaction bar over the controls
        let content = bar.shrink(inset);
        let rows_top = content.bottom() - rows_height;
        let mut tray_rect = None;
        if reacting {
            let tray = Rect::from_center_size(
                pos2(content.center().x, content.top() + REACTION / 2.0),
                vec2(tray_width, REACTION),
            );
            tray_rect = Some(tray);
            // the first pass it is drawn, however it was opened, the first reaction takes the focus
            let opened = !ctx.data(|d| d.get_temp::<bool>(id.with("tray-drawn"))).unwrap_or(false);
            let mut words = self.words.reaction_bar.clone().unwrap_or_else(|| ReactionBarWords {
                label: self.words.reactions.clone(),
                ..Default::default()
            });
            if self.words.reaction_bar.is_none() {
                words.label = self.words.reactions.clone();
            }
            // a child of its own, so the bar's place in the page stays the frame's
            let mut tray_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(tray)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            let given = ReactionBar::new(id.with("tray"))
                .reactions(&quick)
                .recent(self.recent)
                .framed(false)
                .picker_offset(MENU_OFFSET)
                .picker_corners(tray_corners)
                .focus_first(opened)
                .words(words)
                .show(&mut tray_ui);
            if given.is_some() {
                out.reaction = given;
            }
        }
        ctx.data_mut(|d| d.insert_temp(id.with("tray-drawn"), reacting));

        // the controls, centered on the row
        let mut x = 0.0;
        let mut row_top = rows_top - side - GAP;
        let mut taken = 0;
        let mut controls: Vec<Response> = Vec::new();
        let mut reactions_toggle = None;
        let mut take = |width: f32| {
            // each row centered on its own
            if let Some((_, line)) = lines.iter().find(|(start, _)| *start == taken) {
                x = content.center().x - line / 2.0;
                row_top += side + GAP;
            }
            taken += 1;
            let rect = Rect::from_min_size(pos2(x, row_top), vec2(width, side));
            x += width + GAP;
            rect
        };

        // the microphone and the camera, each joined to its chevron
        for which in [CallBarMenu::Microphone, CallBarMenu::Camera] {
            let (state, lists, with_devices, on, off_icon, label, devices_label, key) = match which {
                CallBarMenu::Microphone => (
                    self.muted,
                    self.microphones,
                    mic_devices,
                    Icon::Mic,
                    Icon::MicOff,
                    if self.muted == Some(true) {
                        &self.words.unmute
                    } else {
                        &self.words.mute
                    },
                    &self.words.microphone_devices,
                    mic_key,
                ),
                _ => (
                    self.camera_off,
                    self.cameras,
                    camera_devices,
                    Icon::Video,
                    Icon::VideoOff,
                    if self.camera_off == Some(true) {
                        &self.words.camera_on
                    } else {
                        &self.words.camera_off
                    },
                    &self.words.camera_devices,
                    camera_key,
                ),
            };
            let Some(off) = state else { continue };
            let whole = take(side + if with_devices { chevron } else { 0.0 });
            let toggle_rect = Rect::from_min_size(whole.min, vec2(side, side));
            let toggle = ui.interact(toggle_rect, id.with((which as u8, "toggle")), Sense::click());
            toggle.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, label));
            // its key said to a screen reader, as the web's aria-keyshortcuts
            if let Some(key) = key {
                let said = aria_keys(&ctx, &key);
                ctx.accesskit_node_builder(toggle.id, |node| node.set_keyboard_shortcut(said));
            }
            let look = if off { Look::Off } else { Look::Rest };
            let joined = with_devices.then_some(whole);
            paint_control(ui, &t, &toggle, "control", look, joined, true);
            // the icon centered in the toggle's box, padded 4 at its start and 2 at its end when joined
            let nudge = if with_devices { 1.0 } else { 0.0 };
            let ink = control_ink(&t, "control", look, toggle.hovered());
            icons::paint(
                ui.painter(),
                toggle_rect.center() + vec2(nudge, 0.0),
                if off { off_icon } else { on },
                16.0,
                ink,
            );
            let keys_written = key.map(|key| call_bar_keys(&ctx, &key));
            tip(&toggle, label, keys_written.as_deref());
            if toggle.clicked() {
                match which {
                    CallBarMenu::Microphone => out.muted = Some(!off),
                    _ => out.camera_off = Some(!off),
                }
            }
            controls.push(toggle);
            if with_devices {
                let chevron_rect = Rect::from_min_max(pos2(toggle_rect.right(), whole.top()), whole.max);
                let trigger = ui.interact(chevron_rect, id.with((which as u8, "devices")), Sense::click());
                trigger.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, devices_label));
                let open = menu == Some(which);
                let look = if off {
                    Look::Off
                } else if open {
                    Look::Open
                } else {
                    Look::Rest
                };
                paint_control(ui, &t, &trigger, "devices", look, Some(whole), false);
                let ink = control_ink(&t, "devices", look, trigger.hovered());
                icons::paint(ui.painter(), chevron_rect.center(), Icon::ChevronUp, 14.0, ink);
                tip(&trigger, devices_label, None);
                let still_open = menu_popup(
                    ui,
                    &t,
                    &trigger,
                    open,
                    RectAlign::TOP_START,
                    tray_corners,
                    &device_rows_width(ui, &t, lists),
                    |ui| {
                        if let Some(chosen) = device_groups(ui, &t, trigger.id, lists) {
                            out.device = Some(chosen);
                        }
                    },
                );
                set_menu(&mut menu, which, still_open);
                controls.push(trigger);
            }
        }

        let press = |ui: &mut Ui,
                     controls: &mut Vec<Response>,
                     rect: Rect,
                     key: &str,
                     pressed: bool,
                     label: &str,
                     icon: Icon| {
            let hit = ui.interact(rect, id.with(key), Sense::click());
            hit.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, pressed, label));
            let look = if pressed { Look::Pressed } else { Look::Rest };
            paint_control(ui, &t, &hit, "control", look, None, true);
            icons::paint(
                ui.painter(),
                rect.center(),
                icon,
                16.0,
                control_ink(&t, "control", look, hit.hovered()),
            );
            tip(&hit, label, None);
            let clicked = hit.clicked();
            controls.push(hit);
            clicked
        };

        if inline && let Some(sharing) = self.sharing {
            let rect = take(side);
            if press(
                ui,
                &mut controls,
                rect,
                "share",
                sharing,
                &self.words.share,
                Icon::ScreenShare,
            ) {
                out.sharing = Some(!sharing);
            }
        }
        if self.react {
            let rect = take(side);
            let hit = ui.interact(rect, id.with("reactions"), Sense::click());
            hit.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, reacting, &self.words.reactions));
            let look = if reacting { Look::Pressed } else { Look::Rest };
            paint_control(ui, &t, &hit, "control", look, None, true);
            icons::paint(
                ui.painter(),
                rect.center(),
                Icon::SmilePlus,
                16.0,
                control_ink(&t, "control", look, hit.hovered()),
            );
            tip(&hit, &self.words.reactions, None);
            if hit.clicked() {
                menu = if reacting { None } else { Some(CallBarMenu::Reactions) };
                ctx.request_repaint();
            }
            reactions_toggle = Some(hit.clone());
            controls.push(hit);
        }
        if inline && let Some(raised) = self.hand_raised {
            let rect = take(side);
            if press(
                ui,
                &mut controls,
                rect,
                "hand",
                raised,
                &self.words.raise_hand,
                Icon::Hand,
            ) {
                out.hand_raised = Some(!raised);
            }
        }
        if has_more {
            let rect = take(side);
            let trigger = ui.interact(rect, id.with("more"), Sense::click());
            trigger.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &self.words.more));
            let open = menu == Some(CallBarMenu::More);
            let look = if open { Look::Open } else { Look::Rest };
            paint_control(ui, &t, &trigger, "control", look, None, true);
            icons::paint(
                ui.painter(),
                rect.center(),
                Icon::Ellipsis,
                16.0,
                control_ink(&t, "control", look, trigger.hovered()),
            );
            tip(&trigger, &self.words.more, None);
            let mut rows: Vec<(Option<bool>, Option<Icon>, &str, bool)> = Vec::new();
            if moved_mics {
                rows.push((None, Some(Icon::Mic), &self.words.microphone, true));
            }
            if moved_cameras {
                rows.push((None, Some(Icon::Video), &self.words.camera, true));
            }
            if moved_share {
                rows.push((self.sharing, Some(Icon::ScreenShare), &self.words.share, false));
            }
            if moved_hand {
                rows.push((self.hand_raised, Some(Icon::Hand), &self.words.raise_hand, false));
            }
            for item in self.more {
                rows.push((item.checked, item.icon, &item.label, false));
            }
            let width = rows_width(
                ui,
                &t,
                rows.iter()
                    .map(|(check, icon, label, sub)| (check.is_some(), icon.is_some(), *label, *sub)),
            );
            let still_open = menu_popup(ui, &t, &trigger, open, RectAlign::TOP, tray_corners, &width, |ui| {
                let mut at = 0;
                for (lists, word, icon, moved) in [
                    (self.microphones, &self.words.microphone, Icon::Mic, moved_mics),
                    (self.cameras, &self.words.camera, Icon::Video, moved_cameras),
                ] {
                    if !moved {
                        continue;
                    }
                    let row = menu_row(ui, &t, trigger.id.with(("sub", at)), None, Some(icon), word, true, true);
                    at += 1;
                    let config = egui::containers::menu::MenuConfig::new()
                        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                        .style(sub_style(&t, tray_corners));
                    egui::containers::menu::SubMenu::new()
                        .config(config)
                        .show(ui, &row, |ui| {
                            ui.set_width(device_rows_width(ui, &t, lists));
                            ui.spacing_mut().item_spacing.y = 0.0;
                            if let Some(chosen) = device_groups(ui, &t, row.id, lists) {
                                out.device = Some(chosen);
                            }
                        });
                }
                if moved_share
                    && let Some(sharing) = self.sharing
                    && menu_row(
                        ui,
                        &t,
                        trigger.id.with("share"),
                        Some(sharing),
                        Some(Icon::ScreenShare),
                        &self.words.share,
                        false,
                        true,
                    )
                    .clicked()
                {
                    out.sharing = Some(!sharing);
                }
                if moved_hand
                    && let Some(raised) = self.hand_raised
                    && menu_row(
                        ui,
                        &t,
                        trigger.id.with("hand"),
                        Some(raised),
                        Some(Icon::Hand),
                        &self.words.raise_hand,
                        false,
                        true,
                    )
                    .clicked()
                {
                    out.hand_raised = Some(!raised);
                }
                if moved_any && !self.more.is_empty() {
                    separator(ui, &t);
                }
                for item in self.more {
                    let row = menu_row(
                        ui,
                        &t,
                        trigger.id.with(("item", &item.id)),
                        item.checked,
                        item.icon,
                        &item.label,
                        false,
                        !item.disabled,
                    );
                    if row.clicked() && !item.disabled {
                        out.more = Some(item.id.clone());
                        if item.checked.is_none() {
                            ui.close();
                        }
                    }
                }
            });
            set_menu(&mut menu, CallBarMenu::More, still_open);
            controls.push(trigger);
        }
        if self.leave {
            let width = widths.last().copied().unwrap_or(side);
            let rect = take(width);
            let hit = ui.interact(rect, id.with("leave"), Sense::click());
            hit.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &self.words.leave));
            let state = if hit.hovered() { "hover" } else { "rest" };
            let key = format!("call-bar.base.{state}.leave");
            let ground = super::ground(&t, &key, "critical");
            let ink = super::ink(&t, &key, "critical-foreground");
            let radius = CornerRadius::same((side / 2.0).round() as u8);
            ui.painter().rect_filled(rect, radius, ground);
            match leave_words {
                Some(words) => {
                    let x = rect.left() + LEAVE_PAD;
                    icons::paint(ui.painter(), pos2(x + 8.0, rect.center().y), Icon::PhoneOff, 16.0, ink);
                    let at = pos2(x + 16.0 + LEAVE_GAP, rect.center().y - words.size().y / 2.0);
                    ui.painter().galley(at, words, ink);
                }
                None => icons::paint(ui.painter(), rect.center(), Icon::PhoneOff, 16.0, ink),
            }
            super::focus_ring(ui.painter(), &t, rect, radius, &hit);
            tip(&hit, &self.words.leave, None);
            if hit.clicked() {
                out.leave = true;
            }
            controls.push(hit);
        }

        // Left and Right between the controls, stopping at the first and the last
        if let Some(at) = controls.iter().position(Response::has_focus) {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    controls[at].id,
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
                let to = (at as i32 + step).clamp(0, controls.len() as i32 - 1) as usize;
                controls[to].request_focus();
            }
        }

        // the tray closes on Escape (the focus back on its toggle) and on a press outside the bar
        if was_menu == Some(CallBarMenu::Reactions) && menu == Some(CallBarMenu::Reactions) {
            let focus_in_tray = ctx
                .memory(|m| m.focused())
                .and_then(|focused| ctx.read_response(focused))
                .is_some_and(|focused| tray_rect.is_some_and(|tray| tray.intersects(focused.rect)));
            let nothing_focused = ctx.memory(|m| m.focused()).is_none();
            if (focus_in_tray || nothing_focused) && ui.input(|i| i.key_pressed(Key::Escape)) {
                menu = None;
                if let Some(toggle) = &reactions_toggle {
                    toggle.request_focus();
                }
            }
            let pressed_outside = ctx
                .input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|at| !bar.contains(at)))
                && ctx
                    .input(|i| i.pointer.interact_pos())
                    .and_then(|at| ctx.layer_id_at(at))
                    .is_none_or(|layer| layer.order == ui.layer_id().order);
            if pressed_outside {
                menu = None;
            }
        }
        // a menu closed by Escape gives the focus back to its trigger
        if was_menu.is_some() && menu.is_none() && ui.input(|i| i.key_pressed(Key::Escape)) {
            let trigger = match was_menu {
                Some(CallBarMenu::Microphone) => Some(id.with((CallBarMenu::Microphone as u8, "devices"))),
                Some(CallBarMenu::Camera) => Some(id.with((CallBarMenu::Camera as u8, "devices"))),
                Some(CallBarMenu::More) => Some(id.with("more")),
                _ => None,
            };
            if let Some(trigger) = trigger {
                ctx.memory_mut(|m| m.request_focus(trigger));
            }
        }

        if menu != was_menu {
            ctx.request_repaint();
        }
        match self.open_menu {
            Some(held) => *held = menu,
            None => ctx.data_mut(|d| {
                d.insert_temp(own_id, menu);
            }),
        }
        out.open_menu = menu;
        out
    }
}

/// A menu's open state after it was drawn: `which` open, or closed if it was the open one.
fn set_menu(menu: &mut Option<CallBarMenu>, which: CallBarMenu, open: bool) {
    if open {
        *menu = Some(which);
    } else if *menu == Some(which) {
        *menu = None;
    }
}

/// A control's paint key for its look under the pointer or not.
fn paint_key(piece: &str, look: Look, hovered: bool) -> String {
    let state = match (look, hovered) {
        (Look::Off, true) => "off+hover",
        (Look::Off, false) => "off",
        (Look::Pressed, _) => "pressed",
        (Look::Open, _) => "open",
        (Look::Rest, true) => "hover",
        (Look::Rest, false) => "rest",
    };
    format!("call-bar.base.{state}.{piece}")
}

fn control_ink(t: &Tokens, piece: &str, look: Look, hovered: bool) -> Color32 {
    let or = match look {
        Look::Off => "critical-ink",
        Look::Pressed => "primary-ink",
        _ => "foreground",
    };
    super::ink(t, &paint_key(piece, look, hovered), or)
}

/// A round control's ground, its pressed ring and its focus outline. `joined` is the whole round
/// shape a toggle shares with its chevron, cut to this half; `start` says which half it is.
fn paint_control(ui: &Ui, t: &Tokens, hit: &Response, piece: &str, look: Look, joined: Option<Rect>, start: bool) {
    let rect = hit.rect;
    let key = paint_key(piece, look, hit.hovered());
    let or = match (look, hit.hovered()) {
        (Look::Off, true) => t.color_at("critical", 0.25),
        (Look::Off, false) => t.color_at("critical", 0.15),
        (Look::Pressed, _) => t.color_at("primary", 0.12),
        (Look::Open, _) | (Look::Rest, true) => t.color("hover"),
        (Look::Rest, false) => t.color("muted"),
    };
    let paint = t.paint(&key);
    let ground = paint.as_ref().and_then(|p| p.ground).unwrap_or(or);
    let shape = joined.unwrap_or(rect);
    let round = CornerRadius::same((shape.height() / 2.0).round() as u8);
    // the shared shape, cut to this half, so the two halves meet flat
    ui.painter().with_clip_rect(rect).rect_filled(shape, round, ground);
    if look == Look::Pressed {
        let (color, width) = paint
            .as_ref()
            .and_then(|p| p.ring)
            .unwrap_or((t.color_at("primary", 0.6), 1.0));
        ui.painter()
            .rect_stroke(shape, round, Stroke::new(width, color), StrokeKind::Outside);
    }
    if hit.has_focus() {
        let r = round.nw;
        let radius = match joined {
            None => round,
            Some(_) if start => CornerRadius {
                nw: r,
                sw: r,
                ne: 0,
                se: 0,
            },
            Some(_) => CornerRadius {
                nw: 0,
                sw: 0,
                ne: r,
                se: r,
            },
        };
        super::focus_ring(ui.painter(), t, rect, radius, hit);
    }
}

/// A control's name above it in the library's tooltip, with its keys in a key cap after it.
fn tip(response: &Response, label: &str, keys: Option<&str>) {
    let t = tokens(&response.ctx);
    super::overlay::tooltip_with(response, false, RectAlign::TOP, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(TextRole::Help.rich(&t, label).color(t.color("background")));
            if let Some(keys) = keys {
                // a key cap on the tooltip: background/20 (background/10 in the dark) in its ink
                let text = super::keys_galley(ui, &t, TextRole::Badge, keys, 0.0);
                let width = (text.size().x + 8.0).max(20.0);
                let (cap, _) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
                let wash = if t.dark { 0.1 } else { 0.2 };
                ui.painter()
                    .rect_filled(cap, t.radius("sm"), t.color_at("background", wash));
                ui.painter()
                    .galley(cap.center() - text.size() / 2.0, text, t.color("background"));
            }
        });
    });
}

/// Show a menu 12 above `trigger` while `open`: the popup's look padded 8, cornered as the open
/// bar is. Returns whether it is still open after this frame (a press outside or Escape closes it,
/// a press on the trigger toggles it).
#[allow(clippy::too_many_arguments, reason = "the menu's own pieces, each needed")]
fn menu_popup(
    ui: &Ui,
    t: &Tokens,
    trigger: &Response,
    open: bool,
    align: RectAlign,
    corners: f32,
    width: &f32,
    add: impl FnOnce(&mut Ui),
) -> bool {
    let ctx = ui.ctx();
    let popup_id = trigger.id.with("menu");
    let shown = Popup::is_id_open(ctx, popup_id);
    if open && !shown {
        Popup::open_id(ctx, popup_id);
    } else if !open && shown {
        Popup::close_id(ctx, popup_id);
    }
    let frame = super::popup_frame(t)
        .inner_margin(8)
        .corner_radius(CornerRadius::same(corners.round() as u8));
    let width = width.max(trigger.rect.width()).max(128.0);
    Popup::menu(trigger)
        .id(popup_id)
        .align(align)
        .gap(MENU_OFFSET)
        .frame(frame)
        .width(width)
        .style(sub_style(t, corners))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui);
        });
    Popup::is_id_open(ctx, popup_id)
}

/// The submenus' look: the popup's ground and edge, padded 8, cornered as the open bar, as the
/// menu over them.
fn sub_style(t: &Tokens, corners: f32) -> impl Fn(&mut egui::Style) + Send + Sync + 'static {
    let ground = super::ground(t, "dropdown-menu.base.rest.popup", "popover");
    let edge = super::edge(t, "dropdown-menu.base.rest.popup", "border-strong");
    let radius = CornerRadius::same(corners.round() as u8);
    let shadow = t.shadow("elevation-pop");
    move |style: &mut egui::Style| {
        style.visuals.window_fill = ground;
        style.visuals.panel_fill = ground;
        style.visuals.window_stroke = Stroke::new(1.0, edge);
        style.visuals.menu_corner_radius = radius;
        style.visuals.popup_shadow = shadow;
        style.spacing.menu_margin = egui::Margin::same(8);
    }
}

/// How wide a menu of `rows` is: its widest row, each a check's room, an icon, the label and a
/// submenu's chevron.
fn rows_width<'r>(ui: &Ui, t: &Tokens, rows: impl Iterator<Item = (bool, bool, &'r str, bool)>) -> f32 {
    let font = TextRole::Body.font(t);
    rows.map(|(check, icon, label, sub)| {
        let words = ui.fonts_mut(|f| {
            f.layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
        }) * 1.04;
        (if check { 28.0 } else { 6.0 }) + if icon { 22.0 } else { 0.0 } + words + if sub { 28.0 } else { 6.0 }
    })
    .fold(0.0, f32::max)
}

fn device_rows_width(ui: &Ui, t: &Tokens, lists: &[CallDeviceList]) -> f32 {
    let badge = TextRole::Badge.font(t);
    let heads = lists
        .iter()
        .map(|list| {
            ui.fonts_mut(|f| {
                f.layout_no_wrap(list.label.clone(), badge.clone(), Color32::WHITE)
                    .size()
                    .x
            }) + 12.0
        })
        .fold(0.0, f32::max);
    let rows = rows_width(
        ui,
        t,
        lists.iter().flat_map(|list| {
            list.devices
                .iter()
                .map(|device| (true, false, device.label.as_str(), false))
        }),
    );
    heads.max(rows).max(128.0)
}

/// The device lists as radio groups under their headings, set apart by separators; the device
/// chosen: its list's id and its own.
fn device_groups(ui: &mut Ui, t: &Tokens, id: Id, lists: &[CallDeviceList]) -> Option<(String, String)> {
    let mut chosen = None;
    for (index, list) in lists.iter().enumerate() {
        if index > 0 {
            separator(ui, t);
        }
        // the heading: 6 across and 4 down, the badge size in muted-foreground
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(TextRole::Badge.rich(t, &list.label).color(t.color("muted-foreground")));
        });
        ui.add_space(4.0);
        for device in &list.devices {
            let checked = list.selected.as_deref() == Some(device.id.as_str());
            let row = menu_row(
                ui,
                t,
                id.with((&list.id, &device.id)),
                Some(checked),
                None,
                &device.label,
                false,
                true,
            );
            if row.clicked() {
                chosen = Some((list.id.clone(), device.id.clone()));
            }
        }
    }
    chosen
}

/// A separator 1 tall in `border`, across the menu's pad.
fn separator(ui: &mut Ui, t: &Tokens) {
    ui.add_space(4.0);
    let rect = ui.available_rect_before_wrap();
    ui.painter().hline(
        (rect.left() - 4.0)..=(rect.right() + 4.0),
        rect.top(),
        Stroke::new(1.0, t.color("border")),
    );
    ui.add_space(5.0);
}

/// One menu row, as the web's dropdown menu draws its items: a control tall (a finger on a phone),
/// 6 in, lit in the accent; `check` gives it a check's room, 28 in, with the check at 6 while on; a
/// submenu's row ends in a chevron.
#[allow(clippy::too_many_arguments, reason = "a row's own pieces, each needed")]
fn menu_row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    check: Option<bool>,
    icon: Option<Icon>,
    label: &str,
    sub: bool,
    enabled: bool,
) -> Response {
    let height = super::choice_row_height(ui.ctx(), t);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let hit = ui.interact(row, id, if enabled { Sense::click() } else { Sense::hover() });
    hit.widget_info(|| match check {
        Some(on) => WidgetInfo::selected(egui::Role::MenuItemCheckBox, enabled, on, label),
        None => WidgetInfo::labeled(egui::Role::MenuItem, enabled, label),
    });
    let lit = enabled && (hit.hovered() || hit.has_focus());
    let painter = ui.painter();
    if lit {
        painter.rect_filled(
            row,
            t.radius("md"),
            super::ground(t, "dropdown-menu.base.highlighted.item", "accent"),
        );
    }
    let ink = super::dim(
        if lit {
            t.color("accent-foreground")
        } else {
            t.color("popover-foreground")
        },
        enabled,
    );
    let quiet = super::dim(
        if lit {
            t.color("accent-foreground")
        } else {
            t.color("muted-foreground")
        },
        enabled,
    );
    let mut x = row.left() + 6.0;
    if let Some(on) = check {
        if on {
            icons::paint(painter, pos2(x + 8.0, row.center().y), Icon::Check, 16.0, ink);
        }
        x = row.left() + 28.0;
    }
    if let Some(icon) = icon {
        icons::paint(painter, pos2(x + 8.0, row.center().y), icon, 16.0, quiet);
        x += 16.0 + 6.0;
    }
    let room = row.right() - x - if sub { 28.0 } else { 6.0 };
    let words = egui::WidgetText::from(TextRole::Body.rich(t, label)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        room.max(1.0),
        TextRole::Body.font(t),
    );
    painter.galley(pos2(x, row.center().y - words.size().y / 2.0), words, ink);
    if sub {
        icons::paint(
            painter,
            pos2(row.right() - 6.0 - 8.0, row.center().y),
            Icon::ChevronRight,
            16.0,
            quiet,
        );
    }
    hit
}
