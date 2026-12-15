//! What opens over the page: a tooltip, a select's list, and a dialog, after sokkel-ui's `ui/`
//! tooltip, select and dialog.

use egui::{
    Align, Context, CornerRadius, Frame, Id, Layout, Margin, Popup, PopupCloseBehavior, PopupKind, Rect, RectAlign,
    Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, Widget, WidgetText, pos2, vec2,
};

use super::focus_ring;
use crate::{Button, ButtonVariant, Icon, Swatch, TextRole, icons, tokens};

/// How long the pointer rests on a part before its tooltip shows, in seconds.
const TOOLTIP_DELAY: f64 = 0.5;
/// How soon after a grouped tooltip was last shown a neighbor's shows at once, as Base UI's
/// provider's `timeout`, in seconds.
const GROUP_TIMEOUT: f64 = 0.4;

/// Which side of its trigger a tooltip opens on, as the web's `side`; it moves to the other side
/// where there is no room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipSide {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    /// The side a line of text starts on: the left, as the library lays out left to right.
    InlineStart,
    /// The side a line of text ends on: the right.
    InlineEnd,
}

/// Where along its side a tooltip stands, as the web's `align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipAlign {
    #[default]
    Center,
    Start,
    End,
}

/// egui's placement for a side and an alignment.
fn placement(side: TooltipSide, align: TooltipAlign) -> RectAlign {
    use TooltipAlign::{Center, End, Start};
    match (side, align) {
        (TooltipSide::Top, Center) => RectAlign::TOP,
        (TooltipSide::Top, Start) => RectAlign::TOP_START,
        (TooltipSide::Top, End) => RectAlign::TOP_END,
        (TooltipSide::Bottom, Center) => RectAlign::BOTTOM,
        (TooltipSide::Bottom, Start) => RectAlign::BOTTOM_START,
        (TooltipSide::Bottom, End) => RectAlign::BOTTOM_END,
        (TooltipSide::Left | TooltipSide::InlineStart, Center) => RectAlign::LEFT,
        (TooltipSide::Left | TooltipSide::InlineStart, Start) => RectAlign::LEFT_START,
        (TooltipSide::Left | TooltipSide::InlineStart, End) => RectAlign::LEFT_END,
        (TooltipSide::Right | TooltipSide::InlineEnd, Center) => RectAlign::RIGHT,
        (TooltipSide::Right | TooltipSide::InlineEnd, Start) => RectAlign::RIGHT_START,
        (TooltipSide::Right | TooltipSide::InlineEnd, End) => RectAlign::RIGHT_END,
    }
}

/// Where a tooltip placed at `align` may go when it does not fit, in order, as Base UI's: along its
/// own side first (shifted to its start or end), then on the other side.
fn fallbacks(align: RectAlign) -> Vec<RectAlign> {
    const SIDES: [[RectAlign; 3]; 4] = [
        [RectAlign::TOP, RectAlign::TOP_START, RectAlign::TOP_END],
        [RectAlign::BOTTOM, RectAlign::BOTTOM_START, RectAlign::BOTTOM_END],
        [RectAlign::LEFT, RectAlign::LEFT_START, RectAlign::LEFT_END],
        [RectAlign::RIGHT, RectAlign::RIGHT_START, RectAlign::RIGHT_END],
    ];
    let Some(side) = SIDES.iter().position(|s| s.contains(&align)) else {
        return align.symmetries().to_vec();
    };
    let other = side ^ 1;
    let at = SIDES[side].iter().position(|a| *a == align).unwrap_or(0);
    let mut out: Vec<RectAlign> = SIDES[side].iter().copied().filter(|a| *a != align).collect();
    out.push(SIDES[other][at]);
    out.extend(SIDES[other].iter().copied().filter(|a| *a != SIDES[other][at]));
    out
}

/// `align`, or the other side's where the box (last seen `size`) has no room on its own side of
/// `trigger` within `screen` and has it on the other, so a box wider than the window still keeps
/// to the side with room rather than leaving the window.
fn roomy(align: RectAlign, trigger: Rect, screen: Rect, size: egui::Vec2) -> RectAlign {
    let room = |a: RectAlign| {
        if [RectAlign::TOP, RectAlign::TOP_START, RectAlign::TOP_END].contains(&a) {
            trigger.top() - 6.0 - screen.top() >= size.y
        } else if [RectAlign::BOTTOM, RectAlign::BOTTOM_START, RectAlign::BOTTOM_END].contains(&a) {
            screen.bottom() - trigger.bottom() - 6.0 >= size.y
        } else if [RectAlign::LEFT, RectAlign::LEFT_START, RectAlign::LEFT_END].contains(&a) {
            trigger.left() - 6.0 - screen.left() >= size.x
        } else {
            screen.right() - trigger.right() - 6.0 >= size.x
        }
    };
    let other = fallbacks(align)[2];
    if !room(align) && room(other) { other } else { align }
}

/// The library's tooltip with its options, after sokkel-ui's `Tooltip` and `TooltipContent`: a
/// line on the foreground ground in the background's ink, `side` of its trigger (above by
/// default) and `align`ed along it, 6 away with its arrow toward it, moving to the other side
/// where there is no room; `keys` in a key cap after the words. It shows once the pointer has
/// rested on the trigger for 500 ms (at once after a neighbor in a [`tooltip_group`] showed), or
/// at once while the trigger has keyboard focus, and Escape hides it until both leave.
#[must_use = "show it with `.show(response)`"]
pub struct Tooltip {
    text: String,
    side: TooltipSide,
    align: TooltipAlign,
    keys: Option<String>,
    always: bool,
}

impl Tooltip {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            side: TooltipSide::Top,
            align: TooltipAlign::Center,
            keys: None,
            always: false,
        }
    }

    pub fn side(mut self, side: TooltipSide) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: TooltipAlign) -> Self {
        self.align = align;
        self
    }

    /// The key that does the same, in a key cap after the words (`Kbd`).
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = Some(keys.into());
        self
    }

    /// Shown whatever the pointer does, for a story or a guided tour.
    pub fn shown(mut self, shown: bool) -> Self {
        self.always = shown;
        self
    }

    pub fn show(self, response: Response) -> Response {
        let align = placement(self.side, self.align);
        match self.keys {
            Some(keys) => keyed(&response, self.always, &self.text, &keys, align),
            None => show_tooltip_at(&response, self.text, self.always, align),
        }
        response
    }
}

/// The tooltips drawn in `add` share one delay, as the web's `TooltipProvider`: once one has
/// shown, a neighbor's shows at once if the pointer reaches it within 400 ms, rather than waiting
/// its 500 ms.
pub fn tooltip_group<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let flag = Id::unique("sokkel-tooltip-group");
    let outer = ui.data(|d| d.get_temp::<bool>(flag)).unwrap_or(false);
    ui.data_mut(|d| d.insert_temp(flag, true));
    let r = add(ui);
    ui.data_mut(|d| d.insert_temp(flag, outer));
    r
}

