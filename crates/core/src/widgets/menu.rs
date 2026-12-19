//! Menus: a dropdown menu under its trigger, and the command palette over the page on Mod+K,
//! after sokkel-ui's `DropdownMenu` and `CommandPalette`.

use egui::{
    Context, Frame, Id, Key, Margin, Modifiers, Popup, PopupCloseBehavior, Response, Sense, Stroke, TextEdit,
    TextWrapMode, Ui, WidgetText, pos2, vec2,
};

use crate::{Icon, TextRole, Tokens, icons, tokens};

/// The status inks a palette row's hint, second line or meta can take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteTone {
    Critical,
    Warning,
    Good,
    Info,
}

impl PaletteTone {
    fn ink(self, t: &Tokens) -> egui::Color32 {
        t.color(match self {
            PaletteTone::Critical => "critical-ink",
            PaletteTone::Warning => "warning-ink",
            PaletteTone::Good => "good-ink",
            PaletteTone::Info => "info-ink",
        })
    }
}

/// Paints a picture into a rect.
pub type PaintArtwork = dyn Fn(&egui::Painter, egui::Rect) + Send + Sync;

/// A picture painted into a palette row's tile.
#[derive(Clone)]
pub struct RowArtwork(pub std::sync::Arc<PaintArtwork>);

impl std::fmt::Debug for RowArtwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RowArtwork")
    }
}

/// One entry in a menu.
#[derive(Clone, Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "a menu holds a few entries, most of them actions"
)]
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
        /// A dot 8 across in a color in the icon's place, as a track card's affiliations each
        /// lead with theirs.
        dot: Option<egui::Color32>,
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
        /// web's `DataAction.inline`. Needs an icon, unless `inline_label`.
        inline: bool,
        /// Drawn on the row with its label beside its icon (an `xs` ghost button), as the web's
        /// `inline: 'label'`.
        inline_label: bool,
        /// Why a disabled command cannot run now, said in the hint's place.
        reason: Option<String>,
        /// The status ink of the hint, or of a two-line row's second line, as the web's `tone`.
        tone: Option<PaletteTone>,
        /// The status ink of the meta, as the web's `metaTone`.
        meta_tone: Option<PaletteTone>,
        /// What the row is, said faint at its end (Page, Job), unless its group's kind says it.
        kind: Option<String>,
        /// The palette foot's word for choosing it (Open, Run, Switch), over its group's.
        verb: Option<String>,
        /// The keys of a sequence's second press, drawn after the shortcut's with "then" between.
        next: Option<String>,
        /// A picture at a palette row's start in the icon's place; the row two lines tall.
        artwork: Option<RowArtwork>,
        /// The artwork's tile round, as a person's picture.
        round: bool,
        /// One of a group of choices, as the web's `DropdownMenuRadioItem`: the label 28 in, a
        /// check before it while it is the one chosen; with `check`, a setting turned on or off.
        checked: Option<bool>,
        /// A check row, as the web's `DropdownMenuCheckboxItem`, rather than a radio row: a
        /// setting turned over by a press while the menu stays open.
        check: bool,
        /// The row stepped in 28, as the web's `inset`, for a menu lining its words up by hand.
        inset: bool,
        /// Whether a press closes the menu, as Base UI's `closeOnClick`: by default an action's
        /// closes it and a check or radio row's leaves it open.
        close_on_click: Option<bool>,
    },
    /// A label over the items after it.
    Label(String),
    /// A label stepped in 28 on its own, as the web's `DropdownMenuLabel` `inset`, lining its words
    /// up with inset rows in a menu that holds no check: `MenuItem::label(..).inset(true)`.
    InsetLabel(String),
    Separator,
    /// A row that opens its own menu beside the menu, as the web's `DropdownMenuSub`: its label and
    /// icon, a chevron at its end, and its items. A menu numbers the items depth first: the row
    /// takes one index and its items the ones after it, so a pressed item inside is told by its
    /// place in that order.
    Submenu {
        label: String,
        icon: Option<Icon>,
        items: Vec<MenuItem>,
        /// At least this wide, as the web's sub content's `w-52`; it fits its widest entry.
        width: Option<f32>,
        /// What is chosen inside, said muted before the chevron, as the captions menu's choices say.
        hint: Option<String>,
        /// Open the first time it is shown, as a story shows it (the web's `defaultOpen`).
        default_open: bool,
        /// The row stepped in 28, as the web's `inset`.
        inset: bool,
    },
}

impl MenuItem {
    /// A row that opens `items` in a menu beside the menu, as the web's `DropdownMenuSub`.
    pub fn submenu(label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        MenuItem::Submenu {
            label: label.into(),
            icon: None,
            items,
            width: None,
            hint: None,
            default_open: false,
            inset: false,
        }
    }

    /// How many indices the entry takes in a menu's depth-first order: one, and a submenu's items.
    pub fn span(&self) -> usize {
        match self {
            MenuItem::Submenu { items, .. } => 1 + items.iter().map(MenuItem::span).sum::<usize>(),
            _ => 1,
        }
    }

    /// Open the submenu the first time it is shown, as the web's `defaultOpen`.
    pub fn sub_default_open(mut self, open: bool) -> Self {
        if let MenuItem::Submenu { default_open, .. } = &mut self {
            *default_open = open;
        }
        self
    }

    /// The submenu's width at least, as the web's sub content's class does.
    pub fn sub_width(mut self, at_least: f32) -> Self {
        if let MenuItem::Submenu { width, .. } = &mut self {
            *width = Some(at_least);
        }
        self
    }

    pub fn action(label: impl Into<String>) -> Self {
        MenuItem::Action {
            label: label.into(),
            icon: None,
            shortcut: None,
            destructive: false,
            disabled: false,
            tint: None,
            dot: None,
            id: None,
            hint: None,
            code: None,
            meta: None,
            detail: None,
            keywords: Vec::new(),
            mono: false,
            inline: false,
            inline_label: false,
            reason: None,
            tone: None,
            meta_tone: None,
            kind: None,
            verb: None,
            next: None,
            artwork: None,
            round: false,
            checked: None,
            check: false,
            inset: false,
            close_on_click: None,
        }
    }

    /// One of a group of choices, the check before it while `on`, as the web's radio item.
    pub fn checked(mut self, on: bool) -> Self {
        if let MenuItem::Action { checked, .. } = &mut self {
            *checked = Some(on);
        }
        self
    }

    /// A setting turned on or off, the check before it while `on`, as the web's
    /// `DropdownMenuCheckboxItem`: a press turns it over (the app flips it on the index the menu
    /// answers) and the menu stays open.
    pub fn check(mut self, on: bool) -> Self {
        if let MenuItem::Action { checked, check, .. } = &mut self {
            *checked = Some(on);
            *check = true;
        }
        self
    }

    /// A label over the items after it, as [`MenuItem::Label`].
    pub fn label(label: impl Into<String>) -> Self {
        MenuItem::Label(label.into())
    }

    /// Step the row or the label in 28, past where a check stands, as the web's `inset`.
    pub fn inset(mut self, on: bool) -> Self {
        match &mut self {
            MenuItem::Action { inset, .. } | MenuItem::Submenu { inset, .. } => *inset = on,
            MenuItem::Label(label) | MenuItem::InsetLabel(label) => {
                let label = std::mem::take(label);
                self = if on {
                    MenuItem::InsetLabel(label)
                } else {
                    MenuItem::Label(label)
                };
            }
            MenuItem::Separator => {}
        }
        self
    }

    /// Whether a press closes the menu, as Base UI's `closeOnClick`: an action's does and a check
    /// or radio row's does not, unless set here.
    pub fn close_on_click(mut self, close: bool) -> Self {
        if let MenuItem::Action { close_on_click, .. } = &mut self {
            *close_on_click = Some(close);
        }
        self
    }

    /// Whether a press on the row closes its menu.
    fn closes(&self) -> bool {
        match self {
            MenuItem::Action {
                checked,
                close_on_click,
                ..
            } => close_on_click.unwrap_or(checked.is_none()),
            _ => true,
        }
    }

    /// Whether the keys reach the row: an action that is not off, or a submenu's row.
    fn reachable(&self) -> bool {
        matches!(
            self,
            MenuItem::Action { disabled: false, .. } | MenuItem::Submenu { .. }
        )
    }

    /// The words the row starts with, for typing to find it.
    fn typed_words(&self) -> Option<&str> {
        match self {
            MenuItem::Action { label, .. } | MenuItem::Submenu { label, .. } => Some(label),
            _ => None,
        }
    }

    /// Lists the command dimmed and never runs it, saying why in the hint's place, as the web's
    /// `disabled` given words.
    pub fn disabled_because(mut self, why: impl Into<String>) -> Self {
        if let MenuItem::Action { disabled, reason, .. } = &mut self {
            *disabled = true;
            *reason = Some(why.into());
        }
        self
    }

    /// Sets the hint, or a two-line row's second line, in a status ink.
    pub fn tone(mut self, ink: PaletteTone) -> Self {
        if let MenuItem::Action { tone, .. } = &mut self {
            *tone = Some(ink);
        }
        self
    }

    /// Sets the meta in a status ink: a summary saying something is missing, critical.
    pub fn meta_tone(mut self, ink: PaletteTone) -> Self {
        if let MenuItem::Action { meta_tone, .. } = &mut self {
            *meta_tone = Some(ink);
        }
        self
    }

    /// What the row is, said at its end (Page, Form, Receipt), so a group of mixed things tells
    /// them apart; left out where its group's kind already says it.
    pub fn kind(mut self, word: impl Into<String>) -> Self {
        if let MenuItem::Action { kind, .. } = &mut self {
            *kind = Some(word.into());
        }
        self
    }

    /// The palette foot's word for what choosing this row does, said beside Enter while it is the
    /// active row; its group's verb, then the palette's `open` word, when not given.
    pub fn verb(mut self, word: impl Into<String>) -> Self {
        if let MenuItem::Action { verb, .. } = &mut self {
            *verb = Some(word.into());
        }
        self
    }

    /// The keys of a sequence's second press, drawn after the shortcut's with the word `then`
    /// between: G then D.
    pub fn next(mut self, keys: impl Into<String>) -> Self {
        if let MenuItem::Action { next, .. } = &mut self {
            *next = Some(keys.into());
        }
        self
    }

    /// A picture at the palette row's start in the icon's place, painted into its 32 square tile,
    /// such as a drawn cover or a person's picture; the row two lines tall.
    pub fn artwork(mut self, paint: impl Fn(&egui::Painter, egui::Rect) + Send + Sync + 'static) -> Self {
        if let MenuItem::Action { artwork, .. } = &mut self {
            *artwork = Some(RowArtwork(std::sync::Arc::new(paint)));
        }
        self
    }

