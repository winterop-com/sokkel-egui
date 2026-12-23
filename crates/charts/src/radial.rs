//! The kinds drawn round a middle, as sokkel-ui's `radar`, `rose`, `gauge` and `rings` kinds draw
//! them with ECharts: spokes and polygons, wedges round a clock, a figure on a dial, and rings
//! filling toward their figures. Each reads the rows of a [`ChartSpec`] and draws with the painter
//! in the chart tokens.

use std::sync::Arc;

use egui::{
    Align2, Color32, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2,
};
use sokkel_egui::{TextRole, Tokens, Weight};

use crate::SERIES_ORDER;
use crate::data::{aggregate, aggregate_at, distinct, label_of, number_of};
use crate::kinds::{ChartSpec, GaugeDial, axis_font, grid_color, small_font, token_color, value_ticks_in};
use crate::look::{self, TipRow};

/// A round number at or above `value`, whole steps of 1, 2, 2.5, 5 or 10 times a power of ten
/// about a fifth of it, as the web's `niceCeil`.
pub(crate) fn nice_ceil(value: f64) -> f64 {
    if value <= 0.0 || !value.is_finite() {
        return 1.0;
    }
    let step = nice_step(value / 5.0);
    (value / step - 1e-9).ceil() * step
}

/// The step nearest `raw` by ratio of 1, 2, 2.5, 5 and 10 times a power of ten, as the web's
/// `niceStep`.
fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let power = 10f64.powf(raw.log10().floor());
    let far = |factor: f64| (raw / power / factor).ln().abs();
    let best = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .fold(1.0, |best, factor| if far(factor) < far(best) { factor } else { best });
    best * power
}

/// A point `r` from `center` at `degrees`, counted as ECharts counts them: from three o'clock,
/// counterclockwise.
fn polar(center: Pos2, r: f32, degrees: f32) -> Pos2 {
    let a = degrees.to_radians();
    pos2(center.x + r * a.cos(), center.y - r * a.sin())
}

/// The angle of `at` round `center`, as [`polar`] counts it, from 0 to 360.
fn angle_of(center: Pos2, at: Pos2) -> f32 {
    let degrees = (center.y - at.y).atan2(at.x - center.x).to_degrees();
    if degrees < 0.0 { degrees + 360.0 } else { degrees }
}

/// A band from `inner` to `outer` round `center`, from `from` to `to` degrees, filled in `color`:
/// a bare mesh, which egui does not smooth, for a caller that strokes its edge ([`annulus_edge`])
/// or shades with it. A band on its own is an [`arc`].
fn annulus(center: Pos2, (inner, outer): (f32, f32), (from, to): (f32, f32), color: Color32) -> Shape {
    let steps = (((to - from).abs() / 3.0).ceil() as usize).max(2);
    let mut mesh = Mesh::default();
    for i in 0..=steps {
        let a = from + (to - from) * i as f32 / steps as f32;
        mesh.colored_vertex(polar(center, outer, a), color);
        mesh.colored_vertex(polar(center, inner, a), color);
    }
    for i in 0..steps as u32 {
        let k = i * 2;
        mesh.add_triangle(k, k + 1, k + 2);
        mesh.add_triangle(k + 1, k + 3, k + 2);
    }
    Shape::mesh(mesh)
}

/// An arc from `inner` to `outer` round `center`, from `from` to `to` degrees, in `color`: a line as
/// thick as the arc, whose edges egui smooths.
fn arc(center: Pos2, (inner, outer): (f32, f32), (from, to): (f32, f32), color: Color32) -> Shape {
    let sweep = (to - from).abs();
    if sweep < 0.01 {
        return Shape::Noop;
    }
    let steps = ((sweep / 3.0).ceil() as usize).max(2);
    let at = |i: usize| {
        polar(
            center,
            f32::midpoint(inner, outer),
            from + (to - from) * i as f32 / steps as f32,
        )
    };
    let stroke = Stroke::new(outer - inner, color);
    if sweep > 359.9 {
        Shape::closed_line((0..steps).map(at).collect(), stroke)
    } else {
        Shape::line((0..=steps).map(at).collect(), stroke)
    }
}

