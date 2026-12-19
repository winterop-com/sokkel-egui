//! A time axis's parts, after sokkel-ui's `time-axis` (`TimeTicks`, `TimeGrid` and
//! `lib/time-axis`): the ticks that fit a width on a zone's clock, their labels with a marked
//! time's chip, and their lines down a lane. `RunTimeline` and `PlaybackTimeline` both draw their
//! axis with them.

use egui::{Rangef, Rect, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};

use crate::{Day, Tokens, Zone, mono_font, mono_small_size};

pub(crate) const MINUTE: i64 = 60_000;
pub(crate) const HOUR: i64 = 60 * MINUTE;
pub(crate) const DAY: i64 = 24 * HOUR;

/// The steps ticks are placed at, from the finest.
const STEPS: [i64; 12] = [
    15 * MINUTE,
    30 * MINUTE,
    HOUR,
    2 * HOUR,
    3 * HOUR,
    6 * HOUR,
    12 * HOUR,
    DAY,
    2 * DAY,
    3 * DAY,
    7 * DAY,
    14 * DAY,
];
/// The least room a tick's label takes.
const TICK_ROOM: f32 = 64.0;
/// How far a tick's label stays from the mark's, so the two never overlap.
const MARK_ROOM: f32 = 40.0;

/// The clock an axis reads: a zone's, whose offset may change inside the axis, or a fixed offset
/// ahead of UTC; and how it writes a day, with the month's short name.
pub(crate) struct Clock<'a> {
    pub zone: Option<&'a Zone>,
    pub offset: i64,
    /// The months' short names, January first, and the day's form (`{month} {day}`).
    pub day: Option<(&'a [String; 12], &'a str)>,
}

impl<'a> Clock<'a> {
    /// A clock `offset` ahead of UTC, writing a day in English.
    pub fn fixed(offset: i64) -> Self {
        Self {
            zone: None,
            offset,
            day: None,
        }
    }

    /// How far the clock runs ahead of UTC at `at`.
    pub fn offset_at(&self, at: i64) -> i64 {
        self.zone.map_or(self.offset, |zone| zone.offset_at(at))
    }

    /// The day `at` falls on, on this clock: `Nov 20`.
    pub fn day_of(&self, at: i64) -> String {
        let day = Day((at + self.offset_at(at)).div_euclid(DAY) as i32);
        match self.day {
            Some((months, form)) => {
                let (_, month, date) = day.ymd();
                form.replace("{month}", &months[month as usize - 1])
                    .replace("{day}", &date.to_string())
            }
            None => day.short(),
        }
    }
}

/// The ticks along an axis from `from` to `to` that fit `width`: the step and each tick's time,
/// on a clock `offset` ahead of UTC.
pub fn timeline_ticks(from: i64, to: i64, width: f32, offset: i64) -> (i64, Vec<i64>) {
    ticks_on(from, to, width, &Clock::fixed(offset))
}

/// The ticks on `clock`, as the web's `timelineTicks`: stepped from the clock's offset at `from`,
/// a step of a day or more landing on the clock's midnight even across a change of its offset.
pub(crate) fn ticks_on(from: i64, to: i64, width: f32, clock: &Clock) -> (i64, Vec<i64>) {
    let span = (to - from).max(1);
    let most = ((width / TICK_ROOM).floor() as i64).max(2);
    let step = STEPS
        .iter()
        .copied()
        .find(|candidate| span as f64 / *candidate as f64 <= most as f64)
        .unwrap_or(STEPS[STEPS.len() - 1]);
    let offset = clock.offset_at(from);
    let mut ticks = Vec::new();
    let mut at = ((from + offset) as f64 / step as f64).ceil() as i64 * step - offset;
    while at <= to {
        ticks.push(if step >= DAY {
            at + offset - clock.offset_at(at)
        } else {
            at
        });
        at += step;
    }
    (step, ticks)
}

/// The share of the axis a time stands at, from 0 to 1, held to it.
pub(crate) fn axis_share(at: i64, from: i64, to: i64) -> f32 {
    ((at - from) as f64 / (to - from).max(1) as f64).clamp(0.0, 1.0) as f32
}

/// A tick's label: the day (`Nov 17`) at the clock's midnight or for a step of a day or more, else
/// the time (`14:00`) on a 24-hour clock.
#[cfg(test)]
pub(crate) fn tick_label(at: i64, step: i64, offset: i64) -> String {
    label_on(at, step, &Clock::fixed(offset))
}

