//! Rows sized by a figure in nested rectangles, after sokkel-ui's `Chart kind="treemap"`: the
//! rows grouped by each field of a `path` in turn, every group's rectangle as large as its share,
//! laid out as ECharts' treemap lays them out, so the rectangles stay near square.

use egui::{Color32, CornerRadius, FontFamily, FontId, Rect, Sense, Ui, pos2, vec2};
use sokkel_egui::tokens;

use crate::Format;
use crate::data::{Row, label_of, number_of};
use crate::kinds::mix_oklab;
use crate::panel::{Head, chart_frame, drawn_under, fill_height};

/// One group of the tree: its name, its total and what is under it.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeGroup {
    pub name: String,
    pub value: f64,
    pub children: Vec<TreeGroup>,
}

/// The rows grouped by each field of `path` in turn, each group's figure the sum of `y` under it,
/// as the web's `nest`: the groups largest first (those of one figure in the order they first
/// come), and none without a figure above nothing.
pub fn tree_of(rows: &[Row], path: &[&str], y: &str) -> Vec<TreeGroup> {
    nest(rows, path, Some(y))
}

/// [`tree_of`], each group's figure the sum of `y`, or its rows counted without one.
pub(crate) fn nest(rows: &[Row], path: &[&str], y: Option<&str>) -> Vec<TreeGroup> {
    let Some((field, rest)) = path.split_first() else {
        return Vec::new();
    };
    let mut groups: Vec<(String, Vec<Row>)> = Vec::new();
    for row in rows {
        let name = label_of(row.get(field));
        if name.is_empty() {
            continue;
        }
        match groups.iter_mut().find(|(one, _)| *one == name) {
            Some((_, kept)) => kept.push(row.clone()),
            None => groups.push((name, vec![row.clone()])),
        }
    }
    let mut tree: Vec<TreeGroup> = groups
        .into_iter()
        .map(|(name, kept)| {
            let value = match y {
                Some(y) => kept.iter().filter_map(|row| number_of(row.get(y))).sum(),
                None => kept.len() as f64,
            };
            TreeGroup {
                name,
                value,
                children: nest(&kept, rest, y),
            }
        })
        .filter(|group| group.value > 0.0)
        .collect();
    tree.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal));
    tree
}

/// How near square ECharts' treemap keeps its rectangles: the golden ratio, its `squareRatio`.
const SQUARE_RATIO: f64 = std::f64::consts::GOLDEN_RATIO;

/// The rectangles for `values` in `rect`, as ECharts' treemap lays out a node's children: largest
/// first, rows of them laid along the shorter side while that keeps their worst aspect (weighed by
/// the golden ratio) from growing, each `half_gap` in from its share on every side. Each
/// rectangle is at the value's index; one of no figure is `Rect::NOTHING`.
pub fn squarify(values: &[f64], rect: Rect) -> Vec<Rect> {
    squarify_gapped(values, rect, 0.0)
}

