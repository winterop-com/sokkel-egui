use eframe::egui::{self, Ui};
use sokkel_egui::{
    Checkbox, CheckboxQuiet, CheckboxTone, Icon, Input, KindColor, Segmented, SegmentedOptionWidth, SegmentedSize,
    SegmentedVariant, SwatchOption, SwatchPicker, SwatchPicture, SwatchSize, Tabs, TabsVariant, TextRole, tokens,
};

use super::{State, section};

pub fn checkbox(state: &mut State, ui: &mut Ui) {
    section(ui, "Checked and not");
    ui.add(Checkbox::new(&mut state.notify, "Notify ada on failure"));
    ui.add(Checkbox::new(&mut state.retry, "Retry once"));
    section(ui, "Partly chosen");
    let mut some = true;
    ui.add(Checkbox::new(&mut some, "2 of 5 steps").indeterminate(true));
    section(ui, "Disabled");
    let (mut on, mut off) = (true, false);
    ui.add(Checkbox::new(&mut on, "Keep logs for 30 days").enabled(false));
    ui.add(Checkbox::new(&mut off, "Delete runs after a day").enabled(false));
    section(ui, "As a field");
    // a to-do list's column: each row as wide as its room, the label wrapping inside it
    ui.scope(|ui| {
        ui.set_max_width(320.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        let (mut first, mut second) = (false, true);
        ui.add(Checkbox::new(&mut first, "Review the larkspur sync schedule with grace").field());
        ui.add(Checkbox::new(&mut second, "Rotate the api keys for harbor").field());
    });
}

/// sokkel-ui's `CheckboxField` options: a description, the critical tone, a dot in a kind color
/// with the label quiet while unticked, a done step struck through, a reason, and a titled list.
pub fn checkbox_field(_: &mut State, ui: &mut Ui) {
    let held = |ui: &Ui, key: &str, from: bool| {
        ui.data(|d| d.get_temp::<bool>(egui::Id::unique(("checkbox-field-story", key))))
            .unwrap_or(from)
    };
    let hold = |ui: &Ui, key: &str, value: bool| {
        ui.data_mut(|d| d.insert_temp(egui::Id::unique(("checkbox-field-story", key)), value));
    };
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 48.0;
        ui.vertical(|ui| {
            ui.set_width(320.0);
            section(ui, "With a description");
            let mut notify = held(ui, "notify", true);
            ui.add(
                Checkbox::new(&mut notify, "Notify the person on call")
                    .description("A message to ada when a nightly run fails.")
                    .field(),
            );
            hold(ui, "notify", notify);
            section(ui, "Critical tone");
            let mut gone = held(ui, "gone", false);
            ui.add(
                Checkbox::new(&mut gone, "I understand the runs of harbor are deleted for good")
                    .tone(CheckboxTone::Critical),
            );
            hold(ui, "gone", gone);
            section(ui, "Shut with a reason");
            let mut kept = true;
            ui.add(
                Checkbox::new(&mut kept, "Keep logs for 30 days")
                    .description("Every run's log, then deleted.")
                    .reason("Only an admin may change how long logs are kept.")
                    .field(),
            );
            section(ui, "Disabled");
            let mut off = false;
            ui.add(
                Checkbox::new(&mut off, "Delete runs after a day")
                    .field()
                    .enabled(false),
            );
        });
        ui.vertical(|ui| {
            ui.set_width(320.0);
            section(ui, "Dots, quiet while unticked");
            sokkel_egui::checkbox_list(ui, "Projects", |ui| {
                for (key, label, color, from) in [
                    ("harbor", "harbor", KindColor::Blue, true),
                    ("juniper", "juniper", KindColor::Jade, false),
                    ("larkspur", "larkspur", KindColor::Violet, true),
                ] {
                    let mut on = held(ui, key, from);
                    ui.add(
                        Checkbox::new(&mut on, label)
                            .dot(color)
                            .quiet(CheckboxQuiet::Unchecked)
                            .field(),
                    );
                    hold(ui, key, on);
                }
            });
            section(ui, "A done step quiet and struck through");
            sokkel_egui::checkbox_list(ui, "Hand-over", |ui| {
                for (key, label, from) in [
                    ("read", "Read the log of the worker", true),
                    ("retry", "Retry what failed overnight", true),
                    ("write", "Write down what is left", false),
                ] {
                    let mut on = held(ui, key, from);
                    ui.add(Checkbox::new(&mut on, label).quiet(CheckboxQuiet::Checked).field());
                    hold(ui, key, on);
                }
            });
            section(ui, "Bare boxes, each taking a press near it");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                for key in ["bare-1", "bare-2", "bare-3"] {
                    let mut on = held(ui, key, key == "bare-2");
                    ui.add(Checkbox::new(&mut on, key).hide_label());
                    hold(ui, key, on);
                }
            });
        });
    });
}

