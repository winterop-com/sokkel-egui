//! Markdown held to what the app allows, as the web's options for text other people wrote: the
//! link schemes that are live, addresses rewritten by the app, headings moved down and code's
//! look; the app's own parts where the text marks them; a streaming answer's caret; raw HTML; and
//! a text drawn from its tree.

use std::cell::Cell;

use egui::{Frame, Margin};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Markdown, MarkdownInlineCode, MarkdownUrlUse, install};

const REPLY: &str = "# Retry notes

Run `tidevann runs retry` after [the fix](https://example.org/docs/runs), not [a script](javascript:alert(1)) or [a mail](mailto:ops@example.org), and see [the run](runs/42).

## What failed

The `upload` step, twice.";

/// Draws `REPLY` held to `https` and relative links, addresses resolved against the app's server,
/// and keeps the address last pressed.
fn held() -> Harness<'static, Option<String>> {
    let mut harness = Harness::builder().with_size([420.0, 260.0]).build_ui_state(
        |ui, pressed: &mut Option<String>| {
            install(ui.ctx(), &Appearance::default());
            let resolve = |url: &str, use_: MarkdownUrlUse| match use_ {
                MarkdownUrlUse::Link if !url.contains(':') => format!("https://example.org/{url}"),
                _ => url.to_owned(),
            };
            Frame::NONE.inner_margin(Margin::same(12)).show(ui, |ui| {
                let shown = Markdown::new(REPLY)
                    .link_schemes(&["https", "relative"])
                    .resolve_url(&resolve)
                    .heading_offset(2)
                    .inline_code(MarkdownInlineCode::Wash)
                    .open_urls(false)
                    .show(ui);
                if shown.url.is_some() {
                    *pressed = shown.url;
                }
            });
        },
        None,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn only_the_listed_schemes_are_live() {
    let harness = held();
    assert!(harness.query_by_label("the fix").is_some());
    assert!(harness.query_by_label("a mail").is_none(), "mailto is not listed");
    assert!(harness.query_by_label("a script").is_none(), "a script is never live");
}

#[test]
fn an_address_is_the_apps_before_it_is_followed() {
    let mut harness = held();
    harness.get_by_label("the run").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_deref(), Some("https://example.org/runs/42"));
}

#[test]
fn held_text_is_drawn_with_its_headings_down_and_code_washed() {
    let mut harness = held();
    harness.snapshot("markdown_held");
}

#[test]
fn a_part_is_drawn_where_its_marker_stands_and_a_streaming_answer_has_its_caret() {
    let drawn = Cell::new(0);
    let mut harness = Harness::builder().with_size([420.0, 300.0]).build_ui(|ui| {
        install(ui.ctx(), &Appearance::default());
        let runs = |ui: &mut egui::Ui| {
            drawn.set(drawn.get() + 1);
            sokkel_egui::Banner::new(sokkel_egui::BannerTone::Info, "nightly-export: 3 runs, 1 failed").show(ui);
        };
        let parts: [(&str, sokkel_egui::MarkdownPart<'_>); 1] = [("runs", &runs)];
        Frame::NONE.inner_margin(Margin::same(12)).show(ui, |ui| {
            Markdown::new("Last night:\n\n<!-- part:runs -->\n\nA part the app lacks: <!-- part:gone -->nothing.")
                .parts(&parts)
                .show(ui);
            ui.add_space(12.0);
            Markdown::new("Retry it from the failed step, then\n\n- read the log\n- write down what is left in the")
                .streaming(true)
                .caret(true)
                .show(ui);
        });
    });
    harness.run_steps(3);
    assert!(drawn.get() > 0, "the part is drawn");
    harness.snapshot("markdown_streaming");
}

#[test]
fn raw_html_is_typed_or_read_as_the_app_allows() {
    let text = "Press <kbd>Ctrl</kbd> and <b>Retry</b>.<script>alert(1)</script>";
    let mut harness = Harness::builder().with_size([420.0, 120.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        Frame::NONE.inner_margin(Margin::same(12)).show(ui, |ui| {
            Markdown::new(text).show(ui);
            ui.add_space(8.0);
            Markdown::new(text).allow_html(true).show(ui);
        });
    });
    harness.run_steps(3);
    assert!(
        harness.query_by_label_contains("<script>").is_some(),
        "off, the HTML is typed"
    );
    assert!(
        harness.query_by_label("Press Ctrl and Retry.").is_some(),
        "allowed, the script is gone"
    );
    harness.snapshot("markdown_html");
}

#[test]
fn a_tree_is_drawn_as_its_text_is() {
    let tree = serde_json::json!({"type": "root", "children": [
        {"type": "heading", "depth": 2, "children": [{"type": "text", "value": "Hand-over"}]},
        {"type": "paragraph", "children": [
            {"type": "text", "value": "See "},
            {"type": "link", "url": "https://example.org/runs", "children": [{"type": "text", "value": "the runs"}]},
            {"type": "text", "value": ", not *these*."}
        ]}
    ]});
    let harness = Harness::builder().with_size([420.0, 120.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        Markdown::new("").tree(&tree).open_urls(false).show(ui);
    });
    assert!(harness.query_by_label("the runs").is_some(), "the link node is a link");
    assert!(harness.query_by_label("See the runs, not *these*.").is_some());
}

#[test]
fn a_formula_is_its_source_in_the_code_face_and_prices_stay_prices() {
    let text = "A share of failures, $f = \\frac{n_\\text{failed}}{n}$, and \\(x^2\\) inline; \"costs $5 and $10\" stays prices.\n\n$$\n\\bar{t} = \\frac{1}{n} \\sum_{i=1}^{n} t_i\n$$";
    let mut harness = Harness::builder().with_size([420.0, 220.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        Frame::NONE.inner_margin(Margin::same(12)).show(ui, |ui| {
            Markdown::new(text).show(ui);
            ui.add_space(8.0);
            Markdown::new("Off, $x$ is dollars.").math(false).show(ui);
        });
    });
    harness.run_steps(3);
    assert!(
        harness.query_by_label("Copy").is_none(),
        "a display formula has no copy"
    );
    harness.snapshot("markdown_math");
}
