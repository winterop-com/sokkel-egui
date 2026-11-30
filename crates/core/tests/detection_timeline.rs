//! A detection timeline of a street's twelve seconds: the alerts' lane first, a lane per kind of
//! thing, a walker lost and found as two stretches, the playhead, and presses that seek: a span to
//! its start, a lane anywhere to that moment.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::detections::{DetectionTiming, detection_spans};
use sokkel_egui::{Appearance, Detection, DetectionSample, DetectionTimeline, TimelineSpan, TrackAffiliation, install};

fn sampled(from: f64, to: f64, skip: impl Fn(f64) -> bool) -> Vec<DetectionSample> {
    (0..=48)
        .map(|step| f64::from(step) * 0.25)
        .filter(|t| *t >= from && *t <= to && !skip(*t))
        .map(|t| DetectionSample::new(t, 0.5, 0.5, 0.1, 0.2))
        .collect()
}

fn spans() -> Vec<TimelineSpan> {
    let street = vec![
        Detection::new("p-17", sampled(0.0, 11.75, |_| false)).label("person"),
        Detection::new("p-23", sampled(0.0, 11.75, |t| t > 4.6 && t < 5.9))
            .label("person")
            .affiliation(TrackAffiliation::Unknown),
        Detection::new("v-4", sampled(1.25, 7.0, |_| false))
            .label("vehicle")
            .affiliation(TrackAffiliation::Neutral),
    ];
    detection_spans(&street, DetectionTiming::default())
        .into_iter()
        .map(|span| {
            let alert = span.affiliation == Some(TrackAffiliation::Unknown);
            TimelineSpan { alert, ..span.into() }
        })
        .collect()
}

#[derive(Default)]
struct Watch {
    time: f64,
}

fn timeline(seekable: bool) -> Harness<'static, Watch> {
    let appearance = Appearance::default();
    let spans = spans();
    let mut harness = Harness::builder().with_size([560.0, 160.0]).build_ui_state(
        move |ui, watch: &mut Watch| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                if let Some(seconds) = DetectionTimeline::new("timeline", &spans, 12.0)
                    .time(Some(watch.time))
                    .seekable(seekable)
                    .show(ui)
                {
                    watch.time = seconds;
                }
            });
        },
        Watch { time: 4.0 },
    );
    harness.run_steps(2);
    harness.fit_contents();
    harness
}

#[test]
fn alerts_first_then_a_lane_per_kind() {
    let mut harness = timeline(false);
    assert!(harness.query_by_label("Detections over time").is_some());
    assert!(harness.query_by_label("Alerts").is_some());
    harness.snapshot("detection_timeline");
}

#[test]
fn a_span_seeks_to_its_start_and_a_lane_to_its_moment() {
    let mut harness = timeline(true);
    // the walker lost behind the vehicle is two stretches
    assert!(harness.query_by_label("Go to person p-23 at 0:06").is_some());
    harness
        .get_by_role_and_label(Role::Button, "Go to vehicle v-4 at 0:01")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().time, 1.25);
}
