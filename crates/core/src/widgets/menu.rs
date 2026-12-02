//! Menus: a dropdown menu under its trigger, and the command palette over the page on Mod+K,
//! after sokkel-ui's `DropdownMenu` and `CommandPalette`.

use egui::{
    Context, Frame, Id, Key, Margin, Modifiers, Popup, PopupCloseBehavior, Response, Sense, Stroke, TextEdit,
    TextWrapMode, Ui, WidgetText, pos2, vec2,
};

use crate::{Icon, TextRole, Tokens, icons, tokens};

/// One entry in a menu.
#[derive(Clone, Debug)]
pub enum MenuItem {
    /// An action: its label, an icon, and the shortcut that does the same, drawn at its end.
    Action {
        label: String,
        icon: Option<Icon>,
        shortcut: Option<String>,
        destructive: bool,
        /// Shown but not chosen, dimmed.
        disabled: bool,
        /// The icon's own color, as a board column's state icon; the muted ink when `None`.
        tint: Option<egui::Color32>,
        /// What the app knows the command by, for a palette built from parts of its own.
        id: Option<String>,
        /// Quiet words: after the label in the palette, at the row's end in a menu, such as "in use".
        hint: Option<String>,
        /// An addressable code after the label in the palette, in the code face, such as a job's id.
        code: Option<String>,
        /// A quiet summary at a palette row's end, in the code face, such as a count or a time.
        meta: Option<String>,
        /// A second line under the label in the palette, muted, as the web's `detail`; the row two
        /// lines tall.
        detail: Option<String>,
        /// Other words a palette's search finds it by.
        keywords: Vec<String>,
        /// The label in the code face, for a command named by a code rather than words.
        mono: bool,
        /// Also drawn as a button on a table's row, shown while the row is pointed at, as the
        /// web's `DataAction.inline`. Needs an icon.
        inline: bool,
    },
    /// A label over the items after it.
    Label(String),
    Separator,
}

impl MenuItem {
    pub fn action(label: impl Into<String>) -> Self {
        MenuItem::Action {
            label: label.into(),
            icon: None,
            shortcut: None,
            destructive: false,
            disabled: false,
            tint: None,
            id: None,
            hint: None,
            code: None,
            meta: None,
            detail: None,
            keywords: Vec::new(),
            mono: false,
            inline: false,
        }
    }

    /// The label in the code face, for a command named by a code rather than words, as the web's
    /// `mono`.
    pub fn mono(mut self, on: bool) -> Self {
        if let MenuItem::Action { mono, .. } = &mut self {
            *mono = on;
        }
        self
    }

    /// An addressable code after the label and its hint in the palette, in the code face, such as
    /// a job's id; the search finds the command by it.
    pub fn code(mut self, text: impl Into<String>) -> Self {
        if let MenuItem::Action { code, .. } = &mut self {
            *code = Some(text.into());
        }
        self
    }

    /// A quiet summary at a palette row's end, in the code face, so a fact such as a count or a
    /// time need not become a second line.
    pub fn meta(mut self, text: impl Into<String>) -> Self {
        if let MenuItem::Action { meta, .. } = &mut self {
            *meta = Some(text.into());
        }
        self
    }

    /// The id the app knows the command by.
    pub fn id(mut self, command: impl Into<String>) -> Self {
        if let MenuItem::Action { id, .. } = &mut self {
            *id = Some(command.into());
        }
        self
    }

    /// A muted second line under the label in the palette, which its search also finds it by.
    pub fn detail(mut self, line: impl Into<String>) -> Self {
        if let MenuItem::Action { detail, .. } = &mut self {
            *detail = Some(line.into());
        }
        self
    }

    /// Quiet words after the label in the palette (at the row's end in a menu): why it cannot run
    /// now, or the choice in use.
    pub fn hint(mut self, word: impl Into<String>) -> Self {
        if let MenuItem::Action { hint, .. } = &mut self {
            *hint = Some(word.into());
        }
        self
    }

    /// Other words the palette's search finds the command by.
    pub fn keywords(mut self, words: impl IntoIterator<Item = impl Into<String>>) -> Self {
        if let MenuItem::Action { keywords, .. } = &mut self {
            keywords.extend(words.into_iter().map(Into::into));
        }
        self
    }

    /// The command's id, if it was given one.
    pub fn command_id(&self) -> Option<&str> {
        match self {
            MenuItem::Action { id, .. } => id.as_deref(),
            _ => None,
        }
    }

    /// An action shown dimmed that cannot be chosen, as the column a card is already in.
    pub fn disabled(mut self, off: bool) -> Self {
        if let MenuItem::Action { disabled, .. } = &mut self {
            *disabled = off;
        }
        self
    }

    /// The icon in a color of its own.
    pub fn tint(mut self, color: egui::Color32) -> Self {
        if let MenuItem::Action { tint, .. } = &mut self {
            *tint = Some(color);
        }
        self
    }

    pub fn icon(mut self, glyph: Icon) -> Self {
        if let MenuItem::Action { icon, .. } = &mut self {
            *icon = Some(glyph);
        }
        self
    }

    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        if let MenuItem::Action { shortcut, .. } = &mut self {
            *shortcut = Some(keys.into());
        }
        self
    }

    /// Also a button on a table's row, shown while the row is pointed at (`DataTable::actions`),
    /// as the web's `DataAction.inline`. Needs an icon.
    pub fn inline(mut self, on: bool) -> Self {
        if let MenuItem::Action { inline, .. } = &mut self {
            *inline = on;
        }
        self
    }

    /// An action that destroys, in the destructive ink.
    pub fn destructive(mut self) -> Self {
        if let MenuItem::Action { destructive, .. } = &mut self {
            *destructive = true;
        }
        self
    }
}

