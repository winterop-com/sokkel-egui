//! Choosing: Checkbox, Tabs and Segmented, after sokkel-ui's components of the same names.

use egui::{
    Color32, CornerRadius, Rect, Response, Role, Sense, Stroke, StrokeKind, TextWrapMode, Ui, Widget, WidgetInfo,
    WidgetText, pos2, vec2,
};

use super::{dim, focus_ring};
use crate::{Icon, TextRole, icons, tokens};

/// A 16px checkbox, with its label beside it when given; `indeterminate` shows a dash for a set
/// partly chosen. Its hit area reaches 12 past the box across and 8 down and up, so a box drawn
/// bare (a table's select column) takes a press near it.
#[must_use = "add it with `ui.add(...)`"]
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: String,
    show_label: bool,
    indeterminate: bool,
    enabled: bool,
    field: bool,
    quiet: Option<CheckboxQuiet>,
    mark: Option<CheckboxMark<'a>>,
    description: Option<String>,
    tone: CheckboxTone,
    dot: Option<super::KindColor>,
    reason: Option<String>,
}

/// What a checkbox paints into the 16 square before its label.
type CheckboxMark<'a> = Box<dyn Fn(&egui::Painter, Rect) + 'a>;

/// Which state sets a checkbox's label quiet, in `muted-foreground`, as sokkel-ui's
/// `CheckboxField` `quiet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxQuiet {
    /// While ticked, struck through too: a checklist's step that is done.
    Checked,
    /// While not ticked: a toggle whose thing is hidden while off (a calendar).
    Unchecked,
}

/// How a checkbox field's row is framed, as sokkel-ui's `CheckboxField` `tone`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxTone {
    #[default]
    Plain,
    /// The row on `critical/4` with a `critical/30` edge, 12 in across and 10 down, no hover wash:
    /// an acknowledgement a destructive step waits on.
    Critical,
}