/// The edge of a band, as [`annulus`] fills it.
fn annulus_edge(center: Pos2, (inner, outer): (f32, f32), (from, to): (f32, f32), stroke: Stroke) -> Shape {
    let steps = (((to - from).abs() / 3.0).ceil() as usize).max(2);
    let at = |r: f32, i: usize| polar(center, r, from + (to - from) * i as f32 / steps as f32);
    let mut points: Vec<Pos2> = (0..=steps).map(|i| at(outer, i)).collect();
    points.extend((0..=steps).rev().map(|i| at(inner, i)));
    Shape::closed_line(points, stroke)
}

/// A figure written large in the middle of a chart, at `size` and the semibold weight.
fn figure(ui: &Ui, t: &Tokens, text: &str, size: f32) -> Arc<egui::Galley> {
    WidgetText::from(
        TextRole::Statistic
            .rich(t, text)
            .size(size)
            .variation("wght", t.weight(Weight::Semibold)),
    )
    .into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Statistic.font(t),
    )
}

/// Whether `at` is inside the polygon `points`.
fn inside(points: &[Pos2], at: Pos2) -> bool {
    let mut hit = false;
    let mut j = points.len().wrapping_sub(1);
    for i in 0..points.len() {
        let (a, b) = (points[i], points[j]);
        if (a.y > at.y) != (b.y > at.y) && at.x < (b.x - a.x) * (at.y - a.y) / (b.y - a.y) + a.x {
            hit = !hit;
        }
        j = i;
    }
    hit
}

/// A label set at the end of a spoke, its side facing out from the middle.
fn outward(degrees: f32) -> Align2 {
    let (x, y) = (degrees.to_radians().cos(), degrees.to_radians().sin());
    let h = if x > 0.1 {
        egui::Align::Min
    } else if x < -0.1 {
        egui::Align::Max
    } else {
        egui::Align::Center
    };
    let v = if y > 0.1 {
        egui::Align::Max
    } else if y < -0.1 {
        egui::Align::Min
    } else {
        egui::Align::Center
    };
    Align2([h, v])
}