pub(crate) fn popover_frame(t: &Tokens) -> Frame {
    super::popup_frame(t).inner_margin(Margin::same(4))
}

/// Draw one action row; true when it was pressed.
/// How a row of actions is drawn: a dropdown menu's (a control tall, 6 in) or the palette's (34
/// tall, 8 in); both a finger tall on a phone, and lit in the accent, as every list of choices is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowLook {
    Menu,
    Palette,
}

pub(crate) fn action_row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    item: &MenuItem,
    highlighted: bool,
    look: RowLook,
) -> (Response, bool) {
    let MenuItem::Action {
        label,
        icon,
        shortcut,
        destructive,
        disabled,
        tint,
        hint,
        code,
        meta,
        detail,
        mono,
        ..
    } = item
    else {
        unreachable!()
    };
    let (height, pad) = match look {
        RowLook::Menu => (super::choice_row_height(ui.ctx(), t), 6.0),
        RowLook::Palette if super::is_phone(ui.ctx()) => (t.length("spacing-finger"), 8.0),
        RowLook::Palette => (palette_row(t), 8.0),
    };
    // a palette row with a detail is two lines tall: the detail's line more
    let detail = detail.as_ref().filter(|_| look == RowLook::Palette);
    let height = height
        + if detail.is_some() {
            TextRole::Help.line_height(t)
        } else {
            0.0
        };
    let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let sense = if *disabled { Sense::hover() } else { Sense::click() };
    let hit = ui.interact(row, id, sense).union(hit);
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !*disabled, label));
    let painter = ui.painter();
    let lit = !*disabled && (highlighted || hit.hovered() || hit.has_focus());
    if lit {
        painter.rect_filled(
            row,
            // a menu's rows round as radius-md; the palette's, in a dialog, as radius-lg
            t.radius(if look == RowLook::Menu { "md" } else { "lg" }),
            if *destructive {
                t.color_at("destructive", 0.1)
            } else {
                super::ground(t, "dropdown-menu.base.highlighted.item", "accent")
            },
        );
    }
    // a lit row's icon, label and hint take the accent's ink
    let accent_ink = lit && !*destructive;
    let ink = super::dim(
        if *destructive {
            t.color("destructive")
        } else if accent_ink {
            t.color("accent-foreground")
        } else {
            t.color("popover-foreground")
        },
        !*disabled,
    );
    let mut x = row.left() + pad;
    if let Some(glyph) = icon {
        icons::paint(
            painter,
            pos2(x + 8.0, row.center().y),
            *glyph,
            16.0,
            super::dim(
                if *destructive || accent_ink {
                    ink
                } else {
                    tint.unwrap_or(t.color("muted-foreground"))
                },
                !*disabled,
            ),
        );
        // the icon, then 8 to the label
        x += 16.0 + 8.0;
    }
    let quiet = if accent_ink {
        t.color("accent-foreground")
    } else {
        t.color("muted-foreground")
    };
    let small = |text: &str, code_face: bool, wrap: TextWrapMode, width: f32| {
        let rich = if code_face {
            egui::RichText::new(text).font(crate::mono_font(
                ui.ctx(),
                crate::mono_size(t, TextRole::Help.font(t).size),
                400.0,
            ))
        } else {
            TextRole::Help.rich(t, text)
        };
        WidgetText::from(rich).into_galley(ui, Some(wrap), width, TextRole::Help.font(t))
    };
    // a one-line palette row says its hint and its code after the label, as the web's; a menu, or
    // a two-line row, says its quiet fact at its end: the meta, the hint or the code
    let inline = look == RowLook::Palette && detail.is_none();
    let keys = shortcut
        .as_ref()
        .map(|keys| super::keys_galley(ui, t, TextRole::Help, keys, 1.0));
    let end_fact: Option<(&str, bool)> = match (look, inline) {
        (RowLook::Palette, true) => meta.as_deref().map(|m| (m, true)),
        (RowLook::Palette, false) => meta
            .as_deref()
            .map(|m| (m, true))
            .or(hint.as_deref().map(|h| (h, false)))
            .or(code.as_deref().map(|c| (c, true))),
        (RowLook::Menu, _) if keys.is_none() => hint.as_deref().map(|h| (h, false)),
        _ => None,
    };
    let end = end_fact.map(|(text, code_face)| small(text, code_face, TextWrapMode::Extend, f32::INFINITY));
    let room = row.right()
        - 8.0
        - x
        - keys.as_ref().map_or(0.0, |k| k.size().x + 16.0)
        - end.as_ref().map_or(0.0, |e| e.size().x + 12.0);
    let words = if *mono {
        egui::RichText::new(label.as_str()).font(crate::mono_font(
            ui.ctx(),
            crate::mono_size(t, TextRole::Body.font(t).size),
            400.0,
        ))
    } else {
        TextRole::Body.rich(t, label)
    };
    let galley = WidgetText::from(words).into_galley(ui, Some(TextWrapMode::Truncate), room, TextRole::Body.font(t));
    let baseline_of = |galley: &egui::Galley| {
        galley
            .rows
            .first()
            .and_then(|row| row.row.glyphs.first().map(|g| row.pos.y + g.pos.y))
            .unwrap_or(galley.size().y)
    };
    match detail {
        None => {
            let label_at = pos2(x, row.center().y - galley.size().y / 2.0);
            let baseline = label_at.y + baseline_of(&galley);
            let mut after = x + galley.size().x;
            let rest = room - galley.size().x;
            if inline {
                // on one line the hint gives way first, then the code, and the label last
                let code_full = code
                    .as_deref()
                    .map(|c| small(c, true, TextWrapMode::Extend, f32::INFINITY).size().x);
                let code_room = code_full.map(|w| w.min((rest - 8.0).max(0.0)));
                let hint_room = rest - code_room.map_or(0.0, |w| w + 8.0) - 8.0;
                for (text, code_face, width) in [
                    (hint.as_deref(), false, hint_room),
                    (code.as_deref(), true, code_room.unwrap_or(0.0)),
                ] {
                    let Some(text) = text else { continue };
                    if width < 12.0 {
                        continue;
                    }
                    let quiet_words = small(text, code_face, TextWrapMode::Truncate, width);
                    let top = baseline - baseline_of(&quiet_words);
                    let width = quiet_words.size().x;
                    ui.painter().galley(pos2(after + 8.0, top), quiet_words, quiet);
                    after += 8.0 + width;
                }
            }
            ui.painter().galley(label_at, galley, ink);
        }
        Some(detail) => {
            let under = WidgetText::from(TextRole::Help.rich(t, detail)).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                room,
                TextRole::Help.font(t),
            );
            let top = row.center().y - (galley.size().y + under.size().y) / 2.0;
            let label_height = galley.size().y;
            ui.painter().galley(pos2(x, top), galley, ink);
            ui.painter().galley(pos2(x, top + label_height), under, quiet);
        }
    }
    let mut right = row.right() - 8.0;
    if let Some(keys) = keys {
        right -= keys.size().x;
        let at = pos2(right, row.center().y - keys.size().y / 2.0);
        ui.painter().galley(at, keys, quiet);
        right -= 16.0;
    }
    if let Some(end) = end {
        let at = pos2(right - end.size().x, row.center().y - end.size().y / 2.0);
        ui.painter().galley(at, end, quiet);
    }
    let pressed = hit.clicked();
    (hit, pressed)
}