    /// The artwork's tile round, as a person's picture.
    pub fn round(mut self, on: bool) -> Self {
        if let MenuItem::Action { round, .. } = &mut self {
            *round = on;
        }
        self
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
        if let MenuItem::Action { hint, .. } | MenuItem::Submenu { hint, .. } = &mut self {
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

    /// A dot 8 across in `color` before the label, 6 apart, in the icon's place, as sokkel-ui's
    /// menu items lead with a `Dot`; an icon given too is drawn in its stead.
    pub fn dot(mut self, color: egui::Color32) -> Self {
        if let MenuItem::Action { dot, .. } = &mut self {
            *dot = Some(color);
        }
        self
    }

    pub fn icon(mut self, glyph: Icon) -> Self {
        if let MenuItem::Action { icon, .. } | MenuItem::Submenu { icon, .. } = &mut self {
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

    /// Also a button on a table's row with its label beside its icon, if any: an `xs` ghost
    /// button, as the web's `DataAction.inline` of `'label'`.
    pub fn inline_label(mut self, on: bool) -> Self {
        if let MenuItem::Action {
            inline, inline_label, ..
        } = &mut self
        {
            *inline = on;
            *inline_label = on;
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

/// Lays out a quiet piece of a row in the help size, in the code face or not.
fn small_galley(
    ui: &Ui,
    t: &Tokens,
    text: &str,
    code_face: bool,
    wrap: TextWrapMode,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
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
}

/// A label's first baseline, from its galley's top.
fn baseline_of(galley: &egui::Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|row| row.row.glyphs.first().map(|g| row.pos.y + g.pos.y))
        .unwrap_or(galley.size().y)
}

/// A row's label in the body size, or in the code face with `mono`.
fn label_galley(ui: &Ui, t: &Tokens, label: &str, mono: bool, room: f32) -> std::sync::Arc<egui::Galley> {
    let words = if mono {
        egui::RichText::new(label).font(crate::mono_font(
            ui.ctx(),
            crate::mono_size(t, TextRole::Body.font(t).size),
            400.0,
        ))
    } else {
        TextRole::Body.rich(t, label)
    };
    WidgetText::from(words).into_galley(ui, Some(TextWrapMode::Truncate), room.max(1.0), TextRole::Body.font(t))
}

/// Draw one dropdown menu row (a control tall, 6 in, a finger tall on a phone, lit in the accent
/// as every list of choices is); true when it was pressed. With `gutter` the menu holds a check or
/// radio row, and the row's words start 28 in past where a check stands.
pub(crate) fn action_row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    item: &MenuItem,
    highlighted: bool,
    gutter: bool,
) -> (Response, bool) {
    let MenuItem::Action {
        label,
        icon,
        shortcut,
        destructive,
        disabled,
        tint,
        dot,
        hint,
        reason,
        mono,
        checked,
        check,
        inset,
        ..
    } = item
    else {
        unreachable!()
    };
    let height = super::choice_row_height(ui.ctx(), t);
    let pad = 6.0;
    // the place alone, so the row is one focus stop: the one the keys reach by its id
    let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let sense = if *disabled { Sense::hover() } else { Sense::click() };
    let hit = ui.interact(row, id, sense).union(hit);
    hit.widget_info(|| match checked {
        // a check row and a radio row say whether they are on, as menuitemcheckbox and menuitemradio
        Some(on) => egui::WidgetInfo::selected(
            if *check {
                egui::Role::MenuItemCheckBox
            } else {
                egui::Role::MenuItemRadio
            },
            !*disabled,
            *on,
            label,
        ),
        None => egui::WidgetInfo::labeled(egui::Role::Button, !*disabled, label),
    });
    let painter = ui.painter();
    let lit = !*disabled && (highlighted || hit.hovered() || hit.has_focus());
    if lit {
        painter.rect_filled(
            row,
            t.radius("md"),
            if *destructive {
                // destructive/10, destructive/20 in the dark
                t.paint("dropdown-menu.base.destructive+highlighted.item")
                    .and_then(|p| p.ground)
                    .unwrap_or_else(|| t.color_at("destructive", if t.dark { 0.2 } else { 0.1 }))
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
    if let Some(on) = checked {
        // a check or radio item's check in a 16 box 6 in, its label 28 in (`pl-7`) whether on or not
        if *on {
            icons::paint(painter, pos2(x + 8.0, row.center().y), Icon::Check, 16.0, ink);
        }
    }
    if checked.is_some() || gutter || *inset {
        // past the gutter, where a check stands, as every row of a menu holding one
        x = row.left() + 28.0;
    }
    if let Some(glyph) = icon {
        // in the row's ink, as the web's icons take `currentColor`, unless it has a color of its own
        icons::paint(
            painter,
            pos2(x + 8.0, row.center().y),
            *glyph,
            16.0,
            super::dim(
                if *destructive || accent_ink {
                    ink
                } else {
                    tint.unwrap_or(ink)
                },
                !*disabled,
            ),
        );
        // the icon, then 8 to the label
        x += 16.0 + 8.0;
    } else if let Some(color) = dot {
        // the dot 8 across, then 6 to the label, as the web's item spaces its children
        painter.circle_filled(pos2(x + 4.0, row.center().y), 4.0, super::dim(*color, !*disabled));
        x += 8.0 + 6.0;
    }
    let quiet = super::dim(
        if accent_ink {
            t.color("accent-foreground")
        } else {
            t.color("muted-foreground")
        },
        !*disabled,
    );
    // a menu says its quiet words (why it cannot run, or its hint) at its end, where no keys are
    // tracked 0.1em, as the web's `tracking-widest`
    let keys = shortcut
        .as_ref()
        .map(|keys| super::keys_galley(ui, t, TextRole::Help, keys, 0.1 * TextRole::Help.font(t).size));
    let end = match keys {
        None => reason
            .as_deref()
            .or(hint.as_deref())
            .map(|h| small_galley(ui, t, h, false, TextWrapMode::Extend, f32::INFINITY)),
        Some(_) => None,
    };
    let room = row.right()
        - 8.0
        - x
        - keys.as_ref().map_or(0.0, |k| k.size().x + 16.0)
        - end.as_ref().map_or(0.0, |e| e.size().x + 12.0);
    let galley = label_galley(ui, t, label, *mono, room);
    ui.painter()
        .galley(pos2(x, row.center().y - galley.size().y / 2.0), galley, ink);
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

/// One piece of a palette row's keys: a key cap, or the word between a sequence's presses.
enum KeyPiece {
    Cap(std::sync::Arc<egui::Galley>),
    Word(std::sync::Arc<egui::Galley>),
}

/// The caps of one press: whitespace parts each a cap, a modifier's symbol a cap of its own
/// (`⌘K` is ⌘ and K), as the web's `keyLabels` writes them.
fn press_caps(keys: &str) -> Vec<String> {
    let mut caps = Vec::new();
    for part in keys.split_whitespace() {
        let mut rest = String::new();
        for c in part.chars() {
            if matches!(c, '⌘' | '⇧' | '⌥' | '⌃') && rest.is_empty() {
                caps.push(c.to_string());
            } else {
                rest.push(c);
            }
        }
        if !rest.is_empty() {
            caps.push(rest);
        }
    }
    caps
}

/// The keys that run a command as key caps (on `muted`, 20 tall, at least 20 wide, 4 in, 4 apart),
/// a sequence's two presses with `then` between, 6 from it.
fn key_pieces(ui: &Ui, t: &Tokens, keys: &str, next: Option<&str>, then: &str) -> Vec<KeyPiece> {
    let cap = |key: &str| KeyPiece::Cap(super::keys_galley(ui, t, TextRole::Badge, key, 0.0));
    let mut pieces: Vec<KeyPiece> = press_caps(keys).iter().map(|k| cap(k)).collect();
    if let Some(next) = next {
        pieces.push(KeyPiece::Word(small_galley(
            ui,
            t,
            then,
            false,
            TextWrapMode::Extend,
            f32::INFINITY,
        )));
        pieces.extend(press_caps(next).iter().map(|k| cap(k)));
    }
    pieces
}

fn cap_width(galley: &egui::Galley) -> f32 {
    (galley.size().x + 8.0).max(20.0)
}

fn keys_width(pieces: &[KeyPiece]) -> f32 {
    let mut width = 0.0;
    for (index, piece) in pieces.iter().enumerate() {
        if index > 0 {
            let word = matches!(piece, KeyPiece::Word(_)) || matches!(pieces[index - 1], KeyPiece::Word(_));
            width += if word { 6.0 } else { 4.0 };
        }
        width += match piece {
            KeyPiece::Cap(g) => cap_width(g),
            KeyPiece::Word(g) => g.size().x,
        };
    }
    width
}

/// Paints the keys from `left`, centered on `y`; the words between presses in `word_ink`.
fn paint_keys(
    painter: &egui::Painter,
    t: &Tokens,
    pieces: Vec<KeyPiece>,
    left: f32,
    y: f32,
    word_ink: egui::Color32,
    opacity: f32,
) {
    let mut x = left;
    let mut word_before = false;
    for (index, piece) in pieces.into_iter().enumerate() {
        let word = matches!(piece, KeyPiece::Word(_));
        if index > 0 {
            x += if word || word_before { 6.0 } else { 4.0 };
        }
        word_before = word;
        match piece {
            KeyPiece::Cap(galley) => {
                let width = cap_width(&galley);
                let cap = egui::Rect::from_min_size(pos2(x, y - 10.0), vec2(width, 20.0));
                painter.rect_filled(cap, t.radius("sm"), t.color("muted").gamma_multiply(opacity));
                painter.galley(
                    pos2(
                        cap.center().x - galley.size().x / 2.0,
                        cap.center().y - galley.size().y / 2.0,
                    ),
                    galley,
                    t.color("muted-foreground").gamma_multiply(opacity),
                );
                x += width;
            }
            KeyPiece::Word(galley) => {
                let width = galley.size().x;
                painter.galley(pos2(x, y - galley.size().y / 2.0), galley, word_ink);
                x += width;
            }
        }
    }
}

/// A palette row's height: its inset over and under its label's line (`py-1.5` on `text-sm`).
fn palette_row(t: &crate::Tokens) -> f32 {
    2.0 * t.length("palette-row-inset-y") + TextRole::Body.line_height(t)
}

/// Whether a command is drawn as a two-line row: with a second line or a picture.
fn two_lines(item: &MenuItem) -> bool {
    matches!(item, MenuItem::Action { detail, artwork, .. } if detail.is_some() || artwork.is_some())
}

/// A palette row's one-line height: a finger tall on a phone.
fn one_line_height(ctx: &Context, t: &Tokens) -> f32 {
    if super::is_phone(ctx) {
        t.length("spacing-finger")
    } else {
        palette_row(t)
    }
}

/// Rounds a picture's tile: the painter clips to rectangles only, so each corner outside its arc
/// is filled in the row's grounds, a fan from the corner.
pub(crate) fn round_corners(painter: &egui::Painter, tile: egui::Rect, radius: f32, grounds: &[egui::Color32]) {
    let inner = tile.shrink(radius);
    for ground in grounds {
        let mut mesh = egui::Mesh::default();
        for (corner, center, start) in [
            (tile.right_bottom(), inner.right_bottom(), 0.0_f32),
            (tile.left_bottom(), inner.left_bottom(), 90.0),
            (tile.left_top(), inner.left_top(), 180.0),
            (tile.right_top(), inner.right_top(), 270.0),
        ] {
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(corner, *ground);
            for step in 0..=8 {
                let angle = (start + step as f32 * 90.0 / 8.0).to_radians();
                mesh.colored_vertex(center + radius * vec2(angle.cos(), angle.sin()), *ground);
            }
            for step in 0..8 {
                mesh.add_triangle(base, base + 1 + step, base + 2 + step);
            }
        }
        painter.add(mesh);
    }
}

/// Draw one command palette row, as the web's palette draws a command: its icon, label, hint and
/// code, and at its end a summary, its kind and its keys; a two-line row as a search result is
/// drawn. `then` is the word between a sequence's presses, `group_kind` the kind its group already
/// says, and `wrap` lets its words wrap whole over more lines. True when it was pressed.
#[allow(clippy::too_many_arguments, reason = "the row's look comes from its palette")]
pub(crate) fn palette_action_row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    item: &MenuItem,
    highlighted: bool,
    then: &str,
    group_kind: Option<&str>,
    wrap: bool,
    query: Option<&str>,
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
        reason,
        tone,
        meta_tone,
        kind,
        next,
        artwork,
        round,
        ..
    } = item
    else {
        unreachable!()
    };
    let pad = t.length("palette-row-inset-x");
    let inset_y = t.length("palette-row-inset-y");
    let width = ui.available_width();
    let two = two_lines(item);
    // the pieces first, so the row knows its height: at the start the icon or the tile, at the end
    // right to left the keys, the kind 8 before them, then the quiet fact or the summary
    let start = if two && (artwork.is_some() || icon.is_some()) {
        32.0 + 10.0
    } else if !two && icon.is_some() {
        16.0 + 8.0
    } else {
        0.0
    };
    let pieces = shortcut
        .as_deref()
        .map(|keys| key_pieces(ui, t, keys, next.as_deref(), then));
    let kind = kind.as_deref().filter(|kind| Some(*kind) != group_kind);
    let shown_kind = kind.map(|kind| small_galley(ui, t, kind, false, TextWrapMode::Extend, f32::INFINITY));
    let keys_wide = pieces.as_ref().map_or(0.0, |p| keys_width(p));
    let mut end = keys_wide;
    if let Some(kind) = &shown_kind {
        end += kind.size().x + if pieces.is_some() { 8.0 } else { 0.0 };
    }
    if end > 0.0 {
        end += 8.0;
    }
    // the hint's place says why a disabled command cannot run
    let hint = reason.as_deref().or(hint.as_deref());
    // a two-line row's quiet fact at its end, in words: why, the meta, the hint or the code; a
    // one-line row's summary in the code face, 12 after the label
    // below 640 a one-line row's summary folds under its label, as the web's `max-sm`
    let folded = !two && meta.is_some() && ui.ctx().content_rect().width() < 640.0;
    let fact = if folded {
        None
    } else if two {
        match (reason.as_deref(), meta.as_deref()) {
            (Some(why), _) => Some((why, false, false)),
            (None, Some(meta)) => Some((meta, false, true)),
            (None, None) => hint.or(code.as_deref()).map(|fact| (fact, false, false)),
        }
    } else {
        meta.as_deref().map(|meta| (meta, true, true))
    };
    let fact = fact.map(|(text, code_face, is_meta)| {
        (
            small_galley(ui, t, text, code_face, TextWrapMode::Extend, f32::INFINITY),
            is_meta,
        )
    });
    if let Some((galley, _)) = &fact {
        end += galley.size().x + if two { 10.0 } else { 12.0 };
    }
    let room = (width - 2.0 * pad - start - end).max(1.0);
    let line_mode = if wrap {
        TextWrapMode::Wrap
    } else {
        TextWrapMode::Truncate
    };
    let label_words = |ui: &Ui| {
        let words = if *mono {
            egui::RichText::new(label.as_str()).font(crate::mono_font(
                ui.ctx(),
                crate::mono_size(t, TextRole::Body.font(t).size),
                400.0,
            ))
        } else {
            TextRole::Body.rich(t, label)
        };
        WidgetText::from(words).into_galley(ui, Some(line_mode), room, TextRole::Body.font(t))
    };
    // two lines: the title over its second line; one: the label, then the hint and the code after
    // it on its baseline, or, wrapping, all three as words that flow over the lines; a search's
    // result with the query's words marked in its title and its second line, the rest in the
    // row's own ink
    let marked = |ui: &Ui, text: &str, query: &str, role: TextRole| {
        let mut job = super::search_results::marked(ui, text, query, role, 400.0, egui::Color32::PLACEHOLDER, room);
        if wrap {
            job.wrap = egui::text::TextWrapping::wrap_at_width(room);
        }
        ui.painter().layout_job(job)
    };
    let title = match query {
        Some(query) if !*mono => marked(ui, label, query, TextRole::Body),
        _ => label_words(ui),
    };
    let under = if two {
        detail.as_deref().map(|detail| match query {
            Some(query) => marked(ui, detail, query, TextRole::Help),
            None => WidgetText::from(TextRole::Help.rich(t, detail)).into_galley(
                ui,
                Some(line_mode),
                room,
                TextRole::Help.font(t),
            ),
        })
    } else {
        None
    };
    let body_line = TextRole::Body.line_height(t);
    let help_line = TextRole::Help.line_height(t);
    // wrapping, the label, the hint and the code flow as the web's `flex-wrap`: each beside the
    // last, 8 apart, where it fits, else on a line of its own, wrapping inside when wider than
    // one; each line set on its first baseline. Each piece with its place from the words' top
    // left, and which piece it is: 0 the label, 1 the hint, 2 the code
    let flowing = (!two && wrap).then(|| {
        let mut items = vec![(title.clone(), 0, TextRole::Body.line_height(t))];
        if let Some(hint) = hint {
            items.push((small_galley(ui, t, hint, false, TextWrapMode::Wrap, room), 1, help_line));
        }
        if let Some(code) = code.as_deref() {
            items.push((small_galley(ui, t, code, true, TextWrapMode::Wrap, room), 2, help_line));
        }
        type Placed = (std::sync::Arc<egui::Galley>, usize, f32, f32);
        let mut lines: Vec<Vec<Placed>> = vec![Vec::new()];
        let mut x = 0.0;
        for (galley, which, line_height) in items {
            let wide = galley.size().x;
            let line = lines.last_mut().expect("a line");
            if !line.is_empty() && x + 8.0 + wide > room {
                lines.push(Vec::new());
                x = 0.0;
            }
            let line = lines.last_mut().expect("a line");
            let at = if line.is_empty() { 0.0 } else { x + 8.0 };
            x = at + wide;
            line.push((galley, which, at, line_height));
        }
        // each piece stands in lines of its role's height, its glyphs centered in each: its
        // baseline that far down, and the line as deep as its deepest piece under the baseline
        let ascent = |g: &egui::Galley, line_height: f32| {
            let glyphs = g.rows.first().map_or(g.size().y, |row| row.height());
            (line_height - glyphs) / 2.0 + baseline_of(g)
        };
        let depth =
            |g: &egui::Galley, line_height: f32| g.rows.len().max(1) as f32 * line_height - ascent(g, line_height);
        let mut placed = Vec::new();
        let mut y = 0.0;
        for line in lines {
            let baseline = line.iter().map(|(g, _, _, h)| ascent(g, *h)).fold(0.0, f32::max);
            let below = line.iter().map(|(g, _, _, h)| depth(g, *h)).fold(0.0, f32::max);
            for (galley, which, at, line_height) in line {
                let glyphs = galley.rows.first().map_or(galley.size().y, |row| row.height());
                let top = y + baseline - ascent(&galley, line_height) + (line_height - glyphs) / 2.0;
                placed.push((galley, which, vec2(at, top)));
            }
            y += baseline + below;
        }
        (placed, y)
    });
    let lines = if two {
        let title_height = if wrap { title.size().y.max(body_line) } else { body_line };
        let under_height = under
            .as_ref()
            .map_or(0.0, |u| if wrap { u.size().y.max(help_line) } else { help_line });
        let words = title_height + under_height;
        if artwork.is_some() || icon.is_some() {
            words.max(32.0)
        } else {
            words
        }
    } else if let Some((_, height)) = &flowing {
        height.max(body_line) + if folded { help_line } else { 0.0 }
    } else if folded {
        body_line + help_line
    } else {
        body_line
    };
    let height = (2.0 * inset_y + lines).max(one_line_height(ui.ctx(), t));
    let (row, hit) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let sense = if *disabled { Sense::hover() } else { Sense::click() };
    let hit = ui.interact(row, id, sense).union(hit);
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !*disabled, label));
    // a disabled row at half strength, every piece of it
    let opacity = if *disabled { super::DISABLED } else { 1.0 };
    let fade = |color: egui::Color32| color.gamma_multiply(opacity);
    let lit = !*disabled && (highlighted || hit.hovered() || hit.has_focus());
    let highlight_ground = if *destructive {
        t.color_at("destructive", 0.1)
    } else {
        super::ground(t, "dropdown-menu.base.highlighted.item", "accent")
    };
    if lit {
        ui.painter().rect_filled(row, t.radius("lg"), highlight_ground);
    }
    // the active row's icon, label and quiet words take the accent's ink, unless a tone sets them
    let accent_ink = lit && !*destructive;
    let ink = fade(if *destructive {
        t.color("destructive")
    } else if accent_ink {
        t.color("accent-foreground")
    } else {
        t.color("popover-foreground")
    });
    let quiet = fade(if accent_ink {
        t.color("accent-foreground")
    } else {
        t.color("muted-foreground")
    });
    let toned = |ink: &Option<PaletteTone>| ink.map_or(quiet, |tone| fade(tone.ink(t)));
    let x = row.left() + pad;
    if two {
        // a tile at the start: the artwork, or the icon on `muted`
        let tile = egui::Rect::from_min_size(pos2(x, row.center().y - 16.0), vec2(32.0, 32.0));
        let radius = if *round { 16.0 } else { f32::from(t.radius("md").nw) };
        if artwork.is_some() || icon.is_some() {
            ui.painter()
                .rect_filled(tile, egui::CornerRadius::same(radius as u8), fade(t.color("muted")));
        }
        if let Some(RowArtwork(paint)) = artwork {
            paint(&ui.painter().with_clip_rect(tile.intersect(ui.clip_rect())), tile);
            let mut grounds = vec![t.color("popover")];
            if lit {
                grounds.push(highlight_ground);
            }
            round_corners(ui.painter(), tile, radius, &grounds);
        } else if let Some(glyph) = icon {
            icons::paint(
                ui.painter(),
                tile.center(),
                *glyph,
                16.0,
                fade(t.color("muted-foreground")),
            );
        }
    } else if let Some(glyph) = icon {
        icons::paint(
            ui.painter(),
            pos2(x + 8.0, row.center().y),
            *glyph,
            16.0,
            fade(if *destructive {
                t.color("destructive")
            } else if accent_ink {
                t.color("accent-foreground")
            } else {
                tint.unwrap_or(t.color("muted-foreground"))
            }),
        );
    }
    let mut right = row.right() - pad;
    if let Some(pieces) = pieces {
        paint_keys(
            ui.painter(),
            t,
            pieces,
            right - keys_wide,
            row.center().y,
            quiet,
            opacity,
        );
        right -= keys_wide + 8.0;
    }
    if let Some(kind) = shown_kind {
        let faint = fade(if accent_ink {
            t.color("accent-foreground")
        } else {
            t.color("faint")
        });
        let width = kind.size().x;
        ui.painter()
            .galley(pos2(right - width, row.center().y - kind.size().y / 2.0), kind, faint);
        right -= width + 8.0;
    }
    if let Some((galley, is_meta)) = fact {
        let ink = if is_meta && reason.is_none() {
            toned(meta_tone)
        } else {
            quiet
        };
        let width = galley.size().x;
        ui.painter()
            .galley(pos2(right - width, row.center().y - galley.size().y / 2.0), galley, ink);
    }
    let words_x = x + start;
    let top = row.center().y - lines / 2.0;
    if two {
        let words_height = lines.min(
            if wrap { title.size().y.max(body_line) } else { body_line }
                + under
                    .as_ref()
                    .map_or(0.0, |u| if wrap { u.size().y.max(help_line) } else { help_line }),
        );
        let top = row.center().y - words_height / 2.0;
        let title_line = if wrap { title.size().y.max(body_line) } else { body_line };
        let title_top = top + (title_line - title.size().y).max(0.0) / 2.0;
        ui.painter().galley(pos2(words_x, title_top), title, ink);
        if let Some(under) = under {
            let under_top = top + title_line + (help_line - under.size().y).max(0.0) / 2.0;
            ui.painter().galley(pos2(words_x, under_top), under, toned(tone));
        }
    } else if let Some((placed, height)) = flowing {
        for (galley, which, at) in placed {
            let color = match which {
                0 => ink,
                1 if reason.is_none() => toned(tone),
                _ => quiet,
            };
            ui.painter().galley(pos2(words_x, top) + at, galley, color);
        }
        if folded && let Some(meta) = meta.as_deref() {
            let summary = small_galley(ui, t, meta, true, TextWrapMode::Wrap, room);
            let under_top = top + height.max(body_line) + (help_line - summary.rows[0].height()).max(0.0) / 2.0;
            ui.painter().galley(pos2(words_x, under_top), summary, toned(meta_tone));
        }
    } else if folded {
        // the label on its line, the summary under it in the code face
        let title_top = top + (body_line - title.size().y) / 2.0;
        ui.painter().galley(pos2(words_x, title_top), title, ink);
        if let Some(meta) = meta.as_deref() {
            let summary = small_galley(ui, t, meta, true, TextWrapMode::Truncate, room);
            let under_top = top + body_line + (help_line - summary.size().y) / 2.0;
            ui.painter().galley(pos2(words_x, under_top), summary, toned(meta_tone));
        }
    } else {
        let label_at = pos2(words_x, row.center().y - title.size().y / 2.0);
        let baseline = label_at.y + baseline_of(&title);
        let mut after = words_x + title.size().x;
        let rest = room - title.size().x;
        // on one line the hint gives way first, then the code, and the label last
        let code_full = code.as_deref().map(|c| {
            small_galley(ui, t, c, true, TextWrapMode::Extend, f32::INFINITY)
                .size()
                .x
        });
        let code_room = code_full.map(|w| w.min((rest - 8.0).max(0.0)));
        let hint_room = rest - code_room.map_or(0.0, |w| w + 8.0) - 8.0;
        for (text, code_face, width, color) in [
            (
                hint,
                false,
                hint_room,
                if reason.is_some() { quiet } else { toned(tone) },
            ),
            (code.as_deref(), true, code_room.unwrap_or(0.0), quiet),
        ] {
            let Some(text) = text else { continue };
            if width < 12.0 {
                continue;
            }
            let words = small_galley(ui, t, text, code_face, TextWrapMode::Truncate, width);
            let top = baseline - baseline_of(&words);
            let width = words.size().x;
            ui.painter().galley(pos2(after + 8.0, top), words, color);
            after += 8.0 + width;
        }
        ui.painter().galley(label_at, title, ink);
    }
    let pressed = hit.clicked() && !*disabled;
    (hit, pressed)
}

/// Which side of its trigger a dropdown menu opens on, as the web's `side`; egui moves it to the
/// other side when there is no room there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
    /// The line's start: the left, as egui lays its lines out left to right.
    InlineStart,
    /// The line's end: the right.
    InlineEnd,
}

/// A menu under its trigger: actions with icons and shortcuts, labels and separators, check and
/// radio rows, and submenus. Returns the index of the action pressed this frame, by the menu's
/// depth-first order.
///
/// The keys are the web's: ArrowDown, ArrowUp, Enter or Space on the trigger open it with its first
/// row (its last on ArrowUp) highlighted; the arrows stop at the first and the last row, Home and
/// End reach them, typing moves to the next row whose label starts with what was typed, ArrowRight
/// opens a submenu and ArrowLeft closes it, and Escape closes the menu, the focus back on the
/// trigger.
pub struct DropdownMenu<'a> {
    items: &'a [MenuItem],
    width: f32,
    default_open: bool,
    end: bool,
    center: bool,
    side: MenuSide,
    context: bool,
}

impl<'a> DropdownMenu<'a> {
    pub fn new(items: &'a [MenuItem]) -> Self {
        Self {
            items,
            width: 0.0,
            default_open: false,
            end: false,
            center: false,
            side: MenuSide::Bottom,
            context: false,
        }
    }

    /// Open on a right-click (a secondary press) on the trigger, at the pointer, as a context menu
    /// does, rather than on a press; its popup is the trigger's own, apart from a menu button's.
    pub fn context(mut self, context: bool) -> Self {
        self.context = context;
        self
    }

    /// Open the menu over its trigger rather than under it, as `side="top"` does, for a trigger
    /// at the window's foot such as a bottom pane's.
    pub fn up(mut self, up: bool) -> Self {
        if up {
            self.side = MenuSide::Top;
        } else if self.side == MenuSide::Top {
            self.side = MenuSide::Bottom;
        }
        self
    }

    /// Which side of the trigger the menu opens on, as the web's `side`: under it by default.
    pub fn side(mut self, side: MenuSide) -> Self {
        self.side = side;
        self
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

    /// At least this wide, as a class giving the web's menu a width; by default the menu fits its
    /// widest entry, at least its trigger and 128, and at most the window less 32.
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
        let popup_id = trigger.id.with(if self.context { "context-menu" } else { "menu" });
        let opened_once = trigger.id.with("menu-opened-once");
        if self.default_open && !ctx.data(|d| d.get_temp::<bool>(opened_once).unwrap_or(false)) {
            ctx.data_mut(|d| d.insert_temp(opened_once, true));
            Popup::open_id(&ctx, popup_id);
        }
        let was_open = Popup::is_id_open(&ctx, popup_id);
        let (down, up, home, last, press_key, escape, typed, now) = ctx.input(|i| {
            let typed: String = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Text(text) if !text.trim().is_empty() => Some(text.clone()),
                    _ => None,
                })
                .collect();
            (
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::Home),
                i.key_pressed(Key::End),
                i.key_pressed(Key::Enter) || i.key_pressed(Key::Space),
                i.key_pressed(Key::Escape),
                typed,
                i.time,
            )
        });
        // a row asked for as the menu opened takes the focus the pass after, as the menu's first
        // pass only sizes it and lets no row hold the focus
        let focus_next = popup_id.with("focus-next");
        let asked = ctx.data_mut(|d| {
            let asked = d.get_temp::<Id>(focus_next);
            d.remove::<Id>(focus_next);
            asked
        });
        if let Some(id) = asked
            && was_open
        {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        let mut open_now = None;
        if !self.context && !was_open && trigger.has_focus() {
            let rows = level_rows(self.items, popup_id, 0);
            if down || up {
                // the arrows open the menu rather than move the focus, the first row (the last
                // on ArrowUp) highlighted
                open_now = Some(egui::SetOpenCommand::Bool(true));
                ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                let row = if up { rows.last() } else { rows.first() };
                if let Some((id, _)) = row {
                    ctx.data_mut(|d| d.insert_temp(focus_next, *id));
                }
            } else if trigger.clicked() && press_key {
                // Enter and Space press the trigger, which opens the menu: its first row highlighted
                if let Some((id, _)) = rows.first() {
                    ctx.data_mut(|d| d.insert_temp(focus_next, *id));
                }
            }
        }
        if was_open {
            let focused = ctx.memory(|m| m.focused());
            if let Some((rows, at)) = focused.and_then(|focused| focused_level(self.items, popup_id, 0, focused)) {
                let mut go = None;
                // the arrows stop at the first and the last row rather than go round
                if (down && at + 1 == rows.len()) || (up && at == 0) {
                    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                }
                if home {
                    go = Some(0);
                }
                if last {
                    go = Some(rows.len() - 1);
                }
                if !typed.is_empty() {
                    let typed_id = popup_id.with("typed");
                    let (before, at_time) = ctx.data(|d| d.get_temp::<(String, f64)>(typed_id)).unwrap_or_default();
                    let typed = if now - at_time < 0.5 { before + &typed } else { typed };
                    ctx.data_mut(|d| d.insert_temp(typed_id, (typed.clone(), now)));
                    go = typed_match(&rows, &typed, at).or(go);
                }
                if let Some(go) = go {
                    ctx.memory_mut(|m| {
                        m.move_focus(egui::FocusDirection::None);
                        m.request_focus(rows[go].0);
                    });
                }
            }
        }
        let screen = ctx.content_rect();
        let width = menu_width(&ctx, &t, self.items)
            .max(trigger.rect.width())
            .max(128.0)
            .max(self.width)
            .min(screen.width() - 32.0);
        // at most the room on its side, as the web's `--available-height`, scrolling past it
        let room = match self.side {
            MenuSide::Top | MenuSide::Bottom => {
                (trigger.rect.top() - screen.top()).max(screen.bottom() - trigger.rect.bottom()) - 4.0
            }
            _ => screen.height(),
        } - 2.0 * 4.0
            - 2.0
            - 8.0;
        let tall = menu_height(&ctx, &t, self.items) > room;
        let mut pressed = None;
        let mut popup = if self.context {
            Popup::context_menu(trigger)
        } else {
            // by the trigger as drawn, not by a finger's hit area wider than it on a phone
            let mut drawn = trigger.clone();
            drawn.interact_rect = trigger.interact_rect.intersect(trigger.rect);
            Popup::menu(trigger).anchor(&drawn)
        };
        if let Some(command) = open_now {
            popup = popup.open_memory(Some(command));
        }
        let align = |start: egui::RectAlign, middle: egui::RectAlign, end: egui::RectAlign| {
            if self.center {
                middle
            } else if self.end {
                end
            } else {
                start
            }
        };
        use egui::RectAlign as A;
        popup
            .id(popup_id)
            .align(match self.side {
                MenuSide::Bottom => align(A::BOTTOM_START, A::BOTTOM, A::BOTTOM_END),
                MenuSide::Top => align(A::TOP_START, A::TOP, A::TOP_END),
                MenuSide::Left | MenuSide::InlineStart => align(A::LEFT_START, A::LEFT, A::LEFT_END),
                MenuSide::Right | MenuSide::InlineEnd => align(A::RIGHT_START, A::RIGHT, A::RIGHT_END),
            })
            .frame(popover_frame(&t))
            .gap(4.0)
            .width(width)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                if tall {
                    egui::ScrollArea::vertical()
                        .id_salt(popup_id.with("scroll"))
                        .max_height(room.max(64.0))
                        .auto_shrink([false, true])
                        .show(ui, |ui| menu_body(ui, &t, popup_id, self.items, 0, width, &mut pressed));
                } else {
                    menu_body(ui, &t, popup_id, self.items, 0, width, &mut pressed);
                }
            });
        let closed = was_open && !Popup::is_id_open(&ctx, popup_id);
        // closed by the keys, the focus goes back to the trigger, as the web's `finalFocus`
        if closed && (escape || (press_key && pressed.is_some())) {
            trigger.request_focus();
        }
        pressed
    }
}

