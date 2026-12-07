//! How a position and a map's scale are written, after sokkel-ui-maps' `formatCoordinates` and
//! `roundScale`: latitude first with each hemisphere's letter, in decimal degrees or degrees,
//! minutes and seconds, and the round length a scale bar is drawn at. A position is `(lat, lon)` in
//! degrees, as [`crate::geodesy`] takes it.

use sokkel_egui::numbers::{locale_number, to_fixed};

use crate::geodesy::DistanceUnit;

/// How a position is written: decimal degrees, or degrees, minutes and seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoordinateFormat {
    #[default]
    Decimal,
    Dms,
}

/// The letters a position's hemispheres are written with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hemispheres {
    pub north: String,
    pub south: String,
    pub east: String,
    pub west: String,
}

impl Default for Hemispheres {
    fn default() -> Self {
        Self {
            north: "N".into(),
            south: "S".into(),
            east: "E".into(),
            west: "W".into(),
        }
    }
}

fn dms(value: f64) -> String {
    let whole = value.abs();
    let mut deg = whole.floor();
    let mut min = ((whole - deg) * 60.0).floor();
    let mut sec = (((whole - deg) * 60.0 - min) * 60.0).round();
    if sec == 60.0 {
        sec = 0.0;
        min += 1.0;
    }
    if min == 60.0 {
        min = 0.0;
        deg += 1.0;
    }
    format!("{deg}° {min:02}′ {sec:02}″")
}

/// A position written latitude first, each with its hemisphere: `60.3913° N, 5.3221° E`, or in
/// degrees, minutes and seconds: `60° 23′ 29″ N, 5° 19′ 20″ E`.
pub fn format_coordinates((lat, lon): (f64, f64), format: CoordinateFormat, hemispheres: &Hemispheres) -> String {
    let lat_letter = if lat < 0.0 {
        &hemispheres.south
    } else {
        &hemispheres.north
    };
    let lon_letter = if lon < 0.0 {
        &hemispheres.west
    } else {
        &hemispheres.east
    };
    match format {
        CoordinateFormat::Dms => format!("{} {lat_letter}, {} {lon_letter}", dms(lat), dms(lon)),
        CoordinateFormat::Decimal => format!(
            "{}° {lat_letter}, {}° {lon_letter}",
            to_fixed(lat.abs(), 4),
            to_fixed(lon.abs(), 4)
        ),
    }
}

/// A round length for a scale bar no longer than `max_meters`: 1, 2 or 5 times a power of ten in
/// the unit's own measure (in meters below a kilometer), as its meters, its value in that measure
/// and whether that measure is meters.
pub fn round_scale(max_meters: f64, unit: DistanceUnit) -> (f64, f64, bool) {
    let small = unit == DistanceUnit::Km && max_meters < 1000.0;
    let per = if small { 1.0 } else { unit.meters() };
    let most = max_meters / per;
    if most.is_nan() || most <= 0.0 || !most.is_finite() {
        return (0.0, 0.0, small);
    }
    let power = 10f64.powf(most.log10().floor());
    let step = [5.0, 2.0, 1.0]
        .into_iter()
        .map(|each| each * power)
        .find(|each| *each <= most)
        .unwrap_or(power);
    (step * per, step, small)
}

/// The scale bar for a map whose `meters` span `pixels` across its middle: the longest round
/// length that fits in `max_width`, as its width and its words (`20 km`, `500 m`).
pub fn scale_bar(meters: f64, pixels: f64, unit: DistanceUnit, max_width: f64) -> Option<(f32, String)> {
    if meters.is_nan() || pixels.is_nan() || meters <= 0.0 || pixels <= 0.0 {
        return None;
    }
    let per_pixel = meters / pixels;
    let (round, value, small) = round_scale(per_pixel * max_width, unit);
    if round == 0.0 {
        return None;
    }
    let symbol = if small { "m" } else { unit.symbol() };
    Some((
        (round / per_pixel).round() as f32,
        format!("{} {symbol}", locale_number(value)),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BERGEN: (f64, f64) = (60.3913, 5.3221);

    #[test]
    fn positions_are_written_latitude_first() {
        let words = Hemispheres::default();
        assert_eq!(
            format_coordinates(BERGEN, CoordinateFormat::Decimal, &words),
            "60.3913° N, 5.3221° E"
        );
        assert_eq!(
            format_coordinates(BERGEN, CoordinateFormat::Dms, &words),
            "60° 23′ 29″ N, 5° 19′ 20″ E"
        );
        assert_eq!(
            format_coordinates((-33.9, -18.4), CoordinateFormat::Decimal, &words),
            "33.9000° S, 18.4000° W"
        );
    }

    #[test]
    fn a_scale_bar_is_a_round_length_that_fits() {
        assert_eq!(round_scale(870.0, DistanceUnit::Km), (500.0, 500.0, true));
        assert_eq!(round_scale(34_000.0, DistanceUnit::Km), (20_000.0, 20.0, false));
        assert_eq!(round_scale(0.0, DistanceUnit::Km).0, 0.0);
        // 100 m across 100 pixels: 96 m fits, 50 m drawn 50 wide
        assert_eq!(
            scale_bar(100.0, 100.0, DistanceUnit::Km, 96.0),
            Some((50.0, "50 m".into()))
        );
        assert_eq!(
            scale_bar(1_000_000.0, 100.0, DistanceUnit::Km, 96.0),
            Some((50.0, "500 km".into()))
        );
        assert_eq!(scale_bar(0.0, 100.0, DistanceUnit::Km, 96.0), None);
    }
}
