//! The handles on the selected object, after three.js's `TransformControls` as the web's canvas
//! sets them up (size 0.9): arrows and planes to move, rings to rotate, boxes to scale; X, Y and Z
//! in the axis colors, the one under the pointer or in a drag in `warning`. They stand at a fixed
//! size on the screen, drawn over the scene with egui's painter.

use egui::{Painter, Pos2, Rect, Shape, Stroke, vec2};
use glam::{Quat, Vec3};
use sokkel_egui::Tokens;

use crate::scene::SceneTransform;
use crate::tools::SceneTool;
use crate::view::Camera;

/// The axes the handles use: the world's, or the object's own, turned with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransformSpaceValue {
    #[default]
    World,
    Local,
}

impl TransformSpaceValue {
    pub fn name(self) -> &'static str {
        match self {
            Self::World => "world",
            Self::Local => "local",
        }
    }
}

/// The steps the handles snap to with snapping on: units for move, degrees for rotate and a share
/// for scale; half a unit, 15 degrees and a tenth by default, as the web's `SNAP_STEPS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneSnap {
    pub move_by: f32,
    pub rotate_by: f32,
    pub scale_by: f32,
}

impl Default for SceneSnap {
    fn default() -> Self {
        Self {
            move_by: 0.5,
            rotate_by: 15.0,
            scale_by: 0.1,
        }
    }
}

/// One handle: an axis's arrow (or a scale handle's box), a plane between two axes (named by the
/// third), a ring about an axis, or the scale handle's middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handle {
    Axis(usize),
    Plane(usize),
    Ring(usize),
    Uniform,
}

/// The handles of a tool on an object, as they stand this frame.
pub(crate) struct Handles {
    tool: SceneTool,
    pivot: Vec3,
    axes: [Vec3; 3],
    /// The handles' unit in the world: three.js's gizmo scale at the object's distance.
    unit: f32,
    /// Points per world unit at the object's distance.
    scale: f32,
    eye: Vec3,
}

const AXIS_KEYS: [&str; 3] = ["axis-x", "axis-y", "axis-z"];

impl Handles {
    /// The handles of `tool` on an object at `transform`, or `None` for a tool without handles.
    pub fn new(
        tool: SceneTool,
        space: TransformSpaceValue,
        transform: &SceneTransform,
        camera: &Camera,
        rect: Rect,
    ) -> Option<Self> {
        if !matches!(tool, SceneTool::Move | SceneTool::Rotate | SceneTool::Scale) {
            return None;
        }
        let pivot = Vec3::from(transform.position);
        // scale always runs along the object's own axes, as three.js's does
        let turn = if space == TransformSpaceValue::Local || tool == SceneTool::Scale {
            transform.quat()
        } else {
            Quat::IDENTITY
        };
        let distance = (camera.position - pivot).length();
        let tan = (camera.fov.to_radians() / 2.0).tan();
        let unit = distance * (1.9 * tan).min(7.0) * 0.9 / 4.0;
        let scale = rect.height() / (2.0 * distance * tan);
        Some(Self {
            tool,
            pivot,
            axes: [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z],
            unit,
            scale,
            eye: (camera.position - pivot).normalize_or(Vec3::Z),
        })
    }

    /// Whether an axis's handle shows: not when it points at the viewer.
    fn axis_shows(&self, axis: usize) -> bool {
        self.axes[axis].dot(self.eye).abs() < 0.99
    }

    /// Whether a plane's handle shows: not when seen edge on.
    fn plane_shows(&self, normal: usize) -> bool {
        self.axes[normal].dot(self.eye).abs() > 0.2
    }

    fn at(&self, camera: &Camera, rect: Rect, offset: Vec3) -> Option<Pos2> {
        camera.project(rect, self.pivot + offset * self.unit)
    }

    /// A ring about `axis` as points on the screen, each with whether it faces the viewer.
    fn ring(&self, camera: &Camera, rect: Rect, axis: usize) -> Vec<(Pos2, bool)> {
        let (u, v) = (self.axes[(axis + 1) % 3], self.axes[(axis + 2) % 3]);
        (0..=64)
            .filter_map(|i| {
                let a = i as f32 / 64.0 * std::f32::consts::TAU;
                let offset = (u * a.cos() + v * a.sin()) * 0.5;
                let front = offset.dot(self.eye) >= -1e-4;
                self.at(camera, rect, offset).map(|p| (p, front))
            })
            .collect()
    }