/// A menu under its trigger: actions with icons and shortcuts, labels and separators. Returns the
/// index of the action pressed this frame.
pub struct DropdownMenu<'a> {
    items: &'a [MenuItem],
    width: f32,
    default_open: bool,
    end: bool,
    center: bool,
}

impl<'a> DropdownMenu<'a> {
    pub fn new(items: &'a [MenuItem]) -> Self {
        Self {
            items,
            width: 220.0,
            default_open: false,
            end: false,
            center: false,
        }
    }

    /// Line the menu's end up with its trigger's, as `align="end"` does.
    pub fn end(mut self, end: bool) -> Self {
        self.end = end;
        self
    }

    /// Line the menu's center up with its trigger's, as `align="center"` does.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// At least this wide; by default the menu fits its widest entry.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Open the menu the first time it is shown, as a story shows it.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Show the menu for `trigger`: it opens and closes with a press on the trigger.
    pub fn show(self, trigger: &Response) -> Option<usize> {
        let ctx = trigger.ctx.clone();
        let t = tokens(&ctx);
        let popup_id = trigger.id.with("menu");
        let opened_once = trigger.id.with("menu-opened-once");
        if self.default_open && !ctx.data(|d| d.get_temp::<bool>(opened_once).unwrap_or(false)) {
            ctx.data_mut(|d| d.insert_temp(opened_once, true));
            Popup::open_id(&ctx, popup_id);
        }
        // as wide as its widest entry, and at least its trigger and 128
        let measure = |text: &str, role: TextRole| {
            // the face at its default weight, with room for the role's heavier ones
            let font = role.font(&t);
            ctx.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
                    .size()
                    .x
            }) * 1.04
        };
        let widest = self
            .items
            .iter()
            .map(|item| match item {
                MenuItem::Action {
                    label, icon, shortcut, ..
                } => {
                    16.0 + measure(label, TextRole::Body)
                        + if icon.is_some() { 24.0 } else { 0.0 }
                        + shortcut
                            .as_deref()
                            // "⌘" is drawn as an icon about as wide as a capital, which the text faces stand in for
                            .map_or(0.0, |keys| 24.0 + measure(&keys.replace('⌘', "W"), TextRole::Help))
                }
                MenuItem::Label(label) => 12.0 + measure(label, TextRole::Badge),
                MenuItem::Separator => 0.0,
            })
            .fold(0.0, f32::max);
        let width = widest.max(trigger.rect.width()).max(128.0).max(self.width);
        let mut pressed = None;
        Popup::menu(trigger)
            .id(popup_id)
            .align(if self.center {
                egui::RectAlign::BOTTOM
            } else if self.end {
                egui::RectAlign::BOTTOM_END
            } else {
                egui::RectAlign::BOTTOM_START
            })
            .frame(popover_frame(&t))
            .gap(4.0)
            .width(width)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, item) in self.items.iter().enumerate() {
                    match item {
                        MenuItem::Separator => {
                            ui.add_space(4.0);
                            let rect = ui.available_rect_before_wrap();
                            ui.painter().hline(
                                (rect.left() - 4.0)..=(rect.right() + 4.0),
                                rect.top(),
                                Stroke::new(1.0, t.color("border")),
                            );
                            ui.add_space(5.0);
                        }
                        MenuItem::Label(label) => {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.add_space(6.0);
                                ui.label(TextRole::Badge.rich(&t, label).color(t.color("muted-foreground")));
                            });
                            ui.add_space(4.0);
                        }
                        action => {
                            let (_, clicked) = action_row(ui, &t, popup_id.with(index), action, false, RowLook::Menu);
                            if clicked {
                                pressed = Some(index);
                                ui.close();
                            }
                        }
                    }
                }
            });
        pressed
    }
}

/// A group of commands in the palette, under a title.
#[derive(Clone, Debug)]
pub struct CommandGroup {
    pub title: String,
    pub items: Vec<MenuItem>,
}