/// The rows of one level of a menu the keys reach, each with its id and its words: `menu` the
/// level's id (a submenu's is its row's), `first` its first entry's index.
fn level_rows(items: &[MenuItem], menu: Id, first: usize) -> Vec<(Id, &str)> {
    let mut rows = Vec::new();
    let mut index = first;
    for item in items {
        if item.reachable() {
            rows.push((menu.with(index), item.typed_words().unwrap_or_default()));
        }
        index += item.span();
    }
    rows
}

/// The level of a menu holding the focused row: its rows the keys reach and where the focused one
/// is among them.
fn focused_level(items: &[MenuItem], menu: Id, first: usize, focused: Id) -> Option<(Vec<(Id, &str)>, usize)> {
    let rows = level_rows(items, menu, first);
    if let Some(at) = rows.iter().position(|(id, _)| *id == focused) {
        return Some((rows, at));
    }
    let mut index = first;
    for item in items {
        if let MenuItem::Submenu { items: inside, .. } = item
            && let Some(found) = focused_level(inside, menu.with(index), index + 1, focused)
        {
            return Some(found);
        }
        index += item.span();
    }
    None
}

/// The next row after `from` whose words start with what was typed, as the web's typeahead: a
/// character typed again steps through the rows it starts, more characters stay on a match.
fn typed_match(rows: &[(Id, &str)], typed: &str, from: usize) -> Option<usize> {
    let typed = typed.to_lowercase();
    let start = if typed.chars().count() == 1 { from + 1 } else { from };
    (0..rows.len())
        .map(|step| (start + step) % rows.len())
        .find(|&at| rows[at].1.to_lowercase().starts_with(&typed))
}