/// Say `text` in a tooltip above `response` once the pointer has rested on it, or while it has
/// keyboard focus: the foreground ground with the background's ink, as sokkel-ui's tooltip.
pub fn tooltip(response: Response, text: impl Into<String>) -> Response {
    show_tooltip(response, text.into(), false)
}

/// The tooltip shown whatever the pointer does, for a story or a guided tour.
pub fn tooltip_shown(response: Response, text: impl Into<String>) -> Response {
    show_tooltip(response, text.into(), true)
}

/// Say `text` in a tooltip as [`tooltip`] does, opening to the `align` side of the part, as a
/// map's button in a corner opens it away from the corner.
pub fn tooltip_aside(response: Response, text: impl Into<String>, align: RectAlign) -> Response {
    let t = tokens(&response.ctx);
    let text = text.into();
    tooltip_with(&response, false, align, |ui| {
        ui.set_max_width(320.0);
        ui.label(TextRole::Help.rich(&t, &text).color(t.color("background")));
    });
    response
}

/// Say `text` in a tooltip with `keys`, the key that does the same, in a key cap after it (`Move`
/// `W`), opening to the `align` side of the part, as the web's tooltip with a `Kbd` in it: the cap
/// 20 tall and at least as wide, 4 in at its sides, `text.xs` medium in `background` on
/// `background/20` (`/10` in dark), and the tooltip 6 in on its right rather than 12.
pub fn tooltip_keys(response: Response, text: impl Into<String>, keys: &str, align: RectAlign) -> Response {
    keyed(&response, false, &text.into(), keys, align);
    response
}

fn keyed(response: &Response, always: bool, text: &str, keys: &str, align: RectAlign) {
    let t = tokens(&response.ctx);
    let text = text.to_owned();
    let keys = keys.to_owned();
    tooltip_framed(
        response,
        always,
        align,
        Margin {
            left: 12,
            right: 6,
            top: 6,
            bottom: 6,
        },
        |ui| {
            ui.set_max_width(320.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(TextRole::Help.rich(&t, &text).color(t.color("background")));
                let ink = t.color("background");
                let galley = super::keys_galley(ui, &t, TextRole::Badge, &keys, 0.0);
                let size = vec2((galley.size().x + 8.0).max(20.0), 20.0);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let ground = t.color_at("background", if t.dark { 0.10 } else { 0.20 });
                ui.painter().rect_filled(rect, t.radius("sm"), ground);
                let at = rect.center() - galley.size() / 2.0;
                ui.painter().galley(at, galley, ink);
            });
        },
    );
}

fn show_tooltip(response: Response, text: String, always: bool) -> Response {
    show_tooltip_at(&response, text, always, RectAlign::TOP);
    response
}

fn show_tooltip_at(response: &Response, text: String, always: bool, align: RectAlign) {
    let t = tokens(&response.ctx);
    tooltip_with(response, always, align, |ui| {
        ui.set_max_width(320.0);
        ui.label(TextRole::Help.rich(&t, &text).color(t.color("background")));
    });
}

/// A tooltip whose content the part draws (on the tooltip's `foreground` ground, its words in
/// `background`), shown as [`tooltip`] shows one: after the delay under the pointer, on focus, on
/// a tap, `align`ed to the trigger. True while it shows.
pub(crate) fn tooltip_with(
    response: &Response,
    always: bool,
    align: RectAlign,
    add: impl FnOnce(&mut egui::Ui),
) -> bool {
    tooltip_framed(response, always, align, Margin::symmetric(12, 6), add)
}

fn tooltip_framed(
    response: &Response,
    always: bool,
    align: RectAlign,
    margin: Margin,
    add: impl FnOnce(&mut egui::Ui),
) -> bool {
    let ctx = response.ctx.clone();
    let t = tokens(&ctx);
    let id = response.id.with("tooltip");
    let rest = ctx.data(|d| d.get_temp::<f64>(id));
    let now = ctx.input(|i| i.time);
    let held = tap_held(&ctx, response, id, now, &t);
    // in a group, a neighbor shown a moment ago lets this one show at once
    let group = Id::unique("sokkel-tooltip-group");
    let grouped = ctx.data(|d| d.get_temp::<bool>(group)).unwrap_or(false);
    let last = ctx.data(|d| d.get_temp::<f64>(group.with("shown")));
    let warm = grouped && last.is_some_and(|at| now - at <= GROUP_TIMEOUT);
    let show = if held {
        true
    } else if response.hovered() {
        let since = rest.unwrap_or(if warm { now - TOOLTIP_DELAY } else { now });
        ctx.data_mut(|d| d.insert_temp(id, since));
        if now - since < TOOLTIP_DELAY {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(TOOLTIP_DELAY));
        }
        now - since >= TOOLTIP_DELAY
    } else {
        ctx.data_mut(|d| d.remove::<f64>(id));
        response.has_focus()
    };
    // Escape hides it, the focus staying on the trigger, until the pointer and the focus leave
    let escaped_id = id.with("escaped");
    let mut escaped = ctx.data(|d| d.get_temp::<bool>(escaped_id)).unwrap_or(false);
    if !response.hovered() && !response.has_focus() && !held {
        escaped = false;
    } else if show && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        escaped = true;
    }
    ctx.data_mut(|d| d.insert_temp(escaped_id, escaped));
    let show = (show && !escaped) || always;
    if show && grouped {
        ctx.data_mut(|d| d.insert_temp(group.with("shown"), now));
    }
    let frame = Frame::new()
        .fill(super::ground(&t, "tooltip.base.rest.box", "foreground"))
        .corner_radius(t.radius("md"))
        .inner_margin(margin);
    let size_id = id.with("size");
    let size = ctx
        .data(|d| d.get_temp::<egui::Vec2>(size_id))
        .unwrap_or(vec2(0.0, 28.0));
    let align = roomy(align, response.rect, ctx.content_rect(), size);
    let fallbacks = fallbacks(align);
    let shown = Popup::from_response(response)
        .kind(PopupKind::Tooltip)
        .open(show)
        .frame(frame)
        .gap(6.0)
        .align(align)
        .align_alternatives(&fallbacks)
        .show(add);
    let showing = shown.is_some();
    // the arrow, 10 wide, from the tooltip's side that faces the trigger toward it
    if let Some(shown) = shown {
        let tip = shown.response.rect;
        ctx.data_mut(|d| d.insert_temp(size_id, tip.size()));
        let painter = ctx.layer_painter(shown.response.layer_id);
        // beside the trigger, the arrow from the side that faces it
        let beside = tip.right() <= response.rect.left() || tip.left() >= response.rect.right();
        let arrow = if beside {
            let y = response.rect.center().y.clamp(tip.top() + 10.0, tip.bottom() - 10.0);
            let (edge, toward) = if tip.center().x > response.rect.center().x {
                (tip.left(), -1.0)
            } else {
                (tip.right(), 1.0)
            };
            vec![
                pos2(edge - toward, y - 5.0),
                pos2(edge - toward, y + 5.0),
                pos2(edge + toward * 5.0, y),
            ]
        } else {
            let x = response.rect.center().x.clamp(tip.left() + 10.0, tip.right() - 10.0);
            let (edge, toward) = if tip.center().y > response.rect.center().y {
                (tip.top(), -1.0)
            } else {
                (tip.bottom(), 1.0)
            };
            vec![
                pos2(x - 5.0, edge - toward),
                pos2(x + 5.0, edge - toward),
                pos2(x, edge + toward * 5.0),
            ]
        };
        painter.add(egui::Shape::convex_polygon(arrow, t.color("foreground"), Stroke::NONE));
    }
    showing
}