impl CommandGroup {
    pub fn new(title: impl Into<String>, items: impl IntoIterator<Item = MenuItem>) -> Self {
        Self {
            title: title.into(),
            items: items.into_iter().collect(),
        }
    }
}

/// What the palette was asked this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PaletteOutcome {
    /// The command run, as its group and its index in the group.
    pub run: Option<(usize, usize)>,
    /// Escape, a press on the shade, or a command run.
    pub close: bool,
    /// The running command was let go, by Stop waiting or Escape once it had run `busy-release`:
    /// the app stops it if it can, and the palette closes.
    pub stop_waiting: bool,
}

/// The words the palette says, English by default.
#[derive(Clone, Debug)]
pub struct PaletteWords {
    pub placeholder: String,
    pub no_match: String,
    /// Beside the command that runs, in its keys' place.
    pub running: String,
    /// The row that lets a running command go, once it has run `busy-release`.
    pub stop_waiting: String,
    /// Said where nothing is listed while the app's own search is out.
    pub searching: String,
}

impl Default for PaletteWords {
    fn default() -> Self {
        Self {
            placeholder: "Search or run a command".into(),
            no_match: "No command matches.".into(),
            running: "Running".into(),
            stop_waiting: "Stop waiting".into(),
            searching: "Searching".into(),
        }
    }
}

/// Mod+K, consumed: true on the frame it is pressed. Mod is Ctrl, and on macOS Cmd or Ctrl but not
/// both, as sokkel-ui's shell binds it (`alsoCtrl`); it is heard in a field too.
pub fn palette_shortcut(ctx: &Context) -> bool {
    // an open palette takes the key itself, and closes
    if palette_open(ctx) {
        return false;
    }
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    let chord = |m: &Modifiers| {
        // `command` is Cmd on macOS and Ctrl elsewhere; `mac_cmd` is Cmd itself
        let held = if mac {
            (m.mac_cmd || m.command) != m.ctrl
        } else {
            (m.ctrl || m.command) && !m.mac_cmd
        };
        held && !m.alt && !m.shift
    };
    ctx.input_mut(|i| {
        let at = i.events.iter().position(
            |event| matches!(event, egui::Event::Key { key: Key::K, pressed: true, modifiers, .. } if chord(modifiers)),
        );
        at.map(|at| i.events.remove(at)).is_some()
    })
}

fn palette_seen_id() -> Id {
    Id::unique("sokkel-palette-seen")
}

/// A palette was drawn on the frame before this one.
fn palette_open(ctx: &Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(palette_seen_id()))
        .is_some_and(|seen| seen + 1 >= pass)
}

/// Mod+K pressed, consumed, whether or not a palette is open: what an open palette closes on.
fn mod_k(ctx: &Context) -> bool {
    ctx.data_mut(|d| d.remove::<u64>(palette_seen_id()));
    let pressed = palette_shortcut(ctx);
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(palette_seen_id(), pass));
    pressed
}

/// The command palette: a search over the page's commands in their groups, narrowed as one types,
/// the arrows moving the highlight and Enter running it.
pub struct CommandPalette<'a> {
    id: Id,
    groups: &'a [CommandGroup],
    query: &'a mut String,
    highlight: &'a mut usize,
    words: PaletteWords,
    running: Option<(usize, usize)>,
    searching: bool,
    width: f32,
    filter: PaletteFilter<'a>,
}

/// A palette row's height: 6 over and under its label's line (`py-1.5` on `text-sm`).
fn palette_row(t: &crate::Tokens) -> f32 {
    12.0 + TextRole::Body.line_height(t)
}

/// How the palette matches a command to what is typed, as the web's `filter` (`paletteFilter` in a
/// shell): each command scored, those scoring above nothing kept best first in their group, ties in
/// the order given, and the groups best first by their best command.
#[derive(Clone, Copy, Default)]
pub enum PaletteFilter<'a> {
    /// The list's own matching, cmdk's fuzzy [`command_score`] over a command's label and id,
    /// found by its keywords and second line too.
    #[default]
    Fuzzy,
    /// Every term typed found in the label, the group's title, the hint, the second line or the
    /// keywords: a label starting with the query first, then one holding it, then one holding every
    /// term, as the web's `termScore`.
    Terms,
    /// The app's own score: the command, the query and its group's title.
    Score(&'a dyn Fn(&MenuItem, &str, &str) -> f64),
}

/// How well `item` in the group titled `group` matches `query` by its terms, as the web's
/// `termScore`: 4 for a label starting with the query, 3 for one holding it, 2 for one holding
/// every term, 1 for terms found elsewhere, 0 for a term not found.
pub fn term_score(item: &MenuItem, query: &str, group: &str) -> f64 {
    let asked = query.trim().to_lowercase();
    if asked.is_empty() {
        return 1.0;
    }
    let MenuItem::Action {
        label,
        hint,
        code,
        detail,
        keywords,
        ..
    } = item
    else {
        return 0.0;
    };
    let label = label.to_lowercase();
    let found = [
        label.as_str(),
        group,
        hint.as_deref().unwrap_or(""),
        code.as_deref().unwrap_or(""),
        detail.as_deref().unwrap_or(""),
    ]
    .into_iter()
    .chain(keywords.iter().map(String::as_str))
    .collect::<Vec<_>>()
    .join("\n")
    .to_lowercase();
    let terms: Vec<&str> = asked.split_whitespace().collect();
    if !terms.iter().all(|term| found.contains(term)) {
        0.0
    } else if label.starts_with(&asked) {
        4.0
    } else if label.contains(&asked) {
        3.0
    } else if terms.iter().all(|term| label.contains(term)) {
        2.0
    } else {
        1.0
    }
}

