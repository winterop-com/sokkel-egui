//! A thing carried from the keyboard, after sokkel-ui's `DragDrop` keyboard sensor: a source's grip
//! picks a [`DragData`] up with Space or Enter, the arrows carry it from one drop target to the
//! next, Space or Enter lets it go on the target it is over, and Escape puts it back.
//!
//! egui's own drag and drop follows the pointer alone, so the keyboard's carry is a channel of its
//! own: a part that takes drops calls [`carry_target`] for each place a thing may land, beside its
//! pointer drop, and draws the place as held while the carried thing is over it.

use egui::{Context, Id, Key, Modifiers, Ui};

use super::DragData;

/// What is carried, where from, and the drop targets of the frame before and of this one.
#[derive(Clone, Debug)]
struct Carry {
    from: Id,
    data: DragData,
    /// The target it is over, by its place among the last frame's targets.
    at: usize,
    /// Let go: the target it is over takes it on the next frame.
    dropping: bool,
    targets: Vec<Id>,
    last: Vec<Id>,
    pass: u64,
}

fn key() -> Id {
    Id::unique("sokkel-keyboard-carry")
}

/// Picks `data` up from the keyboard, from the grip `from`.
pub fn carry_pick_up(ctx: &Context, from: Id, data: DragData) {
    ctx.data_mut(|d| {
        d.insert_temp(
            key(),
            Carry {
                from,
                data,
                at: 0,
                dropping: false,
                targets: Vec::new(),
                last: Vec::new(),
                pass: u64::MAX,
            },
        )
    });
}

/// What is carried from the keyboard now, if anything.
pub fn carried(ctx: &Context) -> Option<DragData> {
    ctx.data(|d| d.get_temp::<Carry>(key())).map(|carry| carry.data)
}

/// Whether the thing carried was picked up by the grip `from`.
pub fn carried_from(ctx: &Context, from: Id) -> bool {
    ctx.data(|d| d.get_temp::<Carry>(key()))
        .is_some_and(|carry| carry.from == from)
}

/// Puts the carried thing back where it was.
pub fn carry_cancel(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<Carry>(key()));
}

/// The grip's keys while it carries: the arrows go to the next target or the one before, Space or
/// Enter lets go, Escape puts it back. Called by the source while its grip has the focus; whether
/// it still carries.
pub fn carry_steer(ui: &Ui, grip: Id) -> bool {
    let Some(mut carry) = ui.data(|d| d.get_temp::<Carry>(key())) else {
        return false;
    };
    if carry.from != grip {
        return false;
    }
    // the grip keeps the arrows and Escape while it carries
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            grip,
            egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
                ..Default::default()
            },
        )
    });
    let count = carry.last.len().max(carry.targets.len());
    let (next, back, drop, cancel) = ui.input_mut(|i| {
        let none = Modifiers::NONE;
        (
            i.consume_key(none, Key::ArrowDown) || i.consume_key(none, Key::ArrowRight),
            i.consume_key(none, Key::ArrowUp) || i.consume_key(none, Key::ArrowLeft),
            i.consume_key(none, Key::Space) || i.consume_key(none, Key::Enter),
            i.consume_key(none, Key::Escape),
        )
    });
    if cancel {
        carry_cancel(ui.ctx());
        return false;
    }
    if count > 0 {
        if next {
            carry.at = (carry.at + 1) % count;
        } else if back {
            carry.at = (carry.at + count - 1) % count;
        }
    }
    if drop {
        if count == 0 {
            carry_cancel(ui.ctx());
            return false;
        }
        carry.dropping = true;
    }
    ui.data_mut(|d| d.insert_temp(key(), carry));
    ui.ctx().request_repaint();
    true
}

/// A place a carried thing may land, as a drop target registers it each frame: whether the thing
/// carried from the keyboard is over it now, and the thing once it is let go there (taken, so the
/// carry ends). `takes` says whether this target takes the thing at all.
pub fn carry_target(ctx: &Context, id: Id, takes: impl FnOnce(&DragData) -> bool) -> CarryAt {
    let Some(mut carry) = ctx.data(|d| d.get_temp::<Carry>(key())) else {
        return CarryAt::default();
    };
    if !takes(&carry.data) {
        return CarryAt::default();
    }
    let pass = ctx.cumulative_pass_nr();
    if carry.pass != pass {
        carry.last = std::mem::take(&mut carry.targets);
        carry.pass = pass;
        if carry.at >= carry.last.len() {
            carry.at = 0;
        }
    }
    carry.targets.push(id);
    let over = carry.last.get(carry.at) == Some(&id) || (carry.last.is_empty() && carry.targets.len() == 1);
    if over && carry.dropping {
        let data = carry.data.clone();
        ctx.data_mut(|d| d.remove::<Carry>(key()));
        return CarryAt {
            over: true,
            dropped: Some(data),
        };
    }
    ctx.data_mut(|d| d.insert_temp(key(), carry));
    CarryAt { over, dropped: None }
}

/// Where a keyboard carry stands at one drop target.
#[derive(Clone, Debug, Default)]
pub struct CarryAt {
    /// The carried thing is over this target: draw it held.
    pub over: bool,
    /// The thing let go on this target this frame.
    pub dropped: Option<DragData>,
}