/// A tap by touch or pen on the trigger, as 0.28.1's `tap`: a press that ends on the trigger
/// shows the tooltip and holds it for `tip-hold`, or until the next press anywhere or a second tap
/// on the trigger. A mouse press, hover and focus are left as they were. It reads the pointer's
/// place, not the trigger's sense, so a shut button's reason shows on a tap too.
fn tap_held(ctx: &Context, response: &Response, id: Id, now: f64, t: &crate::Tokens) -> bool {
    #[derive(Clone, Copy, Default)]
    struct Tap {
        /// A touch press began on the trigger.
        pressed: bool,
        /// Held until this time.
        until: Option<f64>,
        /// The press that began ends the hold, and its release does not open it again.
        closing: bool,
    }
    let key = id.with("tap");
    let mut tap: Tap = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
    let (pressed, released, touch, at) = ctx.input(|i| {
        (
            i.pointer.any_pressed(),
            i.pointer.any_released(),
            i.any_touches(),
            i.pointer.interact_pos(),
        )
    });
    let on_trigger = at.is_some_and(|p| response.rect.contains(p));
    if pressed {
        if tap.until.is_some() {
            // the next press anywhere ends the hold; on the trigger, its release does not reopen it
            tap.until = None;
            tap.closing = on_trigger;
        } else if touch && on_trigger {
            tap.pressed = true;
        }
    }
    if released {
        if tap.pressed && on_trigger && !tap.closing {
            let hold = f64::from(t.duration("tip-hold").unwrap_or(4000.0)) / 1000.0;
            tap.until = Some(now + hold);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(hold));
        }
        tap.pressed = false;
        tap.closing = false;
    }
    if tap.until.is_some_and(|until| now >= until) {
        tap.until = None;
    }
    ctx.data_mut(|d| d.insert_temp(key, tap));
    tap.until.is_some()
}

/// One choice from a list in a popup under a trigger that looks like an input: `field` ground,
/// `input` edge, the chosen option's label and a chevron.
#[must_use = "add it with `ui.add(...)`"]
pub struct Select<'a> {
    chosen: &'a mut usize,
    options: Vec<String>,
    label: String,
    width: f32,
    default_open: bool,
    swatches: Option<Vec<Option<Swatch>>>,
    dots: Option<Vec<egui::Color32>>,
    dot_rows: Option<Vec<Vec<egui::Color32>>>,
    small: bool,
    bare: bool,
    quiet: bool,
    codes: Option<Vec<String>>,
    placeholder: Option<String>,
    icon: Option<Icon>,
    fit: bool,
    end: bool,
    groups: Vec<(usize, String)>,
    listed: Option<Vec<(String, String)>>,
}

impl<'a> Select<'a> {
    /// `label` names the select for assistive technology.
    pub fn new(
        chosen: &'a mut usize,
        options: impl IntoIterator<Item = impl Into<String>>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            chosen,
            options: options.into_iter().map(Into::into).collect(),
            label: label.into(),
            width: 220.0,
            default_open: false,
            swatches: None,
            dots: None,
            dot_rows: None,
            small: false,
            bare: false,
            quiet: false,
            codes: None,
            placeholder: None,
            icon: None,
            fit: false,
            end: false,
            groups: Vec::new(),
            listed: None,
        }
    }

    /// A Lucide icon of 16 before the chosen value, 6 from it, as a trigger's own
    /// `<SlidersHorizontal />` beside its `SelectValue`.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// As wide as the chosen value, as the web's trigger is (`w-fit`), rather than the width given;
    /// its list then at least 144 wide (`min-w-36`).
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// The list lined up with the trigger's end, as `align="end"`, for a select at a bar's end.
    pub fn end(mut self, end: bool) -> Self {
        self.end = end;
        self
    }

    /// The options in groups, each named over its first option, as the web's `SelectGroup` with its
    /// `SelectLabel`: `(first, name)` pairs, `first` the index of the group's first option. A name
    /// stands in a 24 row (4 over and under) in the help's role and the muted ink, in line with the
    /// options' words.
    pub fn groups(mut self, groups: impl IntoIterator<Item = (usize, impl Into<String>)>) -> Self {
        self.groups = groups.into_iter().map(|(first, name)| (first, name.into())).collect();
        self
    }

    /// How each option is listed in the popup, where it differs from its label in the trigger: a
    /// name in the code face and a muted detail after it, 8 apart, as an item's two spans in the
    /// web's `SelectItem` (a model's name and its rounding).
    pub fn listed(mut self, listed: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        self.listed = Some(
            listed
                .into_iter()
                .map(|(name, detail)| (name.into(), detail.into()))
                .collect(),
        );
        self
    }

    /// A code after each option's label, small in the code face and quiet, as a period's id
    /// after its name.
    pub fn codes(mut self, codes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.codes = Some(codes.into_iter().map(Into::into).collect());
        self
    }

    /// Muted words in the trigger while no option is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The small size, as the web's `size="sm"`: `control-sm` tall and otherwise as the default,
    /// its words in the body's role (a bare select in a chip's frame keeps the help's).
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// The quiet trigger, as the web's `variant="quiet"`: a ghost button that shows the chosen
    /// value, for a value picked in a bar or beside a heading: no ground or edge, `hover` under
    /// the pointer and while open, its words in the action's role, 8 in at its start and 6 at its
    /// end.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// No ground or edge of its own, for a select set into another part's frame, such as a
    /// variable's chip.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// A sample before each option's label, as a theme's colors; `None` draws an empty dashed box.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = Option<Swatch>>) -> Self {
        self.swatches = Some(swatches.into_iter().collect());
        self
    }

    /// Open the list the first time the select is shown, as a story shows it.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl Select<'_> {
    /// How far the label moves for the swatch before it: 28 and a gap of 8.
    /// A dot of 10 before each option's label in its color, as sokkel-ui's `Dot` in a select's items.
    pub fn dots(mut self, dots: impl IntoIterator<Item = egui::Color32>) -> Self {
        self.dots = Some(dots.into_iter().collect());
        self
    }

    /// A row of dots of 10, 6 apart, before each option's label, as a palette's colors drawn as a
    /// `Row` of sokkel-ui's `Dot`s in a select's items.
    pub fn dot_rows(mut self, rows: impl IntoIterator<Item = Vec<egui::Color32>>) -> Self {
        self.dot_rows = Some(rows.into_iter().collect());
        self
    }

    /// Paints a row of dots from `left` on the line through `y`.
    fn paint_dot_row(painter: &egui::Painter, left: f32, y: f32, dots: &[egui::Color32]) {
        for (at, dot) in dots.iter().enumerate() {
            painter.circle_filled(pos2(left + 5.0 + at as f32 * 16.0, y), 5.0, *dot);
        }
    }

    fn lead(&self) -> f32 {
        if let Some(rows) = &self.dot_rows {
            let most = rows.iter().map(Vec::len).max().unwrap_or(0) as f32;
            most * 16.0 - 6.0 + 8.0
        } else if self.swatches.is_some() {
            36.0
        } else if self.dots.is_some() {
            18.0
        } else {
            0.0
        }
    }
}

