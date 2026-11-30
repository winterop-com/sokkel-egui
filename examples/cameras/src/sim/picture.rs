//! One picture of a camera's view at a moment, as the web's `drawPicture` paints it on a canvas:
//! the sky, then the water with its far shore, swell and quay, or the ground with its buildings,
//! road and path; what moves through it, farthest first; and a little grain, as a camera has.
//!
//! These are the picture's own colors, what the camera sees and not the interface, so they are the
//! scene's and not tokens. The shapes go onto the shared clips' `Canvas`, in the picture's own
//! pixels, clipped to the picture.

use eframe::egui::{Painter, Rect};
use tidevann_shared::clips::Seeded;
use tidevann_shared::clips::scenes::{Canvas, Rgba, hsl};

use super::world::{BUILDINGS, CameraSpec, HORIZON, Label, SceneKind, View, WIDE, daylight, seen_at};

/// `#rrggbb` as the canvas reads it.
fn hex(color: &str) -> Rgba {
    let channel = |at: usize| f64::from(u8::from_str_radix(&color[at..at + 2], 16).unwrap_or(0));
    Rgba::new(channel(1), channel(3), channel(5), 1.0)
}

/// A color as `globalAlpha` paints it.
fn faded(mut color: Rgba, alpha: f64) -> Rgba {
    color.a *= alpha;
    color
}

/// A seed as `seed >>> 0` takes it.
fn uint32(value: f64) -> u32 {
    value.trunc().rem_euclid(4_294_967_296.0) as u32
}