fn squarify_gapped(values: &[f64], rect: Rect, half_gap: f64) -> Vec<Rect> {
    let mut out = vec![Rect::NOTHING; values.len()];
    let (width, height) = (f64::from(rect.width().max(0.0)), f64::from(rect.height().max(0.0)));
    let area = width * height;
    // largest first, ties in their own order, as ECharts' `sort: 'desc'`
    let mut order: Vec<usize> = (0..values.len()).filter(|i| values[*i] > 0.0).collect();
    order.sort_by(|a, b| values[*b].partial_cmp(&values[*a]).unwrap_or(std::cmp::Ordering::Equal));
    let mut sum: f64 = order.iter().map(|i| values[*i]).sum();
    if sum <= 0.0 || area <= 0.0 {
        return out;
    }
    // those smaller than a pixel are left out, as `visibleMin: 1`
    while let Some(&last) = order.last() {
        if values[last] / sum * area >= 1.0 || order.len() == 1 {
            break;
        }
        sum -= values[last];
        order.pop();
    }
    let areas: Vec<f64> = order.iter().map(|i| values[*i] / sum * area).collect();
    // the room left: x, y, width, height
    let mut room = [f64::from(rect.left()), f64::from(rect.top()), width, height];
    let worst = |row: &[usize], fixed: f64, row_area: f64| -> f64 {
        let most = row.iter().map(|i| areas[*i]).filter(|a| *a > 0.0).fold(0.0, f64::max);
        let least = row
            .iter()
            .map(|i| areas[*i])
            .filter(|a| *a > 0.0)
            .fold(f64::INFINITY, f64::min);
        let square = row_area * row_area;
        let f = fixed * fixed * SQUARE_RATIO;
        if square > 0.0 {
            (f * most / square).max(square / (f * least))
        } else {
            f64::INFINITY
        }
    };
    let mut place = |row: &[usize], row_area: f64, fixed: f64, room: &mut [f64; 4], flush: bool| {
        // along x when the row lies across the room's width, else along y
        let (a0, a1) = if fixed == room[2] { (0, 1) } else { (1, 0) };
        let mut last = room[a0];
        let mut other = if fixed > 0.0 { row_area / fixed } else { 0.0 };
        if flush || other > room[a1 + 2] {
            other = room[a1 + 2];
        }
        for (at, i) in row.iter().enumerate() {
            let step = if other > 0.0 { areas[*i] / other } else { 0.0 };
            let size1 = (other - 2.0 * half_gap).max(0.0);
            let remain = room[a0] + room[a0 + 2] - last;
            let modwh = if at == row.len() - 1 || remain < step {
                remain
            } else {
                step
            };
            let size0 = (modwh - 2.0 * half_gap).max(0.0);
            let mut min = [0.0; 2];
            let mut size = [0.0; 2];
            min[a1] = room[a1] + half_gap.min(size1 / 2.0);
            min[a0] = last + half_gap.min(size0 / 2.0);
            size[a1] = size1;
            size[a0] = size0;
            last += modwh;
            out[order[*i]] =
                Rect::from_min_size(pos2(min[0] as f32, min[1] as f32), vec2(size[0] as f32, size[1] as f32));
        }
        room[a1] += other;
        room[a1 + 2] -= other;
    };
    let mut fixed = room[2].min(room[3]);
    let mut best = f64::INFINITY;
    let mut row: Vec<usize> = Vec::new();
    let mut row_area = 0.0;
    let mut i = 0;
    while i < areas.len() {
        row.push(i);
        row_area += areas[i];
        let score = worst(&row, fixed, row_area);
        if score <= best {
            i += 1;
            best = score;
        } else {
            row.pop();
            row_area -= areas[i];
            place(&row, row_area, fixed, &mut room, false);
            fixed = room[2].min(room[3]);
            row.clear();
            row_area = 0.0;
            best = f64::INFINITY;
        }
    }
    if !row.is_empty() {
        place(&row, row_area, fixed, &mut room, true);
    }
    out
}

/// A treemap in a chart's panel, as the web's `Chart kind="treemap"` draws it with ECharts: the
/// top groups 2 apart, each group headed by its name in a 22 band (the label size and four
/// fifths) on its color 30 percent into the card, the leaves 1 apart on the card with their color
/// 78 percent into it, named top left with their figure under the name in the code face. A top
/// group takes the series color of its place among the rows; those under it shades of it, each
/// sibling a step lighter. Under the pointer, the path to a leaf with its figure and its share.
pub struct TreemapPanel<'a> {
    title: String,
    subtitle: Option<String>,
    rows: &'a [Row],
    path: Vec<String>,
    y: String,
    format: Option<Format>,
    height: f32,
    frame_height: Option<f32>,
}

impl<'a> TreemapPanel<'a> {
    pub fn new(title: impl Into<String>, rows: &'a [Row], path: &[&str], y: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            rows,
            path: path.iter().map(|one| (*one).to_owned()).collect(),
            y: y.into(),
            format: None,
            height: 224.0,
            frame_height: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// How a figure is written in the labels and the tooltip.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(format));
        self
    }