impl<'a> Checkbox<'a> {
    /// A checkbox with its label beside it.
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            checked,
            label: label.into(),
            show_label: true,
            indeterminate: false,
            enabled: true,
            field: false,
            quiet: None,
            mark: None,
            description: None,
            tone: CheckboxTone::Plain,
            dot: None,
            reason: None,
        }
    }

    /// While ticked, the label in `muted-foreground` and struck through, as sokkel-ui's
    /// `CheckboxField` `quiet="checked"` sets a checklist's step that is done.
    pub fn quiet_checked(mut self, quiet: bool) -> Self {
        self.quiet = quiet.then_some(CheckboxQuiet::Checked);
        self
    }

    /// Which state sets the label quiet, as the web's `quiet`: [`CheckboxQuiet::Unchecked`] for a
    /// toggle whose thing is hidden while off, [`CheckboxQuiet::Checked`] for a step that is done.
    pub fn quiet(mut self, quiet: CheckboxQuiet) -> Self {
        self.quiet = Some(quiet);
        self
    }

    /// A mark painted into a 16 square between the box and the label, 8 from each, as an option
    /// list's icon before an option's label: a status dot, a track's glyph.
    pub fn mark(mut self, paint: impl Fn(&egui::Painter, Rect) + 'a) -> Self {
        self.mark = Some(Box::new(paint));
        self
    }

    /// As sokkel-ui's `CheckboxField`: the whole row is the label, as wide as its room, 8 in and
    /// 6 down, the box 10 before the label, the `hover` ground under the pointer.
    pub fn field(mut self) -> Self {
        self.field = true;
        self
    }

    /// A line under the label in `text.xs` and `muted-foreground`: what ticking it means.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How the row is framed; [`CheckboxTone::Critical`] draws it as a field.
    pub fn tone(mut self, tone: CheckboxTone) -> Self {
        self.tone = tone;
        self
    }

    /// A round dot 10 across in a kind color before the label on its first line, 8 before its
    /// words, as a calendar's toggle wears its calendar's color.
    pub fn dot(mut self, dot: super::KindColor) -> Self {
        self.dot = Some(dot);
        self
    }

    /// Why it cannot be ticked or unticked now: the box is shut yet stays a Tab stop, a press doing
    /// nothing, the row faded as disabled, and the reason said in a tooltip over the row on hover,
    /// on focus and on a tap, and as the box's description to a screen reader.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// The label only names the box for assistive technology, as in a table's row.
    pub fn hide_label(mut self) -> Self {
        self.show_label = false;
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let critical = self.tone == CheckboxTone::Critical;
        let field = self.field || critical;
        let (inset, gap) = if critical {
            (vec2(12.0, 10.0), 10.0)
        } else if field {
            (vec2(8.0, 6.0), 10.0)
        } else {
            (vec2(0.0, 0.0), 8.0)
        };
        let shut = self.reason.is_some();
        let live = self.enabled && !shut;
        // the label wraps in the room it is given, so a long one never pushes past its column
        let mark_room = if self.mark.is_some() && self.show_label {
            16.0 + 8.0
        } else {
            0.0
        };
        let room = (ui.available_width() - inset.x * 2.0 - 16.0 - gap - mark_room).max(48.0);
        let hushed = match self.quiet {
            Some(CheckboxQuiet::Checked) => *self.checked,
            Some(CheckboxQuiet::Unchecked) => !*self.checked,
            None => false,
        };
        let label_ink = t.color(if hushed { "muted-foreground" } else { "foreground" });
        // the dot stands in the first line's room before the words, 10 across and 8 before them
        let dot_room = if self.dot.is_some() { 10.0 + 8.0 } else { 0.0 };
        let galley = self.show_label.then(|| {
            let text = TextRole::Body.rich(&t, &self.label).color(label_ink);
            let text = if hushed && self.quiet == Some(CheckboxQuiet::Checked) {
                text.strikethrough()
            } else {
                text
            };
            // a field's label lines are 20 tall, as the web's `leading-5`
            let text = if field { text.line_height(Some(20.0)) } else { text };
            let mut job = egui::text::LayoutJob::default();
            text.append_to(
                &mut job,
                ui.style(),
                egui::FontSelection::FontId(TextRole::Body.font(&t)),
                egui::Align::Min,
            );
            if let Some(section) = job.sections.first_mut() {
                section.leading_space = dot_room;
            }
            job.wrap.max_width = room;
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        });
        let described = self
            .description
            .as_ref()
            .filter(|_| self.show_label)
            .map(|description| {
                WidgetText::from(super::xs_rich(&t, description).color(t.color("muted-foreground"))).into_galley(
                    ui,
                    Some(TextWrapMode::Wrap),
                    room,
                    TextRole::Body.font(&t),
                )
            });
        let first_row = galley
            .as_ref()
            .and_then(|g| g.rows.first().map(|r| r.height()))
            .unwrap_or(16.0);
        let words_width = galley
            .as_ref()
            .map_or(0.0, |g| g.size().x)
            .max(described.as_ref().map_or(0.0, |d| d.size().x));
        let text_width = if self.show_label {
            words_width + gap + mark_room
        } else {
            0.0
        };
        let words_height = galley.as_ref().map_or(0.0, |g| g.size().y) + described.as_ref().map_or(0.0, |d| d.size().y);
        let height = words_height.max(16.0);
        let sense = if live {
            Sense::click()
        } else if shut {
            // shut with a reason it stays a Tab stop, so the reason can be read
            Sense::focusable_noninteractive()
        } else {
            Sense::hover()
        };
        let width = if field { ui.available_width() } else { 16.0 + text_width };
        let (outer, drawn) = ui.allocate_exact_size(vec2(width, height + inset.y * 2.0), Sense::hover());
        let rect = Rect::from_min_size(outer.min + inset, vec2(16.0 + text_width, height));
        // the box beside the label's first line
        let middle = if height > first_row + 1.0 {
            rect.top() + first_row / 2.0
        } else {
            rect.center().y
        };
        let mark = Rect::from_min_size(pos2(rect.left(), middle - 8.0), vec2(16.0, 16.0));
        // a field's row is its hit area; a bare box's reaches 12 past it across and 8 down and up
        let hit = if field {
            outer
        } else {
            outer.union(mark.expand2(vec2(12.0, 8.0)))
        };
        let mut response = ui.interact(hit, drawn.id.with("box"), sense);
        response.rect = outer;
        if live && response.clicked() {
            *self.checked = !*self.checked;
            response.mark_changed();
        }
        let on = *self.checked || self.indeterminate;
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, self.enabled, on, &self.label));
        if let Some(reason) = &self.reason {
            let said = reason.clone();
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(said));
            response = super::tooltip(response, reason.clone());
        }
        if !ui.is_rect_visible(outer) {
            return response;
        }
        // disabled or shut, the row once at the disabled opacity, the box with it
        let mut painter = ui.painter().clone();
        if !live {
            painter.multiply_opacity(super::DISABLED);
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
            }
        }
        if critical {
            painter.rect(
                outer,
                t.radius("control"),
                t.color_at("critical", 0.04),
                Stroke::new(1.0, t.color_at("critical", 0.3)),
                StrokeKind::Inside,
            );
        } else if field && live && response.hovered() {
            painter.rect_filled(outer, t.radius("control"), t.color("hover"));
        }
        let radius = t.radius("sm");
        paint_check_box(&painter, &t, mark, on, self.indeterminate, true);
        focus_ring(&painter, &t, mark, radius, &response);
        if let Some(galley) = galley {
            if let Some(paint) = &self.mark {
                paint(
                    &painter,
                    Rect::from_min_size(pos2(mark.right() + gap, middle - 8.0), vec2(16.0, 16.0)),
                );
            }
            let words_x = mark.right() + gap + mark_room;
            let top = if described.is_some() || height > first_row + 1.0 {
                rect.top()
            } else {
                rect.center().y - galley.size().y / 2.0
            };
            if let Some(dot) = self.dot {
                let first = galley.rows.first().map_or(first_row, |r| r.height());
                painter.circle_filled(
                    pos2(words_x + 5.0, top + first / 2.0),
                    5.0,
                    t.color(&format!("kind-{}", dot.key())),
                );
            }
            let under = top + galley.size().y;
            painter.galley(pos2(words_x, top), galley, label_ink);
            if let Some(described) = described {
                painter.galley(pos2(words_x, under), described, t.color("muted-foreground"));
            }
        }
        response
    }
}

