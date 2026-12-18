use egui::{
    Color32, CornerRadius, CursorIcon, Key, OpenUrl, Response, Role, Sense, Stroke, StrokeKind, TextWrapMode, Ui,
    Widget, WidgetInfo, WidgetText, pos2, vec2,
};

use super::{dim, focus_ring, focus_visible};
use crate::{Icon, TextRole, icons, tokens};

/// A dot before a button's words, as the web's small `Dot`.
const DOT: f32 = 6.0;

/// The border every button has, `border border-transparent`: drawn in an outlined button's edge
/// ink, and in the others transparent with the ground kept inside it (`bg-clip-padding`).
const BORDER: f32 = 1.0;

/// Where a button stands in a joined group, as the web's `ButtonGroup`: the first keeps its start
/// corners, the last its end corners, one between neither, and every one after the first leaves
/// out its start border (`border-l-0`) so the edges between them are one line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupPlace {
    First,
    Middle,
    Last,
}

impl GroupPlace {
    fn corners(self, radius: u8) -> CornerRadius {
        match self {
            Self::First => CornerRadius {
                nw: radius,
                sw: radius,
                ne: 0,
                se: 0,
            },
            Self::Middle => CornerRadius::ZERO,
            Self::Last => CornerRadius {
                nw: 0,
                sw: 0,
                ne: radius,
                se: radius,
            },
        }
    }
}

/// How a button looks, as sokkel-ui's `Button` `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

impl ButtonVariant {
    /// The variant's name in sokkel-design's paints: `button.<key>.<state>.container`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
            Self::Link => "link",
        }
    }
}

/// How big a button is, as sokkel-ui's `Button` `size`, on the one size scale (`xs`, `sm`, `md`,
/// `lg`; `md` the default): as tall as the density's `control-xs`, `control-sm`, `control` and
/// `control-lg` (24, 28, 32 and 36 at regular). Square at a size (`square-xs` to `square-lg`, an
/// icon alone) is [`Button::square`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

