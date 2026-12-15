//! A form's answers worked out and asked again, after sokkel-ui's `Patterns/Answers/Computed` and
//! `Patterns/Repeated group` stories: a value the form works out, and a group of steps the reader
//! adds, removes and puts in order.

use eframe::egui::{Ui, vec2};
use sokkel_egui::{ComputedField, FieldIssue, Input, RepeatedGroup, RequiredMark};

use super::{State, section};

/// The repeated group story's steps, as typed.
pub fn steps() -> Vec<String> {
    vec![
        "Export the nightly tables".into(),
        "Sync the inventory".into(),
        "Rebuild the index".into(),
    ]
}

/// The column a field story stands in, as the web's `frame: 'column'`.
fn column<R>(ui: &mut Ui, show: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui(vec2(480.0, 0.0), show).inner
}

pub fn computed(_: &mut State, ui: &mut Ui) {
    column(ui, |ui| {
        section(ui, "Worked out, in figures that line up");
        ComputedField::new(
            "Rows exported",
            Some("12,480".into()),
            "The rows of every table nightly-export reads, added up.",
        )
        .unit(Some("rows"))
        .formula("sum(tables.rows)")
        .numeric(true)
        .show(ui);
        section(ui, "Waiting on the answers it reads");
        ComputedField::new(
            "Hours a run takes",
            None,
            "The rows to export over the rows an hour harbor's runner takes.",
        )
        .unit(Some("h"))
        .show(ui);
    });
}

pub fn repeated_steps(state: &mut State, ui: &mut Ui) {
    ui.allocate_ui(vec2(640.0, 0.0), |ui| {
        let steps = &mut state.steps;
        let out = RepeatedGroup::new("Steps", steps.len())
            .description(Some(
                "What the run does, in order. Drag a step by its grip, or move it with its buttons.",
            ))
            .required(true)
            .required_mark(RequiredMark::Word)
            .issues(
                [FieldIssue::warning("Two steps write the same table.").detail("Rebuild the index after the sync.")],
            )
            .min(1)
            .max(Some(5))
            .moves(true)
            .grip(true)
            .show(ui, |ui, index| {
                let name = format!("Step {}", index + 1);
                ui.add(Input::new(&mut steps[index]).name(name));
            });
        if out.added {
            steps.push(String::new());
        }
        if let Some(at) = out.removed {
            steps.remove(at);
        }
        if let Some((from, to)) = out.moved {
            let step = steps.remove(from);
            steps.insert(to, step);
        }
        section(ui, "Read only");
        let mut kept = ["ada".to_owned(), "grace".to_owned()];
        RepeatedGroup::new("Reviewers", kept.len())
            .required(true)
            .error(Some("A run needs a reviewer who did not write it."))
            .moves(true)
            .read_only(true)
            .show(ui, |ui, index| {
                let name = format!("Reviewer {}", index + 1);
                ui.add(Input::new(&mut kept[index]).name(name).held(true));
            });
    });
}
