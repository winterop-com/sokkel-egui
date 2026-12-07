//! Distances, bearings and the lines between positions over the earth, after sokkel-ui-maps'
//! `geodesy`: the great circle on a sphere of the earth's mean radius, and the rhumb line, the line
//! a straight stroke on a Mercator map is. A position here is `(lat, lon)` in degrees, as a
//! [`Route`](crate::Route)'s points are.

/// The earth's mean radius in meters, which the great-circle formulas take as a sphere's.
pub const EARTH_RADIUS: f64 = 6_371_008.8;

/// A unit distances are written in: kilometers, statute miles or nautical miles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DistanceUnit {
    #[default]
    Km,
    Mi,
    Nmi,
}

impl DistanceUnit {
    /// How many meters one of the unit is.
    pub fn meters(self) -> f64 {
        match self {
            Self::Km => 1000.0,
            Self::Mi => 1609.344,
            Self::Nmi => 1852.0,
        }
    }

    /// How the unit is written after a number.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Km => "km",
            Self::Mi => "mi",
            Self::Nmi => "NM",
        }
    }
}

/// A bearing brought into 0 up to but not including 360 degrees.
pub fn normalize_bearing(bearing: f64) -> f64 {
    let turned = bearing.rem_euclid(360.0);
    if turned >= 360.0 { 0.0 } else { turned }
}

/// A longitude brought into -180 to 180.
fn wrap_longitude(lon: f64) -> f64 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}

