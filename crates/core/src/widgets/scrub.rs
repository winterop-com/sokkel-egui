//! A drag sideways that changes a number, after sokkel-ui's `useScrub`: a number field's label, a
//! property row's label and a vector field's axis tags are such handles.

use egui::{CursorIcon, Id, Response, Ui};

/// How far, in pixels, a press must travel before it counts as a scrub, so a click on the handle
/// stays a click (`SCRUB_SLOP`).
pub const SCRUB_SLOP: f32 = 3.0;

/// How a drag on a scrub handle moves a number: a `step` a pixel and the grid the value falls on,
/// kept within `min` and `max`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrubRange {
    pub step: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl ScrubRange {
    pub fn new(step: f64) -> Self {
        Self {
            step,
            min: None,
            max: None,
        }
    }

    fn clamp(&self, value: f64) -> f64 {
        let value = self.min.map_or(value, |m| value.max(m));
        self.max.map_or(value, |m| value.min(m))
    }
}

/// How many decimals a number is written with.
fn decimals(value: f64) -> i32 {
    let written = format!("{value}");
    written.find('.').map_or(0, |point| (written.len() - point - 1) as i32)
}

/// Where a scrub stands after a drag of `pixels`: one step a pixel, a tenth of a step with `fine`,
/// kept within the bounds, as the web's `scrubBy`. Not on the step grid yet; [`scrubbed`] puts it
/// there.
pub fn scrub_by(at: f64, pixels: f64, range: ScrubRange, fine: bool) -> f64 {
    let unit = if fine { range.step / 10.0 } else { range.step };
    range.clamp(at + pixels * unit)
}

/// The value a scrub at `at` gives, as the web's `scrubbed`: on the grid of steps from `min` (or
/// 0), of a tenth of `step` with `fine`, written with no more decimals than the step has, and kept
/// within the bounds; at a bound it is the bound, so a drag to the end reaches it.
pub fn scrubbed(at: f64, range: ScrubRange, fine: bool) -> f64 {
    if let Some(max) = range.max.filter(|max| at >= *max) {
        return max;
    }
    if let Some(min) = range.min.filter(|min| at <= *min) {
        return min;
    }
    let unit = if fine { range.step / 10.0 } else { range.step };
    let origin = range.min.unwrap_or(0.0);
    let places = (decimals(range.step) + i32::from(fine)).max(decimals(origin));
    let on_grid = origin + ((at - origin) / unit).round() * unit;
    let scale = 10f64.powi(places);
    range.clamp((on_grid * scale).round() / scale)
}

/// A drag under way on a handle.
#[derive(Clone, Copy, Debug)]
struct Drag {
    x: f32,
    at: f64,
    last: f64,
    moved: bool,
}

/// What a scrub handle did this frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Scrub {
    /// The value the drag reached this frame, when it moved the number.
    pub value: Option<f64>,
    /// A drag moved past the slop on this press: the click that ends it is not a click.
    pub moved: bool,
}

/// Makes `handle` (sensing clicks and drags) a scrub handle over `value`: a sideways arrow under
/// the pointer, and a press moved past [`SCRUB_SLOP`] sideways turns each pixel into a step, a
/// tenth of one with Shift, as the web's `useScrub`.
pub(crate) fn scrub(ui: &Ui, handle: &Response, value: Option<f64>, range: ScrubRange) -> Scrub {
    let key = handle.id.with("sokkel-scrub");
    let held: Option<Drag> = ui.data(|d| d.get_temp(key));
    if handle.hovered() || held.is_some_and(|d| d.moved) {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if !handle.is_pointer_button_down_on() {
        if held.is_some() {
            ui.data_mut(|d| d.remove::<Drag>(key));
        }
        return Scrub {
            value: None,
            moved: held.is_some_and(|d| d.moved),
        };
    }
    let (origin, now, fine) = ui.input(|i| (i.pointer.press_origin(), i.pointer.interact_pos(), i.modifiers.shift));
    let mut drag = held.unwrap_or_else(|| {
        let at = range.clamp(value.unwrap_or(0.0));
        Drag {
            x: origin.or(now).map_or(0.0, |p| p.x),
            at,
            last: at,
            moved: false,
        }
    });
    let mut out = Scrub::default();
    if let Some(now) = now {
        let pixels = now.x - drag.x;
        if drag.moved || pixels.abs() >= SCRUB_SLOP {
            drag.moved = true;
            drag.x = now.x;
            drag.at = scrub_by(drag.at, f64::from(pixels), range, fine);
            let next = scrubbed(drag.at, range, fine);
            if next != drag.last {
                drag.last = next;
                out.value = Some(next);
            }
        }
    }
    out.moved = drag.moved;
    ui.data_mut(|d| d.insert_temp(key, drag));
    out
}

/// Where a property row hands a field in it its label as a scrub handle: the rows being drawn, the
/// innermost last.
pub(crate) fn rows_id() -> Id {
    Id::unique("sokkel-property-rows")
}

/// The label of the property row a field is drawn in, as a scrub handle, telling the row it is one:
/// `None` outside a row.
pub(crate) fn row_handle(ui: &Ui) -> Option<Response> {
    let row: Id = ui.data(|d| d.get_temp::<Vec<Id>>(rows_id()))?.last().copied()?;
    ui.data_mut(|d| d.insert_temp(row.with("scrubs"), true));
    ui.data(|d| d.get_temp::<Response>(row.with("label")))
}

/// Tells the property row a control is drawn in that the control takes a press on its label, and
/// whether its label was pressed: the first such control in the row takes the focus, as the web's
/// label does for the input it names. `false` outside a row.
pub(crate) fn row_focus(ui: &Ui) -> bool {
    let Some(row) = ui
        .data(|d| d.get_temp::<Vec<Id>>(rows_id()))
        .and_then(|rows| rows.last().copied())
    else {
        return false;
    };
    ui.data_mut(|d| {
        d.insert_temp(row.with("focusable"), true);
        d.remove_temp::<bool>(row.with("focus")).unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::{ScrubRange, scrub_by, scrubbed};

    #[test]
    fn a_scrub_lands_on_the_step_grid_within_the_bounds() {
        let range = ScrubRange {
            step: 0.1,
            min: Some(0.0),
            max: Some(1.0),
        };
        assert_eq!(scrubbed(scrub_by(0.5, 3.0, range, false), range, false), 0.8);
        assert_eq!(scrubbed(scrub_by(0.5, 3.0, range, true), range, true), 0.53);
        assert_eq!(scrubbed(scrub_by(0.5, 40.0, range, false), range, false), 1.0);
        assert_eq!(scrubbed(scrub_by(0.5, -40.0, range, false), range, false), 0.0);
        let free = ScrubRange::new(1.0);
        assert_eq!(scrubbed(scrub_by(2.0, -5.0, free, false), free, false), -3.0);
        assert_eq!(scrubbed(12.4, free, false), 12.0);
    }
}