/// A radar, as the web's `radar` kind: the categories of `x` as spokes from the top
/// counterclockwise, 68% of the room's half round a middle 52% down, `levels` rings (4) as polygons
/// or circles with `round`, in the grid's color; a polygon per series, 1.5 wide with points 4
/// across, faintly filled (14%) unless `fill` is none, a `dashed` series an outline alone. Every
/// spoke runs from 0 to `max` or a round number over the largest figure, save those `rims` ends
/// elsewhere. Under the pointer the polygon is emphasized, the others faded, and its figures said.
pub(crate) fn radar_chart(ui: &mut Ui, t: &Arc<Tokens>, spec: &ChartSpec, height: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let plain = ChartSpec {
        stack: None,
        ..spec.clone()
    };
    let Some(data) = plain.pivot() else {
        return response;
    };
    let n = data.categories.len();
    if n == 0 {
        return response;
    }
    let shown: Vec<(usize, &crate::Series)> = data
        .series
        .iter()
        .enumerate()
        .filter(|(_, s)| spec.shown(&s.name))
        .collect();
    let largest = shown
        .iter()
        .flat_map(|(_, s)| s.values.iter().flatten().copied())
        .fold(0.0, f64::max);
    let rim = spec.max.unwrap_or_else(|| nice_ceil(largest));
    let rims: Vec<f64> = data
        .categories
        .iter()
        .map(|name| {
            spec.rims
                .iter()
                .find(|(one, _)| one == name)
                .map_or(rim, |(_, end)| *end)
        })
        .collect();
    let center = pos2(rect.center().x, rect.top() + rect.height() * 0.52);
    let radius = rect.width().min(rect.height()) / 2.0 * 0.68;
    let angle = |i: usize| 90.0 + 360.0 * i as f32 / n as f32;
    let painter = ui.painter_at(rect);
    let grid = Stroke::new(1.0, grid_color(t));
    let levels = spec.levels.unwrap_or(4).max(1);
    for level in 1..=levels {
        let r = radius * level as f32 / levels as f32;
        if spec.round {
            painter.circle_stroke(center, r, grid);
        } else {
            let ring: Vec<Pos2> = (0..n).map(|i| polar(center, r, angle(i))).collect();
            painter.add(Shape::closed_line(ring, grid));
        }
    }
    let font = axis_font(t);
    for (i, name) in data.categories.iter().enumerate() {
        painter.line_segment([center, polar(center, radius, angle(i))], grid);
        painter.text(
            polar(center, radius + 6.0, angle(i)),
            outward(angle(i)),
            name,
            font.clone(),
            t.color("muted-foreground"),
        );
    }
    let polygons: Vec<Vec<Pos2>> = shown
        .iter()
        .map(|(_, s)| {
            (0..n)
                .map(|i| {
                    let value = s.values.get(i).copied().flatten().unwrap_or(0.0).max(0.0);
                    let share = if rims[i] > 0.0 { value / rims[i] } else { 0.0 };
                    polar(center, radius * share as f32, angle(i))
                })
                .collect()
        })
        .collect();
    let hovered = response
        .hover_pos()
        .and_then(|at| polygons.iter().rposition(|points| inside(points, at)))
        .or_else(|| {
            let named = spec.hovered.as_deref()?;
            shown.iter().position(|(_, s)| s.name == named)
        });
    for (k, ((index, series), points)) in shown.iter().zip(&polygons).enumerate() {
        let color = spec.color_of(t, &series.name, *index);
        let blurred = hovered.is_some_and(|h| h != k);
        let (line, area, point) = if blurred {
            (0.2, 0.04 / 0.14, 0.25)
        } else {
            (1.0, 1.0, 1.0)
        };
        let dashed = spec.dashed.contains(&series.name);
        if !dashed && spec.fill != Some(crate::Fill::None) {
            let fill = color.gamma_multiply(0.14 * area);
            let mut mesh = Mesh::default();
            mesh.colored_vertex(center, fill);
            for at in points {
                mesh.colored_vertex(*at, fill);
            }
            for i in 0..n as u32 {
                mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n as u32);
            }
            painter.add(Shape::mesh(mesh));
        }
        let stroke = Stroke::new(1.5, color.gamma_multiply(line));
        if dashed {
            let mut closed = points.clone();
            closed.push(points[0]);
            painter.extend(Shape::dashed_line(&closed, stroke, 5.0, 2.5));
        } else {
            painter.add(Shape::closed_line(points.clone(), stroke));
            for at in points {
                painter.circle_filled(*at, 2.0, color.gamma_multiply(point));
            }
        }
    }
    if let Some(k) = hovered
        && response.hover_pos().is_some()
    {
        let (_, series) = shown[k];
        let rows: Vec<(Color32, String, String)> = data
            .categories
            .iter()
            .enumerate()
            .map(|(i, name)| {
                (
                    Color32::TRANSPARENT,
                    name.clone(),
                    spec.written(series.values.get(i).copied().flatten()),
                )
            })
            .collect();
        look::tooltip(&response, t, &series.name, rows.into_iter().map(TipRow::from).collect());
    }
    response
}

