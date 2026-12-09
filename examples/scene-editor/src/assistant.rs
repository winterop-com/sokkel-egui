//! The scene's assistant, simulated, as the web's `assistant.ts`: it reads a request about the
//! object in the chat's context and makes the change it names (move, turn, scale, color, hide or
//! show, duplicate, delete, add an object, or a script's speed), saying what it did. What it cannot
//! read, it says so, with what it can do.

use sokkel_egui::regex::Regex;

use crate::js::number_to_string;
use crate::lua::{local_number, set_local_number};
use crate::model::{Ids, PrefabId, Script, Thing, copy_of, round, round_vector, thing_of};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub text: String,
    /// The objects after the change, when it made one.
    pub things: Option<Vec<Thing>>,
    /// A script changed, when it changed one.
    pub script: Option<Script>,
    /// The object to select after the change (`Some(None)` to select none).
    pub select: Option<Option<String>>,
}

impl Answer {
    fn says(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    fn changes(text: impl Into<String>, things: Vec<Thing>) -> Self {
        Self {
            text: text.into(),
            things: Some(things),
            ..Self::default()
        }
    }
}

const COLORS: [(&str, &str); 11] = [
    ("red", "#b22222"),
    ("green", "#2e8b57"),
    ("blue", "#4682b4"),
    ("yellow", "#ffd700"),
    ("orange", "#ff8c00"),
    ("white", "#f5f5f5"),
    ("black", "#1f1f1f"),
    ("gray", "#808080"),
    ("grey", "#808080"),
    ("brown", "#8b4513"),
    ("purple", "#6a5acd"),
];

const AXES: [(&str, (usize, f64)); 7] = [
    ("up", (1, 1.0)),
    ("down", (1, -1.0)),
    ("left", (0, -1.0)),
    ("right", (0, 1.0)),
    ("forward", (2, -1.0)),
    ("back", (2, 1.0)),
    ("backward", (2, 1.0)),
];

const HELP: &str = "I can change the object in context: **move** it up, down, left, right, forward or back by some meters, **turn** it by degrees, **scale** it, color it (red, green, blue, yellow, orange, white, gray), **hide** or **show** it, **duplicate** or **delete** it, and make its script **faster** or **slower**. I can also **add** a buoy, a skiff, a trawler, a rock, a pier or a lighthouse.";

/// Whether `pattern` matches in `text`, as `RegExp.test`.
fn test(pattern: &str, text: &str) -> bool {
    Regex::new(pattern, false)
        .and_then(|regex| regex.is_match(text))
        .unwrap_or(false)
}

/// The first number in `text`, or `fallback`.
fn amount(text: &str, fallback: f64) -> f64 {
    Regex::new(r"-?\d+(?:\.\d+)?", false)
        .and_then(|regex| regex.find_all(text).first().copied())
        .map_or(fallback, |(start, end)| text[start..end].parse().unwrap_or(fallback))
}

fn fixed(vector: &[f64; 3]) -> String {
    vector
        .iter()
        .map(|value| number_to_string(round(*value)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The answer to `prompt` about `thing` (none when the chat has no object in context).
pub fn answer(prompt: &str, thing: Option<&Thing>, things: &[Thing], scripts: &[Script], ids: &mut Ids) -> Answer {
    let said = prompt.to_lowercase();

    let added = test(r"\b(add|place|put|new)\b", &said)
        .then(|| PrefabId::ALL.into_iter().find(|id| said.contains(id.id())))
        .flatten();
    if let Some(added) = added {
        let at = thing.map_or([0.0; 3], |thing| {
            round_vector([thing.position[0] + 2.0, 0.0, thing.position[2] + 2.0])
        });
        let made = thing_of(added, things, at, ids);
        let beside = thing.map_or(String::new(), |thing| format!(", beside {}", thing.name));
        let mut next = things.to_vec();
        next.push(made.clone());
        return Answer {
            text: format!(
                "Added **{}** at {}{beside}, and selected it.",
                made.name,
                fixed(&made.position)
            ),
            things: Some(next),
            select: Some(Some(made.id)),
            ..Answer::default()
        };
    }

    let Some(thing) = thing else {
        return Answer::says(format!(
            "Select an object in the viewport or the hierarchy first, so I know which one you mean. {HELP}"
        ));
    };
    let set = |patch: &dyn Fn(&mut Thing)| -> Vec<Thing> {
        things
            .iter()
            .map(|one| {
                let mut one = one.clone();
                if one.id == thing.id {
                    patch(&mut one);
                }
                one
            })
            .collect()
    };

    if test(r"\b(delete|remove)\b", &said) {
        return Answer {
            text: format!("Deleted **{}**.", thing.name),
            things: Some(things.iter().filter(|one| one.id != thing.id).cloned().collect()),
            select: Some(None),
            ..Answer::default()
        };
    }

    if test(r"\b(duplicate|copy|clone)\b", &said) {
        let named = copy_of(thing, things, ids);
        let mut next = things.to_vec();
        next.push(named.clone());
        return Answer {
            text: format!(
                "Duplicated **{}** as **{}**, a step to the side.",
                thing.name, named.name
            ),
            things: Some(next),
            select: Some(Some(named.id)),
            ..Answer::default()
        };
    }

    if test(r"\bhide\b", &said) {
        return Answer::changes(
            format!(
                "**{}** is hidden; show it again from the hierarchy's eye or by asking.",
                thing.name
            ),
            set(&|one| one.visible = false),
        );
    }
    if test(r"\bshow\b", &said) {
        return Answer::changes(format!("**{}** is shown.", thing.name), set(&|one| one.visible = true));
    }

    if let Some((name, color)) = COLORS.iter().find(|(name, _)| test(&format!(r"\b{name}\b"), &said)) {
        return Answer::changes(
            format!("Painted **{}** {name}.", thing.name),
            set(&|one| one.color = (*color).to_owned()),
        );
    }

    if test(r"\b(move|raise|lower|lift|shift)\b", &said) {
        let way = AXES
            .iter()
            .find(|(name, _)| test(&format!(r"\b{name}\b"), &said))
            .map(|(name, _)| *name)
            .or_else(|| {
                if said.contains("raise") || said.contains("lift") {
                    Some("up")
                } else if said.contains("lower") {
                    Some("down")
                } else {
                    None
                }
            });
        let Some(way) = way else {
            return Answer::says("Which way: up, down, left, right, forward or back?");
        };
        let (axis, sign) = AXES.iter().find(|(name, _)| *name == way).map_or((1, 1.0), |(_, a)| *a);
        let by = amount(&said, 1.0).abs();
        let mut position = thing.position;
        position[axis] += sign * by;
        let next = round_vector(position);
        return Answer::changes(
            format!(
                "Moved **{}** {way} by {} m, to {}.",
                thing.name,
                number_to_string(by),
                fixed(&next)
            ),
            set(&|one| one.position = next),
        );
    }

    if test(r"\b(turn|rotate|spin)\b", &said) {
        let by = amount(&said, 90.0) * if test(r"\b(left|counter)", &said) { -1.0 } else { 1.0 };
        let rotation = round_vector([
            thing.rotation[0],
            ((thing.rotation[1] + by) % 360.0 + 360.0) % 360.0,
            thing.rotation[2],
        ]);
        return Answer::changes(
            format!(
                "Turned **{}** by {} degrees about Y, to {}.",
                thing.name,
                number_to_string(by),
                number_to_string(rotation[1])
            ),
            set(&|one| one.rotation = rotation),
        );
    }

    if test(r"\b(scale|bigger|larger|smaller|shrink|grow)\b", &said) {
        let factor = if test(r"\b(smaller|shrink)\b", &said) {
            0.5
        } else if test(r"\b(bigger|larger|grow)\b", &said) && !test(r"\d", &said) {
            2.0
        } else {
            amount(&said, 1.0)
        };
        if factor <= 0.0 {
            return Answer::says("A scale has to be more than 0.");
        }
        let scale = round_vector(thing.scale.map(|value| value * factor));
        return Answer::changes(
            format!(
                "Scaled **{}** by {}, to {}.",
                thing.name,
                number_to_string(factor),
                fixed(&scale)
            ),
            set(&|one| one.scale = scale),
        );
    }

    if test(r"\b(faster|slower|speed)\b", &said) {
        let Some(script) = scripts
            .iter()
            .find(|one| thing.script.as_deref() == Some(one.id.as_str()))
        else {
            return Answer::says(format!(
                "**{}** has no script to speed up or slow down. Give it one in the inspector.",
                thing.name
            ));
        };
        let found = ["speed", "period", "lap"]
            .into_iter()
            .find_map(|key| local_number(&script.source, key).map(|now| (key, now)));
        let Some((name, now)) = found else {
            return Answer::says(format!(
                "{} sets no `speed`, `period` or `lap` I could change; edit it in its tab.",
                script.name
            ));
        };
        let quicker = !said.contains("slower");
        // A speed grows to go faster; a period or a lap shrinks.
        let factor = match (name == "speed", quicker) {
            (true, true) | (false, false) => 2.0,
            _ => 0.5,
        };
        let next = round(now * factor);
        return Answer {
            text: format!(
                "Set `{name}` in {} from {} to {}; it plays {} on every object that runs it. Undo takes it back.",
                script.name,
                number_to_string(now),
                number_to_string(next),
                if quicker { "faster" } else { "slower" }
            ),
            script: Some(Script {
                source: set_local_number(&script.source, name, next),
                ..script.clone()
            }),
            ..Answer::default()
        };
    }

    Answer::says(format!("I did not catch that. {HELP}"))
}

/// The clauses of a request, as `split(/\s*(?:,|;|\band then\b|\bthen\b|\band\b)\s*/i)` cuts it,
/// trimmed and the empty ones left out.
pub fn clauses(prompt: &str) -> Vec<String> {
    let Some(regex) = Regex::new(r"\s*(?:,|;|\band then\b|\bthen\b|\band\b)\s*", true) else {
        return vec![prompt.to_owned()];
    };
    let mut out = Vec::new();
    let mut from = 0;
    for (start, end) in regex.find_all(prompt) {
        out.push(&prompt[from..start]);
        from = end;
    }
    out.push(&prompt[from..]);
    out.into_iter()
        .map(|clause| crate::js::trim(clause).to_owned())
        .filter(|clause| !clause.is_empty())
        .collect()
}

/// The answer to a request of several clauses ("make it blue and move it up 2"), each made in turn
/// on what the one before left.
pub fn answer_all(prompt: &str, thing: Option<&Thing>, things: &[Thing], scripts: &[Script], ids: &mut Ids) -> Answer {
    let clauses = clauses(prompt);
    if clauses.len() <= 1 {
        return answer(prompt, thing, things, scripts, ids);
    }
    let mut now: Option<Vec<Thing>> = None;
    let mut about: Option<Thing> = thing.cloned();
    let mut script: Option<Script> = None;
    let mut select: Option<Option<String>> = None;
    let mut texts = Vec::new();
    for clause in &clauses {
        let shown: Vec<Script> = match &script {
            None => scripts.to_vec(),
            Some(changed) => scripts
                .iter()
                .map(|one| {
                    if one.id == changed.id {
                        changed.clone()
                    } else {
                        one.clone()
                    }
                })
                .collect(),
        };
        let current = now.as_deref().unwrap_or(things);
        let one = answer(clause, about.as_ref(), current, &shown, ids);
        texts.push(one.text);
        if let Some(next) = one.things {
            now = Some(next);
        }
        if let Some(changed) = one.script {
            script = Some(changed);
        }
        if let Some(chosen) = one.select {
            select = Some(chosen);
        }
        let current = now.as_deref().unwrap_or(things);
        about = match &select {
            None => about.and_then(|was| current.iter().find(|one| one.id == was.id).cloned()),
            Some(chosen) => chosen
                .as_ref()
                .and_then(|id| current.iter().find(|one| &one.id == id).cloned()),
        };
    }
    Answer {
        text: texts.join("\n\n"),
        things: now,
        script,
        select,
    }
}
