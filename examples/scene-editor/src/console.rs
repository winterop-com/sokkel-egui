//! What the scene, its scripts and the editor tell the console, as the web's `console.ts`.

use std::sync::atomic::{AtomicI64, Ordering};

use sokkel_egui::{LogLevel, LogLine};

static LOCAL_OFFSET: AtomicI64 = AtomicI64::new(0);

/// Sets how far the computer's zone stands from UTC, in milliseconds; UTC until then, as the
/// tests run.
pub fn set_local_offset(ms: i64) {
    LOCAL_OFFSET.store(ms, Ordering::Relaxed);
}

/// The wall clock as the console prints it: `20:14:02.118`, at `ms` since 1970 in the zone set.
pub fn stamp(ms: i64) -> String {
    let within = (ms + LOCAL_OFFSET.load(Ordering::Relaxed)).rem_euclid(86_400_000);
    let (hours, minutes) = (within / 3_600_000, within / 60_000 % 60);
    let (seconds, millis) = (within / 1000 % 60, within % 1000);
    format!("{hours:02}:{minutes:02}:{seconds:02}.{millis:03}")
}

/// A line of the console, stamped at `ms`.
pub fn line(level: LogLevel, source: &str, text: impl Into<String>, ms: i64) -> LogLine {
    LogLine {
        at: Some(stamp(ms)),
        level: Some(level),
        source: Some(source.to_owned()),
        text: text.into(),
        fields: Vec::new(),
    }
}