/// A Nightingale rose, as the web's `rose` kind: the categories of `x` round a circle from the top
/// clockwise, each a wedge 92% of its share of the turn, as long as its figure from 6% to 80% of
/// the room's half; the series of `series` stacked outward in each, parted by the card. A single
/// series takes the color `colors` names for each category. Circles at the value axis' three
/// steps and lines between the categories in the grid's color, the rim in the border's, the
/// categories written outside it. Under the pointer the category is shaded and its figures said.
pub(crate) fn rose_chart(ui: &mut Ui, t: &Arc<Tokens>, spec: &ChartSpec, height: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let plain = ChartSpec {
        stack: None,
        ..spec.clone()
    };
    let Some(data) = plain.pivot() else {
        return response;
    };
    let n = data.categories.len();
    if n == 0 {
        return response;
    }
    let single = spec.series.is_none() && data.series.len() == 1;
    let shown: Vec<(usize, &crate::Series)> = data
        .series
        .iter()
        .enumerate()
        .filter(|(_, s)| spec.shown(&s.name))
        .collect();
    let total = |i: usize| -> f64 {
        shown
            .iter()
            .map(|(_, s)| s.values.get(i).copied().flatten().unwrap_or(0.0).max(0.0))
            .sum()
    };
    let largest = (0..n).map(total).fold(0.0, f64::max);
    let (_, end, step) = value_ticks_in(0.0, largest, false, 3, None);
    let center = pos2(rect.center().x, rect.top() + rect.height() * 0.52);
    let half = rect.width().min(rect.height()) / 2.0;
    let (r0, r1) = (half * 0.06, half * 0.8);
    let r_of = |v: f64| r0 + (r1 - r0) * (v / end).clamp(0.0, 1.0) as f32;
    let band = 360.0 / n as f32;
    // the first category's middle at the top, the rest on clockwise
    let start = |i: usize| 90.0 + band / 2.0 - band * i as f32;
    let painter = ui.painter_at(rect);
    let pointer = response.hover_pos();
    let hovered = pointer.filter(|at| at.distance(center) <= r1).map(|at| {
        let from_top = (start(0) - angle_of(center, at)).rem_euclid(360.0);
        ((from_top / band) as usize).min(n - 1)
    });
    if let Some(i) = hovered {
        painter.add(annulus(
            center,
            (r0, r1),
            (start(i), start(i) - band),
            t.color_at("muted-foreground", 0.14),
        ));
    }
    let grid = Stroke::new(1.0, grid_color(t));
    let mut tick = step;
    while tick < end - 1e-9 {
        painter.circle_stroke(center, r_of(tick), grid);
        tick += step;
    }
    for i in 0..n {
        painter.line_segment([polar(center, r0, start(i)), polar(center, r1, start(i))], grid);
    }
    painter.circle_stroke(center, r1, Stroke::new(1.0, t.color("border")));
    let card = t.color("card");
    for (i, name) in data.categories.iter().enumerate() {
        let gap = band * 0.04;
        let (from, to) = (start(i) - gap, start(i) - band + gap);
        let mut reach = 0.0;
        for (index, series) in &shown {
            let Some(value) = series.values.get(i).copied().flatten().filter(|v| *v > 0.0) else {
                continue;
            };
            let color = if single && spec.colors.iter().any(|(one, _)| one == name) {
                spec.color_of(t, name, i)
            } else {
                spec.color_of(t, &series.name, *index)
            };
            let (inner, outer) = (r_of(reach), r_of(reach + value));
            painter.add(annulus(center, (inner, outer), (from, to), color));
            painter.add(annulus_edge(center, (inner, outer), (from, to), Stroke::new(1.0, card)));
            reach += value;
        }
    }
    let font = axis_font(t);
    let mut taken: Vec<Rect> = Vec::new();
    for (i, name) in data.categories.iter().enumerate() {
        let middle = start(i) - band / 2.0;
        let galley = painter.layout_no_wrap(name.clone(), font.clone(), t.color("muted-foreground"));
        let place = outward(middle).anchor_size(polar(center, r1 + 8.0, middle), galley.size());
        // a label over one already written is left out, as ECharts' `hideOverlap`
        if taken.iter().any(|one| one.intersects(place)) {
            continue;
        }
        taken.push(place);
        painter.galley(place.min, galley, t.color("muted-foreground"));
    }
    if let Some(i) = hovered {
        let rows: Vec<(Color32, String, String)> = shown
            .iter()
            .filter_map(|(index, series)| {
                let value = series.values.get(i).copied().flatten()?;
                let name = &data.categories[i];
                let color = if single && spec.colors.iter().any(|(one, _)| one == name) {
                    spec.color_of(t, name, i)
                } else {
                    spec.color_of(t, &series.name, *index)
                };
                Some((color, series.name.clone(), spec.written(Some(value))))
            })
            .collect();
        look::tooltip(
            &response,
            t,
            &data.categories[i],
            rows.into_iter().map(TipRow::from).collect(),
        );
    }
    response
}

/// The one figure a gauge shows, as the web's `gaugeFigure`: every row's first `y` combined by
/// `aggregate` (the sum by default), or the rows counted.
pub fn gauge_figure(spec: &ChartSpec) -> Option<f64> {
    let Some(field) = spec.y.first() else {
        return Some(spec.rows.len() as f64);
    };
    let values: Vec<f64> = spec.rows.iter().filter_map(|row| number_of(row.get(field))).collect();
    aggregate(&values, aggregate_at(&spec.aggregate, 0))
}

/// Which step of a scale a figure reaches, as the web's `stepAt`: the last whose `value` it is at
/// or past, the first for none.
pub(crate) fn step_at(value: Option<f64>, steps: &[crate::ChartStep]) -> usize {
    let Some(value) = value.filter(|v| v.is_finite()) else {
        return 0;
    };
    let mut found = 0;
    for (index, step) in steps.iter().enumerate().skip(1) {
        if step.value.is_some_and(|at| value >= at) {
            found = index;
        }
    }
    found
}