/// A button. `busy` shows a spinner and takes no press; `reason` disables it and says why on hover;
/// `href` makes it a link drawn as a button ([`Button::href`]).
#[must_use = "add it with `ui.add(...)`"]
#[derive(Clone)]
pub struct Button {
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    busy: bool,
    enabled: bool,
    reason: Option<String>,
    icon: Option<Icon>,
    square: bool,
    trailing: Option<Icon>,
    muted: bool,
    note: Option<String>,
    pressed: Option<bool>,
    /// Where it goes: a link drawn as the button.
    href: Option<String>,
    /// The icon in an ink of its own, as `<Check className="text-good-ink" />`.
    pub(crate) icon_ink: Option<Color32>,
    /// The words and icon in an ink of their own, as `text-critical-ink`.
    pub(crate) ink: Option<Color32>,
    /// A progress ring in the icon's place, at this share from 0 to 1.
    pub(crate) ring: Option<f32>,
    /// Drawn as a button at rest that takes no press, as a `pointer-events-none` status.
    pub(crate) still: bool,
    /// The label said to a screen reader and not drawn, as `sr-only`: the icon alone.
    pub(crate) unseen_label: bool,
    /// The icon filled in its ink, as the web's `fill-current` on a play or pause glyph.
    filled_icon: bool,
    /// The spinner in the icon's place while the button still takes a press, as a read-aloud
    /// loading its audio that a press stops.
    pub(crate) spinning: bool,
    /// Drawn over a picture: light on dark in either scheme, as a player's own controls are.
    on_picture: bool,
    /// A small dot before the words, and whether it breathes with the live pulse.
    dot: Option<(Color32, bool)>,
    /// Its place in a joined group of buttons.
    grouped: Option<GroupPlace>,
    /// Pressed is said to a screen reader and not drawn as the muted ground.
    quiet_press: bool,
    /// The critical tint under the pointer whatever the variant.
    destructive_hover: bool,
    /// It opens a menu, and whether the menu is open.
    opens_menu: Option<bool>,
    /// Marked invalid by a form.
    invalid: bool,
    /// At least this wide, its words centered.
    min_width: f32,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Md,
            busy: false,
            enabled: true,
            reason: None,
            icon: None,
            square: false,
            trailing: None,
            muted: false,
            note: None,
            pressed: None,
            href: None,
            icon_ink: None,
            filled_icon: false,
            ink: None,
            ring: None,
            still: false,
            unseen_label: false,
            spinning: false,
            on_picture: false,
            dot: None,
            grouped: None,
            quiet_press: false,
            destructive_hover: false,
            opens_menu: None,
            invalid: false,
            min_width: 0.0,
        }
    }

    /// At least `width` wide, its words centered, as a dialog's verb takes its share of a line
    /// once the verbs wrap (`*:grow`).
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// Under the pointer the critical tint (`critical/10`, its words in `critical-ink`) whatever
    /// the variant, as the web's `destructiveHover`, for a button that destroys but should not
    /// shout until pointed at.
    pub fn destructive_hover(mut self, on: bool) -> Self {
        self.destructive_hover = on;
        self
    }

    /// The button opens a menu, as the web's `opensMenu` (`aria-haspopup`): it does not sink when
    /// pressed, and while `open` it draws the open state (`aria-expanded`): the hover ground and
    /// the foreground ink on an outline or ghost button. A screen reader hears it expanded or not.
    pub fn opens_menu(mut self, open: bool) -> Self {
        self.opens_menu = Some(open);
        self
    }

    /// Marked invalid by a form, as a control in a refused group (`aria-invalid`): the issue edge
    /// (`critical/80`) at rest, and with keyboard focus a 3 wide critical ring outside it too.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// One of a joined group of buttons, as the web's `ButtonGroup`: its corners at the group's
    /// ends only, the control's whatever its size, and after the first its start border left out,
    /// so the buttons are laid side by side with no gap between them.
    pub fn grouped(mut self, place: GroupPlace) -> Self {
        self.grouped = Some(place);
        self
    }

    /// A 6 dot in `color` before the words, as the web's `<Dot size="sm" />` as a button's first
    /// child; a `live` one breathes with the shared live pulse, held still while motion is off.
    pub fn dot(mut self, color: Color32, live: bool) -> Self {
        self.dot = Some((color, live));
        self
    }

    /// A ghost button drawn over a picture, as a video's controls and what stands over them: its
    /// words in `terminal-foreground` and its hover ground `terminal-foreground/15`.
    pub fn on_picture(mut self, on: bool) -> Self {
        self.on_picture = on;
        self
    }

    /// A toggle: pressed, it stands on the muted ground, as the web's `Toggle` with
    /// `aria-pressed`, and says so to a screen reader.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// A toggle whose state its icon shows (a like's thumb filled): on or off said to a screen
    /// reader, as the web's `aria-pressed`, with no ground of its own.
    pub fn pressed_quietly(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self.quiet_press = true;
        self
    }

    /// Its words in the muted ink, as a quiet ghost button's `text-muted-foreground`.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// A few words after its label at the regular weight in the muted ink, as a trigger saying its
    /// view has changed.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// An icon after the words in the muted ink, as a trigger's chevron.
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A Lucide icon before the label; a busy button shows its spinner in the icon's place.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Drawn square at its size's height, for an icon alone (`square`; sizes `square-xs` to
    /// `square-lg`): the icon given by [`Button::icon`] without the words, which stay its name and
    /// its tooltip. A button with no icon keeps its words.
    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }

    /// The icon filled in the ink, as the web's `fill-current` on a Play button's glyph, a saved
    /// bookmark or a held like; an icon with no filled form ([`icons::paint_filled`]) is drawn as
    /// its lines whatever this says.
    pub fn filled_icon(mut self, filled: bool) -> Self {
        self.filled_icon = filled;
        self
    }

    /// Where it goes, as the web's `href`: the button is then a link drawn as the button at its
    /// variant and size. A press, or Enter while it has the focus, opens the address in this tab; a
    /// middle click, or a press or Enter with the command key held, opens it in a new one; Space
    /// does not follow it, as on any link, and a screen reader names a link. With a reason, busy or
    /// disabled it is drawn as the shut button instead, since a link cannot be shut.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Disable the button and say why in a tooltip.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// A corner's radius `by` smaller, for the ground inside a border.
