//! A time to look back at, after sokkel-ui's `PlaybackTimeline` (sokkel-design's
//! `playback-timeline` spec), on the run timeline's axis.

use egui::{
    Align, CornerRadius, Key, Layout, Modifiers, Rangef, Rect, Sense, Shape, Stroke, StrokeKind, TextWrapMode, Ui,
    UiBuilder, WidgetInfo, WidgetText, pos2, vec2,
};

use super::time_axis::{Axis, Clock, DAY, MINUTE, axis_share, paint_time_grid, paint_time_ticks, ticks_on};
use super::{Button, ButtonSize, ButtonVariant, IconButton};
use crate::{Icon, TextRole, Zone, code_font, tokens};

/// How near the live edge a drag lets go to return to live.
pub const LIVE_SNAP: f32 = 8.0;
/// How often playing moves the time on, in milliseconds.
const FRAME: i64 = 250;
/// How many steps Page Up and Page Down move.
const PAGE: i64 = 10;
/// The strip's and the ticks' rows' height.
const ROW: f32 = 32.0;

/// The words a playback timeline says.
#[derive(Clone, Debug)]
pub struct PlaybackTimelineWords {
    /// The live button's word, the readout's while live, and the live edge's chip.
    pub live: String,
    /// The live button's tooltip while playing back, saying a press returns to live.
    pub go_live: String,
    pub play: String,
    pub pause: String,
    pub step_back: String,
    pub step_forward: String,
    /// The playhead's name, as a slider, where no `label` names what is played back.
    pub position: String,
    /// The months' short names, January first, a day is written with on the ticks and the readout.
    pub months: [String; 12],
    /// How a day is written: `{month} {day}` (Nov 20), or a language's own order (`{day}. {month}`).
    pub day: String,
}