/// Where `value` stands from `min` to `max`, from 0 to 1, as the web's `shareOn`.
fn share_on(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return if value >= max { 1.0 } else { 0.0 };
    }
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

/// How many equal parts a needle's scale splits `min` to `max` into, so each tick lands on a round
/// figure, as the web's `dialSplits`.
pub fn dial_splits(min: f64, max: f64) -> usize {
    let span = max - min;
    let round = |value: f64| {
        let mantissa = value / 10f64.powf(value.log10().floor());
        [1.0, 2.0, 2.5, 5.0].iter().any(|m| (mantissa - m).abs() < 1e-9)
    };
    [5, 4, 6, 8, 3, 10]
        .into_iter()
        .find(|count| span > 0.0 && round(span / *count as f64))
        .unwrap_or(5)
}

/// A gauge, as the web's `gauge` kind: one figure ([`gauge_figure`]) on a dial from `min` (0) to
/// `max` (100) in the shape `dial` names. `arc`, `ring` and `half`: a thick arc in the grid's color
/// filled to the figure in its step's color (or the color `colors` names for `y`), the steps' colors
/// a 3 wide band outside it, the figure in the middle in that color at the chart's figure size (the
/// small one with `small`), `total` under it. `bands`: the steps' colors as the thick arc, a
/// triangle inside it pointing at the figure. `needle`: the steps' colors as a thin arc over ticks
/// and round figures, a needle at the figure over its anchor.
pub(crate) fn gauge_chart(ui: &mut Ui, t: &Arc<Tokens>, spec: &ChartSpec, height: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let value = gauge_figure(spec);
    let (min, max) = (spec.min.unwrap_or(0.0), spec.max.unwrap_or(100.0));
    let named = spec
        .y
        .first()
        .and_then(|y| spec.colors.iter().find(|(one, _)| one == y))
        .map(|(_, token)| token.clone());
    let token_of = |step: Option<&crate::ChartStep>| {
        step.and_then(|s| s.color.clone())
            .or_else(|| named.clone())
            .unwrap_or_else(|| SERIES_ORDER[0].to_owned())
    };
    let steps = &spec.steps;
    let tone_token = token_of(steps.get(step_at(value, steps)));
    let tone = token_color(t, &tone_token);
    // the band: each step to the next one's value, the last to the end
    let band: Vec<(f64, f64, Color32)> = if steps.is_empty() {
        vec![(0.0, 1.0, tone)]
    } else {
        let mut from = 0.0;
        steps
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let to = steps
                    .get(i + 1)
                    .and_then(|next| next.value)
                    .map_or(1.0, |v| share_on(v, min, max));
                let piece = (from, to, token_color(t, &token_of(Some(step))));
                from = to;
                piece
            })
            .collect()
    };
    let (start, end, center_y, band_r, arc_r) = match spec.dial {
        GaugeDial::Arc | GaugeDial::Bands => (215.0, -35.0, 0.6, 0.98, 0.88),
        GaugeDial::Needle => (215.0, -35.0, 0.6, 0.88, 0.88),
        GaugeDial::Ring => (90.0, -270.0, 0.5, 0.98, 0.88),
        GaugeDial::Half => (180.0, 0.0, 0.92, 1.76, 1.6),
    };
    let half = rect.width().min(rect.height()) / 2.0;
    let center = pos2(rect.center().x, rect.top() + rect.height() * center_y);
    // a half circle reaches past the room's half; in a box less than twice as wide as it is tall it
    // is drawn smaller, so it stays within the sides
    let fit = ((rect.width() / 2.0 - 2.0) / (half * band_r)).min(1.0);
    let (band_r, arc_r) = (half * band_r * fit, half * arc_r * fit);
    let deg = |share: f64| start + (end - start) * share as f32;
    let share = value.map_or(0.0, |v| share_on(v, min, max));
    let painter = ui.painter_at(rect);
    let paint_band = |r: f32, width: f32| {
        for (from, to, color) in &band {
            if to > from {
                painter.add(arc(center, (r - width, r), (deg(*from), deg(*to)), *color));
            }
        }
    };
    let size = if spec.small {
        t.length("chart-stat-size-small")
    } else {
        t.length("chart-stat-size")
    };
    let written = value.map_or_else(|| "\u{2014}".to_owned(), |v| spec.written(Some(v)));
    let label = spec.total.as_deref();
    // the figure and its label, each centered `at` its share of the arc's radius under the middle
    let write = |figure_at: f32, label_at: f32| {
        let galley = figure(ui, t, &written, size);
        painter.galley(
            pos2(
                center.x - galley.size().x / 2.0,
                center.y + arc_r * figure_at - galley.size().y / 2.0,
            ),
            galley,
            tone,
        );
        if let Some(label) = label {
            painter.text(
                pos2(center.x, center.y + arc_r * label_at),
                Align2::CENTER_CENTER,
                label,
                axis_font(t),
                t.color("muted-foreground"),
            );
        }
    };
    match spec.dial {
        GaugeDial::Bands => {
            paint_band(arc_r, 14.0);
            let a = deg(share);
            let (base, tip) = (arc_r * 0.58, arc_r * 0.74);
            let across = (a + 90.0).to_radians();
            let side = vec2(across.cos(), -across.sin()) * 7.0;
            let foot = polar(center, base, a);
            painter.add(Shape::convex_polygon(
                vec![foot + side, polar(center, tip, a), foot - side],
                tone,
                Stroke::NONE,
            ));
            write(0.04, 0.4);
        }
        GaugeDial::Needle => {
            paint_band(arc_r, 3.0);
            let splits = dial_splits(min, max);
            let outer = arc_r - 3.0 - 4.0;
            for i in 0..=splits * 4 {
                let a = deg(i as f64 / (splits * 4) as f64);
                let (length, width, color) = if i % 4 == 0 {
                    (10.0, 2.0, t.color("muted-foreground"))
                } else {
                    (5.0, 1.0, t.color("faint"))
                };
                painter.line_segment(
                    [polar(center, outer, a), polar(center, outer - length, a)],
                    Stroke::new(width, color),
                );
            }
            for i in 0..=splits {
                let at = min + (max - min) * i as f64 / splits as f64;
                painter.text(
                    polar(center, arc_r - 3.0 - 20.0 - 8.0, deg(i as f64 / splits as f64)),
                    Align2::CENTER_CENTER,
                    spec.tick(at, ""),
                    small_font(t),
                    t.color("muted-foreground"),
                );
            }
            let a = deg(share);
            let across = (a + 90.0).to_radians();
            let side = vec2(across.cos(), -across.sin()) * 2.5;
            painter.add(Shape::convex_polygon(
                vec![center + side, polar(center, arc_r * 0.66, a), center - side],
                t.color("foreground"),
                Stroke::NONE,
            ));
            painter.circle(center, 6.0, t.color("card"), Stroke::new(2.0, t.color("foreground")));
            write(0.58, 0.84);
        }
        GaugeDial::Arc | GaugeDial::Ring | GaugeDial::Half => {
            paint_band(band_r, 3.0);
            let width = if spec.dial == GaugeDial::Half { 12.0 } else { 14.0 };
            painter.add(arc(center, (arc_r - width, arc_r), (deg(0.0), deg(1.0)), grid_color(t)));
            if share > 0.0 {
                painter.add(arc(center, (arc_r - width, arc_r), (deg(0.0), deg(share)), tone));
            }
            let (alone, labeled, title) = match spec.dial {
                GaugeDial::Ring => (0.0, -0.08, 0.3),
                GaugeDial::Half => (-0.22, -0.3, -0.04),
                _ => (0.02, 0.02, 0.46),
            };
            write(if label.is_some() { labeled } else { alone }, title);
        }
    }
    response
}

