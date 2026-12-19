//! The keys a screen answers, sequences such as G then D among them, and the dialog that lists
//! them, after sokkel-ui's `useShortcuts` (`lib/shortcuts.ts`) and `ShortcutsDialog`.

use egui::{Context, Event, Id, Key, Sense, TextWrapMode, Ui, WidgetText, pos2, vec2};

use crate::{TextRole, tokens};

/// How long a sequence waits for its second key, in seconds (sokkel-ui's `SEQUENCE_TIMEOUT`).
pub const SEQUENCE_TIMEOUT: f64 = 1.0;

/// A key a screen answers, after sokkel-ui's `KeyBinding`: the key, the modifiers held with it,
/// what it does, and where it is heard.
///
/// `key` is what the key types (`g`, `?`, `/`) or a named key (`Enter`, `Escape`, `ArrowLeft`,
/// `Space`). A letter is matched by its key whatever its case, `shift` saying whether Shift is
/// held; a character that is not a letter (`?`, `/`, `*`) is matched as the character typed,
/// whatever Shift or Alt the layout took to type it, so `?` works on a Norwegian keyboard as on an
/// American one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub id: String,
    pub key: String,
    /// The command key: ⌘ on a Mac, Ctrl elsewhere.
    pub command: bool,
    pub shift: bool,
    pub alt: bool,
    /// A sequence's second key, pressed within a second of the first (G then D).
    pub next: Option<String>,
    /// What the key does, as the shortcuts dialog lists it; a binding without one is not listed.
    pub label: Option<String>,
    /// The heading the dialog lists it under; `general` when not given.
    pub group: Option<String>,
    /// Heard while typing in a field too, as a chord such as ⌘S may be. A sequence never is.
    pub in_fields: bool,
    /// Heard while a dialog, a sheet, a menu or the palette is open over the page too.
    pub in_dialogs: bool,
    /// Kept and listed, but not heard.
    pub disabled: bool,
}