pub fn input(state: &mut State, ui: &mut Ui) {
    // a form's column, as the web's stories hold their fields (`max-w-md`)
    ui.set_max_width(448.0);
    section(ui, "Plain");
    ui.add(Input::new(&mut state.job).name("Job"));
    section(ui, "Placeholder");
    ui.add(Input::new(&mut state.empty).placeholder("Search jobs"));
    section(ui, "Invalid");
    ui.add(Input::new(&mut state.schedule).name("Schedule").invalid(true));
    section(ui, "Disabled");
    let mut fixed = "worker".to_owned();
    ui.add(Input::new(&mut fixed).name("Service").enabled(false));
}

pub fn tabs(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let tabs = ["Runs", "Schedules", "Settings"];
    section(ui, "Default");
    ui.add(Tabs::new(&mut state.tab, tabs));
    ui.label(
        TextRole::Body
            .rich(&t, format!("{} of nightly-export.", tabs[state.tab]))
            .color(t.color("muted-foreground")),
    );
    section(ui, "Line");
    ui.add(Tabs::new(&mut state.tab, tabs).variant(TabsVariant::Line));
}

pub fn segmented(state: &mut State, ui: &mut Ui) {
    let options = ["Day", "Week", "Month", "Year"];
    for (title, variant) in [
        ("Track", SegmentedVariant::Track),
        ("Tint", SegmentedVariant::Tint),
        ("Outline", SegmentedVariant::Outline),
        ("Solid", SegmentedVariant::Solid),
    ] {
        section(ui, title);
        ui.add(Segmented::new(&mut state.period, options).variant(variant));
    }
}

pub fn segmented_options(state: &mut State, ui: &mut Ui) {
    let [size_md, with_icons, icon_only, hinted, off, locked] = &mut state.segments;
    section(ui, "Size md");
    ui.add(
        Segmented::new(size_md, ["Day", "Week", "Month", "Year", "All time"])
            .size(SegmentedSize::Md)
            .label("Period"),
    );
    section(ui, "Size md, fill");
    ui.add(
        Segmented::new(size_md, ["Day", "Week", "Month", "Year", "All time"])
            .size(SegmentedSize::Md)
            .fill(true)
            .label("Period"),
    );
    section(ui, "Each option as wide as its own label");
    ui.add(
        Segmented::new(hinted, ["All", "Failed", "Waiting for review"])
            .option_width(SegmentedOptionWidth::Content)
            .label("Show"),
    );
    section(ui, "Icons");
    ui.add(
        Segmented::new(with_icons, ["List", "Grid", "Calendar"])
            .icons([Some(Icon::List), Some(Icon::Grid2x2), Some(Icon::CalendarDays)])
            .label("View"),
    );
    section(ui, "Icon only, each as wide as its icon");
    ui.add(
        Segmented::new(icon_only, ["List", "Grid", "Calendar", "Everything"])
            .icons([Some(Icon::List), Some(Icon::Grid2x2), Some(Icon::CalendarDays), None])
            .icon_only(true)
            .label("View"),
    );
    section(
        ui,
        "A hint on an option that is not off, and an off option with its reason",
    );
    ui.add(
        Segmented::new(hinted, ["Nightly", "Hourly", "Every minute"])
            .hints([Some("Runs at 02:00 in Oslo".to_owned()), None, None])
            .label("Schedule"),
    );
    ui.add(
        Segmented::new(off, ["harbor", "juniper", "larkspur"])
            .disabled([None, None, Some("larkspur is archived".to_owned())])
            .label("Project"),
    );
    section(ui, "Disabled");
    ui.add(
        Segmented::new(locked, ["Day", "Week", "Month"])
            .enabled(false)
            .label("Period"),
    );
    ui.add(
        Segmented::new(locked, ["Day", "Week", "Month"])
            .variant(SegmentedVariant::Solid)
            .enabled(false)
            .label("Period"),
    );
}