/// One ring's figure, named by its field or its label of `series`.
#[derive(Clone, Debug, PartialEq)]
pub struct RingFigure {
    pub name: String,
    pub value: Option<f64>,
}

/// The figures a rings chart draws, from the outermost in, as the web's `ringFigures`: one per
/// label of `series`, each its rows' first `y` combined by `aggregate` (or its rows counted), or
/// else one per `y` field, each combined its own way, or else the rows counted.
pub fn ring_figures(spec: &ChartSpec) -> Vec<RingFigure> {
    let combine = |rows: &[&crate::data::Row], field: Option<&String>, index: usize| match field {
        None => Some(rows.len() as f64),
        Some(field) => {
            let values: Vec<f64> = rows.iter().filter_map(|row| number_of(row.get(field))).collect();
            aggregate(&values, aggregate_at(&spec.aggregate, index))
        }
    };
    if let Some(field) = &spec.series {
        return distinct(&spec.rows, field, spec.series_order.as_deref())
            .into_iter()
            .map(|name| {
                let rows: Vec<&crate::data::Row> = spec
                    .rows
                    .iter()
                    .filter(|row| label_of(row.get(field)) == name)
                    .collect();
                RingFigure {
                    value: combine(&rows, spec.y.first(), 0),
                    name,
                }
            })
            .collect();
    }
    let every: Vec<&crate::data::Row> = spec.rows.iter().collect();
    if spec.y.is_empty() {
        return vec![RingFigure {
            name: spec.words.count.clone(),
            value: Some(spec.rows.len() as f64),
        }];
    }
    spec.y
        .iter()
        .enumerate()
        .map(|(index, field)| RingFigure {
            name: field.clone(),
            value: combine(&every, Some(field), index),
        })
        .collect()
}