fn shrunk(radius: CornerRadius, by: f32) -> CornerRadius {
    let less = |r: u8| (f32::from(r) - by).max(0.0) as u8;
    CornerRadius {
        nw: less(radius.nw),
        ne: less(radius.ne),
        sw: less(radius.sw),
        se: less(radius.se),
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let enabled = self.enabled && self.reason.is_none();
        let control = t.length("radius-control");
        // height, side padding, text role and the corner cap the small sizes keep
        let (height, pad, role, cap, glyph) = match self.size {
            ButtonSize::Xs => (t.density("control-xs"), 8.0, TextRole::Badge, 10.0, 12.0),
            ButtonSize::Sm => (t.density("control-sm"), 10.0, TextRole::Badge, 12.0, 14.0),
            ButtonSize::Md => (t.density("control"), 10.0, TextRole::Action, f32::INFINITY, 16.0),
            ButtonSize::Lg => (t.density("control-lg"), 10.0, TextRole::Action, f32::INFINITY, 16.0),
        };
        // a finger tall on a phone, the extra small size aside
        let height = if self.size == ButtonSize::Xs {
            height
        } else {
            super::finger_tall(ui.ctx(), &t, height)
        };
        // the icon's room, or the spinner's in its place: the glyph and the gap after it
        let gap = if self.size == ButtonSize::Xs || self.size == ButtonSize::Sm {
            4.0
        } else {
            6.0
        };
        // square: the icon alone, its words its name and tooltip
        let square = self.square && self.icon.is_some();
        let unseen_label = self.unseen_label || square;
        let lead = if self.busy || self.spinning || self.icon.is_some() || self.ring.is_some() {
            if unseen_label { glyph } else { glyph + gap }
        } else if self.dot.is_some() {
            DOT + gap
        } else {
            0.0
        };
        let note = self.note.as_ref().map(|n| {
            WidgetText::from(TextRole::Body.rich(&t, n)).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Body.font(&t),
            )
        });
        let tail =
            if self.trailing.is_some() { gap + glyph } else { 0.0 } + note.as_ref().map_or(0.0, |n| gap + n.size().x);
        // a trailing icon draws the padding in, as the web's `has-data-[icon=inline-end]`; a
        // leading one keeps it, as the web's plain icon before the words (no `data-icon`); the
        // padding stands inside the border every variant has, transparent where it is not drawn
        let pad = if tail > 0.0 {
            // `pr-1.5` at the small sizes, `pr-2` at the others
            match self.size {
                ButtonSize::Xs | ButtonSize::Sm => 6.0,
                ButtonSize::Md | ButtonSize::Lg => 8.0,
            }
        } else {
            pad
        } + BORDER;
        let radius = match self.grouped {
            // in a group every size keeps the control's corner, and only the group's outer ones
            Some(place) => place.corners(control.floor() as u8),
            None => CornerRadius::same(control.min(cap).floor() as u8),
        };
        let shown = if unseen_label { "" } else { self.label.as_str() };
        let galley = WidgetText::from(role.rich(&t, shown)).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            role.font(&t),
        );
        // after a group's first button its start border is left out
        let joined = matches!(self.grouped, Some(GroupPlace::Middle | GroupPlace::Last));
        let size = if square {
            vec2(height, height)
        } else {
            vec2((galley.size().x + lead + tail + pad * 2.0).max(self.min_width), height)
        } - vec2(if joined { BORDER } else { 0.0 }, 0.0);
        // a link while it can be followed: shut, busy or still, it is the shut button
        let link = self.href.as_deref().filter(|_| enabled && !self.busy && !self.still);
        // a link follows on Enter alone: while Space is pressed on the focused link it senses no
        // press, so egui's Space-as-a-click neither follows it nor reports it clicked
        let spaced = link.is_some()
            && ui.memory(|m| m.has_focus(ui.next_auto_id()))
            && ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter));
        // a busy button, and one disabled with a reason, keep their place in the tab order so the
        // reason can be read; a plain disabled button leaves it
        let sense = if spaced {
            Sense::focusable_noninteractive()
        } else if self.still {
            Sense::hover()
        } else if enabled && !self.busy {
            Sense::click()
        } else if self.busy || self.reason.is_some() {
            Sense::focusable_noninteractive()
        } else {
            Sense::hover()
        };
        // the extra small size keeps its drawn size on a phone and takes a finger-square hit area
        // centered on it, as the web's `FINGER_HIT`
        let finger = self.size == ButtonSize::Xs && super::is_phone(ui.ctx()) && !self.still;
        let (rect, mut response) = ui.allocate_exact_size(size, if finger { Sense::hover() } else { sense });
        if finger {
            let side = t.length("spacing-finger");
            let hit = egui::Rect::from_center_size(rect.center(), vec2(side, side)).union(rect);
            response = ui.interact(hit, response.id.with("finger"), sense);
            response.rect = rect;
        }
        if let Some(open) = self.opens_menu {
            // a screen reader hears that it opens a menu and whether the menu is open
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_has_popup(egui::accesskit::HasPopup::Menu);
                node.set_expanded(open);
            });
        }
        response.widget_info(|| match (link, self.pressed) {
            (Some(_), _) => WidgetInfo::labeled(Role::Link, true, &self.label),
            (None, Some(pressed)) => WidgetInfo::selected(Role::Button, enabled, pressed, &self.label),
            (None, None) => WidgetInfo::labeled(Role::Button, enabled, &self.label),
        });
        if let Some(href) = link {
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            // a middle click, or the command key held, opens it in a new tab, as a browser does
            if response.middle_clicked() || (response.clicked() && ui.input(|i| i.modifiers.command)) {
                ui.ctx().open_url(OpenUrl::new_tab(href));
            } else if response.clicked() {
                ui.ctx().open_url(OpenUrl::same_tab(href));
            }
        }
        if let Some(reason) = &self.reason {
            response = super::tooltip(response, reason.clone());
        } else if square {
            response = super::tooltip(response, self.label.clone());
        }
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let hot = response.hovered() && enabled && !self.busy && !self.still;
        let none = Color32::TRANSPARENT;
        let dark = t.dark;
        // fill, border and ink at rest, and the fill under the pointer
        let (fill, border, ink, hover) = match self.variant {
            ButtonVariant::Default => (
                t.color("primary"),
                none,
                t.color("primary-foreground"),
                t.color_at("primary", 0.8),
            ),
            ButtonVariant::Outline => {
                let (fill, border) = if dark {
                    (t.color_at("input", 0.3), t.color("input"))
                } else {
                    (t.color("background"), t.color("border"))
                };
                (fill, border, t.color("foreground"), t.color("hover"))
            }
            ButtonVariant::Secondary => {
                let secondary = t.color("secondary");
                (
                    secondary,
                    none,
                    t.color("secondary-foreground"),
                    secondary.lerp_to_gamma(t.color("foreground"), 0.05),
                )
            }
            ButtonVariant::Ghost => (none, none, t.color("foreground"), t.color("hover")),
            ButtonVariant::Destructive => {
                let (rest, over) = if dark { (0.2, 0.3) } else { (0.1, 0.2) };
                (
                    t.color_at("destructive", rest),
                    none,
                    t.color("destructive"),
                    t.color_at("destructive", over),
                )
            }
            ButtonVariant::Link => (none, none, t.color("primary-ink"), none),
        };
        // a pressed button sinks a pixel, as `active:translate-y-px` moves it, unless it opens a
        // menu (`not-aria-[haspopup]`)
        let rect = if hot && response.is_pointer_button_down_on() && self.opens_menu.is_none() {
            rect.translate(vec2(0.0, 1.0))
        } else {
            rect
        };
        // under the pointer the hover ground takes the place of the rest ground, as `hover:bg-*` does
        let ground = if hot && hover != none { hover } else { fill };
        let open = self.opens_menu == Some(true);
        // the open state, as `aria-expanded`: the hover ground on an outline or ghost button
        let ground = if open && !hot && matches!(self.variant, ButtonVariant::Outline | ButtonVariant::Ghost) {
            t.color("hover")
        } else {
            ground
        };
        let keyed = focus_visible(ui.ctx(), &response);
        // sokkel-design's resolved paint for the variant in this state, where the tokens carry it
        let state = if hot {
            "hover"
        } else if open {
            "open"
        } else {
            "rest"
        };
        let (ground, border, ink) = match t.paint(&format!("button.{}.{state}.container", self.variant.key())) {
            Some(paint) => (
                paint.ground.unwrap_or(ground),
                paint.edge.unwrap_or(border),
                paint.ink.unwrap_or(ink),
            ),
            None => (ground, border, ink),
        };
        // marked invalid, the issue edge (`critical/80`), and the critical ring with keyboard focus
        let invalid = self.invalid.then(|| {
            let state = if keyed { "invalid+focus" } else { "invalid" };
            let paint = t.paint(&format!("button.{}.{state}.container", self.variant.key()));
            let edge = paint
                .and_then(|p| p.edge)
                .unwrap_or_else(|| t.color_at("critical", 0.8));
            let ring = paint
                .and_then(|p| p.ring)
                .unwrap_or((t.color_at("critical", if t.dark { 0.4 } else { 0.2 }), 3.0));
            (edge, keyed.then_some(ring))
        });
        let border = invalid.map_or(border, |(edge, _)| edge);
        // under the pointer the critical tint, whatever the variant, as `destructiveHover`
        let (ground, ink) = if hot && self.destructive_hover {
            let paint = t.paint("button.destructive-hover.hover.container");
            (
                paint
                    .and_then(|p| p.ground)
                    .unwrap_or_else(|| t.color_at("critical", 0.1)),
                paint.and_then(|p| p.ink).unwrap_or_else(|| t.color("critical-ink")),
            )
        } else {
            (ground, ink)
        };
        let ground = if self.pressed == Some(true) && !self.quiet_press {
            t.color("muted")
        } else if self.on_picture {
            if hot {
                t.color_at("terminal-foreground", 0.15)
            } else {
                none
            }
        } else {
            ground
        };
        let border = if self.on_picture { none } else { border };
        let painter = ui.painter();
        // the border left out at a joined button's start: its neighbour's end border stands there
        let drawn = if joined {
            rect.with_min_x(rect.min.x - BORDER)
        } else {
            rect
        };
        // the ground inside the border (`bg-clip-padding`), the border over its edge
        painter.rect_filled(drawn.shrink(BORDER), shrunk(radius, BORDER), dim(ground, enabled));
        painter.rect_stroke(
            drawn,
            radius,
            Stroke::new(BORDER, dim(border, enabled)),
            StrokeKind::Inside,
        );
        if let Some((_, Some((color, width)))) = invalid {
            painter.rect_stroke(rect, radius, Stroke::new(width, color), StrokeKind::Outside);
        }
        // the ring with keyboard focus alone, as `focus-visible`
        if keyed {
            focus_ring(painter, &t, rect, radius, &response);
        }

        let ink = dim(
            if let Some(own) = self.ink {
                own
            } else if self.on_picture {
                t.color("terminal-foreground")
            } else if self.muted && !hot && !open {
                t.color("muted-foreground")
            } else {
                ink
            },
            enabled,
        );
        let mut x = rect.center().x - (galley.size().x + lead + tail) / 2.0;
        if self.busy || self.spinning {
            super::spinner(ui, painter, pos2(x + glyph / 2.0, rect.center().y), glyph * 0.4, ink);
        } else if let Some(share) = self.ring {
            super::download_button::paint_progress_ring(
                painter,
                &t,
                pos2(x + glyph / 2.0, rect.center().y),
                glyph,
                share,
            );
        } else if let Some(icon) = self.icon {
            let icon_ink = self.icon_ink.map_or(ink, |own| dim(own, enabled));
            let at = pos2(x + glyph / 2.0, rect.center().y);
            if self.filled_icon {
                icons::paint_filled(painter, at, icon, glyph, icon_ink);
            } else {
                icons::paint(painter, at, icon, glyph, icon_ink);
            }
        } else if let Some((color, live)) = self.dot {
            let breath = if live { super::freshness::live_pulse(ui) } else { 1.0 };
            painter.circle_filled(
                pos2(x + DOT / 2.0, rect.center().y),
                DOT / 2.0,
                dim(color, enabled).gamma_multiply(breath),
            );
        }
        x += lead;
        let pos = pos2(x, rect.center().y - galley.size().y / 2.0);
        if self.variant == ButtonVariant::Link && hot {
            let y = pos.y + galley.size().y - 3.0;
            painter.hline(pos.x..=pos.x + galley.size().x, y, Stroke::new(1.0, ink));
        }
        let mut words_end = pos.x + galley.size().x;
        painter.galley(pos, galley, ink);
        if let Some(note) = note {
            let at = pos2(words_end + gap, rect.center().y - note.size().y / 2.0);
            words_end = at.x + note.size().x;
            painter.galley(at, note, dim(t.color("muted-foreground"), enabled));
        }
        if let Some(icon) = self.trailing {
            icons::paint(
                painter,
                pos2(words_end + gap + glyph / 2.0, rect.center().y),
                icon,
                glyph,
                // on a filled ground the button's own ink, else the quiet one
                if matches!(self.variant, ButtonVariant::Default | ButtonVariant::Destructive) {
                    ink
                } else {
                    dim(t.color("muted-foreground"), enabled)
                },
            );
        }
        response
    }
}