    /// The handle under `pointer`, if any.
    pub fn hit(&self, camera: &Camera, rect: Rect, pointer: Pos2) -> Option<Handle> {
        let reach = 7.0;
        let mut best: Option<(f32, Handle)> = None;
        let mut offer = |distance: f32, handle: Handle| {
            if distance <= reach && best.is_none_or(|(d, _)| distance < d) {
                best = Some((distance, handle));
            }
        };
        let center = self.at(camera, rect, Vec3::ZERO)?;
        match self.tool {
            SceneTool::Move | SceneTool::Scale => {
                for axis in 0..3 {
                    if !self.axis_shows(axis) {
                        continue;
                    }
                    let length = if self.tool == SceneTool::Move { 0.6 } else { 0.54 };
                    if let Some(end) = self.at(camera, rect, self.axes[axis] * length) {
                        offer(segment_distance(pointer, center, end), Handle::Axis(axis));
                    }
                }
                if self.tool == SceneTool::Move {
                    for normal in 0..3 {
                        if !self.plane_shows(normal) {
                            continue;
                        }
                        if self
                            .plane_quad(camera, rect, normal)
                            .is_some_and(|quad| inside(pointer, &quad))
                        {
                            offer(0.0, Handle::Plane(normal));
                        }
                    }
                } else if (pointer - center).length() <= 0.08 * self.unit * self.scale + 2.0 {
                    offer(0.0, Handle::Uniform);
                }
            }
            SceneTool::Rotate => {
                for axis in 0..3 {
                    let ring = self.ring(camera, rect, axis);
                    let distance = ring
                        .windows(2)
                        .filter(|pair| pair[0].1 && pair[1].1)
                        .map(|pair| segment_distance(pointer, pair[0].0, pair[1].0))
                        .fold(f32::INFINITY, f32::min);
                    offer(distance, Handle::Ring(axis));
                }
            }
            _ => {}
        }
        best.map(|(_, handle)| handle)
    }

    /// A plane handle's square on the screen: 0.15 square, 0.15 out along both of its axes.
    fn plane_quad(&self, camera: &Camera, rect: Rect, normal: usize) -> Option<[Pos2; 4]> {
        let (u, v) = (self.axes[(normal + 1) % 3], self.axes[(normal + 2) % 3]);
        let corner = |a: f32, b: f32| self.at(camera, rect, u * a + v * b);
        Some([
            corner(0.075, 0.075)?,
            corner(0.225, 0.075)?,
            corner(0.225, 0.225)?,
            corner(0.075, 0.225)?,
        ])
    }

    /// Draws the handles, `hot` the one under the pointer or in a drag.
    pub fn paint(&self, painter: &Painter, tokens: &Tokens, camera: &Camera, rect: Rect, hot: Option<Handle>) {
        let Some(center) = self.at(camera, rect, Vec3::ZERO) else {
            return;
        };
        let active = tokens.color("warning");
        let color = |handle: Handle, axis: usize| {
            if hot == Some(handle) {
                active
            } else {
                tokens.color(AXIS_KEYS[axis])
            }
        };
        let width = 2.0;
        match self.tool {
            SceneTool::Move => {
                for normal in 0..3 {
                    if !self.plane_shows(normal) {
                        continue;
                    }
                    if let Some(quad) = self.plane_quad(camera, rect, normal) {
                        let ink = color(Handle::Plane(normal), normal).gamma_multiply(0.5);
                        painter.add(Shape::convex_polygon(quad.to_vec(), ink, Stroke::NONE));
                    }
                }
                for axis in self.order() {
                    if !self.axis_shows(axis) {
                        continue;
                    }
                    let ink = color(Handle::Axis(axis), axis);
                    let (Some(base), Some(tip)) = (
                        self.at(camera, rect, self.axes[axis] * 0.5),
                        self.at(camera, rect, self.axes[axis] * 0.6),
                    ) else {
                        continue;
                    };
                    painter.line_segment([center, base], Stroke::new(width, ink));
                    let along = (tip - base).normalized();
                    let across = vec2(-along.y, along.x) * (0.04 * self.unit * self.scale).max(3.0);
                    painter.add(Shape::convex_polygon(
                        vec![tip, base + across, base - across],
                        ink,
                        Stroke::NONE,
                    ));
                }
            }
            SceneTool::Scale => {
                for axis in self.order() {
                    if !self.axis_shows(axis) {
                        continue;
                    }
                    let ink = color(Handle::Axis(axis), axis);
                    let Some(end) = self.at(camera, rect, self.axes[axis] * 0.5) else {
                        continue;
                    };
                    painter.line_segment([center, end], Stroke::new(width, ink));
                    let half = (0.04 * self.unit * self.scale).max(3.0);
                    painter.rect_filled(Rect::from_center_size(end, vec2(half, half) * 2.0), 0.0, ink);
                }
                let half = (0.04 * self.unit * self.scale).max(3.0);
                let ink = if hot == Some(Handle::Uniform) {
                    active
                } else {
                    tokens.color("foreground").gamma_multiply(0.6)
                };
                painter.rect_filled(Rect::from_center_size(center, vec2(half, half) * 2.0), 0.0, ink);
            }
            SceneTool::Rotate => {
                for axis in 0..3 {
                    let ink = color(Handle::Ring(axis), axis);
                    let ring = self.ring(camera, rect, axis);
                    for pair in ring.windows(2) {
                        // the half facing away is drawn faint and takes no press
                        let (w, ink) = if pair[0].1 && pair[1].1 {
                            (width, ink)
                        } else {
                            (1.0, ink.gamma_multiply(0.25))
                        };
                        painter.line_segment([pair[0].0, pair[1].0], Stroke::new(w, ink));
                    }
                }
            }
            _ => {}
        }
    }

