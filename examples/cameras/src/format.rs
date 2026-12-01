//! How the watch writes its times, as the web's `format.ts`: the clock in 24 hours, a day and a
//! time, how long ago, and a span of the review. Times are written in UTC, the zone the web's
//! tests run in.

use tidevann_shared::js::{MONTHS, utc_parts};

/// Scene seconds as milliseconds, as `new Date(t * 1000)` holds them (cut toward zero).
fn ms(t: f64) -> i64 {
    (t * 1000.0) as i64
}

/// Scene seconds as the clock on the wall: `14:03:22`.
pub fn format_clock(t: f64) -> String {
    let (.., hour, minute, second) = utc_parts(ms(t));
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// Scene seconds as a day and a time, as a browser writes `en-GB`: `30 Nov, 14:03`.
pub fn format_stamp(t: f64) -> String {
    let (_, month, day, hour, minute, _) = utc_parts(ms(t));
    format!("{day} {}, {hour:02}:{minute:02}", MONTHS[(month - 1) as usize])
}

/// How long ago, in plain words: just now, 4 min ago, 2 h ago.
pub fn format_ago(t: f64, from: f64) -> String {
    let seconds = crate::sim::world::js_round(from - t).max(0.0);
    if seconds < 45.0 {
        return "just now".to_owned();
    }
    let minutes = crate::sim::world::js_round(seconds / 60.0);
    if minutes < 60.0 {
        return format!("{minutes} min ago");
    }
    format!("{} h ago", crate::sim::world::js_round(minutes / 60.0))
}

/// Seconds into a review as minutes and seconds: `12:05`.
pub fn format_offset(seconds: f64) -> String {
    let whole = seconds.floor().max(0.0) as i64;
    format!("{}:{:02}", whole / 60, whole % 60)
}