/// Whether a menu's entries hold a check or a radio row, which puts every row's words past the
/// gutter, as the web's `has-[[role=menuitemcheckbox],[role=menuitemradio]]`.
fn has_gutter(items: &[MenuItem]) -> bool {
    items
        .iter()
        .any(|item| matches!(item, MenuItem::Action { checked: Some(_), .. }))
}

/// How tall a menu of `items` stands, inside its frame.
fn menu_height(ctx: &Context, t: &Tokens, items: &[MenuItem]) -> f32 {
    let row = super::choice_row_height(ctx, t);
    items
        .iter()
        .map(|item| match item {
            MenuItem::Separator => 9.0,
            MenuItem::Label(_) | MenuItem::InsetLabel(_) => 8.0 + TextRole::Badge.line_height(t),
            _ => row,
        })
        .sum()
}

/// How wide a menu of `items` stands to fit its widest entry: its icon, label and keys, or a
/// submenu's row with its chevron.
fn menu_width(ctx: &Context, t: &Tokens, items: &[MenuItem]) -> f32 {
    let measure = |text: &str, role: TextRole| {
        // the face at its default weight, with room for the role's heavier ones
        let font = role.font(t);
        ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
                .size()
                .x
        }) * 1.04
    };
    // a row past the gutter is 22 wider than one 6 in
    let gutter = has_gutter(items);
    items
        .iter()
        .map(|item| match item {
            MenuItem::Action {
                label,
                icon,
                dot,
                shortcut,
                checked,
                inset,
                ..
            } => {
                16.0 + measure(label, TextRole::Body)
                    + if checked.is_some() || gutter || *inset {
                        22.0
                    } else {
                        0.0
                    }
                    + if icon.is_some() {
                        24.0
                    } else if dot.is_some() {
                        14.0
                    } else {
                        0.0
                    }
                    + shortcut
                        .as_deref()
                        // "⌘" is drawn as an icon about as wide as a capital, which the text faces stand in for
                        .map_or(0.0, |keys| 24.0 + measure(&keys.replace('⌘', "W"), TextRole::Help))
            }
            MenuItem::Submenu {
                label,
                icon,
                hint,
                inset,
                ..
            } => {
                16.0 + measure(label, TextRole::Body)
                    + if gutter || *inset { 22.0 } else { 0.0 }
                    + if icon.is_some() { 24.0 } else { 0.0 }
                    + hint.as_deref().map_or(0.0, |hint| 6.0 + measure(hint, TextRole::Body))
                    + 22.0
            }
            MenuItem::Label(label) => 12.0 + measure(label, TextRole::Badge) + if gutter { 22.0 } else { 0.0 },
            MenuItem::InsetLabel(label) => 12.0 + measure(label, TextRole::Badge) + 22.0,
            MenuItem::Separator => 0.0,
        })
        .fold(0.0, f32::max)
}