/// A theme's sample, 28 by 16 from `left_center`: its background with its text, accent and third
/// chart color as dots, or a dashed empty box for no theme.
pub(crate) fn paint_swatch(
    painter: &egui::Painter,
    t: &crate::Tokens,
    left_center: egui::Pos2,
    swatch: Option<Swatch>,
) {
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - 8.0), vec2(28.0, 16.0));
    let control = t.radius("control");
    let radius = CornerRadius::same(control.nw / 2);
    match swatch {
        Some(swatch) => {
            painter.rect(
                rect,
                radius,
                swatch.ground,
                Stroke::new(1.0, swatch.edge),
                StrokeKind::Inside,
            );
            for (index, dot) in swatch.dots.into_iter().enumerate() {
                painter.circle_filled(
                    pos2(rect.center().x + (index as f32 - 1.0) * 8.0, rect.center().y),
                    3.0,
                    dot,
                );
            }
        }
        None => {
            let shape = egui::Shape::dashed_line(
                &[
                    rect.left_top(),
                    rect.right_top(),
                    rect.right_bottom(),
                    rect.left_bottom(),
                    rect.left_top(),
                ],
                Stroke::new(1.0, t.color("border-strong")),
                3.0,
                2.0,
            );
            painter.extend(shape);
        }
    }
}

impl Widget for Select<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let height = super::finger_tall(
            ui.ctx(),
            &t,
            t.density(if self.small { "control-sm" } else { "control" }),
        );
        let role = if self.quiet {
            TextRole::Action
        } else if self.small && self.bare {
            TextRole::Help
        } else {
            TextRole::Body
        };
        let (pad, end, chevron) = if self.quiet {
            (8.0, 6.0, 16.0)
        } else if self.small && self.bare {
            (8.0, 6.0, 14.0)
        } else {
            (10.0, 8.0, 16.0)
        };
        // the icon before the value and its gap (`gap-1.5`)
        let icon_room = if self.icon.is_some() { 16.0 + 6.0 } else { 0.0 };
        let lead = self.lead() + icon_room;
        // across the row it is given where that row asks it to fill (a setting's control under its words)
        let width = if ui.layout().main_justify {
            ui.available_width()
        } else if self.fit {
            let shown = self
                .options
                .get(*self.chosen)
                .cloned()
                .or_else(|| self.placeholder.clone())
                .unwrap_or_default();
            let words = WidgetText::from(role.rich(&t, shown))
                .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, role.font(&t))
                .size()
                .x;
            pad + lead + words + 6.0 + chevron + end
        } else {
            self.width
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &self.label));
        response = response.accessible_name(&self.label);
        let popup_id = response.id.with("list");
        let opened_once = response.id.with("opened-once");
        if self.default_open && !ui.ctx().data(|d| d.get_temp::<bool>(opened_once).unwrap_or(false)) {
            ui.ctx().data_mut(|d| d.insert_temp(opened_once, true));
            Popup::open_id(ui.ctx(), popup_id);
        }
        let open = Popup::is_id_open(ui.ctx(), popup_id);
        let radius = if self.small {
            CornerRadius::from(t.radius("control").nw.min(10))
        } else {
            t.radius("control")
        };
        let painter = ui.painter();
        let edge = if open || response.has_focus() {
            t.color("ring")
        } else {
            t.color("input")
        };
        let ground = if response.hovered() && !open {
            t.color("hover")
        } else {
            t.color("field")
        };
        if self.quiet {
            if response.hovered() || open {
                painter.rect_filled(rect, radius, t.color("hover"));
            }
        } else if self.bare {
            if ground != t.color("field") {
                painter.rect_filled(rect, CornerRadius::ZERO, ground);
            }
        } else {
            painter.rect(
                rect,
                radius,
                t.color("field"),
                Stroke::new(1.0, edge),
                StrokeKind::Inside,
            );
            if ground != t.color("field") {
                painter.rect_filled(rect.shrink(1.0), radius, ground);
            }
        }
        let current = self.options.get(*self.chosen).cloned();
        let unset = current.is_none();
        let current = current.unwrap_or_else(|| self.placeholder.clone().unwrap_or_default());
        if let Some(icon) = self.icon {
            icons::paint(
                painter,
                pos2(rect.left() + pad + 8.0, rect.center().y),
                icon,
                16.0,
                t.color("foreground"),
            );
        }
        if let Some(dot) = self.dots.as_ref().and_then(|d| d.get(*self.chosen)) {
            painter.circle_filled(pos2(rect.left() + 10.0 + 5.0, rect.center().y), 5.0, *dot);
        }
        if let Some(row) = self.dot_rows.as_ref().and_then(|d| d.get(*self.chosen)) {
            Self::paint_dot_row(painter, rect.left() + 10.0, rect.center().y, row);
        }
        if let Some(swatches) = &self.swatches {
            paint_swatch(
                painter,
                &t,
                pos2(rect.left() + 10.0, rect.center().y),
                swatches.get(*self.chosen).copied().flatten(),
            );
        }
        let galley = WidgetText::from(role.rich(&t, current)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            rect.width() - pad - lead - 6.0 - chevron - end,
            role.font(&t),
        );
        let label_width = galley.size().x;
        painter.galley(
            pos2(rect.left() + pad + lead, rect.center().y - galley.size().y / 2.0),
            galley,
            if unset {
                t.color("muted-foreground")
            } else {
                t.color("foreground")
            },
        );
        let code_of = |index: usize| self.codes.as_ref().and_then(|c| c.get(index)).cloned();
        let mono = crate::mono_font(
            ui.ctx(),
            crate::mono_small_size(&t, TextRole::Help.font(&t).size),
            400.0,
        );
        if let Some(code) = code_of(*self.chosen) {
            painter.text(
                pos2(rect.left() + pad + lead + label_width + 8.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                code,
                mono.clone(),
                t.color("muted-foreground"),
            );
        }
        icons::paint(
            painter,
            pos2(rect.right() - end - chevron / 2.0, rect.center().y),
            Icon::ChevronDown,
            chevron,
            t.color("muted-foreground"),
        );
        if !self.bare && !self.quiet {
            focus_ring(painter, &t, rect, radius, &response);
        }

        // the rows hold no icon: only the dots or swatches lead them
        let lead = self.lead();
        let frame = super::popup_frame(&t).inner_margin(Margin::same(4));
        let mut picked = None;
        Popup::menu(&response)
            .id(popup_id)
            .frame(frame)
            .gap(4.0)
            .width(if self.fit {
                rect.width().max(144.0)
            } else {
                rect.width()
            })
            .align(if self.end {
                egui::RectAlign::BOTTOM_END
            } else {
                egui::RectAlign::BOTTOM_START
            })
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let row_height = super::choice_row_height(ui.ctx(), &t);
                for (index, option) in self.options.iter().enumerate() {
                    if let Some((_, name)) = self.groups.iter().find(|(first, _)| *first == index) {
                        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                        let galley = WidgetText::from(TextRole::Help.rich(&t, name)).into_galley(
                            ui,
                            Some(TextWrapMode::Truncate),
                            head.width() - 16.0,
                            TextRole::Help.font(&t),
                        );
                        ui.painter().galley(
                            pos2(head.left() + 8.0 + lead, head.center().y - galley.size().y / 2.0),
                            galley,
                            t.color("muted-foreground"),
                        );
                    }
                    let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), row_height), Sense::click());
                    let chosen = index == *self.chosen;
                    hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, option));
                    // lit in the accent, as every list of choices is
                    let lit = hit.hovered() || hit.has_focus();
                    let ink = if lit {
                        super::ink(&t, "select.base.highlighted.row", "accent-foreground")
                    } else {
                        t.color("popover-foreground")
                    };
                    if lit {
                        ui.painter().rect_filled(
                            row,
                            t.radius("md"),
                            super::ground(&t, "select.base.highlighted.row", "accent"),
                        );
                    }
                    if let Some(dot) = self.dots.as_ref().and_then(|d| d.get(index)) {
                        ui.painter()
                            .circle_filled(pos2(row.left() + 8.0 + 5.0, row.center().y), 5.0, *dot);
                    }
                    if let Some(dots) = self.dot_rows.as_ref().and_then(|d| d.get(index)) {
                        Self::paint_dot_row(ui.painter(), row.left() + 8.0, row.center().y, dots);
                    }
                    if let Some(swatches) = &self.swatches {
                        paint_swatch(
                            ui.painter(),
                            &t,
                            pos2(row.left() + 8.0, row.center().y),
                            swatches.get(index).copied().flatten(),
                        );
                    }
                    let listed = self.listed.as_ref().and_then(|l| l.get(index));
                    let galley = match listed {
                        // the name in the code face, then the detail muted, 8 after it
                        Some((name, detail)) => {
                            let font = role.font(&t);
                            let code = crate::mono_font(ui.ctx(), crate::mono_size(&t, font.size), 400.0);
                            let mut job = egui::text::LayoutJob::default();
                            // the two spans centered on each other, as the web's flex row of them
                            let center = |font, color| egui::TextFormat {
                                valign: Align::Center,
                                ..egui::TextFormat::simple(font, color)
                            };
                            job.append(name, 0.0, center(code, ink));
                            if !detail.is_empty() {
                                // a lit row's words all take its ink, as the web's `focus:**:text-accent-foreground`
                                let quiet = if lit { ink } else { t.color("muted-foreground") };
                                job.append(detail, 8.0, center(font, quiet));
                            }
                            job.wrap = egui::text::TextWrapping::truncate_at_width(row.width() - 40.0 - lead);
                            ui.fonts_mut(|f| f.layout_job(job))
                        }
                        None => WidgetText::from(role.rich(&t, option)).into_galley(
                            ui,
                            Some(TextWrapMode::Truncate),
                            row.width() - 40.0 - lead,
                            role.font(&t),
                        ),
                    };
                    let option_width = galley.size().x;
                    ui.painter().galley(
                        pos2(row.left() + 8.0 + lead, row.center().y - galley.size().y / 2.0),
                        galley,
                        ink,
                    );
                    if let Some(code) = code_of(index) {
                        ui.painter().text(
                            pos2(row.left() + 8.0 + lead + option_width + 8.0, row.center().y),
                            egui::Align2::LEFT_CENTER,
                            code,
                            mono.clone(),
                            t.color("muted-foreground"),
                        );
                    }
                    if chosen {
                        icons::paint(
                            ui.painter(),
                            pos2(row.right() - 14.0, row.center().y),
                            Icon::Check,
                            16.0,
                            ink,
                        );
                    }
                    if hit.clicked() {
                        picked = Some(index);
                        ui.close();
                    }
                }
            });
        if let Some(index) = picked
            && index != *self.chosen
        {
            *self.chosen = index;
            response.mark_changed();
        }
        response
    }
}