pub fn rating(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "Choice");
    let [export, sync, digest, index] = &mut state.ratings;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        sokkel_egui::Rating::new("How was the export").show(ui, export);
        let said = format!("{export} of 5");
        ui.label(TextRole::Body.rich(&t, said).color(t.color("muted-foreground")));
    });
    ui.add_space(16.0);
    sokkel_egui::Rating::new("How was the sync").small().show(ui, sync);
    ui.add_space(16.0);
    sokkel_egui::Rating::new("How was the digest")
        .disabled(true)
        .show(ui, digest);
    ui.add_space(16.0);
    sokkel_egui::Rating::new("How was the index").max(10).show(ui, index);
    section(ui, "Shown");
    for average in [4.6_f32, 3.5, 2.2, 0.0] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            sokkel_egui::Rating::new("Average").small().shown(ui, average);
            ui.label(
                TextRole::Help
                    .rich(&t, format!("{average:.1}"))
                    .color(t.color("muted-foreground")),
            );
        });
        ui.add_space(8.0);
    }
}

pub fn tags_field(state: &mut State, ui: &mut Ui) {
    const LABELS: &[&str] = &[
        "harbor",
        "juniper",
        "larkspur",
        "nightly",
        "export",
        "inventory",
        "orders",
        "digest",
        "index",
        "urgent",
    ];
    let [labels, notify, projects, steps] = &mut state.tags;
    // as wide as the web's `max-w-md`
    ui.allocate_ui(eframe::egui::vec2(448.0, ui.available_height()), |ui| {
        sokkel_egui::TagsField::new("Labels")
            .suggestions(LABELS)
            .show(ui, labels);
        ui.add_space(16.0);
        let lower = |text: &str| text.trim().to_lowercase();
        sokkel_egui::TagsField::new("Notify")
            .help("Press Enter or type a comma after each name.")
            .placeholder("ada, grace")
            .suggestions(&["ada", "grace", "linus", "margaret"])
            .normalize(&lower)
            .show(ui, notify);
        ui.add_space(16.0);
        sokkel_egui::TagsField::new("Projects")
            .max(3)
            .hint("Up to 3")
            .show(ui, projects);
        ui.add_space(16.0);
        sokkel_egui::TagsField::new("Steps").disabled(true).show(ui, steps);
    });
}

pub fn color_field(state: &mut State, ui: &mut Ui) {
    // eight label colors around the hue circle, as a tag editor offers them
    let swatches: Vec<sokkel_egui::ColorSwatch> = [
        ("Red", 4.0),
        ("Orange", 28.0),
        ("Yellow", 48.0),
        ("Green", 140.0),
        ("Teal", 176.0),
        ("Blue", 212.0),
        ("Violet", 262.0),
        ("Pink", 326.0),
    ]
    .into_iter()
    .map(|(name, h)| {
        sokkel_egui::ColorSwatch::new(sokkel_egui::from_hsv(sokkel_egui::Hsv { h, s: 0.7, v: 0.85 }), name)
    })
    .collect();
    let [label, accent, zone, open] = &mut state.colors;
    // as wide as the web's `max-w-sm`
    ui.allocate_ui(eframe::egui::vec2(384.0, ui.available_height()), |ui| {
        sokkel_egui::ColorField::new("story-label", "Label color", label)
            .swatches(&swatches)
            .show(ui);
        ui.add_space(16.0);
        sokkel_egui::ColorField::new("story-accent", "Accent", accent)
            .help("Leave it empty to follow the theme.")
            .swatches(&swatches)
            .show(ui);
        ui.add_space(16.0);
        sokkel_egui::ColorField::new("story-zone", "Zone color", zone)
            .required(true)
            .swatches(&swatches)
            .show(ui);
        section(ui, "Open");
        sokkel_egui::ColorField::new("story-open", "Label color", open)
            .swatches(&swatches)
            .default_open(true)
            .show(ui);
    });
}

