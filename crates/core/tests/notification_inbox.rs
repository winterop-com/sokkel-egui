//! A notification inbox: the bell names and counts the unread, opens the panel, a notice pressed
//! comes back and leaves the inbox open, Mark all as read is shown while any is unread, Escape
//! closes it, and an empty inbox says so.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Notice, NoticeTone, NotificationInbox, install};

fn notices() -> Vec<Notice> {
    vec![
        Notice::new("n-1", "nightly-export failed", "4 min ago")
            .body("The upload step timed out after 3 tries.")
            .tone(NoticeTone::Critical)
            .unread(true),
        Notice::new("n-2", "grace mentioned you", "18 min ago")
            .body("In harbor: \"can you look at the sync before 10?\"")
            .unread(true),
        Notice::new("n-3", "sync-inventory completed with errors", "1 h ago")
            .body("12 rows were skipped in validate.")
            .tone(NoticeTone::Warning)
            .unread(true),
        Notice::new("n-4", "rebuild-index succeeded", "Yesterday at 23:10").tone(NoticeTone::Good),
        Notice::new("n-5", "linus added you to larkspur", "Monday"),
    ]
}

#[derive(Default)]
struct Inbox {
    notices: Vec<Notice>,
    opened: Vec<String>,
}

fn inbox(notices: Vec<Notice>, open: bool) -> Harness<'static, Inbox> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([400.0, 560.0]).build_ui_state(
        move |ui, inbox: &mut Inbox| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    let shown = NotificationInbox::new("inbox", &inbox.notices)
                        .openable(true)
                        .mark_all_read(true)
                        .default_open(open)
                        .show(ui);
                    if let Some(id) = shown.opened {
                        for notice in &mut inbox.notices {
                            if notice.id == id {
                                notice.unread = false;
                            }
                        }
                        inbox.opened.push(id);
                    }
                    if shown.mark_all_read {
                        for notice in &mut inbox.notices {
                            notice.unread = false;
                        }
                    }
                });
            });
        },
        Inbox {
            notices,
            ..Inbox::default()
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn the_bell_counts_the_unread_and_opens_the_inbox() {
    let mut harness = inbox(notices(), false);
    harness.snapshot("notification_bell");
    harness
        .get_by_role_and_label(Role::Button, "Notifications, 3 unread")
        .click();
    harness.run_steps(3);
    assert!(harness.query_by_label("Mark all as read").is_some());
    harness.snapshot("notification_inbox_open");
}

#[test]
fn a_notice_pressed_comes_back_and_leaves_the_inbox_open() {
    let mut harness = inbox(notices(), true);
    harness
        .get_by_role_and_label(Role::Button, "Unread: grace mentioned you")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().opened, ["n-2"]);
    assert!(harness.query_by_label("Notifications, 2 unread").is_some());
    assert!(
        harness.query_by_label("grace mentioned you").is_some(),
        "the inbox stays open"
    );
}

#[test]
fn mark_all_as_read_clears_the_count_and_escape_closes() {
    let mut harness = inbox(notices(), true);
    harness.get_by_label("Mark all as read").click();
    harness.run_steps(3);
    assert!(harness.query_by_role_and_label(Role::Button, "Notifications").is_some());
    assert!(harness.query_by_label("Mark all as read").is_none());
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("rebuild-index succeeded").is_none());
}

#[test]
fn an_empty_inbox_says_so() {
    let mut harness = inbox(Vec::new(), true);
    assert!(harness.query_by_label("You are all caught up").is_some());
    harness.snapshot("notification_inbox_empty");
}