/// A menu's entries in its popup, `first` the index of the first in the whole menu's depth-first
/// order; a pressed action's index goes into `pressed` and closes the menu.
pub(crate) fn menu_body(
    ui: &mut Ui,
    t: &Tokens,
    popup_id: Id,
    items: &[MenuItem],
    first: usize,
    width: f32,
    pressed: &mut Option<usize>,
) {
    ui.set_width(width);
    ui.spacing_mut().item_spacing.y = 0.0;
    let gutter = has_gutter(items);
    let mut index = first;
    for item in items {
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
            MenuItem::Label(label) | MenuItem::InsetLabel(label) => {
                // past the gutter while the menu holds a check, or stepped in on its own
                let inset = gutter || matches!(item, MenuItem::InsetLabel(_));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(if inset { 28.0 } else { 6.0 });
                    ui.label(TextRole::Badge.rich(t, label).color(t.color("muted-foreground")));
                });
                ui.add_space(4.0);
            }
            MenuItem::Submenu {
                label,
                icon,
                items: inside,
                width: at_least,
                hint,
                default_open,
                inset,
            } => {
                sub_menu(
                    ui,
                    t,
                    popup_id.with(index),
                    (label, *icon, hint.as_deref(), *default_open, gutter || *inset),
                    inside,
                    index + 1,
                    *at_least,
                    pressed,
                );
            }
            action => {
                let (_, clicked) = action_row(ui, t, popup_id.with(index), action, false, gutter);
                if clicked {
                    *pressed = Some(index);
                    // a check or radio row leaves the menu open, unless it closes on a press
                    if action.closes() {
                        ui.close();
                    }
                }
            }
        }
        index += item.span();
    }
}

/// A submenu's row and, while it is open, its menu beside the row: the web's sub content at the
/// row's end with no gap (`sideOffset` 0) and 3 above it (`alignOffset` -3), the popover's frame.
/// It opens when pointed at or pressed, as egui's own submenus do.
#[allow(clippy::too_many_arguments, reason = "a submenu is drawn from its menu's parts")]
fn sub_menu(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    (label, icon, hint, default_open, stepped): (&str, Option<Icon>, Option<&str>, bool, bool),
    items: &[MenuItem],
    first: usize,
    at_least: Option<f32>,
    pressed: &mut Option<usize>,
) {
    let was_open = ui.ctx().data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
    let mut row = MenuItem::action(label);
    if let Some(glyph) = icon {
        row = row.icon(glyph);
    }
    let (hit, _) = action_row(ui, t, id, &row, was_open, stepped);
    // opened by the story until it has been seen open: egui forgets an open submenu it has not
    // shown yet, so it is marked shown too
    let opened_once = id.with("opened-once");
    let opening = default_open && !ui.ctx().data(|d| d.get_temp::<bool>(opened_once).unwrap_or(false));
    if opening {
        let sub = egui::containers::menu::SubMenu::id_from_widget_id(hit.id);
        egui::containers::menu::MenuState::mark_shown(ui.ctx(), sub);
        egui::containers::menu::MenuState::from_ui(ui, |state, _| state.open_item = Some(sub));
    }
    let lit = was_open || hit.hovered() || hit.has_focus();
    let chevron_x = hit.rect.right() - 6.0 - 8.0;
    icons::paint(
        ui.painter(),
        pos2(chevron_x, hit.rect.center().y),
        Icon::ChevronRight,
        16.0,
        if lit {
            t.color("accent-foreground")
        } else {
            t.color("popover-foreground")
        },
    );
    if let Some(hint) = hint {
        // what is chosen, muted, 6 before the chevron
        let words = WidgetText::from(TextRole::Body.rich(t, hint)).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Body.font(t),
        );
        let at = pos2(
            chevron_x - 8.0 - 6.0 - words.size().x,
            hit.rect.center().y - words.size().y / 2.0,
        );
        ui.painter().galley(
            at,
            words,
            if lit {
                t.color("accent-foreground")
            } else {
                t.color("muted-foreground")
            },
        );
    }
    let width = menu_width(ui.ctx(), t, items).max(96.0).max(at_least.unwrap_or(0.0));
    let frame = popover_frame(t);
    let (fill, stroke, radius, shadow) = (frame.fill, frame.stroke, frame.corner_radius, frame.shadow);
    let config = egui::containers::menu::MenuConfig::new()
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .style(move |style: &mut egui::Style| {
            egui::containers::menu::menu_style(style);
            style.spacing.menu_margin = Margin::same(4);
            style.visuals.menu_corner_radius = radius;
            style.visuals.popup_shadow = shadow;
            style.visuals.window_fill = fill;
            style.visuals.window_stroke = stroke;
        })
        // egui puts half the parent's margin between: the parent measured with a margin of 1 and
        // 2 and its stroke of 1 sets the submenu at the row's end and 3 above it
        .submenu_gap(-2.0);
    let shown = ui
        .scope(|ui| {
            ui.style_mut().spacing.menu_margin = Margin::symmetric(1, 2);
            ui.style_mut().visuals.window_stroke = Stroke::new(1.0, stroke.color);
            egui::containers::menu::SubMenu::new()
                .config(config)
                .show(ui, &hit, |ui| {
                    menu_body(ui, t, id, items, first, width, pressed);
                })
        })
        .inner;
    if opening && shown.is_some() {
        ui.ctx().data_mut(|d| d.insert_temp(opened_once, true));
    }
    let open = shown.is_some() && pressed.is_none();
    if open != was_open {
        ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), open));
        ui.ctx().request_repaint();
    }
    if pressed.is_some() {
        ui.close();
    }
}

/// A group of commands in the palette, under a title.
#[derive(Clone, Debug)]
pub struct CommandGroup {
    pub title: String,
    pub items: Vec<MenuItem>,
    /// What every row of the group is (Page), so no row need say it.
    pub kind: Option<String>,
    /// The foot's word for choosing a row of the group (Run, Switch), unless the row names one.
    pub verb: Option<String>,
    /// Where the group stands among the others: lower first, 0 by default, the given order kept
    /// at equal rank.
    pub rank: i32,
}

impl CommandGroup {
    pub fn new(title: impl Into<String>, items: impl IntoIterator<Item = MenuItem>) -> Self {
        Self {
            title: title.into(),
            items: items.into_iter().collect(),
            kind: None,
            verb: None,
            rank: 0,
        }
    }

    /// Where the group stands among the others: lower first, the given order kept at equal rank.
    pub fn rank(mut self, rank: i32) -> Self {
        self.rank = rank;
        self
    }

    /// What every row of the group is, so a row of that kind does not say it again.
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    /// The foot's word for choosing a row of the group, unless the row names its own.
    pub fn verb(mut self, verb: impl Into<String>) -> Self {
        self.verb = Some(verb.into());
        self
    }
}