/// A sky drawn as the web's SVG data draws it: a gradient from top to bottom through its stops.
fn sky(stops: &'static [[u8; 3]]) -> sokkel_egui::PaintSwatch {
    std::sync::Arc::new(move |painter, rect, _| {
        let color = |c: [u8; 3]| eframe::egui::Color32::from_rgb(c[0], c[1], c[2]);
        let mut mesh = eframe::egui::Mesh::default();
        let last = stops.len().saturating_sub(1).max(1) as f32;
        for (i, stop) in stops.iter().enumerate() {
            let y = rect.top() + rect.height() * i as f32 / last;
            mesh.colored_vertex(eframe::egui::pos2(rect.left(), y), color(*stop));
            mesh.colored_vertex(eframe::egui::pos2(rect.right(), y), color(*stop));
            if i > 0 {
                let at = (i as u32) * 2;
                mesh.add_triangle(at - 2, at - 1, at);
                mesh.add_triangle(at - 1, at, at + 1);
            }
        }
        painter.add(mesh);
    })
}

/// The skies a scene picks from, as the web's story draws them.
fn skies() -> Vec<SwatchOption> {
    let sky_option = |value: &str, label: &str, stops: &'static [[u8; 3]]| {
        SwatchOption::new(value, label, SwatchPicture::Paint(sky(stops)))
    };
    vec![
        sky_option(
            "dusk",
            "Dusk",
            &[[0x2b, 0x3a, 0x67], [0xc9, 0x6f, 0x53], [0xf2, 0xb3, 0x6b]],
        ),
        sky_option("clear", "Clear", &[[0x5e, 0xa7, 0xe0], [0xcf, 0xe8, 0xf7]]),
        sky_option("overcast", "Overcast", &[[0x7d, 0x87, 0x90], [0xc3, 0xc9, 0xce]]),
        sky_option("night", "Night", &[[0x06, 0x0b, 0x16], [0x1b, 0x2a, 0x44]]),
        sky_option("fog", "Fog", &[[0xb9, 0xc3, 0xc9], [0xe5, 0xe9, 0xeb]]),
    ]
}

/// A sphere in a shading mode, drawn in the theme's inks.
fn sphere(mode: &'static str) -> SwatchOption {
    let label = match mode {
        "lit" => "Lit",
        "unlit" => "Unlit",
        _ => "Wireframe",
    };
    SwatchOption::painted(mode, label, move |painter, rect, t| {
        painter.rect_filled(rect, 0.0, t.color("muted"));
        let center = rect.center();
        let r = rect.height() / 3.0;
        if mode == "wireframe" {
            let stroke = eframe::egui::Stroke::new(1.0, t.color("foreground"));
            painter.circle_stroke(center, r, stroke);
            painter.add(eframe::egui::Shape::ellipse_stroke(
                center,
                eframe::egui::vec2(r, r * 0.375),
                stroke,
            ));
            painter.add(eframe::egui::Shape::ellipse_stroke(
                center,
                eframe::egui::vec2(r * 0.375, r),
                stroke,
            ));
        } else {
            painter.circle_filled(center, r, t.color("primary"));
            if mode == "lit" {
                painter.circle_filled(
                    center - eframe::egui::vec2(r * 0.375, r * 0.375),
                    r * 0.375,
                    t.color_at("primary-foreground", 0.4),
                );
            }
        }
    })
}

pub fn swatch_picker(state: &mut State, ui: &mut Ui) {
    let skies = skies();
    let shading = [sphere("lit"), sphere("unlit"), sphere("wireframe")];
    let [sky, shade, _, _, _, shut] = &mut state.swatches;
    ui.scope(|ui| {
        ui.set_max_width(560.0);
        section(ui, "Skies, dusk chosen");
        let _ = SwatchPicker::new("skies", sky, &skies).label("Sky").show(ui);
        section(ui, "Drawn pictures: a viewport's shading in the theme's inks");
        let _ = SwatchPicker::new("shading", shade, &shading).label("Shading").show(ui);
        section(ui, "Disabled");
        let _ = SwatchPicker::new("sky-off", shut, &skies)
            .label("Sky")
            .enabled(false)
            .show(ui);
    });
}

pub fn swatch_picker_sizes(state: &mut State, ui: &mut Ui) {
    let skies = skies();
    let [_, _, small, medium, large, _] = &mut state.swatches;
    ui.scope(|ui| {
        ui.set_max_width(560.0);
        for (title, id, size, chosen) in [
            ("Small, each tile at least 64 wide", "sky-sm", SwatchSize::Sm, small),
            ("Medium, at least 88", "sky-md", SwatchSize::Md, medium),
            ("Large, at least 128", "sky-lg", SwatchSize::Lg, large),
        ] {
            section(ui, title);
            let _ = SwatchPicker::new(id, chosen, &skies).label("Sky").size(size).show(ui);
        }
    });
}