/// A button that is an icon alone, after sokkel-ui's `IconButton`: a ghost square `control-sm` tall
/// (`square-sm`, the web's default),
/// the icon in `muted-foreground`, under the pointer the `hover` ground and the foreground ink; its
/// label is what a screen reader hears and what the pointer is told.
pub struct IconButton {
    icon: crate::Icon,
    label: String,
    glyph: Option<f32>,
    xs: bool,
    md: bool,
    outline: bool,
    secondary: bool,
    destructive: bool,
    on_picture: bool,
    pressed: Option<bool>,
    enabled: bool,
    on_card: bool,
    tip: Option<egui::RectAlign>,
    /// Draws the glyph in place of the icon: at its center and size, in its ink.
    painted: Option<GlyphPainter>,
    /// The keys that do the same, in a key cap after the name in its tooltip.
    shortcut: Option<String>,
    /// Why it is shut, said in its tooltip in place of its name.
    reason: Option<String>,
    /// The icon's ink at rest in place of the quiet ink.
    ink: Option<Color32>,
    /// A longer sentence its tooltip says in place of its label.
    sentence: Option<String>,
    /// A stop of the Tab order (by default), or the pointer's alone.
    focusable: bool,
}

/// What draws a button's glyph in place of its icon: the painter, its center, its size and its ink.
type GlyphPainter = Box<dyn FnOnce(&egui::Painter, egui::Pos2, f32, Color32)>;