/// A checkbox's 16 square: ticked (or a dash, `indeterminate`) on `primary` while `on`, an
/// `input` edge while not, faded while not `enabled`.
pub(crate) fn paint_check_box(
    painter: &egui::Painter,
    t: &crate::Tokens,
    mark: Rect,
    on: bool,
    indeterminate: bool,
    enabled: bool,
) {
    let radius = t.radius("sm");
    let (fill, edge) = if on {
        (t.color("primary"), t.color("primary"))
    } else if t.dark {
        (t.color_at("input", 0.3), t.color("input"))
    } else {
        (Color32::TRANSPARENT, t.color("input"))
    };
    painter.rect(
        mark,
        radius,
        dim(fill, enabled),
        Stroke::new(1.0, dim(edge, enabled)),
        StrokeKind::Inside,
    );
    if on {
        let glyph = if indeterminate { Icon::Minus } else { Icon::Check };
        icons::paint(
            painter,
            mark.center(),
            glyph,
            14.0,
            dim(t.color("primary-foreground"), enabled),
        );
    }
}

/// How a tab list looks: a muted track with the chosen tab raised, or a line under the chosen tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Default,
    Line,
}

/// A tab list: one of `tabs` chosen, by index.
#[must_use = "add it with `ui.add(...)`"]
pub struct Tabs<'a> {
    chosen: &'a mut usize,
    tabs: Vec<String>,
    variant: TabsVariant,
}

impl<'a> Tabs<'a> {
    pub fn new(chosen: &'a mut usize, tabs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            chosen,
            tabs: tabs.into_iter().map(Into::into).collect(),
            variant: TabsVariant::Default,
        }
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Widget for Tabs<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let role = TextRole::Badge;
        let line = self.variant == TabsVariant::Line;
        let galleys: Vec<_> = self
            .tabs
            .iter()
            .map(|tab| {
                WidgetText::from(role.rich(&t, tab)).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    role.font(&t),
                )
            })
            .collect();
        let (inset, gap) = if line { (0.0, 4.0) } else { (3.0, 0.0) };
        let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 14.0).collect();
        let width = widths.iter().sum::<f32>() + gap * (widths.len().saturating_sub(1)) as f32 + 2.0 * inset;
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
        if !line {
            ui.painter().rect_filled(rect, t.radius("control"), t.color("muted"));
        }
        let mut x = rect.left() + inset;
        for (index, (galley, tab_width)) in galleys.into_iter().zip(widths).enumerate() {
            let tab = Rect::from_min_size(
                pos2(x, rect.top() + inset),
                vec2(tab_width, rect.height() - 2.0 * inset - 1.0),
            );
            let id = response.id.with(index);
            let hit = ui.interact(tab, id, Sense::click());
            let chosen = *self.chosen == index;
            hit.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &self.tabs[index]));
            if hit.clicked() && !chosen {
                *self.chosen = index;
                response.mark_changed();
            }
            let painter = ui.painter();
            if chosen && !line {
                let (ground, edge) = if t.dark {
                    (t.color_at("input", 0.3), t.color("input"))
                } else {
                    (t.color("background"), Color32::TRANSPARENT)
                };
                painter.rect(tab, t.radius("md"), ground, Stroke::new(1.0, edge), StrokeKind::Inside);
            }
            if chosen && line {
                let y = rect.bottom() + 4.0;
                painter.line_segment(
                    [pos2(tab.left(), y), pos2(tab.right(), y)],
                    Stroke::new(2.0, t.color("foreground")),
                );
            }
            let ink = if chosen || hit.hovered() {
                t.color("foreground")
            } else if t.dark {
                t.color("muted-foreground")
            } else {
                t.color_at("foreground", 0.6)
            };
            painter.galley(tab.center() - galley.size() / 2.0, galley, ink);
            focus_ring(painter, &t, tab, t.radius("md"), &hit);
            x += tab_width + gap;
        }
        response
    }
}

/// How a segmented control looks, as sokkel-ui's `Segmented` `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedVariant {
    /// The options on a muted track, the chosen one raised on the card ground.
    #[default]
    Track,
    /// Loose options, the chosen one washed in the primary color.
    Tint,
    /// Options in an outlined row, divided, the chosen one on the secondary ground.
    Outline,
    /// Options in an outlined row, the chosen one filled with the primary color.
    Solid,
}

/// How tall a segmented control stands, as sokkel-ui's `Segmented` `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedSize {
    /// A settings row's or a toolbar's control: every labelled option as wide as the widest.
    #[default]
    Sm,
    /// Beside a form field at its height, in `text.sm`, each option as wide as its face; below
    /// breakpoint-md a grid two wide filling the row, each cell a finger tall.
    Md,
}

/// How wide each option of a segmented control is, as sokkel-ui's `Segmented` `optionWidth`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedOptionWidth {
    /// Every labelled option as wide as the widest label.
    #[default]
    Equal,
    /// Each option as wide as its own label, with the same padding around every label, for labels
    /// of very different lengths. With fill, or where the options wrap, every option grows by the
    /// same amount.
    Content,
}

/// One choice among a few options, all in view.
#[must_use = "add it with `ui.add(...)`"]
pub struct Segmented<'a> {
    chosen: &'a mut usize,
    options: Vec<String>,
    variant: SegmentedVariant,
    size: SegmentedSize,
    option_width: SegmentedOptionWidth,
    counts: Vec<Option<usize>>,
    dots: Vec<Option<Color32>>,
    fill: bool,
    off: Vec<Option<String>>,
    hints: Vec<Option<String>>,
    icons: Vec<Option<Icon>>,
    icon_only: bool,
    label: Option<String>,
    enabled: bool,
    edge: Option<Color32>,
}