/// Rings, as the web's `rings` kind: one per [`ring_figures`] from the outermost in, each 12 thick
/// and parted from the next by the card 2 wide, 92% of the room's half at the outermost, filling
/// from the top clockwise to its figure's share of `min` (0) to `max` (100) over a track in the
/// grid's color. The figures are written in the middle in their rings' colors, at the chart's
/// figure size for one ring, else in lines 1.5 the text size apart. Hidden rings drop out.
pub(crate) fn rings_chart(ui: &mut Ui, t: &Arc<Tokens>, spec: &ChartSpec, height: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let figures: Vec<(Color32, RingFigure)> = ring_figures(spec)
        .into_iter()
        .enumerate()
        .map(|(index, figure)| (spec.color_of(t, &figure.name, index), figure))
        .filter(|(_, figure)| spec.shown(&figure.name))
        .collect();
    let (min, max) = (spec.min.unwrap_or(0.0), spec.max.unwrap_or(100.0));
    let center = rect.center();
    let outer = rect.width().min(rect.height()) / 2.0 * 0.92;
    let painter = ui.painter_at(rect);
    let card = Stroke::new(2.0, t.color("card"));
    let pointer = response.hover_pos();
    let mut hovered = None;
    for (index, (color, figure)) in figures.iter().enumerate() {
        let r = outer - 12.0 * index as f32;
        let ring = (r - 12.0, r);
        let share = figure.value.map_or(0.0, |v| share_on(v, min, max)) as f32;
        let filled = 90.0 - 360.0 * share;
        if share < 1.0 {
            painter.add(arc(center, ring, (filled, -270.0), grid_color(t)));
            painter.add(annulus_edge(center, ring, (filled, -270.0), card));
        }
        if share > 0.0 {
            painter.add(arc(center, ring, (90.0, filled), *color));
            painter.add(annulus_edge(center, ring, (90.0, filled), card));
        }
        if let Some(at) = pointer {
            let d = at.distance(center);
            let from_top = (90.0 - angle_of(center, at)).rem_euclid(360.0);
            if d >= ring.0 && d <= ring.1 && from_top <= 360.0 * share {
                hovered = Some(index);
            }
        }
    }
    let single = figures.len() == 1;
    let body = t.text("xs").size;
    let line = (body * 1.5).round();
    let count = figures.len() as f32;
    for (index, (color, figure)) in figures.iter().enumerate() {
        let size = if single { t.length("chart-stat-size") } else { body };
        let galley = self::figure(ui, t, &spec.written(figure.value), size);
        let y = center.y + (index as f32 - (count - 1.0) / 2.0) * line;
        painter.galley(
            pos2(center.x - galley.size().x / 2.0, y - galley.size().y / 2.0),
            galley,
            *color,
        );
    }
    if let Some(index) = hovered {
        let (color, figure) = &figures[index];
        look::tooltip(
            &response,
            t,
            "",
            vec![(*color, figure.name.clone(), spec.written(figure.value))]
                .into_iter()
                .map(TipRow::from)
                .collect(),
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_ends_and_splits_land_on_round_figures() {
        assert_eq!(nice_ceil(87.0), 100.0);
        assert_eq!(nice_ceil(0.0), 1.0);
        assert_eq!(nice_ceil(23.0), 25.0);
        assert_eq!(dial_splits(0.0, 100.0), 5);
        assert_eq!(dial_splits(0.0, 60.0), 6);
    }
}