/// Something drawn into a dialog's room: its header bar, its count.
type DialogPart<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A dialog over the page: the shade over everything else, a box in the popover ground with its
/// title and description, its body, and a footer band holding its actions at the end.
///
/// Opening focuses the first control in the body (the footer's first verb where the body has none),
/// Tab stays inside it, and once it asks to close the focus goes back to what had it when it opened.
pub struct Dialog<'a> {
    id: Id,
    title: String,
    description: Option<String>,
    width: f32,
    /// A full-screen sheet on a phone; a confirm dialog stays a box sized to its words.
    pub(crate) sheet: bool,
    /// Held between the body and the footer: a problem line saying why the dialog's work failed.
    status: Option<String>,
    close: Option<String>,
    header: Option<DialogPart<'a>>,
    note: Option<String>,
    count: Option<DialogPart<'a>>,
    dismissible: bool,
    outside_press: bool,
    /// The app's footer focuses its own verb on opening, in place of the first control.
    pub(crate) focus_verb: bool,
}

/// The dialog's focus when it opened, and the frame it was last drawn in.
#[derive(Clone, Copy, Debug)]
struct DialogOpened {
    frame: u64,
    opener: Option<Id>,
    /// Its first control has taken the focus, the frame after it opened, once its layer holds it.
    settled: bool,
}

/// Whether the dialog `id` gives the focus to its first control this frame: the frame after it
/// opened, once the page under it is out of reach.
fn dialog_settling(ctx: &Context, id: Id) -> bool {
    let frame_nr = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<DialogOpened>(id.with("opened")))
        .is_some_and(|was| !was.settled && was.frame + 1 == frame_nr)
}