/// A tick's label on `clock`.
pub(crate) fn label_on(at: i64, step: i64, clock: &Clock) -> String {
    let wall = at + clock.offset_at(at);
    if wall.rem_euclid(DAY) == 0 || step >= DAY {
        clock.day_of(at)
    } else {
        let minutes = wall.rem_euclid(DAY) / MINUTE;
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

/// An axis's span in time and where it is drawn across.
#[derive(Clone, Copy)]
pub(crate) struct Axis {
    pub from: i64,
    pub to: i64,
    pub x: Rangef,
}

impl Axis {
    pub fn x_of(&self, at: i64) -> f32 {
        self.x.min + axis_share(at, self.from, self.to) * self.x.span()
    }
}

/// The labels along `row`, each in the code face at `text.2xs` in `muted-foreground` centered on
/// its tick, and `mark`'s word on a primary chip in capitals; a label within 2 percent of either
/// end or too near the mark is left out. A mark at either end keeps its chip inside the axis, the
/// whole chip on one side of it, and labels on that side keep further off.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_time_ticks(
    ui: &Ui,
    t: &Tokens,
    axis: Axis,
    row: Rangef,
    ticks: &[i64],
    step: i64,
    clock: &Clock,
    mark: Option<(i64, &str)>,
) {
    let tiny = t.text("2xs");
    let size = mono_small_size(t, tiny.size);
    let label_font = mono_font(ui.ctx(), size, tiny.weight);
    let muted = t.color("muted-foreground");
    let middle = row.center();
    let width = axis.x.span();
    let mark_share = mark
        .filter(|(at, _)| *at >= axis.from && *at <= axis.to)
        .map(|(at, _)| axis_share(at, axis.from, axis.to));
    let pinned_end = mark_share.is_some_and(|s| s > 0.97);
    let pinned_start = mark_share.is_some_and(|s| s < 0.03);
    let clear = |share: f32| {
        let Some(mark) = mark_share else { return true };
        let apart = (share - mark) * width;
        let room = if (pinned_end && apart < 0.0) || (pinned_start && apart > 0.0) {
            MARK_ROOM * 1.5
        } else {
            MARK_ROOM
        };
        apart.abs() > room
    };
    let painter = ui.painter();
    for tick in ticks {
        let share = axis_share(*tick, axis.from, axis.to);
        if share <= 0.02 || share >= 0.98 || !clear(share) {
            continue;
        }
        painter.text(
            pos2(axis.x_of(*tick), middle),
            egui::Align2::CENTER_CENTER,
            label_on(*tick, step, clock),
            label_font.clone(),
            muted,
        );
    }
    if let (Some(share), Some((_, word))) = (mark_share, mark) {
        let chip_font = mono_font(ui.ctx(), size, 500.0);
        let galley = WidgetText::from(egui::RichText::new(word.to_uppercase()).font(chip_font.clone())).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            chip_font,
        );
        let x = axis.x.min + share * width;
        let chip_width = galley.size().x + 8.0;
        let left = if pinned_end {
            x - chip_width
        } else if pinned_start {
            x
        } else {
            x - chip_width / 2.0
        };
        let chip = Rect::from_min_size(pos2(left, middle - 8.0), vec2(chip_width, 16.0));
        painter.rect_filled(chip, t.radius("mini"), t.color("primary"));
        painter.galley(
            pos2(chip.left() + 4.0, chip.center().y - galley.size().y / 2.0),
            galley,
            t.color("primary-foreground"),
        );
    }
}

/// The ticks' lines down `lane`, 1 wide in `border`, and `mark`'s line in `primary` over them.
pub(crate) fn paint_time_grid(
    painter: &egui::Painter,
    t: &Tokens,
    axis: Axis,
    lane: Rangef,
    ticks: &[i64],
    mark: Option<i64>,
) {
    for tick in ticks {
        let x = axis.x_of(*tick);
        painter.vline(x.round() + 0.5, lane, Stroke::new(1.0, t.color("border")));
    }
    if let Some(at) = mark.filter(|at| *at >= axis.from && *at <= axis.to) {
        painter.vline(axis.x_of(at), lane, Stroke::new(1.0, t.color("primary")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_name_the_day_at_midnight_and_the_time_between() {
        assert_eq!(tick_label(0, HOUR, 0), "Jan 1");
        assert_eq!(tick_label(14 * HOUR, HOUR, 0), "14:00");
        assert_eq!(tick_label(14 * HOUR, DAY, 0), "Jan 1");
        assert_eq!(tick_label(23 * HOUR, HOUR, HOUR), "Jan 2");
    }

    #[test]
    fn a_days_ticks_land_on_the_zones_midnight_across_a_change_of_its_offset() {
        // an hour ahead of UTC until the third day, two after
        let zone = Zone::with_rules("Test/Shift", |at| if at < 2 * DAY { HOUR } else { 2 * HOUR });
        let clock = Clock {
            zone: Some(&zone),
            offset: 0,
            day: None,
        };
        let (step, ticks) = ticks_on(0, 5 * DAY, 150.0, &clock);
        assert!(step >= DAY);
        for tick in ticks {
            assert_eq!(
                (tick + clock.offset_at(tick)).rem_euclid(DAY),
                0,
                "a tick at the zone's midnight"
            );
        }
        assert_eq!(label_on(2 * DAY - HOUR, HOUR, &clock), "Jan 3");
    }

    #[test]
    fn six_hours_over_six_hundred_take_hourly_ticks() {
        let (step, ticks) = timeline_ticks(0, 6 * HOUR, 600.0, 0);
        assert_eq!(step, HOUR);
        assert_eq!(ticks.len(), 7);
    }
}