/// When the palette's running command, and its search, began, on the context's clock.
#[derive(Clone, Copy, Default)]
struct Since {
    running: Option<f64>,
    searching: Option<f64>,
}

impl<'a> CommandPalette<'a> {
    pub fn new(
        id: impl egui::AsIdSalt,
        groups: &'a [CommandGroup],
        query: &'a mut String,
        highlight: &'a mut usize,
    ) -> Self {
        Self {
            id: Id::unique(id),
            groups,
            query,
            highlight,
            words: PaletteWords::default(),
            running: None,
            searching: false,
            width: 384.0,
            filter: PaletteFilter::Fuzzy,
        }
    }

    /// How the commands match what is typed: fuzzy by default, by terms, or by the app's score.
    pub fn filter(mut self, filter: PaletteFilter<'a>) -> Self {
        self.filter = filter;
        self
    }

    /// The box's width, as the web's `width` (and the shell's `paletteWidth`): 384 by default
    /// (`sm`), 512 `md` or 672 `lg`, for a chooser whose rows say more than a command's name. A
    /// window too narrow for it keeps 16 either side.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The command that is running, by its group and index, as F23 holds it: the palette stays
    /// open (Escape, Mod+K and the shade do nothing) and other choices are ignored, the command's
    /// row says it runs, and after `busy-release` a Stop waiting row at the list's top, and Escape,
    /// let it go (`PaletteOutcome::stop_waiting`).
    pub fn running(mut self, command: Option<(usize, usize)>) -> Self {
        self.running = command;
        self
    }

    /// The app's own search is out: after `wait-shown` the palette says Searching where nothing is
    /// listed, or dims the earlier rows and passes over them; an answer sooner draws neither.
    pub fn searching(mut self, searching: bool) -> Self {
        self.searching = searching;
        self
    }