impl<'a> Segmented<'a> {
    pub fn new(chosen: &'a mut usize, options: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            chosen,
            options: options.into_iter().map(Into::into).collect(),
            variant: SegmentedVariant::Track,
            size: SegmentedSize::Sm,
            option_width: SegmentedOptionWidth::Equal,
            counts: Vec::new(),
            dots: Vec::new(),
            fill: false,
            off: Vec::new(),
            hints: Vec::new(),
            icons: Vec::new(),
            icon_only: false,
            label: None,
            enabled: true,
            edge: None,
        }
    }

    /// The track's edge in an issue's color, as a field's choice wears its issue's edge itself.
    pub(crate) fn edge(mut self, edge: Option<Color32>) -> Self {
        self.edge = edge;
        self
    }

    /// What the group is called, for a screen reader, as the web's `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `sm` (the default) or `md`, as the web's `size`.
    pub fn size(mut self, size: SegmentedSize) -> Self {
        self.size = size;
        self
    }

    /// How wide each option is, as the web's `optionWidth`: [`SegmentedOptionWidth::Equal`] (the
    /// default) or [`SegmentedOptionWidth::Content`]. Below breakpoint-md, md's grid cells stay
    /// equal either way.
    pub fn option_width(mut self, option_width: SegmentedOptionWidth) -> Self {
        self.option_width = option_width;
        self
    }

    /// The whole control can be used, as the web's `disabled` turned around: while off it fades
    /// to `disabled-opacity`, its options leave the tab order and a press does nothing. A `Ui`
    /// that is itself disabled turns it off too.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// An icon before each option's label, 14 and 6 from it, as the web's option `icon`.
    pub fn icons(mut self, icons: impl IntoIterator<Item = Option<Icon>>) -> Self {
        self.icons = icons.into_iter().collect();
        self
    }

    /// The options that have an icon show it alone, their label naming them to a screen reader and
    /// in a tooltip, as the web's option `iconOnly`: such an option is as wide as its icon, 6 each
    /// side, rather than taking a share, and a finger wide on a phone.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    /// A tooltip for each option, shown on hover and on keyboard focus, as the web's option
    /// `hint`. An off option's own hint (`disabled`) is taken when this gives none.
    pub fn hints(mut self, hints: impl IntoIterator<Item = Option<String>>) -> Self {
        self.hints = hints.into_iter().collect();
        self
    }

    /// Options that cannot be chosen now, each with what to do first (shown while it is pointed
    /// at or focused), as the web's option `disabled` with its `hint`: drawn in the faint ink, a
    /// press does nothing, and it stays in the tab order so its hint can say why.
    pub fn disabled(mut self, off: impl IntoIterator<Item = Option<String>>) -> Self {
        self.off = off.into_iter().collect();
        self
    }

    /// Stretch the control across its room, as the web's `fill`, so controls stacked in one
    /// column line up on both edges. Where the room is narrower than the options they wrap onto
    /// more lines, each holding as many and shared out evenly.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// How many each option holds, after its label, for options that filter a list.
    pub fn counts(mut self, counts: impl IntoIterator<Item = Option<usize>>) -> Self {
        self.counts = counts.into_iter().collect();
        self
    }

    /// A small dot before each option's label in the color of the state it filters to.
    pub fn dots(mut self, dots: impl IntoIterator<Item = Option<Color32>>) -> Self {
        self.dots = dots.into_iter().collect();
        self
    }

    pub fn variant(mut self, variant: SegmentedVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// Where each of `widths` stands: lines of options, each line's options in their order with the
/// width each takes. Every option keeps its own width while the line has room; a line's spare
/// room goes in equal parts to the options that `grow`, or is shared evenly among all with
/// `equal`. Where the room is narrower than the row the options wrap, the lines evened out.
fn segment_lines(widths: &[f32], grow: &[bool], room: f32, gap: f32, equal: bool) -> Vec<Vec<(usize, f32)>> {
    let count = widths.len();
    if count == 0 {
        return Vec::new();
    }
    let span = |from: usize, to: usize| widths[from..to].iter().sum::<f32>() + gap * (to - from - 1) as f32;
    // as many lines as filling each in turn needs
    let mut lines = 1;
    let mut used = 0.0;
    let mut on_line = 0;
    for &width in widths {
        let next = if on_line == 0 { width } else { used + gap + width };
        if on_line > 0 && next > room {
            lines += 1;
            used = width;
            on_line = 1;
        } else {
            used = next;
            on_line += 1;
        }
    }
    // the lines evened out where every one still fits, else filled in turn
    let per_line = count.div_ceil(lines);
    let even: Vec<(usize, usize)> = (0..count)
        .step_by(per_line)
        .map(|from| (from, (from + per_line).min(count)))
        .collect();
    let breaks = if even.iter().all(|&(from, to)| to - from == 1 || span(from, to) <= room) {
        even
    } else {
        let mut breaks = Vec::new();
        let mut from = 0;
        for to in 1..=count {
            if to - from > 1 && span(from, to) > room {
                breaks.push((from, to - 1));
                from = to - 1;
            }
        }
        breaks.push((from, count));
        breaks
    };
    breaks
        .into_iter()
        .map(|(from, to)| {
            let n = to - from;
            let line_room = room - gap * (n - 1) as f32;
            if equal {
                return (from..to).map(|index| (index, line_room / n as f32)).collect();
            }
            let growing = (from..to).filter(|&index| grow[index]).count();
            let spare = (line_room - widths[from..to].iter().sum::<f32>()).max(0.0);
            (from..to)
                .map(|index| {
                    let extra = if grow[index] && growing > 0 {
                        spare / growing as f32
                    } else {
                        0.0
                    };
                    (index, widths[index] + extra)
                })
                .collect()
        })
        .collect()
}

impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let variant = self.variant;
        let md = self.size == SegmentedSize::Md;
        let phone = super::is_phone(ui.ctx());
        let disabled = !self.enabled || !ui.is_enabled();
        // md in text.sm, sm in text.xs; the chosen option at medium weight, the others at regular
        let (rest_role, chosen_role) = if md {
            (TextRole::Body, TextRole::Action)
        } else {
            (TextRole::Help, TextRole::Badge)
        };
        let galley = |ui: &Ui, option: &str, role: TextRole| {
            WidgetText::from(role.rich(&t, option)).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                role.font(&t),
            )
        };
        let galleys: Vec<_> = self
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| {
                let role = if index == *self.chosen { chosen_role } else { rest_role };
                galley(ui, option, role)
            })
            .collect();
        // an option's face: its dot (6, then 6), its icon (14, then 6), its label, and its count
        // (6, then the count in the code face at 70 percent); the icon alone with icon_only
        let count_galley = |ui: &Ui, index: usize| {
            self.counts.get(index).copied().flatten().map(|n| {
                let mono = crate::mono_font(ui.ctx(), crate::mono_small_size(&t, rest_role.font(&t).size), 400.0);
                WidgetText::from(egui::RichText::new(n.to_string()).font(mono.clone())).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    mono,
                )
            })
        };
        let icon_of = |index: usize| self.icons.get(index).copied().flatten();
        let bare = |index: usize| self.icon_only && icon_of(index).is_some();
        let face = |ui: &Ui, index: usize, label: f32| {
            if bare(index) {
                return 14.0;
            }
            let icon = if icon_of(index).is_some() { 20.0 } else { 0.0 };
            let dot = if self.dots.get(index).copied().flatten().is_some() {
                12.0
            } else {
                0.0
            };
            dot + icon + label + count_galley(ui, index).map_or(0.0, |c| 6.0 + c.size().x)
        };
        // the face at medium weight, so an option keeps its width once chosen
        let faces: Vec<f32> = self
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| face(ui, index, galley(ui, option, chosen_role).size().x))
            .collect();
        // at sm every labelled option as wide as the widest labelled face, as the web lays each
        // face over the others, or with content each as wide as its own; an icon-only option as
        // wide as its icon, 6 each side
        let widest = (0..faces.len())
            .filter(|&index| !bare(index))
            .map(|index| faces[index])
            .fold(0.0, f32::max);
        let finger = t.length("spacing-finger");
        let (widths, grow): (Vec<f32>, Vec<bool>) = (0..faces.len())
            .map(|index| match (md, bare(index)) {
                (true, _) => (faces[index] + 24.0, true),
                (false, true) => (
                    if phone {
                        (faces[index] + 12.0).max(finger)
                    } else {
                        faces[index] + 12.0
                    },
                    false,
                ),
                (false, false) if self.option_width == SegmentedOptionWidth::Content => (faces[index] + 20.0, true),
                (false, false) => (widest + 20.0, true),
            })
            .unzip();
        // the frame's edge and padding, and the gap between options
        let (inset, gap) = match variant {
            SegmentedVariant::Track => (2.0, 0.0),
            SegmentedVariant::Tint => (0.0, 2.0),
            SegmentedVariant::Outline | SegmentedVariant::Solid => (1.0, 0.0),
        };
        // a finger tall on a phone, where each option is pressed; from breakpoint-md a sm line
        // with its frame a small control's height, a md one a control's
        let height = if phone {
            finger
        } else if md {
            (t.density("control") - 2.0 * inset).max(t.density("control-sm"))
        } else {
            t.density("control-sm") - 2.0 * inset
        };
        let count = galleys.len();
        let natural = widths.iter().sum::<f32>() + gap * count.saturating_sub(1) as f32 + 2.0 * inset;
        let room = ui.available_width();
        let width = if self.fill || (md && phone) {
            room
        } else {
            natural.min(room)
        };
        let inner = width - 2.0 * inset;
        let lines: Vec<Vec<(usize, f32)>> = if md && phone {
            // a grid two wide, an odd last option spanning both
            (0..count)
                .step_by(2)
                .map(|from| {
                    if from + 1 < count {
                        let half = (inner - gap) / 2.0;
                        vec![(from, half), (from + 1, half)]
                    } else {
                        vec![(from, inner)]
                    }
                })
                .collect()
        } else {
            segment_lines(
                &widths,
                &grow,
                inner,
                gap,
                md && self.fill && self.option_width == SegmentedOptionWidth::Equal,
            )
        };
        let rows = lines.len().max(1) as f32;
        let (rect, mut response) = ui.allocate_exact_size(
            vec2(width, rows * height + (rows - 1.0) * gap + 2.0 * inset),
            Sense::hover(),
        );
        if let Some(label) = &self.label {
            response.widget_info(|| WidgetInfo::labeled(Role::Group, !disabled, label));
        }
        let mut places = vec![Rect::NOTHING; count];
        for (line, options) in lines.iter().enumerate() {
            let mut x = rect.left() + inset;
            let y = rect.top() + inset + line as f32 * (height + gap);
            for &(index, share) in options {
                places[index] = Rect::from_min_size(pos2(x, y), vec2(share, height));
                x += share + gap;
            }
        }
        let control = t.radius("control");
        let mut painter = ui.painter().clone();
        if !self.enabled && ui.is_enabled() {
            painter.multiply_opacity(t.number("disabled-opacity").unwrap_or(super::DISABLED));
        }
        match variant {
            SegmentedVariant::Track => {
                let (ground, edge) = if t.dark {
                    (t.color("background"), t.color("border-strong"))
                } else {
                    (t.color("muted"), t.color("border"))
                };
                painter.rect(
                    rect,
                    control,
                    ground,
                    Stroke::new(1.0, self.edge.unwrap_or(edge)),
                    StrokeKind::Inside,
                );
            }
            SegmentedVariant::Outline => {
                painter.rect_stroke(
                    rect,
                    control,
                    Stroke::new(1.0, t.color("border-strong")),
                    StrokeKind::Inside,
                );
            }
            SegmentedVariant::Solid => {
                painter.rect_stroke(rect, control, Stroke::new(1.0, t.color("border")), StrokeKind::Inside);
            }
            SegmentedVariant::Tint => {}
        }
        // the focus outline drawn once every option is, so it stands over its neighbours
        let mut ring = None;
        for (index, galley) in galleys.into_iter().enumerate() {
            let option = places[index];
            let off = self.off.get(index).cloned().flatten();
            // an off option still takes the focus, so its hint can say why; a disabled control
            // leaves the tab order
            let sense = if disabled { Sense::hover() } else { Sense::click() };
            let mut hit = ui.interact(option, response.id.with(index), sense);
            let chosen = *self.chosen == index;
            hit.widget_info(|| {
                WidgetInfo::selected(Role::Button, !disabled && off.is_none(), chosen, &self.options[index])
            });
            let hint = self
                .hints
                .get(index)
                .cloned()
                .flatten()
                .or_else(|| off.clone())
                .or_else(|| bare(index).then(|| self.options[index].clone()));
            if let Some(hint) = &hint {
                if hit.has_focus() && !hit.hovered() {
                    hit.show_tooltip_text(hint);
                }
                hit = hit.on_hover_text(hint);
            }
            if (disabled || off.is_some()) && hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
            }
            if hit.clicked() && !chosen && off.is_none() && !disabled {
                *self.chosen = index;
                response.mark_changed();
            }
            // the outer options of an outlined row keep the frame's corners on their outer side
            let edge_radius = |first: bool, last: bool| {
                let r = control.nw.saturating_sub(1);
                CornerRadius {
                    nw: if first { r } else { 0 },
                    sw: if first { r } else { 0 },
                    ne: if last { r } else { 0 },
                    se: if last { r } else { 0 },
                }
            };
            let radius = match variant {
                SegmentedVariant::Track => t.radius("mini"),
                SegmentedVariant::Tint => control,
                _ => edge_radius(index == 0, index + 1 == count),
            };
            let hovered = hit.hovered() && !disabled && off.is_none();
            let (ground, ink) = match (variant, chosen) {
                (SegmentedVariant::Track, true) => (
                    if t.dark {
                        t.color_at("input", 0.5)
                    } else {
                        t.color("card")
                    },
                    t.color("foreground"),
                ),
                (SegmentedVariant::Tint, true) => (t.color_at("primary", 0.15), t.color("primary-ink")),
                (SegmentedVariant::Outline, true) => (t.color("secondary"), t.color("foreground")),
                (SegmentedVariant::Solid, true) => (t.color("primary"), t.color("primary-foreground")),
                (_, false) if off.is_some() => (Color32::TRANSPARENT, t.color("faint")),
                (SegmentedVariant::Track, false) if hovered => (t.color_at("foreground", 0.05), t.color("foreground")),
                (_, false) if hovered => (t.color("hover"), t.color("foreground")),
                (_, false) => (Color32::TRANSPARENT, t.color("muted-foreground")),
            };
            if chosen && variant == SegmentedVariant::Track {
                let ring = if t.dark {
                    t.color("input")
                } else {
                    t.color("border-strong")
                };
                // the thumb raised by the node shadow in light
                if !t.dark {
                    painter.add(t.shadow("elevation-node").as_shape(option, radius));
                }
                painter.rect(option, radius, ground, Stroke::new(1.0, ring), StrokeKind::Inside);
            } else {
                painter.rect_filled(option, radius, ground);
            }
            if variant == SegmentedVariant::Outline && index > 0 {
                painter.vline(
                    option.left(),
                    option.y_range(),
                    Stroke::new(1.0, t.color("border-strong")),
                );
            }
            // the face centered: the dot, the icon, the label, the count
            let mut fx = option.center().x - face(ui, index, galley.size().x) / 2.0;
            if !bare(index)
                && let Some(dot) = self.dots.get(index).copied().flatten()
            {
                painter.circle_filled(pos2(fx + 3.0, option.center().y), 3.0, dot);
                fx += 12.0;
            }
            if let Some(icon) = icon_of(index) {
                icons::paint(&painter, pos2(fx + 7.0, option.center().y), icon, 14.0, ink);
                fx += if bare(index) { 14.0 } else { 20.0 };
            }
            if !bare(index) {
                let label_width = galley.size().x;
                painter.galley(pos2(fx, option.center().y - galley.size().y / 2.0), galley, ink);
                fx += label_width;
                if let Some(count) = count_galley(ui, index) {
                    painter.galley(
                        pos2(fx + 6.0, option.center().y - count.size().y / 2.0),
                        count,
                        ink.gamma_multiply(0.7),
                    );
                }
            }
            if hit.has_focus() {
                ring = Some((option, radius, hit));
            }
        }
        if let Some((option, radius, hit)) = ring {
            focus_ring(&painter, &t, option, radius, &hit);
        }
        response
    }
}