impl KeyBinding {
    pub fn new(id: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            command: false,
            shift: false,
            alt: false,
            next: None,
            label: None,
            group: None,
            in_fields: false,
            in_dialogs: false,
            disabled: false,
        }
    }

    /// Held with the command key: ⌘ on a Mac, Ctrl elsewhere.
    pub fn command(mut self) -> Self {
        self.command = true;
        self
    }

    pub fn shift(mut self) -> Self {
        self.shift = true;
        self
    }

    pub fn alt(mut self) -> Self {
        self.alt = true;
        self
    }

    /// Makes the binding a sequence: this key and then `next`, within a second, as G then D.
    pub fn then(mut self, next: impl Into<String>) -> Self {
        self.next = Some(next.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn in_fields(mut self, in_fields: bool) -> Self {
        self.in_fields = in_fields;
        self
    }

    pub fn in_dialogs(mut self, in_dialogs: bool) -> Self {
        self.in_dialogs = in_dialogs;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// One shortcut as the shortcuts dialog lists it: what it does and its keys, in the order they are
/// pressed, a sequence's second press in `next`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub id: String,
    pub action: String,
    pub keys: Vec<String>,
    pub next: Option<Vec<String>>,
}

impl Shortcut {
    pub fn new(id: impl Into<String>, action: impl Into<String>, keys: &[&str]) -> Self {
        Self {
            id: id.into(),
            action: action.into(),
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            next: None,
        }
    }

    /// The keys of a sequence's second press.
    pub fn then(mut self, next: &[&str]) -> Self {
        self.next = Some(next.iter().map(|k| (*k).to_owned()).collect());
        self
    }
}

/// Shortcuts under a heading: Navigation, Editing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutGroup {
    pub title: String,
    pub shortcuts: Vec<Shortcut>,
}

impl ShortcutGroup {
    pub fn new(title: impl Into<String>, shortcuts: impl IntoIterator<Item = Shortcut>) -> Self {
        Self {
            title: title.into(),
            shortcuts: shortcuts.into_iter().collect(),
        }
    }
}

/// A key's name, from the ways a binding may write it.
fn key_name(key: &str) -> &str {
    match key {
        "Space" | "Spacebar" => " ",
        "Esc" => "Escape",
        other => other,
    }
}

fn is_character(key: &str) -> bool {
    key != " " && key.chars().count() == 1
}

fn is_letter(key: &str) -> bool {
    is_character(key) && key.to_lowercase() != key.to_uppercase()
}

/// The keys of a chord as a device writes them, one label per key in the order they are held:
/// `⌥ ⇧ ⌘ K` on a Mac, `Ctrl Alt Shift K` elsewhere; a letter in capitals, a character such as `?`
/// as itself, a named key by its short name or arrow. As sokkel-ui's `keyLabels`.
pub fn key_labels(key: &str, command: bool, shift: bool, alt: bool, apple: bool) -> Vec<String> {
    let key = key_name(key);
    let named = match key {
        " " => Some("Space"),
        "Escape" => Some("Esc"),
        "Enter" => Some(if apple { "↩" } else { "Enter" }),
        "Backspace" => Some(if apple { "⌫" } else { "Backspace" }),
        "Delete" => Some(if apple { "⌦" } else { "Del" }),
        "Tab" => Some(if apple { "⇥" } else { "Tab" }),
        "ArrowLeft" => Some("←"),
        "ArrowRight" => Some("→"),
        "ArrowUp" => Some("↑"),
        "ArrowDown" => Some("↓"),
        "PageUp" => Some("PgUp"),
        "PageDown" => Some("PgDn"),
        _ => None,
    };
    let last = named.map_or_else(
        || {
            if key.chars().count() == 1 {
                key.to_uppercase()
            } else {
                key.to_owned()
            }
        },
        str::to_owned,
    );
    let held: [(bool, &str); 3] = if apple {
        [(alt, "⌥"), (shift, "⇧"), (command, "⌘")]
    } else {
        [(command, "Ctrl"), (alt, "Alt"), (shift, "Shift")]
    };
    held.iter()
        .filter(|(on, _)| *on)
        .map(|(_, label)| (*label).to_owned())
        .chain(std::iter::once(last))
        .collect()
}

/// Whether this device writes its command key as ⌘.
pub(crate) fn apple(ctx: &Context) -> bool {
    matches!(
        ctx.os(),
        egui::os::OperatingSystem::Mac | egui::os::OperatingSystem::IOS
    )
}

/// The groups the shortcuts dialog lists, after sokkel-ui's `shortcutGroups`: every binding with a
/// label and its keys as this device writes them, those with a group of their own first, then those
/// without under `general`, then the groups given. Groups of one title are one, at the first one's
/// place. A shortcut is known by its id and keys together; where the groups given name one a binding
/// already has, the app's own words win and the binding is listed there, not again.
pub fn shortcut_groups(
    bindings: &[KeyBinding],
    given: &[ShortcutGroup],
    general: &str,
    apple: bool,
) -> Vec<ShortcutGroup> {
    let identity = |s: &Shortcut| (s.id.clone(), s.keys.clone(), s.next.clone());
    let app_gives: Vec<_> = given
        .iter()
        .flat_map(|group| group.shortcuts.iter().map(identity))
        .collect();
    let mut groups: Vec<ShortcutGroup> = Vec::new();
    let mut listed = Vec::new();
    let mut add = |title: &str, shortcut: Shortcut| {
        let known = identity(&shortcut);
        if listed.contains(&known) {
            return;
        }
        listed.push(known);
        match groups.iter_mut().find(|group| group.title == title) {
            Some(group) => group.shortcuts.push(shortcut),
            None => groups.push(ShortcutGroup::new(title, [shortcut])),
        }
    };
    let labeled = bindings.iter().filter(|b| b.label.is_some());
    let grouped = labeled.clone().filter(|b| b.group.is_some());
    let ungrouped = labeled.filter(|b| b.group.is_none());
    for binding in grouped.chain(ungrouped) {
        let shortcut = Shortcut {
            id: binding.id.clone(),
            action: binding.label.clone().unwrap_or_default(),
            keys: key_labels(&binding.key, binding.command, binding.shift, binding.alt, apple),
            next: binding
                .next
                .as_ref()
                .map(|next| key_labels(next, false, false, false, apple)),
        };
        if !app_gives.contains(&identity(&shortcut)) {
            add(binding.group.as_deref().unwrap_or(general), shortcut);
        }
    }
    for group in given {
        for shortcut in &group.shortcuts {
            add(&group.title, shortcut.clone());
        }
    }
    groups
}

/// One key press, as a binding is matched against it.
#[derive(Clone, Debug, PartialEq)]
enum Press {
    /// A letter's key or a named key, with the modifiers held.
    Key {
        name: String,
        command: bool,
        ctrl: bool,
        shift: bool,
        alt: bool,
        repeat: bool,
    },
    /// A character that is not a letter, as typed.
    Text(String),
}

impl Press {
    fn is_escape(&self) -> bool {
        matches!(self, Press::Key { name, .. } if name == "Escape")
    }
}

/// The name a binding gives an egui key: a letter in lower case, a named key as the web names it.
fn egui_key_name(key: Key) -> Option<String> {
    let name = match key {
        Key::Escape => "Escape",
        Key::Enter => "Enter",
        Key::Tab => "Tab",
        Key::Space => " ",
        Key::Backspace => "Backspace",
        Key::Delete => "Delete",
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        Key::ArrowUp => "ArrowUp",
        Key::ArrowDown => "ArrowDown",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",
        other => {
            let name = other.name();
            return (name.chars().count() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()))
                .then(|| name.to_lowercase())
                .or_else(|| (name.len() > 1 && name.starts_with('F')).then(|| name.to_owned()));
        }
    };
    Some(name.to_owned())
}

