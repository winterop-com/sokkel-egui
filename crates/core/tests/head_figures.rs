//! The change and figure a dashboard head writes: a stat panel's change beside its title while both
//! fit whole, else under it, the tile growing by that line; a dashboard panel's figure beside the
//! title on one line, else on a line of its own under it; and the arrow by the change's sign or
//! the direction the app gives.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use sokkel_egui::{ChangeDirection, DashboardPanel, PanelFigure, StatPanel, install};

#[test]
fn the_arrow_goes_down_for_either_minus_and_up_otherwise() {
    let way = |change: &str| ChangeDirection::of(change);
    assert_eq!(way("+12%"), ChangeDirection::Up);
    assert_eq!(way("-0.4s"), ChangeDirection::Down);
    assert_eq!(way("\u{2212}12 %"), ChangeDirection::Down);
    assert_eq!(way(" \u{2212}3"), ChangeDirection::Down);
    assert_eq!(way("0%"), ChangeDirection::Up);
    assert_eq!(way(""), ChangeDirection::Up);
}

/// How tall a stat panel `width` wide stands with `delta` against `compared`.
fn stat_panel_height(width: f32, title: &'static str) -> f32 {
    let mut harness = Harness::builder().with_size([width + 40.0, 400.0]).build_ui_state(
        move |ui, height: &mut f32| {
            install(ui.ctx(), &Default::default());
            ui.set_width(width);
            let top = ui.cursor().top();
            StatPanel::new(title, Some(3526.0))
                .delta("+4%")
                .compared("vs yesterday")
                .good(Some(true))
                .show(ui);
            *height = ui.min_rect().bottom() - top;
        },
        0.0,
    );
    harness.run_steps(3);
    *harness.state()
}

#[test]
fn a_stat_panels_change_drops_under_a_title_it_does_not_fit_beside() {
    let beside = stat_panel_height(400.0, "Runs");
    assert!(
        (beside - 112.0).abs() < 1.0 + egui::Spacing::default().item_spacing.y,
        "{beside}"
    );
    let under = stat_panel_height(160.0, "Runs since midnight");
    assert!(
        under > beside + 8.0,
        "the tile grows by the change's line: {beside} {under}"
    );
}

/// How far down a dashboard panel `width` wide writes its figure's middle, from the panel's top.
fn figure_middle(width: f32) -> f32 {
    let mut harness = Harness::builder().with_size([width + 40.0, 400.0]).build_ui_state(
        move |ui, top: &mut f32| {
            install(ui.ctx(), &Default::default());
            ui.set_width(width);
            *top = ui.cursor().top();
            DashboardPanel::new("Runs by job")
                .subtitle("since midnight")
                .figure(
                    PanelFigure::new("81")
                        .unit("runs")
                        .change("+40%", Some(true))
                        .compared("vs. yesterday at this time"),
                )
                .show(ui, |ui| {
                    ui.label("body");
                });
        },
        0.0,
    );
    harness.run_steps(3);
    let figure = harness.get_by_label("81 runs +40% vs. yesterday at this time").rect();
    figure.center().y - *harness.state()
}

#[test]
fn a_dashboard_panels_figure_drops_under_the_title_where_the_two_do_not_fit() {
    // beside the title, on the middle of the head's 40 (and its 1 of edge)
    let wide = figure_middle(720.0);
    assert!((wide - 21.0).abs() < 1.5, "{wide}");
    let narrow = figure_middle(300.0);
    assert!(narrow > wide + 20.0, "on a line of its own: {wide} {narrow}");
}