/// Paints a camera's view at `t` into `rect`.
pub fn paint_picture(painter: &Painter, rect: Rect, camera: &CameraSpec, view: View, t: f64) {
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let c = Canvas::new(&painter, rect);
    let (w, h) = (c.w, c.h);
    let sx = |x: f64| (x - view.x) * view.zoom * w;
    let sy = |y: f64| (y - view.y) * view.zoom * h;
    let zx = view.zoom * w;
    let zy = view.zoom * h;
    let light = daylight(t);
    // Sky, then water or ground below the horizon.
    c.rect_down(
        0.0,
        0.0,
        w,
        h,
        (sy(0.0), sy(HORIZON)),
        &[
            (0.0, hsl(210.0, 45.0, 20.0 + 50.0 * light, 1.0)),
            (1.0, hsl(205.0, 35.0, 35.0 + 45.0 * light, 1.0)),
        ],
    );
    match camera.kind {
        SceneKind::Water => {
            c.rect(
                0.0,
                sy(HORIZON),
                w,
                sy(1.0) - sy(HORIZON),
                hsl(200.0, 35.0, 14.0 + 28.0 * light, 1.0),
            );
            // The far shore, the swell's lines and the quay along the bottom.
            let shore = hsl(150.0, 15.0, 12.0 + 22.0 * light, 1.0);
            let mut edge = vec![(sx(0.0), sy(HORIZON))];
            let mut x = 0.0;
            while x <= WIDE {
                let rise = 0.02 + 0.03 * (x * 3.0 + f64::from(camera.seed)).sin().abs();
                edge.push((sx(x), sy(HORIZON - rise)));
                x += 0.1;
            }
            edge.push((sx(WIDE), sy(HORIZON)));
            c.fill_under(&edge, sy(HORIZON), |_| shore);
            let swell = hsl(200.0, 30.0, 30.0 + 30.0 * light, 0.35);
            let width = 1.0_f64.max(zy * 0.002);
            for row in 0..9 {
                let y = HORIZON + 0.04 + f64::from(row) * 0.045;
                let mut line = Vec::new();
                let mut x = 0.0;
                while x <= WIDE {
                    let wave = (x * 9.0 + t * 0.8 + f64::from(row)).sin() * 0.004;
                    line.push((sx(x), sy(y + wave)));
                    x += 0.05;
                }
                c.line(&line, width, swell);
            }
            c.rect(
                0.0,
                sy(0.8),
                w,
                sy(1.0) - sy(0.8),
                hsl(30.0, 8.0, 22.0 + 30.0 * light, 1.0),
            );
            let bollard = hsl(30.0, 8.0, 14.0 + 20.0 * light, 1.0);
            let mut x = 0.05;
            while x < WIDE {
                c.rect(sx(x), sy(0.79), 0.012 * zx, 0.03 * zy, bollard);
                x += 0.25;
            }
        }
        SceneKind::Land => {
            c.rect(
                0.0,
                sy(HORIZON),
                w,
                sy(1.0) - sy(HORIZON),
                hsl(95.0, 18.0, 14.0 + 26.0 * light, 1.0),
            );
            let alpha = 0.5 + 0.5 * light;
            for building in BUILDINGS.get(camera.id).map(Vec::as_slice).unwrap_or_default() {
                c.rect(
                    sx(building.x),
                    sy(HORIZON - building.h),
                    building.w * zx,
                    building.h * zy,
                    faded(hex(building.color), alpha),
                );
                // Lit windows after dark.
                if light < 0.6 {
                    let lit = faded(hex("#f3d27a"), alpha);
                    let mut wx = building.x + 0.015;
                    while wx < building.x + building.w - 0.02 {
                        c.rect(sx(wx), sy(HORIZON - building.h + 0.03), 0.008 * zx, 0.015 * zy, lit);
                        wx += 0.03;
                    }
                }
            }
            // The road, its middle line and the path beside it.
            c.rect(
                0.0,
                sy(0.6),
                w,
                sy(0.82) - sy(0.6),
                hsl(220.0, 6.0, 14.0 + 22.0 * light, 1.0),
            );
            let middle = hsl(48.0, 70.0, 40.0 + 30.0 * light, 1.0);
            let mut x = 0.0;
            while x < WIDE {
                c.rect(sx(x), sy(0.705), 0.04 * zx, 0.006 * zy, middle);
                x += 0.08;
            }
            c.rect(
                0.0,
                sy(0.84),
                w,
                sy(1.0) - sy(0.84),
                hsl(35.0, 10.0, 26.0 + 30.0 * light, 1.0),
            );
        }
    }
    // What moves, farthest first.
    let mut seen = seen_at(camera.id, t);
    seen.sort_by(|a, b| a.foot[1].total_cmp(&b.foot[1]));
    for one in &seen {
        let x = sx(one.x * WIDE);
        let y = sy(one.y);
        let bw = one.w * WIDE * zx;
        let bh = one.h * zy;
        let body = hex(one.color);
        match one.label {
            Label::Vessel => {
                c.polygon(
                    &[
                        (x, y + bh * 0.55),
                        (x + bw, y + bh * 0.55),
                        (x + bw * 0.88, y + bh),
                        (x + bw * 0.1, y + bh),
                    ],
                    body,
                );
                c.rect(x + bw * 0.3, y + bh * 0.15, bw * 0.35, bh * 0.4, hex("#eceae4"));
                c.rect(x + bw * 0.45, y, bw * 0.05, bh * 0.2, hex("#3a3f46"));
            }
            Label::Vehicle => {
                c.rect(x, y + bh * 0.3, bw, bh * 0.5, body);
                c.rect(x + bw * 0.2, y, bw * 0.55, bh * 0.35, body);
                let wheel = hex("#16181c");
                c.circle(x + bw * 0.22, y + bh * 0.82, bh * 0.17, wheel);
                c.circle(x + bw * 0.78, y + bh * 0.82, bh * 0.17, wheel);
                if light < 0.6 {
                    c.rect(x - bw * 0.02, y + bh * 0.4, bw * 0.06, bh * 0.12, hex("#fff4c2"));
                }
            }
            Label::Person => {
                let step = (t * 6.0 + one.foot[0] * 40.0).sin();
                c.rect(x + bw * 0.15, y + bh * 0.22, bw * 0.7, bh * 0.45, body);
                c.circle(x + bw / 2.0, y + bh * 0.11, bw * 0.38, hex("#e6c7a8"));
                let legs = hex("#2b2f36");
                c.rect(x + bw * (0.2 + step * 0.1), y + bh * 0.66, bw * 0.25, bh * 0.34, legs);
                c.rect(x + bw * (0.55 - step * 0.1), y + bh * 0.66, bw * 0.25, bh * 0.34, legs);
            }
        }
    }
    // A little grain, as a camera has.
    let speck = Rgba::new(0.0, 0.0, 0.0, 0.05);
    let mut random = Seeded::new(uint32((t * 8.0).floor()));
    for _ in 0..80 {
        let x = random.next() * w;
        let y = random.next() * h;
        c.rect(x, y, 2.0, 2.0, speck);
    }
}
