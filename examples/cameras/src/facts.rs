//! What a tile says of its camera beside the picture, as the web's `facts.tsx`: a battery camera's
//! charge, the signal it sends on, and how far behind live its picture runs, moving slowly with the
//! scene's clock.

use sokkel_egui::{CameraFact, Icon};

use crate::data::{CameraRow, sending};
use crate::sim::world::CameraSpec;

/// A slow swing between 0 and 1, its own for each camera.
fn swing(seed: f64, t: f64, period: f64) -> f64 {
    0.5 + 0.5 * (t / period + seed).sin()
}

/// A number rounded as JavaScript's `Math.round` rounds it: a half up, toward positive infinity.
fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// A number to one decimal as JavaScript's `toFixed(1)` writes it.
fn fixed1(x: f64) -> String {
    format!("{:.1}", round(x * 10.0) / 10.0)
}

/// The charge a battery camera holds: it runs down through the day and is topped up at midnight.
pub fn charge_of(t: f64) -> f64 {
    round(96.0 - (t.rem_euclid(86_400.0) / 86_400.0) * 70.0)
}

/// A camera's facts as its tile shows them: the charge while it rests, and the signal and the lag
/// too while it sends.
pub fn facts_of(spec: &CameraSpec, row: Option<&CameraRow>, t: f64) -> Vec<CameraFact> {
    let mut facts = Vec::new();
    let on = sending(row);
    let asleep = row.is_some_and(|row| row.state == sokkel_egui::CameraState::Asleep);
    if spec.battery && (on || asleep) {
        let charge = charge_of(t);
        let icon = if charge < 30.0 {
            Icon::BatteryLow
        } else {
            Icon::BatteryMedium
        };
        facts.push(CameraFact::new("battery", "Battery", format!("{charge}%")).icon(icon));
    }
    if on {
        let seed = f64::from(spec.seed);
        let signal = round(-48.0 - 22.0 * swing(seed, t, 90.0));
        facts.push(CameraFact::new("signal", "Signal", format!("\u{2212}{} dBm", -signal)).icon(Icon::Wifi));
        let behind = 0.4 + 0.8 * swing(seed * 2.0, t, 40.0);
        facts.push(CameraFact::new("behind", "Behind live", format!("{} s", fixed1(behind))).icon(Icon::Timer));
    }
    facts
}