/// One choice of a `ChoiceList`: its value, its words and a line under them.
pub struct Choice<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub description: Option<&'a str>,
}

/// One answer out of a few, each a row with a radio, its words and a line under them, after
/// sokkel-ui's `ChoiceList`: the chosen row on the `secondary` ground, another under the pointer on
/// `hover`, each 10 in and 8 over and under, 2 apart.
pub struct ChoiceList<'a> {
    label: &'a str,
    choices: &'a [Choice<'a>],
    swatches: Option<Vec<Option<crate::Swatch>>>,
    focus: bool,
}

/// What a choice list heard this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChoiceListResponse {
    /// Another choice was made.
    pub changed: bool,
    /// Enter was pressed on a choice: it chooses nothing, and a dialog may take it as its confirm.
    pub entered: bool,
    /// A choice has the focus.
    pub focused: bool,
}

impl<'a> ChoiceList<'a> {
    /// `label` names the list for a screen reader.
    pub fn new(label: &'a str, choices: &'a [Choice<'a>]) -> Self {
        Self {
            label,
            choices,
            swatches: None,
            focus: false,
        }
    }

    /// Takes the focus to its Tab stop (the chosen choice) this frame, as a dialog opening on it.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    /// A theme's sample before each choice's words, 8 before them, as a theme list draws its
    /// themes; the words are then at the body's own weight, as the web's label that is not words
    /// alone.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = Option<crate::Swatch>>) -> Self {
        self.swatches = Some(swatches.into_iter().collect());
        self
    }