    pub fn words(mut self, words: PaletteWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ctx: &Context) -> PaletteOutcome {
        let t = tokens(ctx);
        // how long the command has run and the search been out, on the context's clock
        let now = ctx.input(|i| i.time);
        let since_id = self.id.with("since");
        let mut since: Since = ctx.data(|d| d.get_temp(since_id)).unwrap_or_default();
        since.running = self.running.map(|_| since.running.unwrap_or(now));
        since.searching = self.searching.then(|| since.searching.unwrap_or(now));
        ctx.data_mut(|d| d.insert_temp(since_id, since));
        let after = |start: Option<f64>, key: &str, or: f32| {
            start.map(|start| {
                let wait = f64::from(t.duration(key).unwrap_or(or)) / 1000.0;
                let left = start + wait - now;
                if left > 0.0 {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
                }
                left <= 0.0
            })
        };
        let busy = self.running.is_some();
        let released = after(since.running, "busy-release", 5000.0).unwrap_or(false);
        let waiting = after(since.searching, "wait-shown", 300.0).unwrap_or(false);
        // the commands that match, by group and index, in the order they show: with a query, each
        // scored by the filter, the rows that score kept best first in their group and the groups
        // best first; each group's best score and its rows: (score, group, index)
        type Scored = (f64, Vec<(f64, usize, usize)>);
        let mut groups: Vec<Scored> = Vec::new();
        for (g, group) in self.groups.iter().enumerate() {
            let mut rows = Vec::new();
            for (i, item) in group.items.iter().enumerate() {
                let MenuItem::Action {
                    label,
                    id,
                    keywords,
                    detail,
                    ..
                } = item
                else {
                    continue;
                };
                if self.query.trim().is_empty() {
                    rows.push((1.0, g, i));
                    continue;
                }
                let score = match self.filter {
                    PaletteFilter::Fuzzy => {
                        let value = match id {
                            Some(id) => format!("{label} {id}"),
                            None => label.clone(),
                        };
                        let aliases: Vec<&str> = keywords.iter().map(String::as_str).chain(detail.as_deref()).collect();
                        let aliases: Vec<&str> = aliases.into_iter().map(str::trim).collect();
                        command_score(value.trim(), self.query, &aliases)
                    }
                    PaletteFilter::Terms => term_score(item, self.query, &group.title),
                    PaletteFilter::Score(score) => score(item, self.query, &group.title),
                };
                if score > 0.0 {
                    rows.push((score, g, i));
                }
            }
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            let best = rows.first().map_or(0.0, |row| row.0);
            if !rows.is_empty() {
                groups.push((best, rows));
            }
        }
        // the groups go best first by their best command, ties in their order, as the web's
        // `filterCommands` sorts them
        groups.sort_by(|a, b| b.0.total_cmp(&a.0));
        let shown: Vec<(usize, usize)> = groups
            .into_iter()
            .flat_map(|(_, rows)| rows.into_iter().map(|(_, g, i)| (g, i)))
            .collect();
        // Mod+K closes an open palette, as it opens a closed one
        let toggled = mod_k(ctx);
        let (down, up, home, end, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Home),
                i.consume_key(Modifiers::NONE, Key::End),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        if shown.is_empty() {
            *self.highlight = 0;
        } else {
            // the arrows stop at the first and the last row; Home and End reach them
            let last = shown.len() - 1;
            if down {
                *self.highlight = (*self.highlight + 1).min(last);
            }
            if up {
                *self.highlight = self.highlight.saturating_sub(1);
            }
            if home {
                *self.highlight = 0;
            }
            if end {
                *self.highlight = last;
            }
            *self.highlight = (*self.highlight).min(last);
        }
        let mut outcome = PaletteOutcome::default();
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        if busy {
            // held while the command runs; once released, Escape lets it go
            if released && escape {
                outcome.stop_waiting = true;
                outcome.close = true;
                return outcome;
            }
        } else if toggled {
            outcome.close = true;
            return outcome;
        }
        // a choice is ignored while a command runs, or while the earlier rows wait on a search
        let choosing = !busy && !(self.searching && waiting);
        if choosing
            && enter
            && let Some(choice) = shown.get(*self.highlight)
        {
            outcome.run = Some(*choice);
        }
        // a dialog a third of the way down the window, as wide as its `width` (`max-w-sm` by default)
        let window = ctx.content_rect();
        let width = self.width.min(window.width() - 32.0);
        let inset = t.length("palette-inset");
        let row_x = t.length("palette-row-inset-x");
        let area = egui::Area::new(self.id.with("area"))
            .anchor(egui::Align2::CENTER_TOP, vec2(0.0, (window.height() / 3.0).round()));
        let moved = down || up;
        let response = egui::Modal::new(self.id)
            .area(area)
            .backdrop_color(t.color_at("shade", 0.1))
            .frame(super::dialog_frame(&t).inner_margin(Margin::same(inset as i8)))
            .show(ctx, |ui| {
                let inner = width - 2.0 - 2.0 * inset;
                ui.set_width(inner);
                ui.spacing_mut().item_spacing.y = 0.0;
                // the search: a field on the input's tint, 4 in from the palette's own inset
                ui.add_space(4.0);
                let (field, _) = ui.allocate_exact_size(vec2(inner, t.density("control")), Sense::hover());
                let field = field.shrink2(vec2(4.0, 0.0));
                ui.painter().rect(
                    field,
                    t.radius("control"),
                    t.color_at("input", 0.3),
                    Stroke::new(1.0, t.color_at("input", 0.3)),
                    egui::StrokeKind::Inside,
                );
                icons::paint(
                    ui.painter(),
                    pos2(field.left() + 16.0, field.center().y),
                    Icon::Search,
                    16.0,
                    t.color("muted-foreground").gamma_multiply(0.5),
                );
                let text = egui::Rect::from_min_max(pos2(field.left() + 31.0, field.top()), field.max - vec2(8.0, 0.0));
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(text)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                // centered in the floor egui 0.37 sets a text edit's height to
                let edit = TextEdit::singleline(self.query)
                    .align(egui::Align2::LEFT_CENTER)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .font(TextRole::Body.font(&t))
                    .text_color(t.color("popover-foreground"))
                    .hint_text(
                        TextRole::Body
                            .rich(&t, &self.words.placeholder)
                            .color(t.color("muted-foreground")),
                    )
                    .desired_width(text.width());
                child.add(edit).accessible_name(&self.words.placeholder).request_focus();
                // released, a row at the list's top lets the running command go
                if busy && released {
                    ui.add_space(4.0);
                    let stop = MenuItem::action(self.words.stop_waiting.clone()).icon(Icon::X);
                    let (_, clicked) = ui
                        .horizontal(|ui| {
                            ui.add_space(4.0);
                            ui.allocate_ui(vec2(inner - 8.0, palette_row(&t)), |ui| {
                                action_row(ui, &t, self.id.with("stop-waiting"), &stop, false, RowLook::Palette)
                            })
                            .inner
                        })
                        .inner;
                    if clicked {
                        outcome.stop_waiting = true;
                    }
                }
                if shown.is_empty() {
                    let words = if self.searching && waiting {
                        &self.words.searching
                    } else {
                        &self.words.no_match
                    };
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(TextRole::Body.rich(&t, words).color(t.color("popover-foreground")));
                    });
                    ui.add_space(24.0);
                    return;
                }
                // the earlier rows, dimmed and passed over, while the search is out past its wait
                if self.searching && waiting {
                    ui.multiply_opacity(0.5);
                }
                // the groups, scrolling past 384 or 60 percent of the window and fading at the foot:
                // each 4 in, its title 6 over and under its `text-xs` line, a rule between them, 6
                // under the last
                let searchless = self.query.is_empty();
                let most = 384.0_f32.min(window.height() * 0.6);
                let list = egui::ScrollArea::vertical()
                    .id_salt(self.id.with("list"))
                    .max_height(most)
                    .min_scrolled_height(most)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let mut last_group = None;
                        for (position, (g, i)) in shown.iter().enumerate() {
                            if last_group != Some(*g) {
                                if last_group.is_some() {
                                    ui.add_space(4.0);
                                }
                                // the rule between groups, drawn while nothing is typed, as cmdk's
                                // separator
                                if last_group.is_some() && searchless {
                                    let (rule, _) = ui.allocate_exact_size(vec2(inner, 1.0), Sense::hover());
                                    ui.painter().hline(
                                        (rule.left() - inset)..=(rule.right() + inset),
                                        rule.center().y,
                                        Stroke::new(1.0, t.color("border")),
                                    );
                                }
                                ui.add_space(4.0);
                                let (head, _) = ui
                                    .allocate_exact_size(vec2(inner, 12.0 + t.text("xs").line_height), Sense::hover());
                                let title = WidgetText::from(TextRole::Badge.rich(&t, &self.groups[*g].title))
                                    .into_galley(
                                        ui,
                                        Some(TextWrapMode::Truncate),
                                        inner - 2.0 * row_x,
                                        TextRole::Badge.font(&t),
                                    );
                                ui.painter().galley(
                                    pos2(head.left() + 4.0 + row_x, head.center().y - title.size().y / 2.0),
                                    title,
                                    t.color("muted-foreground"),
                                );
                                last_group = Some(*g);
                            }
                            let item = &self.groups[*g].items[*i];
                            let (hit, clicked) = ui
                                .horizontal(|ui| {
                                    ui.add_space(4.0);
                                    ui.allocate_ui(vec2(inner - 8.0, palette_row(&t)), |ui| {
                                        action_row(
                                            ui,
                                            &t,
                                            self.id.with((g, i)),
                                            item,
                                            position == *self.highlight,
                                            RowLook::Palette,
                                        )
                                    })
                                    .inner
                                })
                                .inner;
                            if position == *self.highlight && moved {
                                hit.scroll_to_me(None);
                            }
                            if self.running == Some((*g, *i)) {
                                // the running command's spinner and word in its keys' place
                                let words = WidgetText::from(
                                    TextRole::Help
                                        .rich(&t, &self.words.running)
                                        .color(t.color("muted-foreground")),
                                )
                                .into_galley(
                                    ui,
                                    Some(TextWrapMode::Extend),
                                    f32::INFINITY,
                                    TextRole::Help.font(&t),
                                );
                                let right = hit.rect.right() - row_x;
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_max(
                                        pos2(right - words.size().x - 22.0, hit.rect.top() + 2.0),
                                        pos2(right + 2.0, hit.rect.bottom() - 2.0),
                                    ),
                                    0.0,
                                    if position == *self.highlight {
                                        t.color("accent")
                                    } else {
                                        t.color("popover")
                                    },
                                );
                                super::spinner(
                                    ui,
                                    ui.painter(),
                                    pos2(right - words.size().x - 12.0, hit.rect.center().y),
                                    5.0,
                                    t.color("muted-foreground"),
                                );
                                ui.painter().galley(
                                    pos2(right - words.size().x, hit.rect.center().y - words.size().y / 2.0),
                                    words,
                                    t.color("muted-foreground"),
                                );
                                // what a screen reader hears of the running row
                                let said = self.words.running.clone();
                                ui.interact(hit.rect, self.id.with("running"), Sense::hover())
                                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
                            }
                            if choosing && hit.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                                *self.highlight = position;
                            }
                            if choosing && clicked {
                                outcome.run = Some((*g, *i));
                            }
                        }
                        ui.add_space(6.0);
                    });
                // the foot fades while more is below, as shadcn's `scroll-fade-b`: over its last
                // twelfth, at most 40, to nothing at the edge
                let below = list.content_size.y - list.inner_rect.height() - list.state.clamped_offset().y;
                if below > 0.5 {
                    let size = (list.inner_rect.height() * 0.12).min(40.0);
                    let fade = egui::Rect::from_min_max(
                        egui::pos2(list.inner_rect.left(), list.inner_rect.bottom() - size),
                        list.inner_rect.max,
                    );
                    ui.painter().add(egui::Shape::gradient_rect(
                        fade,
                        egui::epaint::Direction::TopDown,
                        [egui::Color32::TRANSPARENT, t.color("popover")],
                    ));
                }
            });
        // a running command holds the palette until it is let go
        outcome.close = if busy {
            outcome.stop_waiting
        } else {
            response.should_close() || outcome.run.is_some()
        };
        outcome
    }
}