/// Whether `press` is the chord `key` with its modifiers. `apple` says whether the command key is
/// ⌘; Ctrl on a Mac (or ⌘ elsewhere) held refuses it.
fn matches(key: &str, command: bool, shift: bool, alt: bool, press: &Press, apple: bool) -> bool {
    let want = key_name(key);
    let symbol = is_character(want) && !is_letter(want);
    match press {
        Press::Text(typed) => symbol && !command && typed == want,
        Press::Key {
            name,
            command: held,
            ctrl,
            shift: shifted,
            alt: alted,
            ..
        } => {
            if symbol && !command {
                return false;
            }
            // `command` is ⌘ on a Mac and Ctrl elsewhere; Ctrl as well on a Mac refuses it
            let other = apple && *ctrl && !*held;
            if *held != command || other {
                return false;
            }
            if !symbol && (*alted != alt || *shifted != shift) {
                return false;
            }
            name.eq_ignore_ascii_case(want)
        }
    }
}

/// A sequence's first key, pressed and waiting for its second.
#[derive(Clone, Debug)]
struct Pending {
    /// The ids of the sequences the first key started.
    sequences: Vec<String>,
    /// The single-key binding on the same key, run if no second key comes.
    alone: Option<String>,
    at: f64,
}

fn pending_id() -> Id {
    Id::unique("sokkel-shortcuts-pending")
}

/// Where a press lands: whether focus is in a field being typed in, and whether a layer stands over
/// the page.
#[derive(Clone, Copy, Debug, Default)]
pub struct PressPlace {
    pub field: bool,
    pub dialog: bool,
}

impl PressPlace {
    /// Read from egui: a text edit has the focus; a modal (a dialog, the palette) or a popup (a
    /// menu, a select's list) is open, or `covered` says a layer of the app's own is.
    pub fn of(ctx: &Context, covered: bool) -> Self {
        Self {
            field: ctx.text_edit_focused(),
            dialog: covered || ctx.memory(|m| m.top_modal_layer()).is_some() || egui::Popup::is_any_open(ctx),
        }
    }
}

fn heard(binding: &KeyBinding, repeat: bool, place: PressPlace) -> bool {
    if binding.disabled || repeat {
        return false;
    }
    if place.field && (binding.next.is_some() || !binding.in_fields) {
        return false;
    }
    !(place.dialog && !binding.in_dialogs)
}