    /// Draws the list; true when another choice was made, `value` then holding it.
    ///
    /// The list is one Tab stop, at the chosen choice (the first when none is): the arrows move to
    /// the next or the one before and choose it, wrapping, and Space chooses the focused one.
    pub fn show(self, ui: &mut egui::Ui, value: &mut String) -> bool {
        self.answer(ui, value).changed
    }

    /// Draws the list, as `show`, and says too whether Enter was pressed on a choice.
    pub fn answer(self, ui: &mut egui::Ui, value: &mut String) -> ChoiceListResponse {
        let t = crate::tokens(ui.ctx());
        let width = ui.available_width();
        let mut changed = false;
        let ink = ui.visuals().text_color();
        let list_id = ui.make_persistent_id(("choice-list", self.label));
        let ids: Vec<egui::Id> = (0..self.choices.len()).map(|i| list_id.with(i)).collect();
        // the one Tab stop: the chosen choice, or the first
        let stop = self.choices.iter().position(|c| c.value == value.as_str()).unwrap_or(0);
        if self.focus
            && let Some(id) = ids.get(stop)
        {
            ui.memory_mut(|m| m.request_focus(*id));
        }
        let focused = ids.iter().position(|id| ui.memory(|m| m.has_focus(*id)));
        let entered = focused.is_some() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        // arrows move and choose, wrapping; Space chooses the focused choice
        if let Some(at) = focused
            && !self.choices.is_empty()
        {
            let count = self.choices.len();
            let (next, before, space) = ui.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                        || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                        || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::Space),
                )
            });
            let to = if next {
                Some((at + 1) % count)
            } else if before {
                Some((at + count - 1) % count)
            } else if space {
                Some(at)
            } else {
                None
            };
            if let Some(to) = to {
                if value != self.choices[to].value {
                    *value = self.choices[to].value.to_owned();
                    changed = true;
                }
                ui.memory_mut(|m| m.request_focus(ids[to]));
            }
        }
        let stop = self
            .choices
            .iter()
            .position(|c| c.value == value.as_str())
            .unwrap_or(stop);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (index, choice) in self.choices.iter().enumerate() {
                let chosen = value == choice.value;
                let text = (width - 20.0 - 28.0).max(1.0);
                let sample = self.swatches.as_ref().map(|all| all.get(index).copied().flatten());
                let lead = if sample.is_some() { 28.0 + 8.0 } else { 0.0 };
                let weight = if sample.is_some() {
                    400.0
                } else {
                    t.weight(crate::Weight::Medium)
                };
                let sm = t.text("sm");
                let label = egui::WidgetText::from(
                    egui::RichText::new(choice.label)
                        .size(sm.size)
                        .line_height(Some(sm.line_height))
                        .variation("wght", weight),
                )
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    (text - lead).max(1.0),
                    egui::FontId::proportional(sm.size),
                );
                let line = choice.description.map(|d| {
                    egui::WidgetText::from(crate::TextRole::Help.rich(&t, d)).into_galley(
                        ui,
                        Some(egui::TextWrapMode::Wrap),
                        text,
                        crate::TextRole::Help.font(&t),
                    )
                });
                let height = 16.0 + label.size().y + line.as_ref().map_or(0.0, |l| l.size().y);
                let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                // only the Tab stop takes focus from Tab; every row takes the pointer
                let sense = if index == stop {
                    egui::Sense::click()
                } else {
                    egui::Sense::CLICK
                };
                let response = ui.interact(rect, ids[index], sense);
                response
                    .widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, choice.label));
                if response.has_focus() {
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            ids[index],
                            egui::EventFilter {
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                ..Default::default()
                            },
                        )
                    });
                }
                let painter = ui.painter();
                if chosen {
                    painter.rect_filled(rect, t.radius("control"), t.color("secondary"));
                } else if response.hovered() {
                    painter.rect_filled(rect, t.radius("control"), t.color("hover"));
                }
                // the radio: level with the label's first line (2 down) where a description
                // follows it, centered on the row otherwise
                let middle = if line.is_some() {
                    rect.top() + 8.0 + 2.0 + 8.0
                } else {
                    rect.center().y
                };
                let dot = egui::pos2(rect.left() + 10.0 + 8.0, middle);
                if chosen {
                    painter.circle_filled(dot, 8.0, t.color("primary"));
                    painter.circle_filled(dot, 4.0, t.color("primary-foreground"));
                } else {
                    if t.dark {
                        painter.circle_filled(dot, 8.0, t.color_at("input", 0.3));
                    }
                    painter.circle_stroke(dot, 7.5, egui::Stroke::new(1.0, t.color("input")));
                }
                super::focus_ring(
                    painter,
                    &t,
                    egui::Rect::from_center_size(dot, egui::vec2(16.0, 16.0)),
                    egui::CornerRadius::same(8),
                    &response,
                );
                let x = rect.left() + 10.0 + 16.0 + 12.0;
                let label_height = label.size().y;
                if let Some(sample) = sample {
                    super::overlay::paint_swatch(
                        painter,
                        &t,
                        egui::pos2(x, rect.top() + 8.0 + label_height / 2.0),
                        sample,
                    );
                }
                painter.galley(egui::pos2(x + lead, rect.top() + 8.0), label, ink);
                if let Some(line) = line {
                    painter.galley(
                        egui::pos2(x, rect.top() + 8.0 + label_height),
                        line,
                        t.color("muted-foreground"),
                    );
                }
                // a press chooses (the pointer's, or a screen reader's); of the keys only Space
                // does, never Enter
                if response.clicked() && !ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if !chosen {
                        *value = choice.value.to_owned();
                        changed = true;
                    }
                    ui.memory_mut(|m| m.request_focus(ids[index]));
                }
            }
        })
        .response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::RadioGroup, true, self.label));
        let focused = ids.iter().any(|id| ui.memory(|m| m.has_focus(*id)));
        ChoiceListResponse {
            changed,
            entered,
            focused,
        }
    }
}

