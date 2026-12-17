use eframe::egui::{self, Ui};
use sokkel_egui::{
    Button, ButtonVariant, ConfirmDialog, Dialog, DialogShell, Icon, IssueCount, Select, Switch, Tabs, TextField,
    TextRole, Toast, ToastKind, ToastPriority, Toaster, Tooltip, TooltipAlign, TooltipSide, tokens, tooltip,
    tooltip_shown,
};

use super::{State, section};

pub fn dialog(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "Rename a job");
    if ui
        .add(Button::new("Rename").icon(Icon::Pencil).variant(ButtonVariant::Outline))
        .clicked()
    {
        state.dialog_open = true;
    }
    if state.dialog_open {
        let mut close = false;
        let job = &mut state.job;
        let notify = &mut state.notify;
        let asked = Dialog::new("rename", "Rename nightly-export")
            .description("Runs keep the name they ran under.")
            .show(
                ui.ctx(),
                |ui| {
                    ui.add(TextField::new("Name", job).width(352.0));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add(Switch::new(notify, "Notify ada on failure"));
                        ui.label(
                            TextRole::Body
                                .rich(&t, "Notify ada on failure")
                                .color(t.color("popover-foreground")),
                        );
                    });
                },
                |ui| {
                    if ui.add(Button::new("Rename")).clicked() {
                        close = true;
                    }
                    if ui.add(Button::new("Cancel").variant(ButtonVariant::Outline)).clicked() {
                        close = true;
                    }
                },
            );
        if asked || close {
            state.dialog_open = false;
        }
    }
}

/// A dialog with every part: the corner close, a header bar under the title, the footer's note at
/// its start and the form's issue count beside the verbs.
pub fn dialog_parts(state: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Edit a job: the corner close, a header bar, a note and the issue count",
    );
    let tab_id = egui::Id::unique("story-dialog-parts-tab");
    let mut tab: usize = ui.data(|d| d.get_temp(tab_id)).unwrap_or(0);
    let job = &mut state.job;
    Dialog::new("edit-job", "Edit nightly-export")
        .description("Changes apply from the next run.")
        .corner_close("Close")
        .header(|ui| {
            ui.add(Tabs::new(&mut tab, ["General", "Schedule", "Notify"]));
        })
        .note("Drafts are kept for a day")
        .count(|ui| {
            IssueCount::counts("story-dialog-parts-issues", 2, 1).show(ui);
        })
        .show(
            ui.ctx(),
            |ui| {
                ui.add(TextField::new("Name", job).width(352.0));
            },
            |ui| {
                ui.add(Button::new("Save"));
                ui.add(Button::new("Cancel").variant(ButtonVariant::Outline));
            },
        );
    ui.data_mut(|d| d.insert_temp(tab_id, tab));
}

/// A busy confirm, as the web's `Busy`: the confirm spins saying what it does while the dialog
/// holds, Cancel shut until the wait runs out.
pub fn dialog_busy(_state: &mut State, ui: &mut Ui) {
    section(ui, "Stop every run, the confirm busy");
    let _ = DialogShell::new("story-dialog-busy", "Stop every run of import-orders?", "Stop 8 runs")
        .description("3 runs are going and 5 are queued. Each stops after the step it is on.")
        .width(384.0)
        .destructive(true)
        .busy(Some("Stopping 8 runs".into()))
        .answer(ui.ctx(), |_| {});
}

/// A question asked over a dialog, as the web's `Nested`: the dialog under it wears the nested
/// shade.
pub fn dialog_nested(_state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "Remove a step, asked over the steps");
    let _ = DialogShell::new("story-dialog-steps", "Steps of harbor-orders", "Save steps")
        .description("Each step hands its rows to the next.")
        .answer(ui.ctx(), |ui| {
            for (at, step) in ["fetch", "validate", "load"].iter().enumerate() {
                ui.label(
                    TextRole::Body
                        .rich(&t, format!("{}. {step}", at + 1))
                        .color(t.color("popover-foreground")),
                );
            }
        });
    let _ = ConfirmDialog::new("story-dialog-remove-step", "Remove the validate step?", "Remove step")
        .detail("Rows go from fetch straight to load. Saving the steps makes it stick.")
        .destructive(true)
        .show(ui.ctx());
}