impl IconButton {
    pub fn new(icon: crate::Icon, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
            glyph: None,
            xs: false,
            md: false,
            outline: false,
            secondary: false,
            destructive: false,
            on_picture: false,
            pressed: None,
            enabled: true,
            on_card: false,
            tip: None,
            painted: None,
            shortcut: None,
            reason: None,
            ink: None,
            sentence: None,
            focusable: true,
        }
    }

    /// Out of the Tab order, as the web's `tabIndex={-1}`: pressed by the pointer alone, where
    /// the keyboard reaches what it does another way (a camera pad's directions, its arrows).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// A longer sentence its tooltip says in place of its label, as the web's `tooltip`; the
    /// label stays its name.
    pub fn tooltip(mut self, sentence: impl Into<String>) -> Self {
        self.sentence = Some(sentence.into());
        self
    }

    /// The icon in `ink` at rest rather than the quiet ink, as a ghost button given the ink of the
    /// strip it ends (the web's `text-current`); under the pointer it takes the foreground ink.
    pub fn ink(mut self, ink: Color32) -> Self {
        self.ink = Some(ink);
        self
    }

    /// Outlined over a map or a picture, as a map's own buttons: the `card` ground in either
    /// scheme with the surface's elevation under it, the `hover` ground under the pointer, and
    /// when pressed the `accent` ground and ink in a `primary` edge.
    pub fn on_card(mut self) -> Self {
        self.outline = true;
        self.on_card = true;
        self
    }

    /// Its name in the library's tooltip, opening to this side of it (away from the corner it
    /// stands in), rather than at the pointer.
    pub fn tip(mut self, align: egui::RectAlign) -> Self {
        self.tip = Some(align);
        self
    }

    /// The glyph drawn by the part in place of the icon, at the icon's center and size in its
    /// ink, as a compass's needle turned to the map's bearing.
    pub fn paint_glyph(mut self, paint: impl FnOnce(&egui::Painter, egui::Pos2, f32, Color32) + 'static) -> Self {
        self.painted = Some(Box::new(paint));
        self
    }

    /// On or off, for a button that toggles: on, the `muted` ground and the foreground ink, as the
    /// web's `pressed`.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// The keys that do the same, shown in a key cap after its name in the tooltip, as the web's
    /// `shortcut`: `⌘P`.
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Shut, with why: drawn at the disabled opacity and taking no press, but kept in the tab
    /// order with the reason in its tooltip in place of its name, as the web's `reason`.
    pub fn reason(mut self, reason: Option<impl Into<String>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    /// Shut: drawn at the disabled opacity, taking no press.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Drawn over a picture: the icon in `terminal-muted`, and under the pointer in
    /// `terminal-foreground` on `terminal-foreground/15`.
    pub fn on_picture(mut self, on: bool) -> Self {
        self.on_picture = on;
        self
    }

    /// The icon at `size` rather than the size's own (12 at `xs`, else 16), as a `size-3.5` icon.
    pub fn glyph(mut self, size: f32) -> Self {
        self.glyph = Some(size);
        self
    }

    /// The smallest size, `square-xs`: `control-xs` square, the icon 12, its corners at most 10.
    pub fn xs(mut self) -> Self {
        self.xs = true;
        self
    }

    /// The control's size, `square-md`: `control` square (a finger on a phone), for a button beside
    /// controls of the default size. Without it the button is `square-sm`: `control-sm` square (a
    /// finger on a phone), its corners at most 12.
    pub fn md(mut self) -> Self {
        self.md = true;
        self
    }

    /// The outline variant: the outlined button's ground and border, the icon in the foreground ink.
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// The secondary variant: the `secondary` ground (a touch toward the foreground under the
    /// pointer) and its ink, or sokkel-design's resolved `button.secondary` paint.
    pub fn secondary(mut self) -> Self {
        self.secondary = true;
        self
    }

    /// Under the pointer the critical tint, for a button that removes or deletes.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

impl egui::Widget for IconButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let t = crate::tokens(ui.ctx());
        let side = if self.xs {
            t.density("control-xs")
        } else if self.md {
            super::finger_tall(ui.ctx(), &t, t.density("control"))
        } else {
            super::finger_tall(ui.ctx(), &t, t.density("control-sm"))
        };
        let radius = if self.xs {
            let r = t.radius("control");
            egui::CornerRadius::same(r.nw.min(10))
        } else if self.md {
            t.radius("control")
        } else {
            let r = t.radius("control");
            egui::CornerRadius::same(r.nw.min(12))
        };
        let enabled = self.enabled && self.reason.is_none();
        let sense = if enabled && !self.focusable {
            egui::Sense::CLICK
        } else if enabled {
            egui::Sense::click()
        } else if self.reason.is_some() {
            egui::Sense::focusable_noninteractive()
        } else {
            egui::Sense::hover()
        };
        // `square-xs` keeps its drawn size on a phone and takes a finger-square hit area
        let finger = self.xs && super::is_phone(ui.ctx());
        let (rect, mut response) = ui.allocate_exact_size(
            egui::vec2(side, side),
            if finger { egui::Sense::hover() } else { sense },
        );
        if finger {
            let side = t.length("spacing-finger");
            let hit = egui::Rect::from_center_size(rect.center(), egui::vec2(side, side));
            response = ui.interact(hit, response.id.with("finger"), sense);
            response.rect = rect;
        }
        // a toggle says whether it is pressed, as the web's `aria-pressed`
        response.widget_info(|| match self.pressed {
            Some(pressed) => egui::WidgetInfo::selected(egui::Role::Button, enabled, pressed, &self.label),
            None => egui::WidgetInfo::labeled(egui::Role::Button, enabled, &self.label),
        });
        let hot = response.hovered() && enabled;
        let on = self.pressed == Some(true);
        if self.on_card {
            ui.painter().add(t.shadow("elevation-surface").as_shape(rect, radius));
            let (ground, edge) = if on {
                (t.color("accent"), t.color("primary"))
            } else if hot {
                (t.color("hover"), t.color(if t.dark { "input" } else { "border" }))
            } else {
                (t.color("card"), t.color(if t.dark { "input" } else { "border" }))
            };
            ui.painter().rect(
                rect,
                radius,
                ground,
                egui::Stroke::new(1.0, edge),
                egui::StrokeKind::Inside,
            );
        } else if on {
            ui.painter().rect_filled(rect, radius, t.color("muted"));
        }
        if self.outline && !self.on_card {
            let (fill, border) = if t.dark {
                (t.color_at("input", 0.3), t.color("input"))
            } else {
                (t.color("background"), t.color("border"))
            };
            ui.painter().rect(
                rect,
                radius,
                fill,
                egui::Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
        }
        // the secondary ground and ink, as `Button`'s secondary variant paints them
        let secondary = self.secondary.then(|| {
            let ground = t.color("secondary");
            let ground = if hot {
                ground.lerp_to_gamma(t.color("foreground"), 0.05)
            } else {
                ground
            };
            let ink = t.color("secondary-foreground");
            let state = if hot { "hover" } else { "rest" };
            match t.paint(&format!("button.secondary.{state}.container")) {
                Some(paint) => (paint.ground.unwrap_or(ground), paint.ink.unwrap_or(ink)),
                None => (ground, ink),
            }
        });
        if let Some((ground, _)) = secondary {
            ui.painter().rect_filled(rect, radius, super::dim(ground, enabled));
        } else if hot && self.on_picture {
            ui.painter()
                .rect_filled(rect, radius, t.color_at("terminal-foreground", 0.15));
        } else if hot && self.destructive {
            ui.painter().rect_filled(rect, radius, t.color_at("critical", 0.10));
        } else if hot && !self.on_card {
            ui.painter().rect_filled(rect, radius, t.color("hover"));
        }
        let ink = match (hot, self.destructive) {
            _ if secondary.is_some() => secondary.map_or(Color32::TRANSPARENT, |(_, ink)| ink),
            _ if self.on_card && on => t.color("accent-foreground"),
            (true, _) if self.on_picture => t.color("terminal-foreground"),
            _ if self.on_picture => t.color("terminal-muted"),
            (true, true) => t.color("critical-ink"),
            (true, false) => t.color("foreground"),
            _ if self.outline || on => t.color("foreground"),
            _ => self.ink.unwrap_or_else(|| t.color("muted-foreground")),
        };
        let ink = super::dim(ink, enabled);
        let glyph = self.glyph.unwrap_or(if self.xs { 12.0 } else { 16.0 });
        match self.painted {
            Some(paint) => paint(ui.painter(), rect.center(), glyph, ink),
            None => crate::icons::paint(ui.painter(), rect.center(), self.icon, glyph, ink),
        }
        // the ring with keyboard focus alone, as `focus-visible`
        if focus_visible(ui.ctx(), &response) {
            super::focus_ring(ui.painter(), &t, rect, radius, &response);
        }
        let label = self.sentence.unwrap_or(self.label);
        if let Some(reason) = self.reason {
            return super::tooltip(response, reason);
        }
        match (self.tip, self.shortcut) {
            (align, Some(keys)) => {
                super::overlay::tooltip_keys(response, label, &keys, align.unwrap_or(egui::RectAlign::TOP))
            }
            (Some(align), None) => super::overlay::tooltip_aside(response, label, align),
            (None, None) => response.on_hover_text(label),
        }
    }
}
