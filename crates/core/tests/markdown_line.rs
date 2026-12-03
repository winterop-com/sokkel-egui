//! Markdown opened at a line of its source: the block written there, or the first after it, is
//! given the focus, and a draw of the same line and text leaves the reader where they are.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Markdown, install};

const NOTE: &str = "# Checks\n\nThe first paragraph.\n\n- one\n- two\n- three\n\nA paragraph\nover two lines.\n\n```json\n{\"a\": 1}\n```\n";

struct At {
    line: Option<usize>,
    reached: bool,
}

fn at(line: Option<usize>) -> Harness<'static, At> {
    let mut harness = Harness::builder().with_size([480.0, 400.0]).build_ui_state(
        |ui, at: &mut At| {
            install(ui.ctx(), &Appearance::default());
            at.reached = Markdown::new(NOTE).line(at.line).show(ui).reached.is_some();
        },
        At { line, reached: false },
    );
    harness.run_steps(3);
    harness
}

fn focused(harness: &Harness<'static, At>, label: &str) -> bool {
    use egui_kittest::kittest::NodeT;
    // the words are a node of their own beside the focusable block
    harness
        .query_all_by_label(label)
        .any(|node| node.accesskit_node().is_focused())
}

#[test]
fn the_block_on_the_line_takes_the_focus() {
    let harness = at(Some(3));
    assert!(harness.state().reached);
    assert!(focused(&harness, "The first paragraph."));
}

#[test]
fn the_innermost_block_or_the_next_one() {
    assert!(focused(&at(Some(6)), "two"), "a list item's");
    assert!(
        focused(&at(Some(10)), "A paragraph over two lines."),
        "a paragraph over two lines"
    );
    assert!(focused(&at(Some(4)), "one two three"), "between blocks, the list after");
}

#[test]
fn nothing_past_the_end_or_without_a_line() {
    assert!(!at(Some(40)).state().reached);
    assert!(!at(None).state().reached);
}

#[test]
fn the_same_line_drawn_again_leaves_the_focus_where_the_reader_put_it() {
    let mut harness = at(Some(3));
    harness.state_mut().line = Some(6);
    harness.run_steps(2);
    assert!(focused(&harness, "two"), "a new line is opened");
    // the reader moves the focus away
    harness.ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    harness.run_steps(3);
    assert!(!focused(&harness, "two"), "the same line again takes nothing back");
}
