//! The watch on its held clock: the rows heard a moment after it opens, the half hour before it
//! watched at once for alerts (each zone's hit once, primary zones and cameras that send nothing
//! left out), a reconnect that records again three seconds on, and recording turned on and off.

use cameras::data::{AlertTone, KEPT, Watch, seed_zones, sending};
use cameras::settings::Settings;
use cameras::sim::zones::hits_between;
use sokkel_egui::{CameraState, ZoneTone};
use tidevann_shared::backend::LATENCY;

const NOW: i64 = 1_796_047_402_000;

fn opened() -> Watch {
    let mut watch = Watch::new(NOW, 0.0, Settings::default());
    assert!(!watch.ready(), "nothing is heard before the backend answers");
    watch.advance(NOW + LATENCY);
    assert!(watch.ready());
    watch
}

#[test]
fn opening_raises_what_the_zones_saw_in_the_half_hour_before() {
    let mut watch = opened();
    let to = watch.now().floor();
    let zones = seed_zones();
    let mut expected: Vec<String> = Vec::new();
    for row in watch.cameras.seen() {
        if !sending(Some(row)) {
            continue;
        }
        for hit in hits_between(&row.id, &zones, to - KEPT, to) {
            let id = format!("{}/{}/{}", row.id, hit.zone.id, hit.detection);
            if hit.zone.tone != ZoneTone::Primary && !expected.contains(&id) {
                expected.push(id);
            }
        }
    }
    assert!(!expected.is_empty());
    watch.advance(NOW + 2 * LATENCY);
    let raised: Vec<String> = watch.alerts.seen().iter().map(|alert| alert.id.clone()).collect();
    assert_eq!(raised, expected);
    assert!(
        watch
            .alerts
            .seen()
            .iter()
            .all(|alert| !alert.camera.starts_with("larkspur-pier")),
        "an offline camera raises nothing"
    );
    // the next second raises only what is new
    let before = watch.alerts.seen().len();
    watch.advance(NOW + 1000 + 2 * LATENCY);
    assert!(watch.alerts.seen().len() >= before);
    assert_eq!(watch.checked, (NOW / 1000 + 1) as f64);
    let told = watch.raised.as_ref().map(|alert| alert.tone);
    assert!(told.is_none() || told == Some(AlertTone::Critical));
}

#[test]
fn a_reconnect_records_again_three_seconds_on() {
    let mut watch = opened();
    watch.reconnect("larkspur-pier");
    watch.advance(NOW + 2 * LATENCY);
    assert_eq!(
        watch.cameras.seen_get("larkspur-pier").map(|row| row.state),
        Some(CameraState::Connecting)
    );
    watch.advance(NOW + LATENCY + 3000 + LATENCY);
    let row = watch.cameras.seen_get("larkspur-pier").expect("the pier");
    assert_eq!(row.state, CameraState::Recording);
    assert_eq!(row.recording_since, Some((NOW + LATENCY + 3000) as f64 / 1000.0));
}

#[test]
fn recording_turned_off_and_on() {
    let mut watch = opened();
    watch.set_recording("harbor-gate", false);
    watch.advance(NOW + 2 * LATENCY);
    let row = watch.cameras.seen_get("harbor-gate").expect("the gate");
    assert_eq!((row.state, row.recording_since), (CameraState::Live, None));
    watch.set_recording("harbor-gate", true);
    watch.take_offline("juniper-yard");
    watch.advance(NOW + 3 * LATENCY);
    let row = watch.cameras.seen_get("harbor-gate").expect("the gate");
    assert_eq!(row.state, CameraState::Recording);
    assert_eq!(row.recording_since, Some((NOW + 2 * LATENCY) as f64 / 1000.0));
    assert_eq!(
        watch.cameras.seen_get("juniper-yard").map(|row| row.state),
        Some(CameraState::Offline)
    );
}
