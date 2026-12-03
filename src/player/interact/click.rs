//! The mouse buttons in context, as in Minecraft. The left one held breaks, chops or digs what
//! the last frame offered to break. The right one pressed while the prompt names a thing to
//! use, uses it, as the interact key does. Pressed anywhere else it is the hand's own: it places
//! what the hand holds, guards with a tool, aims a gun or draws a spear back. Use beats place
//! beats guard: the choice is made at the press, from what is aimed at then, and holds until the
//! release.

use bevy::prelude::*;

use super::{Interact, Verb};

/// The button that breaks what the robot aims at, or swings the hand.
pub const PRIMARY: MouseButton = MouseButton::Left;

/// The button that uses what the robot aims at, or does what the hand holds.
pub const SECONDARY: MouseButton = MouseButton::Right;

/// What the right mouse button does from its press to its release.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Secondary {
    /// The button is up.
    #[default]
    Up,
    /// It went down while the prompt named a thing to use, and used it.
    Use,
    /// It went down with nothing to use: it does what the hand holds.
    Hand,
}

impl Verb {
    /// Returns true for an action the right mouse button does on foot as the interact key does:
    /// what is aimed at or stood by is used. Leaving the ship, taking its pilot seat, breaking
    /// stone and mending keep their own keys.
    pub fn clicks(self) -> bool {
        !matches!(self, Verb::Leave | Verb::Helm | Verb::Stone | Verb::Mend)
    }
}

impl Interact {
    /// Returns true when the left mouse button held breaks, chops or digs what the robot aims at,
    /// rather than swinging the hand: the last frame offered it.
    pub fn digs(&self) -> bool {
        self.dig.is_some()
    }
}

impl Secondary {
    /// Returns what a press of the button does while the prompt shows the action `chosen`.
    pub fn at_press(chosen: Option<Verb>) -> Self {
        match chosen.is_some_and(Verb::clicks) {
            true => Secondary::Use,
            false => Secondary::Hand,
        }
    }
}

/// Returns true when the hand may act on the right mouse button: its press used nothing. Without
/// the latch, as in a test of the hands alone, the button is the hand's.
pub fn hand(secondary: Option<&Secondary>) -> bool {
    secondary.is_none_or(|latch| *latch == Secondary::Hand)
}

/// Run condition: the right mouse button went down or up, or the use of its press is still told.
pub(super) fn clicking(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    interact: Option<Res<Interact>>,
) -> bool {
    let moved = buttons.is_some_and(|b| b.just_pressed(SECONDARY) || b.just_released(SECONDARY));
    moved || interact.is_some_and(|interact| interact.used)
}

/// Decides at the press what the right mouse button does until its release, and tells the
/// interact systems of this frame when the press uses the chosen action.
pub(super) fn click(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    (mut interact, mut secondary): (ResMut<Interact>, ResMut<Secondary>),
) {
    let Some(buttons) = buttons else { return };
    let pressed = buttons.just_pressed(SECONDARY);
    let next = match (pressed, buttons.pressed(SECONDARY)) {
        (true, _) => Secondary::at_press(interact.chosen().map(|offer| offer.verb)),
        (false, true) => *secondary,
        (false, false) => Secondary::Up,
    };
    secondary.set_if_neq(next);
    let used = pressed && next == Secondary::Use;
    if interact.used != used {
        interact.used = used;
    }
}