/// The presses of this frame, in order, with where each sits among the input's events.
fn presses(ctx: &Context) -> Vec<(usize, Press)> {
    ctx.input(|i| {
        i.events
            .iter()
            .enumerate()
            .filter_map(|(at, event)| match event {
                Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } => egui_key_name(*key).map(|name| {
                    (
                        at,
                        Press::Key {
                            name,
                            command: modifiers.command,
                            ctrl: modifiers.ctrl,
                            shift: modifiers.shift,
                            alt: modifiers.alt,
                            repeat: *repeat,
                        },
                    )
                }),
                Event::Text(text) if is_character(text) && !is_letter(text) => Some((at, Press::Text(text.clone()))),
                _ => None,
            })
            .collect()
    })
}

/// Hears this frame's key presses against `bindings`, in the order they yield (the first before
/// the rest), and answers with the ids of those that ran, after sokkel-ui's shortcut registry. A
/// binding is quiet in a field and under a layer unless it asks (`in_fields`, `in_dialogs`), and a
/// held key's repeats are not heard. A press that runs a binding is taken from the input.
///
/// A press that starts a sequence waits a second for the second key: that key runs the sequence;
/// Escape drops the wait; any other key, or the time running out, drops it too and runs the
/// single-key binding on the first key, if there is one, before the other key is heard as itself.
/// `covered` says a layer of the app's own stands over the page (the shell's sheet or drawer).
pub fn shortcut_pressed(ctx: &Context, bindings: &[KeyBinding], covered: bool) -> Vec<String> {
    let apple = apple(ctx);
    let place = PressPlace::of(ctx, covered);
    let now = ctx.input(|i| i.time);
    let mut ran = Vec::new();
    let mut pending: Option<Pending> = ctx.data(|d| d.get_temp(pending_id()));
    let mut taken = Vec::new();
    // the time ran out: the first key's own binding runs
    if let Some(was) = &pending
        && now - was.at > SEQUENCE_TIMEOUT
    {
        ran.extend(was.alone.clone());
        pending = None;
    }
    let find = |id: &str| bindings.iter().find(|b| b.id == id);
    for (at, press) in presses(ctx) {
        let repeat = matches!(press, Press::Key { repeat: true, .. });
        if let Some(was) = pending.take() {
            if repeat {
                pending = Some(was);
                taken.push(at);
                continue;
            }
            if press.is_escape() {
                continue;
            }
            let sequence = was.sequences.iter().find_map(|id| {
                find(id).filter(|b| {
                    b.next
                        .as_deref()
                        .is_some_and(|next| matches(next, false, false, false, &press, apple))
                        && heard(b, repeat, place)
                })
            });
            if let Some(sequence) = sequence {
                ran.push(sequence.id.clone());
                taken.push(at);
                continue;
            }
            ran.extend(was.alone);
        }
        let hears =
            |b: &&KeyBinding| matches(&b.key, b.command, b.shift, b.alt, &press, apple) && heard(b, repeat, place);
        let alone = bindings.iter().filter(|b| b.next.is_none()).find(hears);
        let sequences: Vec<String> = bindings
            .iter()
            .filter(|b| b.next.is_some())
            .filter(hears)
            .map(|b| b.id.clone())
            .collect();
        if sequences.is_empty() && alone.is_none() {
            continue;
        }
        taken.push(at);
        if sequences.is_empty() {
            ran.extend(alone.map(|b| b.id.clone()));
        } else {
            pending = Some(Pending {
                sequences,
                alone: alone.map(|b| b.id.clone()),
                at: now,
            });
        }
    }
    if !taken.is_empty() {
        ctx.input_mut(|i| {
            for at in taken.into_iter().rev() {
                i.events.remove(at);
            }
        });
    }
    match pending {
        Some(was) => {
            // the time it waits runs out on a frame of its own
            let left = (SEQUENCE_TIMEOUT - (now - was.at)).max(0.0) + 0.01;
            ctx.data_mut(|d| d.insert_temp(pending_id(), was));
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
        None => ctx.data_mut(|d| d.remove::<Pending>(pending_id())),
    }
    ran
}

/// Where the keys a part binds while it is drawn are kept for the dialog, with the pass each was
/// last offered in.
fn offered_id() -> Id {
    Id::unique("sokkel-offered-bindings")
}

/// Lists keys a part binds itself while it is drawn (a call bar's microphone and camera keys) in
/// the [`ShortcutsDialog`], as sokkel-ui's shortcut registry lists every `useShortcuts`: offered
/// each frame the part is drawn, kept a frame after, so a dialog drawn before the part still lists
/// them. Offering only lists a key; the part hears it itself.
pub fn offer_bindings(ctx: &Context, bindings: impl IntoIterator<Item = KeyBinding>) {
    let pass = ctx.cumulative_pass_nr();
    let bindings: Vec<KeyBinding> = bindings.into_iter().collect();
    ctx.data_mut(|d| {
        let held = d.get_temp_mut_or_default::<Vec<(u64, KeyBinding)>>(offered_id());
        held.retain(|(at, binding)| *at + 1 >= pass && !bindings.iter().any(|b| b.id == binding.id));
        held.extend(bindings.into_iter().map(|binding| (pass, binding)));
    });
}

/// The keys parts offered this frame or the one before, as [`offer_bindings`] keeps them.
pub fn offered_bindings(ctx: &Context) -> Vec<KeyBinding> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<Vec<(u64, KeyBinding)>>(offered_id()))
        .unwrap_or_default()
        .into_iter()
        .filter(|(at, _)| *at + 1 >= pass)
        .map(|(_, binding)| binding)
        .collect()
}