    /// The map's height, 224 (the web's frame body, `h-56`) when not given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The whole frame at least this tall, as a `className` height on the web's `ChartFrame`: the
    /// map keeps its own height and the room past it stays empty under it.
    pub fn frame_height(mut self, height: f32) -> Self {
        self.frame_height = Some(height);
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            ..Head::new(&self.title)
        };
        let path: Vec<&str> = self.path.iter().map(String::as_str).collect();
        let tree = tree_of(self.rows, &path, &self.y);
        // the top groups' colors go by where each first comes among the rows, as the web's `topOf`
        let mut top: Vec<String> = Vec::new();
        if let Some(field) = path.first() {
            for row in self.rows {
                let name = label_of(row.get(field));
                if !name.is_empty() && !top.contains(&name) {
                    top.push(name);
                }
            }
        }
        let format = self.format.clone();
        let written = move |value: f64| match &format {
            Some(format) => format(value),
            None => crate::data::format_number(value),
        };
        chart_frame(ui, head, |ui| {
            let height = fill_height(ui, self.height);
            let t = tokens(ui.ctx());
            let color = |name: &str| crate::series_color(&t, top.iter().position(|one| one == name).unwrap_or(0));
            paint_treemap(ui, height, &tree, &color, &|_| None, &written);
            // the frame's edges, its 32 head and its body's 8 under: the rest of its height left empty
            if let Some(frame) = self.frame_height
                && !sokkel_egui::windowed(ui)
            {
                ui.add_space((frame - 2.0 - 32.0 - 8.0 - height).max(0.0));
            }
            drawn_under(ui, ui.min_rect().bottom());
        });
    }
}

/// A treemap `height` tall across the room, as the web's ECharts treemap: the top groups 2 apart,
/// each a group headed by its name or a leaf, in `top`'s color for it, a group `named` colors in
/// that color; under the pointer the path to a leaf with its figure and its share.
pub(crate) fn paint_treemap(
    ui: &mut Ui,
    height: f32,
    tree: &[TreeGroup],
    top: &dyn Fn(&str) -> Color32,
    named: &dyn Fn(&str) -> Option<Color32>,
    written: &dyn Fn(f64) -> String,
) -> egui::Response {
    let total: f64 = tree.iter().map(|one| one.value).sum();
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let t = tokens(ui.ctx());
    // the boxes drawn within the map, as the web's canvas holds them
    let mut canvas = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    canvas.set_clip_rect(rect.intersect(ui.clip_rect()));
    let look = Look {
        card: t.color("card"),
        ink: t.color("foreground"),
        label: FontId::new(t.length("chart-text-size"), FontFamily::Proportional),
        figure: sokkel_egui::mono_font(ui.ctx(), t.length("chart-text-size-small"), 400.0),
        header: (t.length("chart-text-size") * 1.8).round(),
    };
    // the root: no edge, its groups 2 apart and reaching the box's edges
    let values: Vec<f64> = tree.iter().map(|one| one.value).collect();
    let places = squarify_gapped(&values, rect.expand(1.0), 1.0);
    let mut hovered: Option<(String, f64)> = None;
    let pointer = response.hover_pos();
    for (group, place) in tree.iter().zip(&places) {
        let color = named(&group.name).unwrap_or_else(|| top(&group.name));
        let mut node = Node {
            ui: &canvas,
            look: &look,
            written,
            named,
            pointer,
            hovered: &mut hovered,
        };
        node.paint(group, *place, color, color, &group.name);
    }
    if let Some((said, value)) = hovered {
        let share = if total > 0.0 { value / total * 100.0 } else { 0.0 };
        return response.on_hover_text_at_pointer(format!("{said}\n{} ({share:.1}%)", written(value)));
    }
    response
}

/// What every node is drawn with.
struct Look {
    card: Color32,
    ink: Color32,
    label: FontId,
    figure: FontId,
    /// A group's band for its name.
    header: f32,
}

/// One node's drawing, and the leaf under the pointer.
struct Node<'n, 'u> {
    ui: &'u Ui,
    look: &'n Look,
    written: &'n dyn Fn(f64) -> String,
    named: &'n dyn Fn(&str) -> Option<Color32>,
    pointer: Option<egui::Pos2>,
    hovered: &'n mut Option<(String, f64)>,
}

