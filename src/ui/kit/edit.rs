//! What a control tells the screen that holds it: the player changed its value. Every control
//! of the kit keeps its own value in its component and shows it; a screen that needs the value
//! elsewhere observes [`Edited`].

use bevy::prelude::*;

/// The new value of a control.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A toggle: on or off.
    Flag(bool),
    /// A stepper: its whole number.
    Whole(i32),
    /// A slider: its share, 0 to 1.
    Share(f32),
    /// A choice list or a row of tabs: the index of the chosen one.
    Index(usize),
    /// A text field: what it holds.
    Words(String),
}

/// The player changed the value of the control `source`.
#[derive(Event, Debug, Clone, PartialEq)]
pub struct Edited {
    /// The control.
    pub source: Entity,
    /// Its new value.
    pub value: Value,
    /// False while the change goes on, as while a slider is dragged or a text typed, true once
    /// it is done: a text field sends it on Enter.
    pub last: bool,
}

impl Edited {
    /// Returns a finished change of `source` to `value`.
    pub fn done(source: Entity, value: Value) -> Self {
        Self {
            source,
            value,
            last: true,
        }
    }
}
