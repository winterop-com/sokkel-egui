//! The inspector beside the preview, as the web's `editor/ClipInspector.tsx`: the chosen clip's
//! name, text, then its start, in and out points and duration as an inspector's rows, each label
//! scrubbing its time, and its volume, each change one step of undo; several chosen, each one's
//! start and length; none, a summary of the edit. Split and delete stand in the pane's header.

use eframe::egui::{self, Ui};
use sokkel_egui::{
    DescriptionList, FieldSize, Icon, NumberField, PaneAction, PropertyGroup, PropertyRow, SliderField, TextField,
    inspector_section, panel_section_last,
};

use crate::editor::{
    any_chosen_under, chosen_list, clip_about, edit_summary, in_point_patch, inspector_title, out_point_patch,
    parse_time, time_bounds, volume_percent, within,
};
use crate::editor_page::EditorView;
use crate::model::{Clip, ClipPatch, FRAME, timecode, track_of};

/// A term's column beside its value: the web's `6rem` and the 12 between them.
const TERM: f32 = 108.0;

/// A time field written and read as a timecode, in an inspector row whose label scrubs it a frame a
/// step; the time typed when it is within its bounds. What is typed becomes the time as soon as it
/// reads as one, as the web's `TypedField` takes it.
fn time_field(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: f64,
    (min, max): (Option<f64>, Option<f64>),
    enabled: bool,
) -> Option<f64> {
    let mut typed = value;
    let changed = PropertyRow::new(label).show(ui, |ui| {
        let mut field = NumberField::new(id, label, &mut typed)
            .bare(true)
            .scrub(true)
            .size(FieldSize::Sm)
            .step(FRAME)
            .mono(true)
            .enabled(enabled)
            .format(timecode)
            .parse(parse_time);
        if let Some(min) = min {
            field = field.min(min);
        }
        if let Some(max) = max {
            field = field.max(max);
        }
        ui.add(field).changed()
    });
    (changed && typed != value && within(typed, min, max)).then_some(typed)
}

/// The changes the chosen clip's fields asked for, each with the field it came from.
fn clip_fields(ui: &mut Ui, view: &EditorView, clip: &Clip) -> Vec<(ClipPatch, &'static str)> {
    let mut patches = Vec::new();
    let source = clip.source();
    let locked = track_of(view.edit(), &clip.track).is_some_and(|t| t.is_locked());
    let bounds = time_bounds(clip);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 16.0; // the web's `Stack gap="lg"`, gap-4
        inspector_section(ui, "Clip", |ui| {
            let mut name = clip.name.clone().unwrap_or_default();
            let field = TextField::new("Name", &mut name).placeholder(source.map_or("Title", |s| s.name));
            if ui.add_enabled(!locked, field).changed() {
                patches.push((
                    ClipPatch {
                        name: Some(name),
                        ..ClipPatch::default()
                    },
                    "name",
                ));
            }
            if let Some(text) = &clip.text {
                let mut text = text.clone();
                let field = TextField::new("Text", &mut text)
                    .multiline(true)
                    .help("Written over the picture for the title's time.");
                if ui.add_enabled(!locked, field).changed() {
                    patches.push((
                        ClipPatch {
                            text: Some(text),
                            ..ClipPatch::default()
                        },
                        "text",
                    ));
                }
            }
        });
        inspector_section(ui, "Timing", |ui| {
            PropertyGroup::new().show(ui, |ui| {
                if let Some(start) = time_field(ui, "clip-start", "Start", clip.start, bounds.start, !locked) {
                    patches.push((
                        ClipPatch {
                            start: Some(start),
                            ..ClipPatch::default()
                        },
                        "start",
                    ));
                }
                if source.is_some() {
                    if let Some(at) = time_field(ui, "clip-in", "In point", clip.in_point, bounds.in_point, !locked) {
                        patches.push((in_point_patch(clip, at), "in"));
                    }
                    let out = clip.in_point + clip.duration;
                    if let Some(at) = time_field(ui, "clip-out", "Out point", out, bounds.out_point, !locked) {
                        patches.push((out_point_patch(clip, at), "out"));
                    }
                }
                if let Some(duration) =
                    time_field(ui, "clip-duration", "Duration", clip.duration, bounds.duration, !locked)
                {
                    patches.push((
                        ClipPatch {
                            duration: Some(duration),
                            ..ClipPatch::default()
                        },
                        "duration",
                    ));
                }
            })
        });
        if source.is_some_and(|s| s.kind == crate::media::SourceKind::Audio) {
            inspector_section(ui, "Sound", |ui| {
                let was = volume_percent(clip);
                let mut volume = was;
                PropertyGroup::new().show(ui, |ui| {
                    PropertyRow::new("Volume").show(ui, |ui| {
                        let slider = SliderField::new("Volume", &mut volume, 100.0)
                            .inline(true)
                            .editable(true)
                            .size(FieldSize::Sm)
                            .unit("%");
                        ui.add(slider);
                    });
                });
                if volume != was && !locked {
                    patches.push((
                        ClipPatch {
                            volume: Some(volume / 100.0),
                            ..ClipPatch::default()
                        },
                        "volume",
                    ));
                }
            });
        }
        inspector_section(ui, "About", |ui| {
            let mut list = DescriptionList::new().side(TERM);
            for (term, value) in clip_about(view.edit(), clip) {
                list = list.text(term, value);
            }
            list.show(ui);
        });
    });
    patches
}

/// The inspector's buttons in its pane's header while a clip is chosen, as the web's `ClipActions`:
/// split at the playhead, while it stands inside one of them, and delete.
pub fn clip_actions(view: &EditorView) -> Vec<PaneAction> {
    if view.selected.is_empty() || !view.edit().clips.iter().any(|c| view.selected.contains(&c.id)) {
        return Vec::new();
    }
    let under = any_chosen_under(view.edit(), &view.selected, view.playback.playhead);
    vec![
        PaneAction::new("split", "Split", Icon::Scissors).disabled(!under),
        PaneAction::new("delete", "Delete", Icon::Trash2),
    ]
}

/// The inspector's pane: a section titled for what is chosen, holding the chosen clip's fields, the
/// chosen clips' list, or the edit's summary.
pub fn inspector(ui: &mut Ui, view: &mut EditorView, now: i64) {
    let edit = view.edit().clone();
    let chosen: Vec<&Clip> = edit.clips.iter().filter(|c| view.selected.contains(&c.id)).collect();
    let mut patches = Vec::new();
    egui::ScrollArea::vertical()
        .id_salt("cut-inspector")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            panel_section_last(ui, &inspector_title(&edit, &view.selected), |ui| match chosen[..] {
                [clip] => {
                    let clip = clip.clone();
                    ui.push_id(&clip.id, |ui| {
                        patches = clip_fields(ui, view, &clip)
                            .into_iter()
                            .map(|(patch, field)| (clip.id.clone(), patch, field))
                            .collect();
                    });
                }
                [] => inspector_section(ui, "Summary", |ui| {
                    let mut list = DescriptionList::new().side(TERM);
                    for (term, value) in edit_summary(&edit) {
                        list = list.text(term, value);
                    }
                    list.show(ui);
                }),
                _ => {
                    let mut list = DescriptionList::new().side(TERM);
                    for (term, value) in chosen_list(&edit, &view.selected) {
                        list = list.text(term, value);
                    }
                    list.show(ui);
                }
            });
        });
    for (id, patch, field) in patches {
        view.patch(&id, &patch, field, now);
    }
}
