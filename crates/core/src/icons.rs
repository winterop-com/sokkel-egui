//! Lucide, the one icon set, as sokkel-ui uses it through lucide-react: drawn from Lucide's icon
//! font in a family of its own.

use egui::{Align2, Color32, Context, FontFamily, FontId, Painter, Pos2, RichText};
pub use lucide_icons::Icon;

/// The font family Lucide is installed under.
pub const FAMILY: &str = "lucide";

/// Lucide at `size` points.
pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY.into()))
}

/// An icon as text, for a label or a button's text. Before the icon font is ready (the first frame
/// after `install`) check [`ready`], or paint with [`paint`], which waits by itself.
pub fn rich(icon: Icon, size: f32) -> RichText {
    RichText::new(char::from(icon).to_string()).font(font(size))
}

/// An icon by its Lucide name in kebab case, such as `circle-check`.
pub fn by_name(name: &str) -> Option<Icon> {
    Icon::try_from(name).ok()
}

/// Whether the context's fonts hold Lucide yet: fonts set by `install` reach the painter on the
/// frame after, so an icon in the first frame is skipped rather than drawn from a missing font.
pub fn ready(ctx: &Context) -> bool {
    ctx.fonts(|fonts| {
        fonts
            .definitions()
            .families
            .contains_key(&FontFamily::Name(FAMILY.into()))
    })
}

/// Paint an icon centered on `center`; nothing on a frame before the icon font is ready.
pub fn paint(painter: &Painter, center: Pos2, icon: Icon, size: f32, color: Color32) {
    if !ready(painter.ctx()) {
        painter.ctx().request_repaint();
        return;
    }
    painter.text(
        center,
        Align2::CENTER_CENTER,
        char::from(icon).to_string(),
        font(size),
        color,
    );
}

/// Paint an icon turned `angle` radians clockwise about its drawn middle, which stands on
/// `center`, as a chevron turning while its section opens; nothing before the icon font is ready.
pub fn paint_turned(painter: &Painter, center: Pos2, icon: Icon, size: f32, color: Color32, angle: f32) {
    if !ready(painter.ctx()) {
        painter.ctx().request_repaint();
        return;
    }
    let galley = painter.layout_no_wrap(char::from(icon).to_string(), font(size), color);
    let pivot = galley.mesh_bounds.center().to_vec2();
    let pos = center - egui::emath::Rot2::from_angle(angle) * pivot;
    painter.add(egui::epaint::TextShape::new(pos, galley, color).with_angle(angle));
}

/// Paint an icon filled in its ink, as the web's `fill-current` on a Lucide glyph: a play or pause
/// glyph, the stop square, a bookmark, a thumb up or down. An icon with no filled form here is
/// painted as its lines.
pub fn paint_filled(painter: &Painter, center: Pos2, icon: Icon, size: f32, color: Color32) {
    match icon {
        Icon::Play => crate::widgets::paint_play(painter, center, size, color),
        Icon::Pause => crate::widgets::paint_pause(painter, center, size, color),
        Icon::Square => crate::widgets::paint_square(painter, center, size, color),
        _ => {
            if let Some(outline) = outline(icon) {
                fill(painter, center, size, color, &outline);
            }
            paint(painter, center, icon, size, color);
        }
    }
}

/// The outline of a glyph's filled form on Lucide's 24 grid, along the middle of its stroke (the
/// glyph painted over it rounds its edges), its curves in a few points.
fn outline(icon: Icon) -> Option<Vec<(f32, f32)>> {
    // the thumb up, `M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2
    // 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z`; the thumb down is it turned half round
    const THUMB: [(f32, f32); 17] = [
        (15.0, 5.88),
        (14.0, 10.0),
        (19.83, 10.0),
        (21.35, 10.75),
        (21.75, 12.56),
        (19.42, 20.56),
        (18.7, 21.6),
        (17.5, 22.0),
        (4.0, 22.0),
        (2.6, 21.4),
        (2.0, 20.0),
        (2.0, 12.0),
        (2.6, 10.6),
        (4.0, 10.0),
        (6.76, 10.0),
        (8.55, 8.89),
        (12.0, 2.0),
    ];
    match icon {
        Icon::ThumbsUp => Some(THUMB.iter().copied().chain([(14.6, 2.9), (15.15, 4.3)]).collect()),
        Icon::ThumbsDown => Some(
            THUMB
                .iter()
                .copied()
                .chain([(14.6, 2.9), (15.15, 4.3)])
                .map(|(x, y)| (24.0 - x, 24.0 - y))
                .collect(),
        ),
        // `M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5
        // 20V5a2 2 0 0 1 2-2z`
        Icon::Bookmark => Some(vec![
            (7.0, 3.0),
            (17.0, 3.0),
            (18.4, 3.6),
            (19.0, 5.0),
            (19.0, 20.0),
            (18.7, 20.7),
            (17.5, 20.87),
            (12.99, 18.29),
            (12.0, 18.03),
            (11.01, 18.29),
            (6.5, 20.87),
            (5.3, 20.7),
            (5.0, 20.0),
            (5.0, 5.0),
            (5.6, 3.6),
        ]),
        _ => None,
    }
}

/// A simple polygon on Lucide's 24 grid filled about `center` at `size`, cut into triangles by
/// clipping its ears, so a concave outline (a thumb, a bookmark's notch) fills as drawn.
fn fill(painter: &Painter, center: Pos2, size: f32, color: Color32, outline: &[(f32, f32)]) {
    let s = size / 24.0;
    let points: Vec<Pos2> = outline
        .iter()
        .map(|&(x, y)| center + egui::vec2((x - 12.0) * s, (y - 12.0) * s))
        .collect();
    let mut mesh = egui::Mesh::default();
    for &point in &points {
        mesh.colored_vertex(point, color);
    }
    for [a, b, c] in ears(&points) {
        mesh.add_triangle(a, b, c);
    }
    painter.add(egui::Shape::mesh(mesh));
    // its edge drawn as Lucide strokes it, 2 of 24, so the fill meets the font's glyph laid over it
    painter.add(egui::Shape::closed_line(points, egui::Stroke::new(2.0 * s, color)));
}

/// A simple polygon's triangles by ear clipping, as indices into its points, in either winding.
fn ears(points: &[Pos2]) -> Vec<[u32; 3]> {
    let cross = |o: Pos2, a: Pos2, b: Pos2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let area: f32 = (0..points.len())
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let turn = area.signum();
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut out = Vec::new();
    let mut guard = 0;
    while left.len() > 3 && guard < points.len() * points.len() {
        guard += 1;
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (
                points[left[(i + n - 1) % n]],
                points[left[i]],
                points[left[(i + 1) % n]],
            );
            if cross(a, b, c) * turn <= 0.0 {
                return false;
            }
            // no other corner inside the triangle
            left.iter().all(|&j| {
                let p = points[j];
                p == a
                    || p == b
                    || p == c
                    || !(cross(a, b, p) * turn > 0.0 && cross(b, c, p) * turn > 0.0 && cross(c, a, p) * turn > 0.0)
            })
        });
        let Some(i) = ear else { break };
        out.push([left[(i + n - 1) % n] as u32, left[i] as u32, left[(i + 1) % n] as u32]);
        left.remove(i);
    }
    if left.len() == 3 {
        out.push([left[0] as u32, left[1] as u32, left[2] as u32]);
    }
    out
}