impl Default for PlaybackTimelineWords {
    fn default() -> Self {
        Self {
            live: "Live".into(),
            go_live: "Back to live".into(),
            play: "Play".into(),
            pause: "Pause".into(),
            step_back: "Step back".into(),
            step_forward: "Step forward".into(),
            position: "Time shown".into(),
            months: [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .map(String::from),
            day: "{month} {day}".into(),
        }
    }
}

/// What the timeline was asked this frame.
#[derive(Clone, Debug, Default)]
pub struct PlaybackTimelineResponse {
    /// The time a scrub, a step or playing moved to, or `Some(None)` on returning to live: the
    /// app holds it and gives it back as `value`.
    pub value: Option<Option<i64>>,
    /// Play or Pause pressed, or playing stopped at the live edge.
    pub playing: Option<bool>,
}

/// The time a point `x` along an axis `width` wide stands for, or `None` for live: at or past the
/// live edge, or within `snap` of it.
pub fn scrub_time(x: f32, width: f32, from: i64, to: i64, live: i64, snap: f32) -> Option<i64> {
    if width <= 0.0 {
        return None;
    }
    let at = from + ((x.clamp(0.0, width) / width) as f64 * (to - from) as f64) as i64;
    let live_x = ((live - from) as f64 / (to - from).max(1) as f64) as f32 * width;
    if at >= live || live_x - x <= snap {
        return None;
    }
    Some(at.max(from))
}

/// A time moved by `by` milliseconds and held between the axis's start and the live edge, past
/// which it is live (`None`).
pub fn step_time(value: Option<i64>, by: i64, from: i64, live: i64) -> Option<i64> {
    let next = value.unwrap_or(live) + by;
    if next >= live { None } else { Some(next.max(from)) }
}

/// The readout's time: `Nov 20, 12:30:00` on the clock `offset` ahead of UTC.
pub fn playback_readout(at: i64, offset: i64) -> String {
    readout_on(at, &Clock::fixed(offset))
}

/// The readout's time on `clock`.
fn readout_on(at: i64, clock: &Clock) -> String {
    let wall = at + clock.offset_at(at);
    let seconds = wall.rem_euclid(DAY) / 1000;
    format!(
        "{}, {:02}:{:02}:{:02}",
        clock.day_of(at),
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// A time to look back at, after sokkel-ui's `PlaybackTimeline`, such as a map's tracks an hour
/// ago: a box on the card with a bar of Step back, Play or Pause and Step forward, the readout (Live,
/// or the time shown) and the Live button; under it the run timeline's axis, a 32 strip of the
/// activity's bars over the ticks' lines and the live edge's, and the ticks' labels with the live
/// chip, and a playhead at the time shown to drag or move with the keys. The time is held by the
/// app (`value`, `None` while live) and the response says where it moved.
pub struct PlaybackTimeline<'a> {
    id: egui::Id,
    from: i64,
    to: i64,
    live: Option<i64>,
    value: Option<i64>,
    playing: Option<bool>,
    rate: f64,
    step: i64,
    activity: &'a [f64],
    label: Option<String>,
    offset: i64,
    zone: Option<Zone>,
    words: PlaybackTimelineWords,
}

impl<'a> PlaybackTimeline<'a> {
    /// An axis over `span` (from, to, in milliseconds since the epoch) showing `value`, or the live
    /// edge while it is `None`.
    pub fn new(id: impl egui::AsIdSalt, span: (i64, i64), value: Option<i64>) -> Self {
        Self {
            id: egui::Id::unique(id),
            from: span.0,
            to: span.1,
            live: None,
            value,
            playing: None,
            rate: 60.0,
            step: MINUTE,
            activity: &[],
            label: None,
            offset: 0,
            zone: None,
            words: PlaybackTimelineWords::default(),
        }
    }

    /// The live edge, `to` by default; nothing is played back past it.
    pub fn live(mut self, live: i64) -> Self {
        self.live = Some(live);
        self
    }

    /// Whether it plays, held by the app; without it the timeline holds it itself.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = Some(playing);
        self
    }

    /// How many times real time playing runs: 60, the default, plays a minute a second.
    pub fn rate(mut self, rate: f64) -> Self {
        self.rate = rate;
        self
    }

    /// How far a step moves, in milliseconds: a minute by default.
    pub fn step(mut self, step: i64) -> Self {
        self.step = step.max(1);
        self
    }

    /// Counts in bins of one size from `from` to `to`, drawn as the strip's bars.
    pub fn activity(mut self, activity: &'a [f64]) -> Self {
        self.activity = activity;
        self
    }

    /// What is played back ("Harbor watch"), naming the playhead.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The clock the ticks and the readout read, this far ahead of UTC all year; [`zone`](Self::zone)
    /// takes its place.
    pub fn offset(mut self, offset: i64) -> Self {
        self.offset = offset;
        self
    }

    /// The zone whose clock the ticks and the readout read, as the web's `timeZone`: a day's tick
    /// at its midnight and the readout on its clock, a change of its offset inside the axis
    /// followed.
    pub fn zone(mut self, zone: Zone) -> Self {
        self.zone = Some(zone);
        self
    }

    pub fn words(mut self, words: PlaybackTimelineWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> PlaybackTimelineResponse {
        let t = tokens(ui.ctx());
        let mut out = PlaybackTimelineResponse::default();
        let clock = Clock {
            zone: self.zone.as_ref(),
            offset: self.offset,
            day: Some((&self.words.months, &self.words.day)),
        };
        let from = self.from;
        let to = self.to.max(from + 1);
        let live = self.live.unwrap_or(to).min(to);
        let mut value = self.value;
        let playing_key = self.id.with("playing");
        let frame_key = self.id.with("frame");
        let pointer_key = self.id.with("pointer-focus");
        let held = self
            .playing
            .unwrap_or_else(|| ui.data(|d| d.get_temp(playing_key)).unwrap_or(false));
        let mut playing = held && value.is_some();
        let set_playing = |ui: &Ui, next: bool, out: &mut PlaybackTimelineResponse| {
            if self.playing.is_none() {
                ui.data_mut(|d| d.insert_temp(playing_key, next));
            }
            out.playing = Some(next);
        };

        let width = ui.available_width();
        let origin = ui.cursor().min;
        let border = t.color("border");
        let ground = ui.painter().add(Shape::Noop);
        let inner_left = origin.x + 1.0;
        let inner_right = origin.x + width - 1.0;

        // the bar: the controls, the readout and the Live button
        let side = super::finger_tall(ui.ctx(), &t, t.density("control-sm"));
        let bar = Rect::from_min_max(
            pos2(inner_left + 8.0, origin.y + 1.0 + 4.0),
            pos2(inner_right - 8.0, origin.y + 1.0 + 4.0 + side),
        );
        let mut moved: Option<Option<i64>> = None;
        let mut toggle = false;
        let is_live = value.is_none();
        let mut bar_ui = ui.new_child(
            UiBuilder::new()
                .id_salt(self.id.with("bar"))
                .max_rect(bar)
                .layout(Layout::left_to_right(Align::Center)),
        );
        bar_ui.spacing_mut().item_spacing.x = 4.0;
        if bar_ui
            .add(IconButton::new(Icon::StepBack, &self.words.step_back))
            .clicked()
        {
            moved = Some(step_time(value, -self.step, from, live));
        }
        let (icon, word) = if playing {
            (Icon::Pause, &self.words.pause)
        } else {
            (Icon::Play, &self.words.play)
        };
        if bar_ui.add(IconButton::new(icon, word).enabled(!is_live)).clicked() {
            toggle = true;
        }
        if bar_ui
            .add(IconButton::new(Icon::StepForward, &self.words.step_forward).enabled(!is_live))
            .clicked()
        {
            moved = Some(step_time(value, self.step, from, live));
        }
        let readout_left = bar_ui.cursor().left();
        bar_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let good = t.color("good");
            let button = Button::new(&self.words.live)
                .size(ButtonSize::Sm)
                .variant(if is_live {
                    ButtonVariant::Ghost
                } else {
                    ButtonVariant::Outline
                })
                .pressed(is_live)
                .dot(if is_live { good } else { t.color("faint") }, is_live);
            let mut pressed = ui.add(button);
            if !is_live {
                pressed = super::tooltip(pressed, self.words.go_live.clone());
            }
            if pressed.clicked() {
                moved = Some(None);
            }
            // the readout, in the room left between the controls and the Live button
            let room = Rect::from_min_max(
                pos2(readout_left, bar.top()),
                pos2(ui.cursor().right() - 4.0, bar.bottom()),
            );
            if room.width() > 8.0 {
                let shown = value.unwrap_or(live);
                let said = if is_live {
                    self.words.live.clone()
                } else {
                    readout_on(shown, &clock)
                };
                let font = code_font(ui.ctx(), &t, TextRole::Help);
                let galley = WidgetText::from(egui::RichText::new(&said).font(font.clone())).into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    room.width() - 8.0,
                    font,
                );
                let at = pos2(room.left() + 4.0, room.center().y - galley.size().y / 2.0);
                let readout = ui.interact(
                    Rect::from_min_size(at, galley.size()),
                    self.id.with("readout"),
                    Sense::hover(),
                );
                readout.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &said));
                let ink = if is_live {
                    t.color("good-ink")
                } else {
                    t.color("foreground")
                };
                ui.painter().galley(at, galley, ink);
            }
        });
        let rule_y = bar.bottom() + 4.0;
        ui.painter()
            .hline(inner_left..=inner_right, rule_y + 0.5, Stroke::new(1.0, border));

        // the axis: the strip over the ticks, 12 in from either side, 8 below the bar
        let axis_rect = Rect::from_min_max(
            pos2(inner_left + 12.0, rule_y + 1.0 + 8.0),
            pos2(
                (inner_right - 12.0).max(inner_left + 13.0),
                rule_y + 1.0 + 8.0 + ROW * 2.0,
            ),
        );
        let strip = Rect::from_min_size(axis_rect.min, vec2(axis_rect.width(), ROW));
        let axis = Axis {
            from,
            to,
            x: axis_rect.x_range(),
        };
        let (tick, ticks) = ticks_on(from, to, axis_rect.width(), &clock);
        let head_id = self.id.with("head");

        let pressed = ui.interact(axis_rect, self.id.with("axis"), Sense::click_and_drag());
        if let Some(pointer) = pressed.interact_pointer_pos()
            && (pressed.is_pointer_button_down_on() || pressed.dragged())
        {
            moved = Some(scrub_time(
                pointer.x - axis_rect.left(),
                axis_rect.width(),
                from,
                to,
                live,
                LIVE_SNAP,
            ));
            // the playhead takes the focus, so the keys go on from where the press left it
            if !ui.memory(|m| m.has_focus(head_id)) {
                ui.memory_mut(|m| m.request_focus(head_id));
                ui.data_mut(|d| d.insert_temp(pointer_key, true));
            }
        }
        if pressed.hovered() || pressed.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        // the keys, while the playhead has focus
        if ui.memory(|m| m.has_focus(head_id)) {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    head_id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        tab: false,
                        escape: false,
                    },
                )
            });
            let key = ui.input_mut(|i| {
                let by_shift = |i: &mut egui::InputState, key: Key| {
                    if i.consume_key(Modifiers::SHIFT, key) {
                        Some(true)
                    } else if i.consume_key(Modifiers::NONE, key) {
                        Some(false)
                    } else {
                        None
                    }
                };
                for key in [Key::ArrowLeft, Key::ArrowDown, Key::ArrowRight, Key::ArrowUp] {
                    if let Some(shift) = by_shift(i, key) {
                        let by = if shift { tick } else { self.step };
                        let back = matches!(key, Key::ArrowLeft | Key::ArrowDown);
                        return Some(step_time(value, if back { -by } else { by }, from, live));
                    }
                }
                if i.consume_key(Modifiers::NONE, Key::PageDown) {
                    Some(step_time(value, -self.step * PAGE, from, live))
                } else if i.consume_key(Modifiers::NONE, Key::PageUp) {
                    Some(step_time(value, self.step * PAGE, from, live))
                } else if i.consume_key(Modifiers::NONE, Key::Home) {
                    Some(Some(from))
                } else if i.consume_key(Modifiers::NONE, Key::End) {
                    Some(None)
                } else {
                    None
                }
            });
            if key.is_some() || ui.input(|i| i.key_pressed(Key::Tab)) {
                ui.data_mut(|d| d.insert_temp(pointer_key, false));
            }
            if let Some(next) = key {
                moved = Some(next);
            }
        } else {
            ui.data_mut(|d| d.insert_temp(pointer_key, false));
        }

        // playing moves the time on a frame at a time, and stops at the live edge
        if toggle {
            playing = !playing;
            set_playing(ui, playing, &mut out);
        }
        if let Some(next) = moved {
            if next != value {
                out.value = Some(next);
                value = next;
            }
            if next.is_none() && playing {
                playing = false;
                set_playing(ui, false, &mut out);
            }
        }
        let now = ui.input(|i| i.time);
        if playing && let Some(at) = value {
            let last: f64 = ui.data(|d| d.get_temp(frame_key)).unwrap_or(now);
            let frame = FRAME as f64 / 1000.0;
            if now - last >= frame {
                let next = at + (FRAME as f64 * self.rate) as i64;
                if next >= live {
                    out.value = Some(None);
                    value = None;
                    set_playing(ui, false, &mut out);
                    ui.data_mut(|d| d.remove::<f64>(frame_key));
                } else {
                    out.value = Some(Some(next));
                    value = Some(next);
                    ui.data_mut(|d| d.insert_temp(frame_key, now));
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(FRAME as u64));
                }
            } else {
                ui.data_mut(|d| d.insert_temp(frame_key, last));
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(frame - (now - last)));
            }
        } else {
            ui.data_mut(|d| d.remove::<f64>(frame_key));
        }
        let is_live = value.is_none();
        let shown = value.unwrap_or(live);

        // the strip: the ticks' lines, the activity's bars, the hatch past the live edge and its line
        let painter = ui.painter().with_clip_rect(strip.intersect(ui.clip_rect()));
        painter.rect_filled(strip, t.radius("mini"), t.color_at("muted", 0.5));
        paint_time_grid(&painter, &t, axis, strip.y_range(), &ticks, None);
        if !self.activity.is_empty() {
            let tallest = self
                .activity
                .iter()
                .copied()
                .filter(|c| c.is_finite())
                .fold(1.0_f64, f64::max);
            let bins = self.activity.len() as f32;
            let bin = strip.width() / bins;
            for (index, count) in self.activity.iter().enumerate() {
                let count = if count.is_finite() { count.max(0.0) } else { 0.0 };
                if count <= 0.0 {
                    continue;
                }
                let height = (count / tallest) as f32 * strip.height();
                let left = strip.left() + (index as f32 + 0.1) * bin;
                let start = from + ((to - from) as f64 * index as f64 / bins as f64) as i64;
                let fill = if start <= shown {
                    t.color_at("primary", 0.55)
                } else {
                    t.color_at("muted-foreground", 0.3)
                };
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(left, strip.bottom() - height),
                        pos2(left + bin * 0.8, strip.bottom()),
                    ),
                    CornerRadius::ZERO,
                    fill,
                );
            }
        }
        if live < to {
            let live_x = axis.x_of(live);
            let hatch = painter.with_clip_rect(Rect::from_min_max(pos2(live_x, strip.top()), strip.max));
            let mut x = live_x - strip.height();
            while x < strip.right() {
                hatch.line_segment(
                    [pos2(x, strip.bottom()), pos2(x + strip.height(), strip.top())],
                    Stroke::new(1.0, border),
                );
                x += 6.0;
            }
        }
        paint_time_grid(&painter, &t, axis, strip.y_range(), &[], Some(live));

        // the ticks' labels and the live chip
        paint_time_ticks(
            ui,
            &t,
            axis,
            Rangef::new(strip.bottom(), axis_rect.bottom()),
            &ticks,
            tick,
            &clock,
            Some((live, &self.words.live)),
        );

        // the playhead: a 2 line down the strip and a 10 knob at its top, edged 2 in card
        let head_x = axis.x.min + axis_share(shown, from, to) * axis.x.span();
        let head = Rect::from_center_size(pos2(head_x, strip.center().y), vec2(12.0, ROW));
        let slider = ui.interact(head, head_id, Sense::focusable_noninteractive());
        let name = self.label.clone().unwrap_or_else(|| self.words.position.clone());
        let said = if is_live {
            self.words.live.clone()
        } else {
            readout_on(shown, &clock)
        };
        slider.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::Slider, true, &name);
            info.value = Some(shown as f64);
            info.current_text_value = Some(said.clone());
            info
        });
        let ink = if is_live {
            t.color("good")
        } else {
            t.color("foreground")
        };
        let painter = ui.painter();
        painter.rect_filled(
            Rect::from_center_size(pos2(head_x, strip.center().y), vec2(2.0, ROW)),
            CornerRadius::ZERO,
            ink,
        );
        let knob = pos2(head_x, strip.top() - 4.0 + 5.0);
        painter.circle_filled(knob, 7.0, t.color("card"));
        painter.circle_filled(knob, 5.0, ink);
        let by_pointer: bool = ui.data(|d| d.get_temp(pointer_key)).unwrap_or(false);
        if slider.has_focus() && !by_pointer {
            let width = t.length("focus-ring-width");
            let offset = t.length("focus-ring-offset");
            painter.rect_stroke(
                head.expand(offset),
                t.radius("mini"),
                Stroke::new(width, t.color("ring")),
                StrokeKind::Outside,
            );
        }

        // the box
        let rect = Rect::from_min_max(origin, pos2(origin.x + width, axis_rect.bottom() + 1.0));
        ui.painter()
            .set(ground, Shape::rect_filled(rect, t.radius("surface"), t.color("card")));
        ui.painter()
            .rect_stroke(rect, t.radius("surface"), Stroke::new(1.0, border), StrokeKind::Inside);
        ui.allocate_rect(rect, Sense::hover());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scrub_near_the_live_edge_is_live() {
        assert_eq!(scrub_time(50.0, 100.0, 0, 1000, 1000, LIVE_SNAP), Some(500));
        assert_eq!(scrub_time(93.0, 100.0, 0, 1000, 1000, LIVE_SNAP), None);
        assert_eq!(scrub_time(-5.0, 100.0, 0, 1000, 1000, LIVE_SNAP), Some(0));
    }

    #[test]
    fn a_step_is_held_to_the_axis_and_live_past_it() {
        assert_eq!(step_time(None, -60, 0, 1000), Some(940));
        assert_eq!(step_time(Some(950), 60, 0, 1000), None);
        assert_eq!(step_time(Some(30), -60, 0, 1000), Some(0));
    }

    #[test]
    fn the_readout_says_the_day_and_the_time() {
        let at = 1_795_177_800_000; // 2026-11-20T12:30:00Z
        assert_eq!(playback_readout(at, 0), "Nov 20, 12:30:00");
    }
}