impl Node<'_, '_> {
    /// A node and those under it in `place`: `fill` its color, `own` its top group's, shading its
    /// children's.
    fn paint(&mut self, group: &TreeGroup, place: Rect, fill: Color32, own: Color32, said: &str) {
        if place.width() <= 0.0 || place.height() <= 0.0 {
            return;
        }
        let look = self.look;
        let painter = self.ui.painter();
        let border = 1.0;
        if group.children.is_empty() {
            // the edge on the card, the leaf's color inside it
            painter.rect_filled(place, CornerRadius::ZERO, look.card);
            let content = place.shrink(border);
            painter.rect_filled(content, CornerRadius::ZERO, mix_oklab(fill, look.card, 0.78));
            self.leaf_label(group, content);
            if self.pointer.is_some_and(|at| place.contains(at)) {
                *self.hovered = Some((said.to_owned(), group.value));
            }
            return;
        }
        let ground = mix_oklab(fill, look.card, 0.3);
        painter.rect_filled(place, CornerRadius::ZERO, ground);
        // the name in the band over the children, in the middle of it, from the edge's inside; a
        // group too short for its band shows no name
        let room = (place.width() - 2.0 * border).max(0.0);
        if room > 0.0 && place.height() >= look.header {
            let name = self.truncated(&group.name, look.label.clone(), room);
            let y = place.top() + (look.header - name.size().y) / 2.0;
            painter.galley(pos2(place.left() + border, y), name, look.ink);
        }
        // the children within the edge and under the band, 1 apart
        let half = 0.5;
        let inner = Rect::from_min_max(
            pos2(place.left() + border - half, place.top() + look.header - half),
            pos2(place.right() - (border - half), place.bottom() - (border - half)),
        );
        let values: Vec<f64> = group.children.iter().map(|one| one.value).collect();
        let places = squarify_gapped(&values, inner, f64::from(half));
        let count = group.children.len();
        for (index, (child, at)) in group.children.iter().zip(places).enumerate() {
            // each sibling a step lighter: 92 percent of the top group's color down to 56
            // a group named a color of its own keeps it, and its children shade from it
            let (shade, own) = match (self.named)(&child.name) {
                Some(color) => (color, color),
                None => {
                    let share = (92.0 - 36.0 * index as f32 / (count.max(2) - 1) as f32).round() / 100.0;
                    (mix_oklab(own, look.card, share), own)
                }
            };
            let path = format!("{said} / {}", child.name);
            self.paint(child, at, shade, own, &path);
        }
    }

    /// A leaf's name and its figure under it, 5 in from its top left, each cut short with an
    /// ellipsis and left out where its line does not fit.
    fn leaf_label(&self, group: &TreeGroup, content: Rect) {
        let look = self.look;
        let room = content.width() - 10.0;
        let tall = content.height() - 10.0;
        if room <= 0.0 || tall < look.label.size {
            return;
        }
        let painter = self.ui.painter();
        let name = self.truncated(&group.name, look.label.clone(), room);
        let top = content.top() + 5.0;
        let line = look.label.size;
        painter.galley(pos2(content.left() + 5.0, top), name, look.ink);
        if tall >= line + 2.0 + look.figure.size {
            let figure = self.truncated(&(self.written)(group.value), look.figure.clone(), room);
            painter.galley(pos2(content.left() + 5.0, top + line + 2.0), figure, look.ink);
        }
    }

    /// `text` cut to `room` as ECharts cuts a label: with an ellipsis, unless the room past the
    /// ellipsis would not hold two characters, when it is cut bare.
    fn truncated(&self, text: &str, font: FontId, room: f32) -> std::sync::Arc<egui::Galley> {
        let lay = |text: String| {
            self.ui
                .fonts_mut(|f| f.layout_no_wrap(text, font.clone(), self.look.ink))
        };
        let whole = lay(text.to_owned());
        if whole.size().x <= room {
            return whole;
        }
        let ellipsis = lay("…".to_owned()).size().x;
        let two = 2.0 * lay("a".to_owned()).size().x;
        let (mark, room) = if two > room - ellipsis {
            ("", room)
        } else {
            ("…", room - ellipsis)
        };
        let mut cut = text.to_owned();
        while !cut.is_empty() && lay(cut.clone()).size().x > room {
            cut.pop();
        }
        lay(format!("{cut}{mark}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Cell;

    #[test]
    fn rows_group_by_the_path_and_squarify_fills_the_room() {
        let rows: Vec<Row> = [
            ("hub", "packed", 4.0),
            ("hub", "packed", 2.0),
            ("hub", "unified", 2.0),
            ("runner", "packed", 1.0),
        ]
        .into_iter()
        .map(|(source, format, size)| {
            Row::of([
                ("source", Cell::from(source)),
                ("format", Cell::from(format)),
                ("size", Cell::Number(size)),
            ])
        })
        .collect();
        let tree = tree_of(&rows, &["source", "format"], "size");
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].value, 8.0);
        assert_eq!(tree[0].children[0].value, 6.0);
        let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(90.0, 10.0));
        let places = squarify(&[6.0, 2.0, 1.0], room);
        let area: f32 = places.iter().map(|one| one.area()).sum();
        assert!((area - 900.0).abs() < 0.5, "{area}");
        assert!(places.iter().all(|one| room.expand(0.01).contains_rect(*one)));
    }
}
