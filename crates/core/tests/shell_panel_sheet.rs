//! Below 1024 the shell's open side panel is a sheet over the frame from the window's end, on a
//! scrim; Escape closes it. From 1024 it is a column beside the page.

use egui::{Rect, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, Icon, Rail, RailEntry, RailGroup, Shell, ShellPart, SidePanel, TextRole, TopBar, install, tokens,
};

struct Held {
    place: String,
    open: bool,
}

fn shell(width: f32) -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(width, 560.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let t = tokens(ui.ctx());
            let groups = vec![RailGroup::new(
                None,
                [
                    RailEntry::new("runs", "Runs", Icon::Play),
                    RailEntry::new("schedules", "Schedules", Icon::CalendarClock),
                ],
            )];
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 560.0));
            let Held { place, open } = held;
            Shell::new()
                .panel(open, move |ui| {
                    let mut active = 0;
                    SidePanel::new("run-panel", &["Details"], &mut active).show(ui, |_, ui| {
                        ui.label(
                            TextRole::Body
                                .rich(&t, "nightly-export ran at 02:00 UTC")
                                .color(t.color("foreground")),
                        );
                    });
                })
                .show(ui, rect, |part, ui| match part {
                    ShellPart::Rail => {
                        ui.add(Rail::new("Tidevann", &groups, place));
                    }
                    ShellPart::Top => {
                        TopBar::new(&["Tidevann", "Runs"]).show(ui, |_| {});
                    }
                    _ => {}
                });
        },
        Held {
            place: "runs".into(),
            open: true,
        },
    );
    harness.run_steps(4);
    harness
}

#[test]
fn below_1024_the_open_panel_is_a_sheet_that_escape_closes() {
    let mut harness = shell(900.0);
    harness.get_by_label("nightly-export ran at 02:00 UTC");
    harness.snapshot("shell_panel_sheet");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().open, "Escape closes the sheet");
}

#[test]
fn from_1024_the_open_panel_is_a_column() {
    let mut harness = shell(1200.0);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.state().open, "a column stays open");
}
