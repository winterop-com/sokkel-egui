//! The question a change to a repeating event asks before it is made, after sokkel-ui's
//! `SeriesScopeDialog`: does it reach this event, this and the following ones, or all of them.

use std::sync::Arc;

use egui::{Context, Id, Ui};

use super::{Choice, ChoiceList, DialogShell, ShellAnswer};

/// Which of a repeating event's times a change reaches: the one, it and those after it, or every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeriesScope {
    This,
    Following,
    All,
}

impl SeriesScope {
    /// The three, in the order a dialog offers them by default.
    pub const ALL: [SeriesScope; 3] = [Self::This, Self::Following, Self::All];

    /// Its value as sokkel-ui names it: `this`, `following` or `all`.
    pub fn key(self) -> &'static str {
        match self {
            Self::This => "this",
            Self::Following => "following",
            Self::All => "all",
        }
    }
}

/// What is being done to the event: its times or details changed, or it deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeriesAction {
    Change,
    Delete,
}

/// The dialog's title, by what is done and the event's title.
type Title = Arc<dyn Fn(SeriesAction, &str) -> String + Send + Sync>;

/// The words a series scope dialog says, English by default, as sokkel-ui's
/// `SERIES_SCOPE_DIALOG_WORDS`.
#[derive(Clone)]
pub struct SeriesScopeDialogWords {
    /// The title, naming the event (`seriesScopeDialog.title`): `Change Planning?`,
    /// `Delete Planning?`.
    pub title: Title,
    /// The question under the title, and the choices' name (`seriesScopeDialog.question`).
    pub question: String,
    pub this: String,
    pub following: String,
    pub all: String,
    /// The verb for a change.
    pub change: String,
    /// The verb for a delete.
    pub delete: String,
    pub cancel: String,
}

impl Default for SeriesScopeDialogWords {
    fn default() -> Self {
        Self {
            title: Arc::new(|action, event| match action {
                SeriesAction::Delete => format!("Delete {event}?"),
                SeriesAction::Change => format!("Change {event}?"),
            }),
            question: "It repeats. Which of its events?".into(),
            this: "This event".into(),
            following: "This and the following events".into(),
            all: "All events".into(),
            change: "Save".into(),
            delete: "Delete".into(),
            cancel: "Cancel".into(),
        }
    }
}

impl SeriesScopeDialogWords {
    /// A scope's words.
    pub fn scope(&self, scope: SeriesScope) -> &str {
        match scope {
            SeriesScope::This => &self.this,
            SeriesScope::Following => &self.following,
            SeriesScope::All => &self.all,
        }
    }
}

/// How a series scope dialog was answered this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeriesScopeAnswer {
    /// The verb was pressed (or Enter on a choice, in a change): the app makes the change or the
    /// delete with this scope and closes the dialog.
    Choose(SeriesScope),
    /// Cancel, Escape or a press on the shade: no change.
    Cancel,
}

/// What the dialog keeps between frames: the scope chosen, the frame it was last drawn on, so an
/// opening is told from the frames that follow it, and whether the choices have taken the focus
/// since (the box's first frames, which size it, take none).
#[derive(Clone, Copy, Debug)]
struct Held {
    scope: SeriesScope,
    frame: u64,
    focused: bool,
}

/// The question a change to a repeating event asks before it is made: a dialog at `sm` (a box on a
/// phone too) whose title names the event, the question under it, the `scopes` offered as a choice
/// list with `default_scope` chosen (the first offered when none is), and Cancel and the verb: Save
/// for a change, Delete in the destructive variant for a delete. The choices take the focus as it
/// opens; the arrows choose the next or the one before, and Enter on a choice confirms a change as
/// Save does, never a delete, which takes a press on Delete. Cancel, Escape or the shade make no
/// change. Open is held from outside: the app draws it while open and closes it on an answer. Every
/// opening starts over from `default_scope`.
pub struct SeriesScopeDialog {
    id: Id,
    action: SeriesAction,
    event: String,
    scopes: Vec<SeriesScope>,
    default_scope: Option<SeriesScope>,
    words: SeriesScopeDialogWords,
}

impl SeriesScopeDialog {
    /// The question for `action` done to the event titled `event`.
    pub fn new(id: impl egui::AsIdSalt, action: SeriesAction, event: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            action,
            event: event.into(),
            scopes: SeriesScope::ALL.to_vec(),
            default_scope: None,
            words: SeriesScopeDialogWords::default(),
        }
    }

    /// The scopes offered, in this order; all three by default.
    pub fn scopes(mut self, scopes: impl IntoIterator<Item = SeriesScope>) -> Self {
        self.scopes = scopes.into_iter().collect();
        self
    }

    /// The scope chosen as it opens; the first offered by default.
    pub fn default_scope(mut self, scope: SeriesScope) -> Self {
        self.default_scope = Some(scope);
        self
    }

    pub fn words(mut self, words: SeriesScopeDialogWords) -> Self {
        self.words = words;
        self
    }

    /// Show the dialog; `Some` once it is answered.
    pub fn show(self, ctx: &Context) -> Option<SeriesScopeAnswer> {
        let held_id = self.id.with("held");
        let frame = ctx.cumulative_frame_nr();
        let first = self
            .default_scope
            .filter(|scope| self.scopes.contains(scope))
            .or_else(|| self.scopes.first().copied())
            .unwrap_or(SeriesScope::This);
        let held: Option<Held> = ctx.data(|d| d.get_temp(held_id));
        // an opening: not drawn the frame before, so it starts over
        let opening = held.is_none_or(|held| held.frame + 1 < frame);
        let (mut scope, mut focused) = match held {
            Some(held) if !opening => (held.scope, held.focused),
            _ => (first, false),
        };
        let delete = self.action == SeriesAction::Delete;
        let verb = if delete { &self.words.delete } else { &self.words.change };
        let choices: Vec<Choice> = self
            .scopes
            .iter()
            .map(|scope| Choice {
                value: scope.key(),
                label: self.words.scope(*scope),
                description: None,
            })
            .collect();
        let mut value = scope.key().to_owned();
        let mut entered = false;
        let answer = DialogShell::new(self.id, (self.words.title)(self.action, &self.event), verb.clone())
            .description(self.words.question.clone())
            .width(384.0)
            .fit_on_phone(true)
            .destructive(delete)
            .cancel(self.words.cancel.clone())
            .answer(ctx, |ui: &mut Ui| {
                let heard = ChoiceList::new(&self.words.question, &choices)
                    .focus(!focused)
                    .answer(ui, &mut value);
                entered = heard.entered;
                focused |= heard.focused;
            });
        if let Some(chosen) = self.scopes.iter().find(|scope| scope.key() == value) {
            scope = *chosen;
        }
        ctx.data_mut(|d| d.insert_temp(held_id, Held { scope, frame, focused }));
        match answer {
            Some(ShellAnswer::Confirm) => Some(SeriesScopeAnswer::Choose(scope)),
            Some(_) => Some(SeriesScopeAnswer::Cancel),
            // Enter on a choice confirms a change, as Save does; a delete waits for a press on Delete
            None if entered && !delete => Some(SeriesScopeAnswer::Choose(scope)),
            None => None,
        }
    }
}
