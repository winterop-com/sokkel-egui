use eframe::egui::Ui;
use sokkel_egui::{
    Checkbox, Icon, Input, Segmented, SegmentedSize, SegmentedVariant, Tabs, TabsVariant, TextRole, tokens,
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