    /// The axes farthest from the viewer first, so the nearer are drawn over them.
    fn order(&self) -> [usize; 3] {
        let mut order = [0, 1, 2];
        order.sort_by(|&a, &b| self.axes[a].dot(self.eye).total_cmp(&self.axes[b].dot(self.eye)));
        order
    }

    /// Begins a drag on `handle` from `pointer`.
    pub fn begin(&self, handle: Handle, camera: &Camera, rect: Rect, pointer: Pos2, start: SceneTransform) -> Drag {
        let (origin, direction) = camera.ray(rect, pointer);
        let mut drag = Drag {
            handle,
            start,
            pivot: self.pivot,
            axes: self.axes,
            pointer,
            from: Vec3::ZERO,
            along: 0.0,
            angle: 0.0,
            length: 0.5 * self.unit * self.scale,
        };
        match handle {
            Handle::Axis(axis) => drag.along = along(self.pivot, self.axes[axis], origin, direction).unwrap_or(0.0),
            Handle::Plane(normal) | Handle::Ring(normal) => {
                drag.from = meet(self.pivot, self.axes[normal], origin, direction).unwrap_or(self.pivot);
            }
            Handle::Uniform => {}
        }
        drag
    }
}

/// A drag on a handle: what it began from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drag {
    pub handle: Handle,
    pub start: SceneTransform,
    pivot: Vec3,
    axes: [Vec3; 3],
    pointer: Pos2,
    /// Where the press met the handle's plane (a plane, a ring).
    from: Vec3,
    /// How far along the axis the press was (an arrow, a scale box).
    along: f32,
    /// How far a ring has turned so far, in radians, unsnapped.
    angle: f32,
    /// A scale handle's length on the screen.
    length: f32,
}