/// More verbs than one row holds: each line takes the box's width, the confirm's on top.
pub fn dialog_verbs(_state: &mut State, ui: &mut Ui) {
    section(ui, "Publish an export, its verbs wrapped");
    let _ = DialogShell::new("story-dialog-verbs", "Publish nightly-export", "Save and publish")
        .description("Publishing makes the export's files public to the harbor project.")
        .width(384.0)
        .back("Back")
        .action("Save as draft")
        .action("Save and run")
        .answer(ui.ctx(), |_| {});
}

pub fn select(state: &mut State, ui: &mut Ui) {
    let periods = ["Last hour", "Today", "Last 7 days", "Last 30 days"];
    section(ui, "Closed");
    ui.add(Select::new(&mut state.period, periods, "Period"));
    section(ui, "Open");
    ui.add(Select::new(&mut state.service, ["api", "worker", "scheduler"], "Service").default_open(true));
}

pub fn select_swatches(state: &mut State, ui: &mut Ui) {
    let t = sokkel_egui::tokens(ui.ctx());
    let palettes: [(&str, [&str; 5]); 3] = [
        ("Theme", ["chart-2", "chart-3", "chart-4", "kind-teal", "kind-pink"]),
        (
            "Cool",
            ["kind-teal", "kind-blue", "kind-violet", "kind-jade", "chart-2"],
        ),
        ("Warm", ["kind-pink", "chart-5", "chart-4", "chart-3", "kind-violet"]),
    ];
    let rows: Vec<Vec<eframe::egui::Color32>> = palettes
        .iter()
        .map(|(_, tokens)| tokens.iter().map(|token| t.color(token)).collect())
        .collect();
    section(ui, "Open, each palette's colors before its name");
    ui.add(
        Select::new(&mut state.palette, palettes.iter().map(|(name, _)| *name), "Colors")
            .width(200.0)
            .dot_rows(rows)
            .default_open(true),
    );
    ui.add_space(140.0);
}

pub fn tooltips(_: &mut State, ui: &mut Ui) {
    section(ui, "On hover and focus");
    ui.horizontal(|ui| {
        let copy = ui.add(Button::new("Copy").icon(Icon::Copy).variant(ButtonVariant::Outline));
        tooltip(copy, "Copy the run's id");
    });
    section(ui, "Shown");
    // room above the button for the tooltip it shows
    ui.add_space(40.0);
    ui.horizontal(|ui| {
        let retry = ui.add(
            Button::new("Retry")
                .icon(Icon::RefreshCw)
                .variant(ButtonVariant::Outline),
        );
        tooltip_shown(retry, "Run rebuild-index again from validate");
    });
    ui.add_space(40.0);
}

