//! Choosing by press and key as a file manager or an editor's hierarchy does, after sokkel-ui's
//! `range-select`: a plain press chooses the item alone, Cmd (Ctrl elsewhere) adds or takes one
//! away, and Shift chooses the run from the anchor in the order the items are shown. The tree and
//! the asset grid share it.

use egui::Modifiers;

/// How an item was pressed: with Shift (`range`), with Cmd or Ctrl (`toggle`), or neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangePress {
    pub range: bool,
    pub toggle: bool,
}

impl RangePress {
    /// The modifiers held as a press: Shift ranges, Cmd (Ctrl elsewhere) toggles.
    pub fn of(modifiers: Modifiers) -> Self {
        Self {
            range: modifiers.shift,
            toggle: modifiers.command,
        }
    }
}

/// The ids from `from` to `to` in the order given, both ends counted; just `to` when either is not
/// in it.
pub fn range_between(order: &[&str], from: &str, to: &str) -> Vec<String> {
    let (Some(a), Some(b)) = (
        order.iter().position(|id| *id == from),
        order.iter().position(|id| *id == to),
    ) else {
        return vec![to.to_owned()];
    };
    let (start, end) = if a < b { (a, b) } else { (b, a) };
    order[start..=end].iter().map(|id| (*id).to_owned()).collect()
}

/// The choice after `id` is pressed among the items in `order` (the order they are shown in), and
/// the anchor a Shift press counts its run from, as sokkel-ui's `rangeSelect`.
///
/// - Plain: `id` alone, and it becomes the anchor.
/// - Cmd or Ctrl: `id` added, or taken away when it was chosen; it becomes the anchor.
/// - Shift: the run from the anchor to `id`, in place of the choice; with Cmd or Ctrl too, the run
///   is added to it. The anchor stays. With no anchor, the last item chosen is one; without one in
///   `order`, Shift chooses as a plain press does.
pub fn range_select(
    order: &[&str],
    selected: &[String],
    anchor: Option<&str>,
    id: &str,
    press: RangePress,
) -> (Vec<String>, Option<String>) {
    let anchor = anchor.or(selected.last().map(String::as_str));
    if press.range
        && let Some(anchor) = anchor.filter(|a| order.contains(a))
    {
        let run = range_between(order, anchor, id);
        if !press.toggle {
            return (run, Some(anchor.to_owned()));
        }
        let mut next = selected.to_vec();
        next.extend(run.into_iter().filter(|each| !selected.contains(each)));
        return (next, Some(anchor.to_owned()));
    }
    if press.toggle {
        let next = if selected.iter().any(|each| each == id) {
            selected.iter().filter(|each| *each != id).cloned().collect()
        } else {
            let mut next = selected.to_vec();
            next.push(id.to_owned());
            next
        };
        return (next, Some(id.to_owned()));
    }
    (vec![id.to_owned()], Some(id.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{RangePress, range_select};

    const ORDER: [&str; 5] = ["a", "b", "c", "d", "e"];

    fn ids(list: &[String]) -> Vec<&str> {
        list.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_plain_press_chooses_alone_and_cmd_adds_or_takes_away() {
        let (next, anchor) = range_select(&ORDER, &["a".into()], None, "c", RangePress::default());
        assert_eq!(ids(&next), ["c"]);
        assert_eq!(anchor.as_deref(), Some("c"));
        let toggle = RangePress {
            toggle: true,
            ..Default::default()
        };
        let (next, _) = range_select(&ORDER, &next, anchor.as_deref(), "e", toggle);
        assert_eq!(ids(&next), ["c", "e"]);
        let (next, _) = range_select(&ORDER, &next, Some("e"), "c", toggle);
        assert_eq!(ids(&next), ["e"]);
    }

    #[test]
    fn shift_chooses_the_run_from_the_anchor_which_stays() {
        let range = RangePress {
            range: true,
            ..Default::default()
        };
        let (next, anchor) = range_select(&ORDER, &["b".into()], Some("b"), "d", range);
        assert_eq!(ids(&next), ["b", "c", "d"]);
        assert_eq!(anchor.as_deref(), Some("b"));
        let (next, _) = range_select(&ORDER, &next, anchor.as_deref(), "a", range);
        assert_eq!(ids(&next), ["a", "b"]);
        // with no anchor the last chosen is one
        let (next, _) = range_select(&ORDER, &["d".into()], None, "e", range);
        assert_eq!(ids(&next), ["d", "e"]);
        // with Cmd too the run is added
        let both = RangePress {
            range: true,
            toggle: true,
        };
        let (next, _) = range_select(&ORDER, &["a".into(), "d".into()], Some("d"), "e", both);
        assert_eq!(ids(&next), ["a", "d", "e"]);
    }
}