/// What the palette was asked this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaletteOutcome {
    /// The command run, as its group and its index in the group.
    pub run: Option<(usize, usize)>,
    /// A result of the app's own search opened, as its group's kind and its id; the palette
    /// closes, as the web's `PaletteSearch.onOpen`.
    pub opened: Option<(String, String)>,
    /// Escape, a press on the shade, or a command run.
    pub close: bool,
    /// The running command was let go, by Stop waiting or Escape once it had run `busy-release`:
    /// the app stops it if it can, and the palette closes.
    pub stop_waiting: bool,
    /// Retry was chosen after the app's search failed: the app asks it again.
    pub retry: bool,
    /// The row to the full results page was taken, for this query; the palette closes.
    pub see_all: Option<String>,
}

/// The words the palette says, English by default.
/// The app's own search in the palette, as the web's `PaletteSearch`: what it finds for the query
/// is listed under the commands, grouped by kind as `Search` lists it, each row drawn as a search
/// result is (its picture or icon on a tile, its title over its line, its quiet fact at the end), so
/// one box finds both what to do and what there is. It is asked each frame the query is at least
/// `min_query` characters; its answer is the app's, never filtered again by the palette. It is
/// asked the first query at once and a changed one once typing has paused `debounce`; until then
/// the earlier query's results stay, out of reach, as while [`CommandPalette::searching`].
pub struct PaletteSearch<'a> {
    search: &'a dyn Fn(&str) -> Vec<crate::SearchGroup>,
    min_query: usize,
    debounce: f32,
    see_all: bool,
    failed: Option<String>,
}

impl<'a> PaletteSearch<'a> {
    pub fn new(search: &'a dyn Fn(&str) -> Vec<crate::SearchGroup>) -> Self {
        Self {
            search,
            min_query: 1,
            debounce: 150.0,
            see_all: false,
            failed: None,
        }
    }

    /// Characters needed before the search is asked, as the web's `minQuery`.
    pub fn min_query(mut self, characters: usize) -> Self {
        self.min_query = characters;
        self
    }

    /// Milliseconds of quiet typing before a changed query is asked, as the web's `debounce`: 150
    /// by default, each change asked at once at 0.
    pub fn debounce(mut self, milliseconds: f32) -> Self {
        self.debounce = milliseconds;
        self
    }

    /// The list ends in a row to the full results page for the query, as the web's `onSeeAll`,
    /// standing at the list's foot while the rows scroll; taken, it comes back as
    /// `PaletteOutcome::see_all` and the palette closes.
    pub fn see_all(mut self, see_all: bool) -> Self {
        self.see_all = see_all;
        self
    }

    /// The app's search failed, for this reason: no results are listed, the palette says so
    /// (`PaletteWords::failed`) above a Retry row, which comes back as `PaletteOutcome::retry`.
    pub fn failed(mut self, reason: Option<impl Into<String>>) -> Self {
        self.failed = reason.map(Into::into);
        self
    }
}

/// The query the palette's search was asked, and when the typed one last changed.
#[derive(Clone, Default)]
struct Asked {
    asked: Option<String>,
    typed: String,
    at: f64,
}

#[derive(Clone, Debug)]
pub struct PaletteWords {
    pub placeholder: String,
    pub no_match: String,
    /// Beside the command that runs, in its keys' place.
    pub running: String,
    /// The row that lets a running command go, once it has run `busy-release`.
    pub stop_waiting: String,
    /// Said where no result is listed while the app's own search is out.
    pub searching: String,
    /// Said when the app's own search failed.
    pub failed: String,
    /// The row that asks a failed search again.
    pub retry: String,
    /// The row to the full results page; `{query}` stands for the query.
    pub see_all: String,
    /// Between a sequence's two presses: G then D.
    pub sequence: String,
    /// The dialog's name to a screen reader.
    pub title: String,
    /// The touch screen's Close at the foot.
    pub close: String,
    /// The foot's verb beside Enter when neither the row nor its group names one.
    pub open: String,
    /// The foot's word beside the keys that open the palette.
    pub palette: String,
    /// Under the rows when a command was refused without words of its own.
    pub refused: String,
}

impl Default for PaletteWords {
    fn default() -> Self {
        Self {
            placeholder: "Search or run a command".into(),
            no_match: "No command matches.".into(),
            running: "Running".into(),
            stop_waiting: "Stop waiting".into(),
            searching: "Searching".into(),
            failed: "The search did not answer.".into(),
            retry: "Retry".into(),
            see_all: "See all results for \u{201c}{query}\u{201d}".into(),
            sequence: "then".into(),
            title: "Command palette".into(),
            close: "Close".into(),
            open: "Open".into(),
            palette: "Command palette".into(),
            refused: "The command did not run.".into(),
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

/// The touch screen's Close: a small ghost button with its word; true when pressed.
fn close_button(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    rect: egui::Rect,
    word: std::sync::Arc<egui::Galley>,
    said: &str,
    enabled: bool,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let hit = ui.interact(rect, id, sense);
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, said));
    if enabled && hit.hovered() {
        ui.painter().rect_filled(rect, t.radius("control"), t.color("accent"));
    }
    let ink = super::dim(t.color("popover-foreground"), enabled);
    ui.painter().galley(rect.center() - word.size() / 2.0, word, ink);
    enabled && hit.clicked()
}

/// The strip at the palette's foot, as the web's `foot`: the app's mark and name at its start, and
/// at its end the active row's verb beside Enter and the keys that open the palette.
#[derive(Clone, Debug, Default)]
pub struct PaletteFoot {
    /// The app's mark as SVG, its `currentColor` drawn in the foot's ink at 16.
    pub mark: Option<&'static str>,
    /// The app's name beside its mark.
    pub name: Option<String>,
    /// The keys that open the palette; ⌘K on a Mac, Ctrl K elsewhere, when not given.
    pub keys: Option<String>,
}

impl PaletteFoot {
    pub fn new() -> Self {
        Self::default()
    }

    /// The app's mark as SVG, its `currentColor` drawn in the foot's ink at 16.
    pub fn mark(mut self, svg: &'static str) -> Self {
        self.mark = Some(svg);
        self
    }

    /// The app's name beside its mark.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The keys that open the palette, as a shortcut is written (`⌘K`).
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = Some(keys.into());
        self
    }
}

/// The command palette: a search over the page's commands in their groups, narrowed as one types,
/// the arrows moving the highlight and Enter running it.
pub struct CommandPalette<'a> {
    id: Id,
    groups: std::borrow::Cow<'a, [CommandGroup]>,
    search: Option<PaletteSearch<'a>>,
    query: &'a mut String,
    highlight: &'a mut usize,
    words: PaletteWords,
    running: Option<(usize, usize)>,
    searching: bool,
    width: f32,
    filter: PaletteFilter<'a>,
    description: Option<String>,
    wrap: bool,
    foot: Option<PaletteFoot>,
    refusal: Option<&'a mut Option<String>>,
    touch: Option<bool>,
    /// The typed query waits on its pause before the search is asked it.
    debouncing: bool,
    /// Why the app's search failed, while it is asked.
    failed: Option<String>,
    /// The list ends in the row to the full results page.
    see_all: bool,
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