// How well `abbreviation` matches `string` and its aliases, from 0 to 1, as cmdk 1.1.1's
// `commandScore` (MIT, see THIRD_PARTY_NOTICES.md), which sokkel-ui's palette matches by: a run of
// matching letters scores 1, a match at a word's start after a space 0.9 and after another break
// 0.8, any other match 0.17, and a transposed pair 0.1; each skipped letter, a case mismatch and an
// unmatched tail cost a little more.
const SCORE_CONTINUE_MATCH: f64 = 1.0;
const SCORE_SPACE_WORD_JUMP: f64 = 0.9;
const SCORE_NON_SPACE_WORD_JUMP: f64 = 0.8;
const SCORE_CHARACTER_JUMP: f64 = 0.17;
const SCORE_TRANSPOSITION: f64 = 0.1;
const PENALTY_SKIPPED: f64 = 0.999;
const PENALTY_CASE_MISMATCH: f64 = 0.9999;
const PENALTY_NOT_COMPLETE: f64 = 0.99;

fn is_gap(c: char) -> bool {
    "\\/_+.#\"@[({&".contains(c)
}

fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '-'
}

/// Lower case, with every space and hyphen a space, so they match each other; one character for
/// each of the string's.
fn format_input(chars: &[char]) -> Vec<char> {
    chars
        .iter()
        .map(|c| {
            if is_space(*c) {
                ' '
            } else {
                c.to_lowercase().next().unwrap_or(*c)
            }
        })
        .collect()
}

struct Scoring<'s> {
    string: &'s [char],
    abbreviation: &'s [char],
    lower: &'s [char],
    lower_abbreviation: &'s [char],
    memo: std::collections::HashMap<(usize, usize), f64>,
}