impl Drag {
    /// The object's transform with the pointer at `pointer`.
    pub fn update(
        &mut self,
        tool: SceneTool,
        space: TransformSpaceValue,
        snap: Option<SceneSnap>,
        camera: &Camera,
        rect: Rect,
        pointer: Pos2,
    ) -> SceneTransform {
        let (origin, direction) = camera.ray(rect, pointer);
        let start = self.start;
        let mut position = Vec3::from(start.position);
        let mut rotation = start.quat();
        let mut scale = Vec3::from(start.scale);
        let world = space == TransformSpaceValue::World;
        match (tool, self.handle) {
            (SceneTool::Move, Handle::Axis(axis)) => {
                let Some(now) = along(self.pivot, self.axes[axis], origin, direction) else {
                    return self.start;
                };
                let mut moved = now - self.along;
                if let Some(snap) = snap.filter(|_| !world) {
                    moved = round_to(moved, snap.move_by);
                }
                position += self.axes[axis] * moved;
                if let Some(snap) = snap.filter(|_| world) {
                    position[axis] = round_to(position[axis], snap.move_by);
                }
            }
            (SceneTool::Move, Handle::Plane(normal)) => {
                let Some(now) = meet(self.pivot, self.axes[normal], origin, direction) else {
                    return self.start;
                };
                let moved = now - self.from;
                let (a, b) = ((normal + 1) % 3, (normal + 2) % 3);
                match snap {
                    Some(snap) if world => {
                        position += moved;
                        position[a] = round_to(position[a], snap.move_by);
                        position[b] = round_to(position[b], snap.move_by);
                    }
                    Some(snap) => {
                        position += self.axes[a] * round_to(moved.dot(self.axes[a]), snap.move_by)
                            + self.axes[b] * round_to(moved.dot(self.axes[b]), snap.move_by);
                    }
                    None => position += moved,
                }
            }
            (SceneTool::Rotate, Handle::Ring(axis)) => {
                let normal = self.axes[axis];
                match meet(self.pivot, normal, origin, direction).filter(|_| direction.dot(normal).abs() > 0.05) {
                    Some(now) => {
                        let (v0, v1) = (self.from - self.pivot, now - self.pivot);
                        if v0.length_squared() > 1e-8 && v1.length_squared() > 1e-8 {
                            self.angle += normal.dot(v0.cross(v1)).atan2(v0.dot(v1));
                        }
                        self.from = now;
                    }
                    // seen edge on, the ring turns with the pointer across the screen
                    None => self.angle += (pointer.x - self.pointer.x) * 0.01,
                }
                self.pointer = pointer;
                let angle = match snap {
                    Some(snap) => round_to(self.angle, snap.rotate_by.to_radians()),
                    None => self.angle,
                };
                rotation = Quat::from_axis_angle(normal, angle) * rotation;
            }
            (SceneTool::Scale, Handle::Axis(axis)) => {
                let Some(now) = along(self.pivot, self.axes[axis], origin, direction) else {
                    return self.start;
                };
                if self.along.abs() > 1e-6 {
                    scale[axis] *= now / self.along;
                }
                if let Some(snap) = snap {
                    scale[axis] = round_to(scale[axis], snap.scale_by);
                }
            }
            (SceneTool::Scale, Handle::Uniform) => {
                let moved = (pointer.x - self.pointer.x) - (pointer.y - self.pointer.y);
                scale *= (1.0 + moved / self.length.max(1.0)).max(0.01);
                if let Some(snap) = snap {
                    scale = scale.map(|s| round_to(s, snap.scale_by));
                }
            }
            _ => return self.start,
        }
        SceneTransform::from_parts(position, rotation, scale)
    }
}

fn round_to(value: f32, step: f32) -> f32 {
    if step > 0.0 {
        (value / step).round() * step
    } else {
        value
    }
}

/// How far along the line through `pivot` in `axis` the ray comes nearest to it.
fn along(pivot: Vec3, axis: Vec3, origin: Vec3, direction: Vec3) -> Option<f32> {
    let w = pivot - origin;
    let (a, b, c) = (axis.dot(axis), axis.dot(direction), direction.dot(direction));
    let (d, e) = (axis.dot(w), direction.dot(w));
    let denominator = a * c - b * b;
    (denominator.abs() > 1e-6).then(|| (b * e - c * d) / denominator)
}

/// Where the ray meets the plane through `pivot` facing `normal`.
fn meet(pivot: Vec3, normal: Vec3, origin: Vec3, direction: Vec3) -> Option<Vec3> {
    let facing = normal.dot(direction);
    if facing.abs() < 1e-6 {
        return None;
    }
    let t = normal.dot(pivot - origin) / facing;
    (t > 0.0).then(|| origin + direction * t)
}

fn segment_distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

fn inside(p: Pos2, quad: &[Pos2; 4]) -> bool {
    let mut sign = 0.0_f32;
    for i in 0..4 {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let cross = (b - a).x * (p - a).y - (b - a).y * (p - a).x;
        if cross.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_point_along_an_axis() {
        // a ray straight down onto the X axis at x = 2
        let t = along(Vec3::ZERO, Vec3::X, Vec3::new(2.0, 5.0, 0.0), Vec3::NEG_Y).unwrap();
        assert!((t - 2.0).abs() < 1e-5);
        assert_eq!(
            meet(Vec3::ZERO, Vec3::Y, Vec3::new(1.0, 3.0, 2.0), Vec3::NEG_Y),
            Some(Vec3::new(1.0, 0.0, 2.0))
        );
    }

    #[test]
    fn snapping_rounds_to_the_step() {
        assert_eq!(round_to(1.26, 0.5), 1.5);
        assert_eq!(round_to(-0.2, 0.5), -0.0);
        assert!((round_to(20f32.to_radians(), 15f32.to_radians()) - 15f32.to_radians()).abs() < 1e-6);
    }
}