impl<'a> Dialog<'a> {
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            title: title.into(),
            description: None,
            width: 512.0,
            sheet: true,
            status: None,
            close: None,
            header: None,
            note: None,
            count: None,
            dismissible: true,
            outside_press: true,
            focus_verb: false,
        }
    }

    /// The corner close, named `label` ("Close"): a ghost square at `sm`, 8 from the top and the
    /// end, the header keeping 32 clear of it, for a dialog with nothing to confirm. A press asks to
    /// close. Not drawn while the dialog is held ([`Dialog::dismissible`] false).
    pub fn corner_close(mut self, label: impl Into<String>) -> Self {
        self.close = Some(label.into());
        self
    }

    /// What stands under the title, outside the scroll, as the web's `header`: a step indicator,
    /// a tab bar.
    pub fn header(mut self, header: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.header = Some(Box::new(header));
        self
    }

    /// A note at the footer's start, small and muted, as the web's `footer`.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The form's issue count (an [`IssueCount`](crate::IssueCount)), just before the verbs it
    /// stops, as the web's `count`.
    pub fn count(mut self, count: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.count = Some(Box::new(count));
        self
    }

    /// Whether Escape, the backdrop and the corner close may close it (the default). Held, it
    /// never asks to close and draws no corner close.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether a press on the backdrop asks to close it (the default); Escape still does.
    pub fn close_on_outside_press(mut self, close: bool) -> Self {
        self.outside_press = close;
        self
    }

    /// Why the dialog's work failed, in its status slot between the body and the footer: a
    /// problem line in the critical ink, as sokkel-ui's `DialogShell` `status` with a `ProblemLine`.
    pub fn status(mut self, status: Option<impl Into<String>>) -> Self {
        self.status = status.map(Into::into);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The box's width, 512 by default (sokkel-ui's `md`): 384 `sm`, 672 `lg`, 896 `xl`. It is at
    /// most the window less 32.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Show the dialog; `body` draws its content and `footer` its actions, laid out from the end.
    /// True when it asks to close: Escape, a press on the shade, or the corner close.
    pub fn show(self, ctx: &Context, body: impl FnOnce(&mut Ui), footer: impl FnOnce(&mut Ui)) -> bool {
        self.draw(ctx, Some(body), footer)
    }

    /// The dialog with no body: its title and description, 16 over the footer.
    pub(crate) fn draw(self, ctx: &Context, body: Option<impl FnOnce(&mut Ui)>, footer: impl FnOnce(&mut Ui)) -> bool {
        let t = tokens(ctx);
        // opening: what had the focus, to give it back on close; the first control takes it
        let frame_nr = ctx.cumulative_frame_nr();
        let opened_id = self.id.with("opened");
        let was: Option<DialogOpened> = ctx.data(|d| d.get_temp(opened_id));
        let opening = was.is_none_or(|was| was.frame + 1 < frame_nr);
        let settling = dialog_settling(ctx, self.id);
        let opener = if opening {
            ctx.memory(|m| m.focused())
        } else {
            was.and_then(|was| was.opener)
        };
        ctx.data_mut(|d| {
            d.insert_temp(
                opened_id,
                DialogOpened {
                    frame: frame_nr,
                    opener,
                    settled: !opening && (settling || was.is_some_and(|was| was.settled)),
                },
            );
        });
        if settling && !self.focus_verb {
            // the first control in the body, or the footer's first verb, takes the focus
            ctx.memory_mut(|m| {
                if let Some(focused) = m.focused() {
                    m.surrender_focus(focused);
                }
                m.move_focus(egui::FocusDirection::Next);
            });
        }
        // the footer is drawn while it holds something: verbs, a note or a count
        let footed_id = self.id.with("footed");
        let footed = self.note.is_some() || self.count.is_some() || ctx.data(|d| d.get_temp(footed_id)).unwrap_or(true);
        let closing = std::cell::Cell::new(false);
        let mut header = self.header;
        let mut count = self.count;
        // below 768 a sheet over the whole window, with no corners, edge or shadow
        let sheet = self.sheet && super::is_phone(ctx);
        let frame = if sheet {
            Frame::new().fill(super::ground(&t, "dialog.base.rest.box", "popover"))
        } else {
            super::dialog_frame(&t)
        };
        let response = egui::Modal::new(self.id)
            .backdrop_color(
                t.paint("dialog.base.rest.backdrop")
                    .and_then(|p| p.ground)
                    .unwrap_or_else(|| t.color_at("shade", 0.1)),
            )
            .frame(frame)
            .show(ctx, |ui| {
                let window = ctx.content_rect();
                let width = if sheet {
                    window.width()
                } else {
                    self.width.min(window.width() - 32.0)
                };
                // a sheet's body scrolls in all the window leaves; a box's in the window less 64
                let room_down = if sheet { 0.0 } else { 64.0 };
                // the footer: 16 over and under a control (a finger tall on a phone), and its rule
                let band_height = 1.0 + 16.0 + super::finger_tall(ctx, &t, t.density("control")) + 16.0;
                let band_height = if footed { band_height } else { 0.0 };
                let top = ui.cursor().top();
                let box_top = ui.max_rect().top();
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 0.0;
                let close = self.close.as_ref().filter(|_| self.dismissible);
                Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(width - 32.0);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    // the header keeps 32 at its end while the corner close stands there
                    let words = (width - 32.0 - if close.is_some() { 32.0 } else { 0.0 }).max(1.0);
                    ui.scope(|ui| {
                        ui.set_max_width(words);
                        ui.label(
                            TextRole::DetailTitle
                                .rich(&t, &self.title)
                                .color(t.color("popover-foreground")),
                        );
                        if let Some(description) = &self.description {
                            ui.label(TextRole::Body.rich(&t, description).color(t.color("muted-foreground")));
                        }
                    });
                    // the header bar under the title, outside the scroll, 16 down
                    if let Some(header) = header.take() {
                        ui.add_space(8.0);
                        ui.scope(|ui| {
                            ui.spacing_mut().item_spacing.y = 8.0;
                            header(ui);
                        });
                    }
                    if let Some(body) = body {
                        ui.add_space(8.0);
                        // the box at most the window less 64 tall: the body scrolls in what is left
                        let room = window.height() - room_down - (ui.cursor().top() - top) - 16.0 - band_height;
                        egui::ScrollArea::vertical()
                            .id_salt(self.id.with("body"))
                            .max_height(room.max(t.density("control")))
                            .auto_shrink([false, true])
                            .show(ui, body);
                    }
                    if let Some(status) = &self.status {
                        ui.add_space(8.0);
                        problem_line(ui, &t, status);
                    }
                });
                // the corner close, 8 from the top and the end, drawn after the body so opening
                // focuses the body's first control before it
                if let Some(label) = close {
                    let side = super::finger_tall(ctx, &t, t.density("control-sm"));
                    let at = Rect::from_min_size(
                        pos2(ui.max_rect().right() - 8.0 - side, box_top + 8.0),
                        vec2(side, side),
                    );
                    let mut corner = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(at)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    if corner.add(super::IconButton::new(Icon::X, label)).clicked() {
                        closing.set(true);
                    }
                }
                // a sheet's footer stands at the window's foot
                if sheet {
                    let used = ui.cursor().top() - top;
                    ui.add_space((window.height() - used - band_height).max(0.0));
                }
                if !footed {
                    // nothing in the footer last time: draw it out of sight to see whether it is still empty
                    let mut hidden = ui.new_child(egui::UiBuilder::new().id_salt("dialog-footer-probe").invisible());
                    footer(&mut hidden);
                    if hidden.min_rect().width() > 0.0 {
                        ctx.data_mut(|d| d.insert_temp(footed_id, true));
                        ctx.request_discard("a dialog's footer came to hold something");
                    }
                    return;
                }
                // the footer band: muted at half, a rule above, the surface's lower corners
                let (band, _) = ui.allocate_exact_size(vec2(width, band_height), Sense::hover());
                let radius = if sheet { CornerRadius::ZERO } else { t.radius("surface") };
                ui.painter().rect_filled(
                    band,
                    CornerRadius { nw: 0, ne: 0, ..radius },
                    t.paint("dialog.base.rest.footer")
                        .and_then(|p| p.ground)
                        .unwrap_or_else(|| t.color_at("muted", 0.5)),
                );
                ui.painter()
                    .hline(band.x_range(), band.top() + 0.5, Stroke::new(1.0, t.color("border")));
                let inner = Rect::from_min_max(band.min + vec2(16.0, 0.0), band.max - vec2(16.0, 0.0));
                let verbs = ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner)
                        .layout(Layout::right_to_left(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        footer(ui);
                        // the form's count just before the verbs, then the note at the start
                        if let Some(count) = count.take() {
                            count(ui);
                        }
                        ui.min_rect()
                    },
                );
                let drew = verbs.inner.width() > 0.0;
                if let Some(note) = &self.note {
                    let room = (verbs.inner.left() - 8.0 - inner.left()).max(1.0);
                    let galley = egui::WidgetText::from(TextRole::Help.rich(&t, note)).into_galley(
                        ui,
                        Some(egui::TextWrapMode::Truncate),
                        room,
                        TextRole::Help.font(&t),
                    );
                    ui.painter().galley(
                        pos2(inner.left(), inner.center().y - galley.size().y / 2.0),
                        galley,
                        t.color("muted-foreground"),
                    );
                }
                if !drew && self.note.is_none() {
                    ctx.data_mut(|d| d.insert_temp(footed_id, false));
                    ctx.request_discard("a dialog's footer was empty");
                }
            });
        // held, it never asks to close; a press on the backdrop asks only where it may
        let escape = response.should_close() && !response.backdrop_response.clicked();
        let outside = response.backdrop_response.clicked() && self.outside_press;
        let asked = self.dismissible && (escape || outside || closing.get());
        if asked && let Some(opener) = opener {
            ctx.memory_mut(|m| m.request_focus(opener));
        }
        asked
    }
}