/// The words the shortcuts dialog says, after sokkel-ui's `ShortcutsDialogWords`.
#[derive(Clone, Debug, PartialEq)]
pub struct ShortcutsDialogWords {
    pub title: String,
    /// The heading over bound keys that name no group.
    pub general: String,
    /// The word between the keys of a sequence: G then D.
    pub sequence: String,
}

impl Default for ShortcutsDialogWords {
    fn default() -> Self {
        Self {
            title: "Keyboard shortcuts".into(),
            general: "General".into(),
            sequence: "then".into(),
        }
    }
}

impl ShortcutsDialogWords {
    /// The words under their message ids in `catalog` (`shortcutsDialog.title`, ...), English where
    /// it lacks them.
    pub fn from_catalog(catalog: &crate::Catalog) -> Self {
        let english = Self::default();
        Self {
            title: catalog.word("shortcutsDialog.title", &english.title),
            general: catalog.word("shortcutsDialog.general", &english.general),
            sequence: catalog.word("shortcutsDialog.sequence", &english.sequence),
        }
    }
}

/// Every keyboard shortcut, grouped, each with its keys drawn as keys, after sokkel-ui's
/// `ShortcutsDialog`: the bindings with a label (those given, then those the parts drawn offer
/// with [`offer_bindings`]), written as this device writes them, then the
/// `groups` given for keys the app answers itself. A sequence is drawn as its first keys, the word
/// `sequence` (then), and its second keys. A [`Dialog`](super::Dialog) 448 wide, its list scrolling
/// past 60 percent of the window's height. The [`Shell`](super::Shell) holds one with
/// `Shell::shortcuts`, opened on `?`.
pub struct ShortcutsDialog<'a> {
    open: &'a mut bool,
    bindings: &'a [KeyBinding],
    groups: &'a [ShortcutGroup],
    words: Option<ShortcutsDialogWords>,
}

impl<'a> ShortcutsDialog<'a> {
    pub fn new(open: &'a mut bool) -> Self {
        Self {
            open,
            bindings: &[],
            groups: &[],
            words: None,
        }
    }

    /// The bound keys, listed by their labels.
    pub fn bindings(mut self, bindings: &'a [KeyBinding]) -> Self {
        self.bindings = bindings;
        self
    }