/// A search's result as the palette's row: its title over its line, its quiet fact at the end, its
/// picture or icon on the tile, as the web's palette draws a result with `SearchResultBody`.
fn result_row(result: crate::SearchResult) -> MenuItem {
    let mut item = MenuItem::action(result.title).round(result.round);
    if let MenuItem::Action {
        detail,
        meta,
        icon,
        artwork,
        ..
    } = &mut item
    {
        *detail = result.detail;
        *meta = result.meta;
        *icon = result.icon;
        *artwork = result.artwork;
    }
    item.id(result.id)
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
            groups: std::borrow::Cow::Borrowed(groups),
            search: None,
            query,
            highlight,
            words: PaletteWords::default(),
            running: None,
            searching: false,
            width: 384.0,
            filter: PaletteFilter::Fuzzy,
            description: None,
            wrap: false,
            foot: None,
            refusal: None,
            touch: None,
            debouncing: false,
            failed: None,
            see_all: false,
        }
    }

    /// A line over the search saying what is chosen, for a chooser; a screen reader reads it as the
    /// dialog's description.
    pub fn description(mut self, line: impl Into<String>) -> Self {
        self.description = Some(line.into());
        self
    }

    /// Rows whose words wrap whole over more lines rather than being cut short.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// The strip at the foot: the app's mark and name, the active row's verb beside Enter, and the
    /// keys that open the palette.
    pub fn foot(mut self, foot: PaletteFoot) -> Self {
        self.foot = Some(foot);
        self
    }

    /// Why the last command was refused, said under the rows in the critical ink: the app sets it
    /// when a command it ran fails (an empty text says the `refused` word), and the palette clears
    /// it as the query changes or another command is chosen.
    pub fn refusal(mut self, refusal: &'a mut Option<String>) -> Self {
        self.refusal = Some(refusal);
        self
    }

    /// Whether the screen is a touch screen, with no Escape: Close at the foot. Unset, the palette
    /// takes a touch it has seen as saying so.
    pub fn touch(mut self, touch: bool) -> Self {
        self.touch = Some(touch);
        self
    }

    /// The app's own search, its results listed under the commands; a result chosen comes back as
    /// `PaletteOutcome::opened`.
    pub fn search(mut self, search: PaletteSearch<'a>) -> Self {
        self.search = Some(search);
        self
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

    /// The app's own search is out: its earlier results are out of reach at once, and after
    /// `wait-shown` dimmed and passed over, or, with none listed, the palette says Searching under
    /// the commands; an answer sooner draws neither. The commands stay within reach.
    pub fn searching(mut self, searching: bool) -> Self {
        self.searching = searching;
        self
    }

    pub fn words(mut self, words: PaletteWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(mut self, ctx: &Context) -> PaletteOutcome {
        // the app's search answers after the commands, each group of results a group of rows
        let commands = self.groups.len();
        let mut found: Vec<(String, Vec<String>)> = Vec::new();
        if let Some(search) = self.search.take() {
            let typed = self.query.trim().to_owned();
            let active = typed.chars().count() >= search.min_query.max(1);
            // the query the search is asked: the first at once, a changed one once typing has
            // paused `debounce`; emptied below `min_query`, it starts from nothing
            let now = ctx.input(|i| i.time);
            let asked_id = self.id.with("asked");
            let mut held: Asked = if active {
                ctx.data(|d| d.get_temp(asked_id)).unwrap_or_default()
            } else {
                Asked::default()
            };
            if active {
                if held.typed != typed {
                    held.typed = typed.clone();
                    held.at = now;
                }
                let left = held.at + f64::from(search.debounce) / 1000.0 - now;
                match &held.asked {
                    Some(asked) if *asked == typed => {}
                    Some(_) if search.debounce > 0.0 && left > 0.0 => {
                        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
                    }
                    _ => held.asked = Some(typed.clone()),
                }
            }
            ctx.data_mut(|d| d.insert_temp(asked_id, held.clone()));
            self.debouncing = active && held.asked.as_deref() != Some(typed.as_str());
            self.failed = search.failed.clone().filter(|_| active);
            self.see_all = search.see_all && !typed.is_empty();
            if let Some(asked) = held.asked.as_deref().filter(|_| active && self.failed.is_none()) {
                let mut all = self.groups.to_vec();
                for group in (search.search)(asked) {
                    if group.results.is_empty() {
                        continue;
                    }
                    found.push((group.kind.clone(), group.results.iter().map(|r| r.id.clone()).collect()));
                    all.push(CommandGroup::new(
                        group.title,
                        group.results.into_iter().map(result_row),
                    ));
                }
                self.groups = std::borrow::Cow::Owned(all);
            }
        }
        let mut outcome = self.show_commands(ctx, commands);
        if let Some((g, i)) = outcome.run
            && g >= commands
        {
            outcome.run = None;
            outcome.opened = found
                .get(g - commands)
                .and_then(|(kind, ids)| ids.get(i).map(|id| (kind.clone(), id.clone())));
        }
        outcome
    }

    /// The palette with its first `commands` groups the app's commands, any after them the app's
    /// search's results.
    fn show_commands(mut self, ctx: &Context, commands: usize) -> PaletteOutcome {
        let t = tokens(ctx);
        // how long the command has run and the search been out, on the context's clock
        let now = ctx.input(|i| i.time);
        let since_id = self.id.with("since");
        let mut since: Since = ctx.data(|d| d.get_temp(since_id)).unwrap_or_default();
        since.running = self.running.map(|_| since.running.unwrap_or(now));
        // the search is out, or the typed query waits on its pause: the earlier results are stale
        let pending = self.searching || self.debouncing;
        since.searching = pending.then(|| since.searching.unwrap_or(now));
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
        // stale results are out of reach at once; past `wait-shown` they are dimmed and passed
        // over, and with none listed the palette says it is searching
        let listed = self.groups.len() > commands;
        let dimmed = pending && waiting && listed;
        let said_searching = pending && waiting && !listed;
        let failed = self.failed.clone();
        // the query a search's results mark their words by
        let asked_query = self.query.trim().to_owned();
        // the commands that match, by group and index, in the order they show: with a query, each
        // scored by the filter, the rows that score kept best first in their group and the groups
        // best first; each group's best score and its rows: (score, group, index)
        // the groups as the web's `mergeGroups` lists them: one to a title, at the first one's
        // place and with the lowest rank among them, a command's id listed once; then by rank,
        // lowest first, the given order kept at equal rank
        let mut merged: Vec<(i32, usize, Vec<usize>)> = Vec::new();
        for (g, group) in self.groups.iter().enumerate().take(commands) {
            match merged
                .iter_mut()
                .find(|(_, _, members)| self.groups[members[0]].title == group.title)
            {
                Some((rank, _, members)) => {
                    *rank = (*rank).min(group.rank);
                    members.push(g);
                }
                None => merged.push((group.rank, merged.len(), vec![g])),
            }
        }
        merged.sort_by_key(|(rank, order, _)| (*rank, *order));
        // the search's groups after every command's, in the order the app gave them
        let searched = merged.len();
        for g in commands..self.groups.len() {
            merged.push((i32::MAX, merged.len(), vec![g]));
        }
        let lead: Vec<usize> = merged.iter().map(|(_, _, members)| members[0]).collect();
        type Scored = (f64, Vec<(f64, usize, usize, usize)>);
        let mut groups: Vec<Scored> = Vec::new();
        for (d, (_, _, members)) in merged.iter().enumerate() {
            let mut rows = Vec::new();
            let mut ids = std::collections::HashSet::new();
            for &g in members {
                let group = &self.groups[g];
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
                    if let Some(id) = id
                        && !ids.insert(id.as_str())
                    {
                        continue;
                    }
                    // the search's results are the app's answer, kept as it gave them
                    if self.query.trim().is_empty() || g >= commands {
                        rows.push((1.0, d, g, i));
                        continue;
                    }
                    let score = match self.filter {
                        PaletteFilter::Fuzzy => {
                            let value = match id {
                                Some(id) => format!("{label} {id}"),
                                None => label.clone(),
                            };
                            let aliases: Vec<&str> =
                                keywords.iter().map(String::as_str).chain(detail.as_deref()).collect();
                            let aliases: Vec<&str> = aliases.into_iter().map(str::trim).collect();
                            command_score(value.trim(), self.query, &aliases)
                        }
                        PaletteFilter::Terms => term_score(item, self.query, &group.title),
                        PaletteFilter::Score(score) => score(item, self.query, &group.title),
                    };
                    if score > 0.0 {
                        rows.push((score, d, g, i));
                    }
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
        let results = groups.split_off(
            groups
                .iter()
                .position(|(_, rows)| rows[0].1 >= searched)
                .unwrap_or(groups.len()),
        );
        groups.sort_by(|a, b| b.0.total_cmp(&a.0));
        groups.extend(results);
        let shown: Vec<(usize, usize, usize)> = groups
            .into_iter()
            .flat_map(|(_, rows)| rows.into_iter().map(|(_, d, g, i)| (d, g, i)))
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
        // the rows that can be chosen: a disabled command is passed over
        let mut open: Vec<usize> = shown
            .iter()
            .enumerate()
            .filter(|(_, (_, g, i))| !matches!(self.groups[*g].items[*i], MenuItem::Action { disabled: true, .. }))
            .filter(|(_, (_, g, _))| !(dimmed && *g >= commands))
            .map(|(position, _)| position)
            .collect();
        // after the rows, Retry when the search failed, then the row to the full results page
        let retry_at = failed.is_some().then_some(shown.len());
        let see_all_at = self.see_all.then(|| shown.len() + usize::from(failed.is_some()));
        open.extend(retry_at);
        open.extend(see_all_at);
        if open.is_empty() {
            *self.highlight = 0;
        } else {
            // the arrows stop at the first and the last row that can be chosen; Home and End reach
            // them; a highlight on a disabled row moves on to the next that can be chosen
            let at = *self.highlight;
            let first = open[0];
            let last = open[open.len() - 1];
            let mut chosen = open.iter().copied().find(|p| *p >= at).unwrap_or(last);
            if down {
                chosen = open.iter().copied().find(|p| *p > at).unwrap_or(last);
            }
            if up {
                chosen = open.iter().rev().copied().find(|p| *p < at).unwrap_or(first);
            }
            if home {
                chosen = first;
            }
            if end {
                chosen = last;
            }
            *self.highlight = chosen;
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
        // a choice is ignored while a command runs, and a result while it is stale
        let choosing = !busy;
        if enter && open.contains(&*self.highlight) {
            match shown.get(*self.highlight) {
                Some((_, g, i)) if choosing && !(pending && *g >= commands) => outcome.run = Some((*g, *i)),
                Some(_) => {}
                None if Some(*self.highlight) == retry_at => outcome.retry = true,
                None if choosing => {
                    outcome.see_all = Some(self.query.trim().to_owned());
                    outcome.close = true;
                }
                None => {}
            }
        }
        // a dialog a third of the way down the window, as wide as its `width` (`max-w-sm` by default)
        let window = ctx.content_rect();
        let width = self.width.min(window.width() - 32.0);
        let inset = t.length("palette-inset");
        let row_x = t.length("palette-row-inset-x");
        let area = egui::Area::new(self.id.with("area"))
            .anchor(egui::Align2::CENTER_TOP, vec2(0.0, (window.height() / 3.0).round()));
        let moved = down || up;
        // a touch screen, as the app says or as a touch seen says
        let seen_id = Id::unique("sokkel-touch-seen");
        if ctx.input(|i| i.any_touches()) {
            ctx.data_mut(|d| d.insert_temp(seen_id, true));
        }
        let touch = self
            .touch
            .unwrap_or_else(|| ctx.data(|d| d.get_temp::<bool>(seen_id)).unwrap_or(false));
        // the foot's verb: the active row's, its group's, or the palette's `open`
        let verb = shown
            .get(*self.highlight)
            .and_then(|(_, g, i)| match &self.groups[*g].items[*i] {
                MenuItem::Action { verb, .. } => verb.clone().or_else(|| self.groups[*g].verb.clone()),
                _ => None,
            })
            .unwrap_or_else(|| self.words.open.clone());
        let response = egui::Modal::new(self.id)
            .area(area)
            .backdrop_color(t.color_at("shade", 0.1))
            .frame(super::dialog_frame(&t).inner_margin(Margin::same(inset as i8)))
            .show(ctx, |ui| {
                let inner = width - 2.0 - 2.0 * inset;
                ui.set_width(inner);
                ui.spacing_mut().item_spacing.y = 0.0;
                // the dialog's name to a screen reader, and the description's or the placeholder's
                // words as what it is for
                let said = self
                    .description
                    .clone()
                    .unwrap_or_else(|| self.words.placeholder.clone());
                let title = self.words.title.clone();
                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                    node.set_role(egui::accesskit::Role::Dialog);
                    node.set_label(title);
                    node.set_description(said);
                });
                // a line over the search saying what is chosen, inset as the rows' words are
                if let Some(description) = &self.description {
                    ui.add_space(4.0);
                    let line = WidgetText::from(TextRole::Body.rich(&t, description)).into_galley(
                        ui,
                        Some(TextWrapMode::Wrap),
                        inner - 2.0 * row_x,
                        TextRole::Body.font(&t),
                    );
                    let (place, _) = ui.allocate_exact_size(vec2(inner, line.size().y + 8.0), Sense::hover());
                    ui.painter().galley(
                        pos2(place.left() + row_x, place.top()),
                        line,
                        t.color("muted-foreground"),
                    );
                }
                // the search: a field on the input's tint, 4 in from the palette's own inset
                ui.add_space(4.0);
                // a finger tall on a phone, as the rows are
                let field_height = if super::is_phone(ctx) {
                    t.length("spacing-finger")
                } else {
                    t.density("control")
                };
                let (field, _) = ui.allocate_exact_size(vec2(inner, field_height), Sense::hover());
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
                let typed = child.add(edit).accessible_name(&self.words.placeholder);
                typed.request_focus();
                // typing clears a refusal, as choosing again does
                if (typed.changed() || outcome.run.is_some())
                    && let Some(refusal) = self.refusal.as_deref_mut()
                {
                    *refusal = None;
                }
                // released, a row at the list's top lets the running command go
                if busy && released {
                    ui.add_space(4.0);
                    let stop = MenuItem::action(self.words.stop_waiting.clone()).icon(Icon::X);
                    let (_, clicked) = ui
                        .horizontal(|ui| {
                            ui.add_space(4.0);
                            ui.allocate_ui(vec2(inner - 8.0, palette_row(&t)), |ui| {
                                palette_action_row(
                                    ui,
                                    &t,
                                    self.id.with("stop-waiting"),
                                    &stop,
                                    false,
                                    &self.words.sequence,
                                    None,
                                    false,
                                    None,
                                )
                            })
                            .inner
                        })
                        .inner;
                    if clicked {
                        outcome.stop_waiting = true;
                    }
                }
                // while the search shows its wait or has failed, the palette never says no command
                // matches
                if shown.is_empty() && failed.is_none() && !said_searching {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            TextRole::Body
                                .rich(&t, &self.words.no_match)
                                .color(t.color("popover-foreground")),
                        );
                    });
                    ui.add_space(24.0);
                }
                if !shown.is_empty() || failed.is_some() || said_searching {
                    ui.scope(|ui| {
                        // the groups, scrolling past 384 or 60 percent of the window and fading at the foot:
                        // each 4 in, its title 6 over and under its `text-xs` line, a rule between them, 6
                        // under the last
                        let searchless = self.query.is_empty();
                        // the row to the full results page stands under the list, inside its height
                        let foot_row = if self.see_all { palette_row(&t) } else { 0.0 };
                        let most = 384.0_f32.min(window.height() * 0.6) - foot_row;
                        let list = egui::ScrollArea::vertical()
                            .id_salt(self.id.with("list"))
                            .max_height(most)
                            .min_scrolled_height(most)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                let mut last_group = None;
                                for (position, (d, g, i)) in shown.iter().enumerate() {
                                    if last_group != Some(*d) {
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
                                        let (head, _) = ui.allocate_exact_size(
                                            vec2(inner, 12.0 + t.text("xs").line_height),
                                            Sense::hover(),
                                        );
                                        let title =
                                            WidgetText::from(TextRole::Badge.rich(&t, &self.groups[lead[*d]].title))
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
                                        last_group = Some(*d);
                                    }
                                    let item = &self.groups[*g].items[*i];
                                    // 4 in from the group's sides, as tall as the row asks
                                    // a stale result past the wait, dimmed
                                    let (hit, clicked) = ui
                                        .scope(|ui| {
                                            if dimmed && *g >= commands {
                                                ui.multiply_opacity(0.5);
                                            }
                                            Frame::NONE
                                                .inner_margin(Margin::symmetric(4, 0))
                                                .show(ui, |ui| {
                                                    ui.set_width(inner - 8.0);
                                                    palette_action_row(
                                                        ui,
                                                        &t,
                                                        self.id.with((g, i)),
                                                        item,
                                                        position == *self.highlight,
                                                        &self.words.sequence,
                                                        self.groups[lead[*d]].kind.as_deref(),
                                                        self.wrap,
                                                        (*g >= commands).then_some(asked_query.as_str()),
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
                                    if choosing
                                        && open.contains(&position)
                                        && hit.hovered()
                                        && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                    {
                                        *self.highlight = position;
                                    }
                                    if choosing && clicked && !(pending && *g >= commands) {
                                        outcome.run = Some((*g, *i));
                                    }
                                }
                                // the search's wait or its failure, said centered 24 over and under
                                // in the quiet ink, the spinner beside Searching
                                if failed.is_some() || said_searching {
                                    let words = match &failed {
                                        Some(_) => self.words.failed.clone(),
                                        None => self.words.searching.clone(),
                                    };
                                    let galley = WidgetText::from(TextRole::Body.rich(&t, &words)).into_galley(
                                        ui,
                                        Some(TextWrapMode::Wrap),
                                        inner - 2.0 * row_x,
                                        TextRole::Body.font(&t),
                                    );
                                    let (place, status) =
                                        ui.allocate_exact_size(vec2(inner, galley.size().y + 48.0), Sense::hover());
                                    status.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Status, true, &words));
                                    let spin = if failed.is_none() { 16.0 + 8.0 } else { 0.0 };
                                    let left = place.center().x - (galley.size().x + spin) / 2.0;
                                    if failed.is_none() {
                                        super::spinner(
                                            ui,
                                            ui.painter(),
                                            pos2(left + 8.0, place.center().y),
                                            6.0,
                                            t.color("faint"),
                                        );
                                    }
                                    ui.painter().galley(
                                        pos2(left + spin, place.center().y - galley.size().y / 2.0),
                                        galley,
                                        t.color("muted-foreground"),
                                    );
                                }
                                // Retry, a row as the commands' in the list itself, not in a group, so
                                // across the whole list; its search icon in the quiet ink
                                if let Some(at) = retry_at {
                                    let retry = MenuItem::action(self.words.retry.clone()).icon(Icon::Search);
                                    let (hit, clicked) = Frame::NONE
                                        .show(ui, |ui| {
                                            ui.set_width(inner);
                                            palette_action_row(
                                                ui,
                                                &t,
                                                self.id.with("retry"),
                                                &retry,
                                                at == *self.highlight,
                                                &self.words.sequence,
                                                None,
                                                false,
                                                None,
                                            )
                                        })
                                        .inner;
                                    if hit.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                                        *self.highlight = at;
                                    }
                                    if at == *self.highlight && moved {
                                        hit.scroll_to_me(None);
                                    }
                                    if clicked {
                                        outcome.retry = true;
                                    }
                                }
                                ui.add_space(6.0);
                            });
                        // the foot fades while more is below, as shadcn's `scroll-fade-b`: over its last
                        // twelfth, at most 40, to nothing at the edge
                        // (not over the row to the full results page, which stands at the foot)
                        let below = list.content_size.y - list.inner_rect.height() - list.state.clamped_offset().y;
                        if below > 0.5 && !self.see_all {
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
                }
                // the row to the full results page at the list's foot, a rule over it: its words
                // quiet and cut short, an arrow at its end
                if let Some(at) = see_all_at {
                    if shown.is_empty() && failed.is_none() && !said_searching {
                        ui.add_space(6.0);
                    }
                    let on = at == *self.highlight;
                    // in the list itself, across its whole width
                    let (rect, hit) = ui.allocate_exact_size(vec2(inner, palette_row(&t)), Sense::click());
                    ui.painter()
                        .hline(rect.x_range(), rect.top() - 0.5, Stroke::new(1.0, t.color("border")));
                    let said = self.words.see_all.replace("{query}", self.query.trim());
                    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &said));
                    if on {
                        let ground = super::ground(&t, "dropdown-menu.base.highlighted.item", "accent");
                        ui.painter().rect_filled(rect, t.radius("lg"), ground);
                    }
                    let quiet = if on {
                        t.color("accent-foreground")
                    } else {
                        t.color("muted-foreground")
                    };
                    let words = WidgetText::from(TextRole::Body.rich(&t, &said)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        rect.width() - 2.0 * row_x - 16.0 - 8.0,
                        TextRole::Body.font(&t),
                    );
                    ui.painter().galley(
                        pos2(rect.left() + row_x, rect.center().y - words.size().y / 2.0),
                        words,
                        quiet,
                    );
                    icons::paint(
                        ui.painter(),
                        pos2(rect.right() - row_x - 8.0, rect.center().y),
                        Icon::ArrowRight,
                        16.0,
                        t.color("muted-foreground"),
                    );
                    if hit.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                        *self.highlight = at;
                    }
                    if !busy && hit.clicked() {
                        outcome.see_all = Some(self.query.trim().to_owned());
                        outcome.close = true;
                    }
                }
                // why the last command was refused, across the box under a rule, its words inset
                // as the rows' are
                if let Some(Some(refusal)) = self.refusal.as_deref() {
                    let words = if refusal.is_empty() {
                        &self.words.refused
                    } else {
                        refusal
                    };
                    let (rule, _) = ui.allocate_exact_size(vec2(inner, 1.0), Sense::hover());
                    ui.painter().hline(
                        (rule.left() - inset)..=(rule.right() + inset),
                        rule.center().y,
                        Stroke::new(1.0, t.color("border")),
                    );
                    Frame::NONE
                        .inner_margin(Margin::symmetric(row_x as i8, 8))
                        .show(ui, |ui| {
                            ui.set_width(inner - 2.0 * row_x);
                            super::overlay::problem_line(ui, &t, words);
                        });
                }
                // the foot: under a rule across the box, the app's mark and name, the active row's
                // verb beside Enter and the keys that open the palette; on a touch screen, Close
                let close_here = touch && !(busy && !released);
                if self.foot.is_some() || touch {
                    let (rule, _) = ui.allocate_exact_size(vec2(inner, 1.0), Sense::hover());
                    ui.painter().hline(
                        (rule.left() - inset)..=(rule.right() + inset),
                        rule.center().y,
                        Stroke::new(1.0, t.color("border")),
                    );
                }
                if let Some(foot) = &self.foot {
                    let height = 12.0 + 20.0;
                    let (strip, _) = ui.allocate_exact_size(vec2(inner, height), Sense::hover());
                    let strip = strip.expand2(vec2(inset, 0.0)).shrink2(vec2(12.0, 6.0));
                    let quiet = t.color("muted-foreground");
                    let y = strip.center().y;
                    let mut left = strip.left();
                    if let Some(svg) = foot.mark {
                        // drawn white, then tinted with the foot's ink
                        let white = svg.replace("currentColor", "#ffffff");
                        let uri = format!("bytes://palette-mark-{}.svg", Id::unique(svg).value());
                        egui::Image::from_bytes(uri, white.into_bytes())
                            .tint(quiet)
                            .paint_at(ui, egui::Rect::from_center_size(pos2(left + 8.0, y), vec2(16.0, 16.0)));
                        left += 16.0 + 12.0;
                    }
                    let mut right = strip.right();
                    if touch {
                        let close = WidgetText::from(TextRole::Body.rich(&t, &self.words.close)).into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextRole::Body.font(&t),
                        );
                        let button = egui::Rect::from_min_max(
                            pos2(right - close.size().x - 20.0, strip.top() - 2.0),
                            pos2(right, strip.bottom() + 2.0),
                        );
                        if close_button(
                            ui,
                            &t,
                            self.id.with("close"),
                            button,
                            close,
                            &self.words.close,
                            close_here,
                        ) {
                            outcome.close = true;
                        }
                        right = button.left() - 12.0;
                    } else {
                        // the keys that open the palette, after the word, 6 apart
                        let keys = foot.keys.clone().unwrap_or_else(|| {
                            if ctx.os() == egui::os::OperatingSystem::Mac {
                                "⌘K".into()
                            } else {
                                "Ctrl K".into()
                            }
                        });
                        for (word, keys) in [(self.words.palette.as_str(), keys.as_str()), (verb.as_str(), "↵")] {
                            let pieces = key_pieces(ui, &t, keys, None, "");
                            let wide = keys_width(&pieces);
                            right -= wide;
                            paint_keys(ui.painter(), &t, pieces, right, y, quiet, 1.0);
                            let galley = small_galley(ui, &t, word, false, TextWrapMode::Extend, f32::INFINITY);
                            right -= 6.0 + galley.size().x;
                            ui.painter()
                                .galley(pos2(right, y - galley.size().y / 2.0), galley, quiet);
                            right -= 12.0;
                        }
                    }
                    if let Some(name) = &foot.name {
                        let galley = small_galley(ui, &t, name, false, TextWrapMode::Truncate, (right - left).max(1.0));
                        ui.painter()
                            .galley(pos2(left, y - galley.size().y / 2.0), galley, quiet);
                    }
                } else if touch {
                    // no foot: Close alone at the end, 6 in
                    let close = WidgetText::from(TextRole::Body.rich(&t, &self.words.close)).into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextRole::Body.font(&t),
                    );
                    let (strip, _) = ui.allocate_exact_size(vec2(inner, 12.0 + 32.0), Sense::hover());
                    let strip = strip.shrink(6.0);
                    let button =
                        egui::Rect::from_min_max(pos2(strip.right() - close.size().x - 20.0, strip.top()), strip.max);
                    if close_button(
                        ui,
                        &t,
                        self.id.with("close"),
                        button,
                        close,
                        &self.words.close,
                        close_here,
                    ) {
                        outcome.close = true;
                    }
                }
            });
        // a running command holds the palette until it is let go
        outcome.close = if busy {
            outcome.stop_waiting || (released && outcome.close)
        } else {
            outcome.close || response.should_close() || outcome.run.is_some()
        };
        if busy && released && outcome.close {
            outcome.stop_waiting = true;
        }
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