/// What a confirm dialog was answered this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmAnswer {
    /// Cancel, Escape or a press on the shade.
    Cancel,
    Confirm,
    /// Stop waiting, or Escape, once a busy answer has run `busy-release`: the dialog lets the work
    /// go, and the app stops it if it can and says how it ended elsewhere.
    StopWaiting,
}

/// A dialog with Cancel and its confirm, as sokkel-ui's `DialogShell` with `confirm`: the confirm
/// shut with `why` (said while it is pointed at) until it can go, at the footer's end with Cancel
/// before it.
pub struct DialogShell<'a> {
    dialog: Dialog<'a>,
    confirm: String,
    cancel: String,
    why: Option<String>,
    destructive: bool,
    other: Option<String>,
    back: Option<String>,
}

/// How a dialog shell was answered: its confirm, its other action, Back, or Cancel (Escape, the
/// shade).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellAnswer {
    Confirm,
    Other,
    Back,
    Cancel,
}

impl<'a> DialogShell<'a> {
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>, confirm: impl Into<String>) -> Self {
        Self {
            dialog: Dialog::new(id, title),
            confirm: confirm.into(),
            cancel: "Cancel".into(),
            why: None,
            destructive: false,
            other: None,
            back: None,
        }
    }

    /// Back before the confirm, an outline button named `label` ("Back"), for a dialog of steps,
    /// answered as [`ShellAnswer::Back`].
    pub fn back(mut self, label: impl Into<String>) -> Self {
        self.back = Some(label.into());
        self
    }

    /// Held: no Cancel, and Escape and the backdrop leave it open, as the web's `dismissible={false}`.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dialog = self.dialog.dismissible(dismissible);
        self
    }

    /// Whether a press on the backdrop answers Cancel (the default); Escape still does.
    pub fn close_on_outside_press(mut self, close: bool) -> Self {
        self.dialog = self.dialog.close_on_outside_press(close);
        self
    }

    /// Opening focuses the confirm, so Enter confirms, as the web's `initialFocus="confirm"`; by
    /// default the body's first control takes the focus.
    pub fn focus_confirm(mut self, focus: bool) -> Self {
        self.dialog.focus_verb = focus;
        self
    }

    /// What stands under the title, outside the scroll, as [`Dialog::header`].
    pub fn header(mut self, header: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.dialog = self.dialog.header(header);
        self
    }

    /// A note at the footer's start, as [`Dialog::note`].
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.dialog = self.dialog.note(note);
        self
    }

    /// The form's issue count just before the verbs, as [`Dialog::count`].
    pub fn count(mut self, count: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.dialog = self.dialog.count(count);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.dialog = self.dialog.description(description);
        self
    }

    /// Another answer beside the confirm, an outline button before it, as the web's `actions`:
    /// "Don't save" beside Save.
    pub fn other(mut self, label: impl Into<String>) -> Self {
        self.other = Some(label.into());
        self
    }

    /// The box's width, as `Dialog::width`: 384 for the web's `sm`.
    pub fn width(mut self, width: f32) -> Self {
        self.dialog = self.dialog.width(width);
        self
    }

    /// A box sized to its content on a phone too, as the web's `phone="fit"` keeps a short dialog;
    /// a full-screen sheet there by default.
    pub fn fit_on_phone(mut self, fit: bool) -> Self {
        self.dialog.sheet = !fit;
        self
    }

    /// Why the confirm cannot go yet; none lets it go.
    pub fn why(mut self, why: Option<impl Into<String>>) -> Self {
        self.why = why.map(Into::into);
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn cancel(mut self, cancel: impl Into<String>) -> Self {
        self.cancel = cancel.into();
        self
    }

    /// Show it: true for the confirm, false for Cancel, Escape or the shade, none while it stays.
    pub fn show(self, ctx: &Context, body: impl FnOnce(&mut Ui)) -> Option<bool> {
        self.answer(ctx, body).map(|a| a == ShellAnswer::Confirm)
    }

    /// Show it, with its other action among the answers.
    pub fn answer(self, ctx: &Context, body: impl FnOnce(&mut Ui)) -> Option<ShellAnswer> {
        let mut answer = None;
        let (confirm, cancel, why, destructive, other, back) = (
            self.confirm,
            self.cancel,
            self.why,
            self.destructive,
            self.other,
            self.back,
        );
        let held = !self.dialog.dismissible;
        let settling = self.dialog.focus_verb && dialog_settling(ctx, self.dialog.id);
        let closed = self.dialog.show(ctx, body, |ui: &mut Ui| {
            let mut go = super::Button::new(&confirm);
            if destructive {
                go = go.variant(super::ButtonVariant::Destructive);
            }
            if let Some(why) = &why {
                go = go.reason(why);
            }
            let go = ui.add(go);
            if settling {
                go.request_focus();
            }
            if go.clicked() && why.is_none() {
                answer = Some(ShellAnswer::Confirm);
            }
            if let Some(other) = &other
                && ui
                    .add(super::Button::new(other).variant(super::ButtonVariant::Outline))
                    .clicked()
            {
                answer = Some(ShellAnswer::Other);
            }
            if let Some(back) = &back
                && ui
                    .add(super::Button::new(back).variant(super::ButtonVariant::Outline))
                    .clicked()
            {
                answer = Some(ShellAnswer::Back);
            }
            if !held
                && ui
                    .add(super::Button::new(&cancel).variant(super::ButtonVariant::Ghost))
                    .clicked()
            {
                answer = Some(ShellAnswer::Cancel);
            }
        });
        answer.or(closed.then_some(ShellAnswer::Cancel))
    }
}