    /// Shortcuts the app answers itself, listed after the bound ones.
    pub fn groups(mut self, groups: &'a [ShortcutGroup]) -> Self {
        self.groups = groups;
        self
    }

    pub fn words(mut self, words: ShortcutsDialogWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Draws the dialog while open; Escape, a press beside it or its close shut it.
    pub fn show(self, ctx: &Context) {
        if !*self.open {
            return;
        }
        let words = self
            .words
            .unwrap_or_else(|| ShortcutsDialogWords::from_catalog(&crate::Catalog::of(ctx)));
        // the bindings given, then those the parts drawn offer
        let mut bindings = self.bindings.to_vec();
        bindings.extend(
            offered_bindings(ctx)
                .into_iter()
                .filter(|offered| !self.bindings.iter().any(|b| b.id == offered.id)),
        );
        let shown = shortcut_groups(&bindings, self.groups, &words.general, apple(ctx));
        let close = crate::Catalog::of(ctx).word("dialogShell.close", "Close");
        let closing = super::Dialog::new("sokkel-shortcuts-dialog", &words.title)
            .width(448.0)
            .corner_close(close)
            .show(
                ctx,
                |ui| {
                    let most = ctx.content_rect().height() * 0.6;
                    egui::ScrollArea::vertical()
                        .max_height(most)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 16.0;
                            for group in &shown {
                                shortcut_section(ui, group, &words.sequence);
                            }
                        });
                },
                |_| {},
            );
        if closing {
            *self.open = false;
        }
    }
}

/// A group: its heading in `text.help` at 500, muted, then each shortcut a row 6 apart, its action
/// at the start and its keys at the end.
fn shortcut_section(ui: &mut Ui, group: &ShortcutGroup, then: &str) {
    let t = tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(
            TextRole::Help
                .rich(&t, &group.title)
                .variation("wght", t.weight(crate::Weight::Medium))
                .color(t.color("muted-foreground")),
        );
        for shortcut in &group.shortcuts {
            shortcut_row(ui, shortcut, then);
        }
    });
}

/// A key cap: `text.badge` on `muted`, 20 tall and at least 20 wide, 4 in, `radius-sm`.
fn cap_width(galley: &egui::Galley) -> f32 {
    (galley.size().x + 8.0).max(20.0)
}