/// The great-circle distance between two positions, in meters, by the haversine formula.
pub fn distance(from: (f64, f64), to: (f64, f64)) -> f64 {
    let (lat1, lon1) = (from.0.to_radians(), from.1.to_radians());
    let (lat2, lon2) = (to.0.to_radians(), to.1.to_radians());
    let h = ((lat2 - lat1) / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * ((lon2 - lon1) / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS * h.sqrt().min(1.0).asin()
}

/// The initial bearing from one position toward another along the great circle, in degrees from
/// north, 0 to 360.
pub fn bearing(from: (f64, f64), to: (f64, f64)) -> f64 {
    let (lat1, lon1) = (from.0.to_radians(), from.1.to_radians());
    let (lat2, lon2) = (to.0.to_radians(), to.1.to_radians());
    let y = (lon2 - lon1).sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * (lon2 - lon1).cos();
    normalize_bearing(y.atan2(x).to_degrees())
}

/// The position reached by going `meters` from a position on a bearing in degrees, along the great
/// circle.
pub fn destination(from: (f64, f64), heading: f64, meters: f64) -> (f64, f64) {
    let (lat1, lon1) = (from.0.to_radians(), from.1.to_radians());
    let angle = meters / EARTH_RADIUS;
    let theta = heading.to_radians();
    let lat2 = (lat1.sin() * angle.cos() + lat1.cos() * angle.sin() * theta.cos()).asin();
    let lon2 = lon1 + (theta.sin() * angle.sin() * lat1.cos()).atan2(angle.cos() - lat1.sin() * lat2.sin());
    (lat2.to_degrees(), wrap_longitude(lon2.to_degrees()))
}

/// The great circle between two positions as `steps` + 1 positions, both ends included; its
/// longitudes run on past 180 rather than jump back, so a line across the antimeridian stays whole.
pub fn great_circle(from: (f64, f64), to: (f64, f64), steps: usize) -> Vec<(f64, f64)> {
    let meters = distance(from, to);
    if meters == 0.0 || steps < 1 {
        return vec![from, to];
    }
    let (lat1, lon1) = (from.0.to_radians(), from.1.to_radians());
    let (lat2, lon2) = (to.0.to_radians(), to.1.to_radians());
    let angle = meters / EARTH_RADIUS;
    let mut line = vec![from];
    for step in 1..steps {
        let f = step as f64 / steps as f64;
        let a = ((1.0 - f) * angle).sin() / angle.sin();
        let b = (f * angle).sin() / angle.sin();
        let x = a * lat1.cos() * lon1.cos() + b * lat2.cos() * lon2.cos();
        let y = a * lat1.cos() * lon1.sin() + b * lat2.cos() * lon2.sin();
        let z = a * lat1.sin() + b * lat2.sin();
        line.push((z.atan2((x * x + y * y).sqrt()).to_degrees(), y.atan2(x).to_degrees()));
    }
    line.push(to);
    for index in 1..line.len() {
        let previous = line[index - 1].1;
        line[index].1 = run_on(previous, line[index].1);
    }
    line
}

/// A longitude moved by whole turns to within half a turn of `near`.
pub(crate) fn run_on(near: f64, lon: f64) -> f64 {
    near + (lon - near + 180.0).rem_euclid(360.0) - 180.0
}

/// How far north a latitude stands on a Mercator map, in radians of the stretched scale.
fn mercator_y(lat: f64) -> f64 {
    (std::f64::consts::FRAC_PI_4 + lat.to_radians() / 2.0).tan().ln()
}

/// The constant bearing from one position to another along the rhumb line, in degrees from north,
/// 0 to 360.
pub fn rhumb_bearing(from: (f64, f64), to: (f64, f64)) -> f64 {
    let dy = mercator_y(to.0) - mercator_y(from.0);
    normalize_bearing(wrap_longitude(to.1 - from.1).to_radians().atan2(dy).to_degrees())
}

/// The distance along the rhumb line between two positions, in meters.
pub fn rhumb_distance(from: (f64, f64), to: (f64, f64)) -> f64 {
    let d_lat = (to.0 - from.0).to_radians();
    let dy = mercator_y(to.0) - mercator_y(from.0);
    // along a parallel the stretch is the cosine of the latitude itself
    let q = if dy.abs() > 1e-12 {
        d_lat / dy
    } else {
        from.0.to_radians().cos()
    };
    let d_lon = wrap_longitude(to.1 - from.1).to_radians();
    (d_lat * d_lat + q * q * d_lon * d_lon).sqrt() * EARTH_RADIUS
}

/// The position halfway along the rhumb line between two positions: the middle of a straight
/// stroke on a Mercator map.
pub fn rhumb_middle(from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    let lon = from.1 + wrap_longitude(to.1 - from.1) / 2.0;
    let y = (mercator_y(from.0) + mercator_y(to.0)) / 2.0;
    (
        (2.0 * y.exp().atan() - std::f64::consts::FRAC_PI_2).to_degrees(),
        wrap_longitude(lon),
    )
}

/// The arc of a circle `meters` round a position, from one bearing clockwise to another, as
/// `steps` + 1 positions along it; from 0 to 360 it is the whole circle, closed. Its longitudes run
/// on from the middle's, so a circle across the antimeridian stays whole.
pub fn arc(center: (f64, f64), meters: f64, from: f64, to: f64, steps: usize) -> Vec<(f64, f64)> {
    let sweep = to - from;
    (0..=steps)
        .map(|index| {
            let (lat, lon) = destination(center, from + sweep * index as f64 / steps.max(1) as f64, meters);
            (lat, run_on(center.1, lon))
        })
        .collect()
}

/// A number in en-US's way, with at most `digits` figures after the point and at least `least`,
/// its thousands grouped by commas: `1,250`, `2.5`.
pub(crate) fn group_number(value: f64, least: usize, digits: usize) -> String {
    let text = format!("{:.*}", digits, value.abs());
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut fraction = fraction.to_string();
    while fraction.len() > least && fraction.ends_with('0') {
        fraction.pop();
    }
    let mut grouped = String::new();
    for (index, c) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let sign = if value < 0.0 && text.chars().any(|c| c.is_ascii_digit() && c != '0') {
        "-"
    } else {
        ""
    };
    if fraction.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{fraction}")
    }
}

/// A distance written in a unit: three significant figures below 100, whole above (`4.27 km`,
/// `38.1 km`, `412 km`), and whole meters for less than a kilometer.
pub fn format_distance(meters: f64, unit: DistanceUnit) -> String {
    if unit == DistanceUnit::Km && meters < 1000.0 {
        return format!("{} m", group_number(meters, 0, 0));
    }
    let value = meters / unit.meters();
    let digits = if value < 10.0 {
        2
    } else if value < 100.0 {
        1
    } else {
        0
    };
    format!("{} {}", group_number(value, digits, digits), unit.symbol())
}

/// A bearing written as whole degrees, three digits wide: `047°`.
pub fn format_bearing(value: f64) -> String {
    format!("{:03}°", (normalize_bearing(value).round() as i64) % 360)
}

/// A ring's distance as it is written on the ring: in the unit with no more figures than it has
/// (`20 km`, `2.5 NM`), and whole meters under a kilometer.
pub fn ring_distance(meters: f64, unit: DistanceUnit) -> String {
    if unit == DistanceUnit::Km && meters < 1000.0 {
        return format!("{} m", group_number(meters, 0, 0));
    }
    format!("{} {}", group_number(meters / unit.meters(), 0, 2), unit.symbol())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_and_bearings_follow_the_great_circle() {
        let (oslo, bergen) = ((59.9139, 10.7522), (60.3913, 5.3221));
        assert!((distance(oslo, bergen) - 305_000.0).abs() < 2_000.0);
        assert!((bearing((0.0, 0.0), (1.0, 0.0)) - 0.0).abs() < 1e-9);
        assert!((bearing((0.0, 0.0), (0.0, 1.0)) - 90.0).abs() < 1e-9);
        let there = destination(oslo, 90.0, 10_000.0);
        assert!((distance(oslo, there) - 10_000.0).abs() < 1.0);
    }

    #[test]
    fn a_great_circle_runs_across_the_antimeridian_whole() {
        let line = great_circle((10.0, 170.0), (10.0, -170.0), 4);
        assert_eq!(line.len(), 5);
        assert!(line.windows(2).all(|pair| (pair[1].1 - pair[0].1).abs() < 10.0));
        assert!((line[4].1 - 190.0).abs() < 1e-9);
    }

    #[test]
    fn the_rhumb_line_keeps_its_bearing() {
        assert!((rhumb_bearing((60.0, 5.0), (60.0, 6.0)) - 90.0).abs() < 1e-9);
        let along = rhumb_distance((60.0, 5.0), (60.0, 6.0));
        assert!((along - 55_597.0).abs() < 50.0);
        let middle = rhumb_middle((0.0, 0.0), (0.0, 10.0));
        assert!(middle.0.abs() < 1e-9 && (middle.1 - 5.0).abs() < 1e-9);
    }

    #[test]
    fn distances_are_written_as_the_web_writes_them() {
        assert_eq!(format_distance(420.0, DistanceUnit::Km), "420 m");
        assert_eq!(format_distance(4_270.0, DistanceUnit::Km), "4.27 km");
        assert_eq!(format_distance(38_100.0, DistanceUnit::Km), "38.1 km");
        assert_eq!(format_distance(235_400.0, DistanceUnit::Km), "235 km");
        assert_eq!(format_distance(1_234_000.0, DistanceUnit::Km), "1,234 km");
        assert_eq!(format_bearing(10.2), "010°");
        assert_eq!(format_bearing(359.7), "000°");
        assert_eq!(ring_distance(20_000.0, DistanceUnit::Km), "20 km");
        assert_eq!(ring_distance(4_630.0, DistanceUnit::Nmi), "2.5 NM");
        assert_eq!(ring_distance(500.0, DistanceUnit::Km), "500 m");
        assert_eq!(ring_distance(500.0, DistanceUnit::Mi), "0.31 mi");
    }
}