/// A question with one answer to confirm, after sokkel-ui's `ConfirmDialog`: the title is the
/// question ("Reset the demo data?"), a line under it says what the answer does, and the footer
/// holds Cancel and the answer, drawn destructive when it is one. While the answer is busy the
/// dialog holds; after `busy-release` (5 seconds) Cancel says "Stop waiting" and lets it go, as
/// Escape does, while the shade still holds and the answer stays busy.
pub struct ConfirmDialog {
    id: Id,
    question: String,
    detail: Option<String>,
    confirm: String,
    destructive: bool,
    busy: Option<String>,
    cancel: String,
    stop_waiting: String,
    busy_release: Option<f32>,
}

impl ConfirmDialog {
    pub fn new(id: impl egui::AsIdSalt, question: impl Into<String>, confirm: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            question: question.into(),
            detail: None,
            confirm: confirm.into(),
            destructive: false,
            busy: None,
            cancel: "Cancel".into(),
            stop_waiting: "Stop waiting".into(),
            busy_release: None,
        }
    }

    /// The word Cancel says once a busy answer has run `busy-release`.
    pub fn stop_waiting(mut self, words: impl Into<String>) -> Self {
        self.stop_waiting = words.into();
        self
    }

    /// How long, in milliseconds, a busy answer holds the dialog; `busy-release` by default.
    pub fn busy_release(mut self, ms: f32) -> Self {
        self.busy_release = Some(ms);
        self
    }

    /// One line on what the answer does, where the question does not say it.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Draw the answer as a destructive one.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// While the answer is carried out: the answer says `label` and nothing can be pressed.
    pub fn busy(mut self, label: Option<String>) -> Self {
        self.busy = label;
        self
    }

    /// The word on the button that leaves the question unanswered.
    pub fn cancel(mut self, cancel: impl Into<String>) -> Self {
        self.cancel = cancel.into();
        self
    }

    /// Show the question; `Some` once it is answered.
    pub fn show(self, ctx: &Context) -> Option<ConfirmAnswer> {
        self.ask(ctx, None::<fn(&mut Ui)>)
    }

    /// The question with something under its detail, before the verb, such as a
    /// `ConsequenceList` of what goes with the thing deleted.
    pub fn show_with(self, ctx: &Context, body: impl FnOnce(&mut Ui)) -> Option<ConfirmAnswer> {
        self.ask(ctx, Some(body))
    }

    fn ask(self, ctx: &Context, body: Option<impl FnOnce(&mut Ui)>) -> Option<ConfirmAnswer> {
        let mut answer = None;
        let busy = self.busy.is_some();
        // how long the answer has been busy, on the context's clock, to release the dialog after a wait
        let since = self.id.with("busy-since");
        let now = ctx.input(|i| i.time);
        let released = if busy {
            let started = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(since, || now));
            let wait = f64::from(
                self.busy_release
                    .or_else(|| crate::tokens(ctx).duration("busy-release"))
                    .unwrap_or(5000.0),
            ) / 1000.0;
            let left = started + wait - now;
            if left > 0.0 {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
            left <= 0.0
        } else {
            ctx.data_mut(|d| d.remove_temp::<f64>(since));
            false
        };
        // sokkel-ui's ConfirmDialog is `sm`, and a box on a phone too
        let mut dialog = Dialog::new(self.id, self.question.clone()).width(384.0);
        dialog.sheet = false;
        if let Some(detail) = &self.detail {
            dialog = dialog.description(detail.clone());
        }
        let closed = dialog.draw(ctx, body, |ui| {
            let variant = if self.destructive {
                ButtonVariant::Destructive
            } else {
                ButtonVariant::Default
            };
            let label = self.busy.clone().unwrap_or_else(|| self.confirm.clone());
            if ui.add(Button::new(label).variant(variant).busy(busy)).clicked() && !busy {
                answer = Some(ConfirmAnswer::Confirm);
            }
            let words = if released { &self.stop_waiting } else { &self.cancel };
            let cancel = Button::new(words.clone()).variant(ButtonVariant::Ghost);
            if ui.add_enabled(!busy || released, cancel).clicked() {
                answer = Some(if released {
                    ConfirmAnswer::StopWaiting
                } else {
                    ConfirmAnswer::Cancel
                });
            }
        });
        if released && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            answer = answer.or(Some(ConfirmAnswer::StopWaiting));
        }
        answer.or((closed && !busy).then_some(ConfirmAnswer::Cancel))
    }
}

/// What the unsaved-changes question says, as sokkel-ui's `UnsavedChangesWords`.
#[derive(Clone, Debug)]
pub struct UnsavedChangesWords {
    pub question: String,
    pub detail: String,
    /// The answer that goes back to the changes.
    pub keep: String,
    /// The answer that lets them go.
    pub discard: String,
}

impl Default for UnsavedChangesWords {
    /// The question a form asks before it closes with changes.
    fn default() -> Self {
        Self {
            question: "Discard your changes?".into(),
            detail: "What you changed in this form has not been saved.".into(),
            keep: "Keep editing".into(),
            discard: "Discard".into(),
        }
    }
}

impl UnsavedChangesWords {
    /// The question asked before the app leaves a page with unsaved changes, as `LEAVE_WORDS`.
    pub fn leave() -> Self {
        Self {
            question: "Leave without saving?".into(),
            detail: "What you changed on this page has not been saved.".into(),
            keep: "Stay".into(),
            discard: "Leave".into(),
        }
    }
}

/// The question asked before unsaved changes are let go, after sokkel-ui's `UnsavedChanges`: a
/// confirm dialog whose destructive answer discards them. True to let them go, false to keep them,
/// `None` while it waits.
pub fn unsaved_changes(ctx: &Context, id: impl egui::AsIdSalt, words: &UnsavedChangesWords) -> Option<bool> {
    ConfirmDialog::new(id, &words.question, &words.discard)
        .detail(&words.detail)
        .cancel(&words.keep)
        .destructive(true)
        .show(ctx)
        .map(|answer| answer == ConfirmAnswer::Confirm)
}

/// A problem said in one line with no box, as sokkel-ui's `ProblemLine`: a circled alert, 16 and
/// 2 down, 6 before the words in `text.sm`, all in the critical ink, wrapping. Announced as an alert.
pub(crate) fn problem_line(ui: &mut Ui, t: &crate::Tokens, text: &str) -> Response {
    let ink = t.color("critical-ink");
    let sm = t.text("sm");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (mark, _) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::hover());
        crate::icons::paint(
            ui.painter(),
            pos2(mark.center().x, mark.top() + 2.0 + 8.0),
            Icon::CircleAlert,
            16.0,
            ink,
        );
        let words = ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .size(sm.size)
                    .line_height(Some(20.0))
                    .color(ink),
            )
            .wrap(),
        );
        words.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Alert, true, text));
        words
    })
    .inner
}