/// Tooltips shown on each side of their buttons, at each alignment, and one with its key.
pub fn tooltip_sides(_: &mut State, ui: &mut Ui) {
    let place = |ui: &mut Ui, at: egui::Pos2, word: &str, tip: Tooltip| {
        let rect = egui::Rect::from_min_size(at, egui::vec2(120.0, 32.0));
        let button = ui
            .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Button::new(word).variant(ButtonVariant::Outline))
            })
            .inner;
        tip.shown(true).show(button);
    };
    let origin = ui.cursor().min + egui::vec2(160.0, 80.0);
    let at = |x: f32, y: f32| origin + egui::vec2(x, y);
    place(ui, at(0.0, 0.0), "Top", Tooltip::new("Run nightly-export now"));
    place(
        ui,
        at(280.0, 0.0),
        "Top start",
        Tooltip::new("Pause its schedule").align(TooltipAlign::Start),
    );
    place(
        ui,
        at(560.0, 0.0),
        "Top end",
        Tooltip::new("Copy the run's id").align(TooltipAlign::End),
    );
    place(
        ui,
        at(0.0, 150.0),
        "Bottom",
        Tooltip::new("Open the run").side(TooltipSide::Bottom),
    );
    place(
        ui,
        at(280.0, 150.0),
        "Left",
        Tooltip::new("Earlier runs").side(TooltipSide::Left),
    );
    place(
        ui,
        at(560.0, 150.0),
        "Right",
        Tooltip::new("Later runs").side(TooltipSide::Right),
    );
    place(ui, at(280.0, 300.0), "Search", Tooltip::new("Search runs").keys("/"));
    ui.allocate_space(egui::vec2(ui.available_width(), 400.0));
}

/// Three buttons whose tooltips share one delay: after one has shown, the next shows at once.
pub fn tooltip_group_story(_: &mut State, ui: &mut Ui) {
    section(ui, "One delay for the three");
    ui.add_space(40.0);
    sokkel_egui::tooltip_group(ui, |ui| {
        ui.horizontal(|ui| {
            for (word, tip) in [
                ("Fetch", "Read the orders from larkspur"),
                ("Validate", "Check every row against the rules"),
                ("Upload", "Write the export to harbor"),
            ] {
                let button = ui.add(Button::new(word).variant(ButtonVariant::Outline));
                tooltip(button, tip);
            }
        });
    });
}

/// Toasts at the window's corner: three standing at the start, so they are seen without waiting,
/// and a button that adds one more.
pub fn toasts(_: &mut State, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let seeded = ui.scope_id().with("toasts-seeded");
    if !ui.data(|d| d.get_temp::<bool>(seeded).unwrap_or(false)) {
        ui.data_mut(|d| d.insert_temp(seeded, true));
        Toast::new("Overview deleted").timeout(None).show(&ctx);
        Toast::error("Could not save the dashboard")
            .description("The name is another dashboard's.")
            .timeout(None)
            .show(&ctx);
        Toast::success("Operations made").timeout(None).show(&ctx);
    }
    section(ui, "Toasts");
    if ui
        .add(Button::new("Notify").icon(Icon::Bell).variant(ButtonVariant::Outline))
        .clicked()
    {
        Toast::new("nightly-export succeeded")
            .kind(ToastKind::Info)
            .description("Its run took 4 min 12 s.")
            .show(&ctx);
    }
    Toaster::new().show(&ctx);
}

/// The web story's three stacked toasts, each with its type's mark in its ink: a paused schedule,
/// a slow service, and an import still running; the failed import said at once, as an alert.
pub fn toasts_stacked(_: &mut State, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let seeded = ui.scope_id().with("toasts-stacked-seeded");
    if !ui.data(|d| d.get_temp::<bool>(seeded).unwrap_or(false)) {
        ui.data_mut(|d| d.insert_temp(seeded, true));
        Toast::new("import-orders failed")
            .kind(ToastKind::Error)
            .description("validate rejected 37 rows at 2026-11-04 14:02.")
            .action("View run")
            .priority(ToastPriority::High)
            .timeout(None)
            .show(&ctx);
        Toast::new("Schedule paused")
            .kind(ToastKind::Info)
            .description("nightly-sync starts no runs until resumed.")
            .timeout(None)
            .show(&ctx);
        Toast::new("Service slow")
            .kind(ToastKind::Warning)
            .description("api answered in 4.8s.")
            .timeout(None)
            .show(&ctx);
        Toast::new("Running import-orders")
            .kind(ToastKind::Loading)
            .description("Step 3 of 5, validate.")
            .timeout(None)
            .show(&ctx);
    }
    section(ui, "Press F6 to reach them");
    Toaster::new().show(&ctx);
}