/// Check boxes under a label of their own, after sokkel-ui's `CheckboxList`: the label medium, 6
/// over the boxes.
pub fn checkbox_list<R>(ui: &mut egui::Ui, label: &str, boxes: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = crate::tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(
            crate::TextRole::Body
                .rich(&t, label)
                .variation("wght", t.weight(crate::Weight::Medium)),
        );
        ui.add_space(6.0);
        // the fields 2 apart
        ui.spacing_mut().item_spacing.y = 2.0;
        boxes(ui)
    })
    .inner
}

/// One color among a few, each a swatch pressed in a row that wraps, as sokkel-ui's outline
/// `ToggleGroup` of `Dot`s at `sm`: each a small control square with the `input` edge, its dot of
/// 10 centered, 4 apart, the chosen one on the `muted` ground. Each is named by its label for a
/// screen reader and the pointer.
#[must_use = "add it with `ui.add(...)`"]
pub struct SwatchGroup<'a> {
    chosen: &'a mut usize,
    swatches: &'a [(Color32, String)],
}

impl<'a> SwatchGroup<'a> {
    pub fn new(chosen: &'a mut usize, swatches: &'a [(Color32, String)]) -> Self {
        Self { chosen, swatches }
    }
}

impl Widget for SwatchGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let side = super::finger_tall(ui.ctx(), &t, t.density("control-sm"));
        // a dot of 10 between 10 on each side, at least the control square
        let width = (10.0 + 20.0_f32).max(side);
        let gap = 4.0;
        let room = ui.available_width();
        let per_line = (((room + gap) / (width + gap)).floor() as usize).clamp(1, self.swatches.len().max(1));
        let lines = self.swatches.len().div_ceil(per_line).max(1);
        let used = per_line.min(self.swatches.len()) as f32 * (width + gap) - gap;
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(used.max(0.0), lines as f32 * (side + gap) - gap), Sense::hover());
        let r = t.radius("control");
        let radius = CornerRadius::same(r.nw.min(12));
        for (index, (color, label)) in self.swatches.iter().enumerate() {
            let place = Rect::from_min_size(
                pos2(
                    rect.left() + (index % per_line) as f32 * (width + gap),
                    rect.top() + (index / per_line) as f32 * (side + gap),
                ),
                vec2(width, side),
            );
            let hit = ui.interact(place, response.id.with(index), Sense::click());
            let chosen = *self.chosen == index;
            hit.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, label));
            if hit.clicked() && !chosen {
                *self.chosen = index;
                response.mark_changed();
            }
            let ground = if chosen {
                t.color("muted")
            } else if hit.hovered() {
                t.color("hover")
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect(
                place,
                radius,
                ground,
                Stroke::new(1.0, t.color("input")),
                StrokeKind::Inside,
            );
            ui.painter().circle_filled(place.center(), 5.0, *color);
            focus_ring(ui.painter(), &t, place, radius, &hit);
            let _ = hit.on_hover_text(label.clone());
        }
        response
    }
}