fn shortcut_row(ui: &mut Ui, shortcut: &Shortcut, then: &str) {
    let t = tokens(ui.ctx());
    let caps = |keys: &[String]| -> Vec<std::sync::Arc<egui::Galley>> {
        keys.iter()
            .map(|key| super::keys_galley(ui, &t, TextRole::Badge, key, 0.0))
            .collect()
    };
    let first = caps(&shortcut.keys);
    let second = shortcut.next.as_deref().map(caps);
    let word = second.as_ref().map(|_| {
        WidgetText::from(TextRole::Help.rich(&t, then)).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Help.font(&t),
        )
    });
    // the keys: caps 4 apart in a press, the word 6 from each press
    let press_width = |caps: &[std::sync::Arc<egui::Galley>]| {
        caps.iter().map(|g| cap_width(g)).sum::<f32>() + 4.0 * caps.len().saturating_sub(1) as f32
    };
    let keys_width = press_width(&first)
        + word.as_ref().map_or(0.0, |w| 6.0 + w.size().x + 6.0)
        + second.as_deref().map_or(0.0, press_width);
    let width = ui.available_width();
    let action = WidgetText::from(TextRole::Body.rich(&t, &shortcut.action)).into_galley(
        ui,
        Some(TextWrapMode::Wrap),
        (width - keys_width - 16.0).max(1.0),
        TextRole::Body.font(&t),
    );
    let height = action.size().y.max(20.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let label = format!(
        "{}: {}",
        shortcut.action,
        shortcut.keys.join(" ")
            + &shortcut
                .next
                .as_ref()
                .map(|next| format!(" {then} {}", next.join(" ")))
                .unwrap_or_default()
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListItem, true, &label));
    let painter = ui.painter();
    painter.galley(
        pos2(rect.left(), rect.center().y - action.size().y / 2.0),
        action,
        t.color("popover-foreground"),
    );
    let mut x = rect.right() - keys_width;
    let y = rect.center().y;
    let paint_press = |x: &mut f32, caps: Vec<std::sync::Arc<egui::Galley>>| {
        for (index, galley) in caps.into_iter().enumerate() {
            if index > 0 {
                *x += 4.0;
            }
            let w = cap_width(&galley);
            let cap = egui::Rect::from_min_size(pos2(*x, y - 10.0), vec2(w, 20.0));
            painter.rect_filled(cap, t.radius("sm"), t.color("muted"));
            painter.galley(cap.center() - galley.size() / 2.0, galley, t.color("muted-foreground"));
            *x += w;
        }
    };
    paint_press(&mut x, first);
    if let (Some(word), Some(second)) = (word, second) {
        x += 6.0;
        let w = word.size().x;
        painter.galley(pos2(x, y - word.size().y / 2.0), word, t.color("muted-foreground"));
        x += w + 6.0;
        paint_press(&mut x, second);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str) -> Press {
        Press::Key {
            name: name.into(),
            command: false,
            ctrl: false,
            shift: false,
            alt: false,
            repeat: false,
        }
    }

    #[test]
    fn labels_as_each_device_writes_them() {
        assert_eq!(key_labels("k", true, false, false, true), ["⌘", "K"]);
        assert_eq!(key_labels("k", true, true, false, false), ["Ctrl", "Shift", "K"]);
        assert_eq!(key_labels("?", false, false, false, false), ["?"]);
        assert_eq!(key_labels("Enter", false, false, false, true), ["↩"]);
        assert_eq!(key_labels("Escape", false, false, false, false), ["Esc"]);
    }

    #[test]
    fn a_symbol_is_the_character_typed_and_a_letter_its_key() {
        assert!(matches("?", false, false, false, &Press::Text("?".into()), false));
        assert!(!matches("?", false, false, false, &key("slash"), false));
        assert!(matches("g", false, false, false, &key("g"), false));
        assert!(!matches("g", false, true, false, &key("g"), false));
        let command_k = Press::Key {
            name: "k".into(),
            command: true,
            ctrl: false,
            shift: false,
            alt: false,
            repeat: false,
        };
        assert!(matches("k", true, false, false, &command_k, true));
        assert!(!matches("k", false, false, false, &command_k, true));
    }

    #[test]
    fn groups_list_bound_keys_then_the_apps() {
        let bindings = [
            KeyBinding::new("runs", "g")
                .then("r")
                .label("Go to runs")
                .group("Navigation"),
            KeyBinding::new("search", "/").label("Search"),
            KeyBinding::new("quiet", "x"),
        ];
        let given = [ShortcutGroup::new(
            "Navigation",
            [Shortcut::new("jobs", "Go to jobs", &["G"]).then(&["J"])],
        )];
        let groups = shortcut_groups(&bindings, &given, "General", false);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].title, "Navigation");
        assert_eq!(groups[0].shortcuts.len(), 2);
        assert_eq!(groups[0].shortcuts[0].keys, ["G"]);
        assert_eq!(groups[0].shortcuts[0].next.as_deref(), Some(&["R".to_owned()][..]));
        assert_eq!(groups[1].title, "General");
        assert_eq!(groups[1].shortcuts[0].action, "Search");
    }

    #[test]
    fn heard_is_quiet_in_a_field_and_under_a_layer() {
        let plain = KeyBinding::new("a", "a");
        let field = PressPlace {
            field: true,
            dialog: false,
        };
        let dialog = PressPlace {
            field: false,
            dialog: true,
        };
        assert!(!heard(&plain, false, field));
        assert!(!heard(&plain, false, dialog));
        assert!(heard(&plain.clone().in_dialogs(true), false, dialog));
        assert!(!heard(&plain.clone().then("b").in_fields(true), false, field));
        assert!(heard(&plain, false, PressPlace::default()));
    }
}