impl Scoring<'_> {
    fn find(&self, c: char, from: usize) -> Option<usize> {
        self.lower.get(from..)?.iter().position(|x| *x == c).map(|at| at + from)
    }

    fn score(&mut self, string_index: usize, abbreviation_index: usize) -> f64 {
        if abbreviation_index == self.abbreviation.len() {
            return if string_index == self.string.len() {
                SCORE_CONTINUE_MATCH
            } else {
                PENALTY_NOT_COMPLETE
            };
        }
        if let Some(known) = self.memo.get(&(string_index, abbreviation_index)) {
            return *known;
        }
        let wanted = self.lower_abbreviation[abbreviation_index];
        let next_wanted = self.lower_abbreviation.get(abbreviation_index + 1).copied();
        let mut index = self.find(wanted, string_index);
        let mut high = 0.0;
        while let Some(at) = index {
            let mut score = self.score(at + 1, abbreviation_index + 1);
            let before = at.checked_sub(1).map(|b| self.string[b]);
            if score > high {
                if at == string_index {
                    score *= SCORE_CONTINUE_MATCH;
                } else if before.is_some_and(is_gap) {
                    score *= SCORE_NON_SPACE_WORD_JUMP;
                    let breaks = self.string[string_index..at - 1].iter().filter(|c| is_gap(**c)).count();
                    if breaks > 0 && string_index > 0 {
                        score *= PENALTY_SKIPPED.powi(breaks as i32);
                    }
                } else if before.is_some_and(is_space) {
                    score *= SCORE_SPACE_WORD_JUMP;
                    let breaks = self.string[string_index..at - 1]
                        .iter()
                        .filter(|c| is_space(**c))
                        .count();
                    if breaks > 0 && string_index > 0 {
                        score *= PENALTY_SKIPPED.powi(breaks as i32);
                    }
                } else {
                    score *= SCORE_CHARACTER_JUMP;
                    if string_index > 0 {
                        score *= PENALTY_SKIPPED.powi((at - string_index) as i32);
                    }
                }
                if self.string[at] != self.abbreviation[abbreviation_index] {
                    score *= PENALTY_CASE_MISMATCH;
                }
            }
            // a transposed pair, or a doubled letter, is tried as the two letters swapped
            let lower_before = at.checked_sub(1).map(|b| self.lower[b]);
            if (score < SCORE_TRANSPOSITION && next_wanted.is_some() && lower_before == next_wanted)
                || (next_wanted == Some(wanted) && lower_before != Some(wanted))
            {
                let transposed = self.score(at + 1, abbreviation_index + 2);
                if transposed * SCORE_TRANSPOSITION > score {
                    score = transposed * SCORE_TRANSPOSITION;
                }
            }
            if score > high {
                high = score;
            }
            index = self.find(wanted, at + 1);
        }
        self.memo.insert((string_index, abbreviation_index), high);
        high
    }
}

/// How well `abbreviation` matches `string` and its `aliases`, from 0 (not at all) to 1, as the
/// palette's own matching scores a command, after cmdk's `commandScore`.
pub fn command_score(string: &str, abbreviation: &str, aliases: &[&str]) -> f64 {
    let all = if aliases.is_empty() {
        string.to_owned()
    } else {
        format!("{string} {}", aliases.join(" "))
    };
    let string: Vec<char> = all.chars().collect();
    let abbreviation: Vec<char> = abbreviation.chars().collect();
    let lower = format_input(&string);
    let lower_abbreviation = format_input(&abbreviation);
    let mut scoring = Scoring {
        string: &string,
        abbreviation: &abbreviation,
        lower: &lower,
        lower_abbreviation: &lower_abbreviation,
        memo: std::collections::HashMap::new(),
    };
    scoring.score(0, 0)
}

#[cfg(test)]
mod score_tests {
    use super::command_score;

    #[test]
    fn scores_as_cmdk_does() {
        // a whole word from the start is a run of matches
        assert!((command_score("Wall", "wall", &[]) - 0.9999).abs() < 1e-12);
        // nothing of it: no match
        assert_eq!(command_score("Wall", "xyz", &[]), 0.0);
        // a word's start beats a letter inside a word
        assert!(command_score("Go to sightings", "sig", &[]) > command_score("Go to designs", "sig", &[]));
        // found by an alias
        assert!(command_score("Take the tour", "help", &["help", "guide"]) > 0.0);
        // a letter skipped in order still matches, below a run
        assert!(command_score("Open alerts", "oal", &[]) > 0.0);
        // a transposed pair still matches, weakly
        assert!(command_score("wall", "awll", &[]) > 0.0);
    }

    #[test]
    fn terms_score_as_sokkel_ui_scores_them() {
        use super::{MenuItem, term_score};
        let item = MenuItem::action("Open nightly-export")
            .hint("harbor")
            .detail("every night at 02:00")
            .keywords(["export"]);
        // the label starting with the query, holding it, holding every term, terms elsewhere
        assert_eq!(term_score(&item, "open night", "Jobs"), 4.0);
        assert_eq!(term_score(&item, "nightly", "Jobs"), 3.0);
        assert_eq!(term_score(&item, "export open", "Jobs"), 2.0);
        assert_eq!(term_score(&item, "harbor jobs", "Jobs"), 1.0);
        // a term found nowhere leaves it out, and nothing typed keeps it
        assert_eq!(term_score(&item, "open juniper", "Jobs"), 0.0);
        assert_eq!(term_score(&item, "  ", "Jobs"), 1.0);
    }

    #[test]
    fn scores_as_sokkel_ui_does_to_the_digit() {
        // each as sokkel-ui's commandScore gives it under bun
        let pairs: [(&str, &str, &[&str], f64); 10] = [
            ("Wall wall", "wall", &[], 0.989901),
            ("Go to Sightings sightings", "sig", &["What the finder saw"], 0.891),
            ("Take the tour tour", "tur", &[], 0.167451026104),
            ("Open alerts open-alerts", "oal", &[], 0.8909109),
            ("wall", "awll", &[], 0.1),
            ("Review Harbor quay review-harbor-quay", "harbor q", &[], 0.8909109),
            ("Take every open alert take-all", "take", &["x"], 0.989901),
            ("Juniper/dock #2 (east)", "dock 2", &[], 0.6336),
            ("Larkspur road", "lr", &[], 0.8909109),
            ("Settings", "SET", &[], 0.9898020099),
        ];
        for (string, abbreviation, aliases, web) in pairs {
            let ours = command_score(string, abbreviation, aliases);
            assert!(
                (ours - web).abs() < 1e-9,
                "{string} / {abbreviation}: {ours} against {web}"
            );
        }
    }
}
