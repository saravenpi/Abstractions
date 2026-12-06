//! The stepper: a row that names a setting, shows its value and steps it down and up. Use it
//! for a short run of whole numbers or of named steps, such as Low, Medium, High. For a share
//! the player sets by eye, such as a volume, use a slider.
//!
//! ```text
//! [ [i] Name ........................ Medium   (<) (>) ]
//! ```
//!
//! Left and Right step it while the row has the focus, Enter steps it up and wraps, and the two
//! round buttons take the pointer. The row sends [`Edited`] with [`Value::Whole`].

use bevy::prelude::*;

use crate::ui::icon::Icon;

use crate::ui::item::{entry, step_button};
use crate::ui::role::Role;
use crate::ui::style::Tone;
use crate::ui::table::{row_with, value_cell};
use crate::ui::text::label;
use crate::ui::theme;

/// A stepper row: its value and the steps it may take.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stepper {
    /// The value now.
    pub value: i32,
    /// The least value.
    pub min: i32,
    /// The most value.
    pub max: i32,
    /// How much one step changes the value.
    pub step: i32,
    /// What follows the number, such as " deg". Unused when the steps have names.
    pub unit: &'static str,
    /// The name of each value from `min` up, when the steps have names.
    pub names: &'static [&'static str],
}

impl Stepper {
    /// Returns a stepper over the whole numbers from `min` to `max`, on `value`.
    pub fn range(value: i32, min: i32, max: i32) -> Self {
        Self {
            value: value.clamp(min, max),
            min,
            max,
            step: 1,
            unit: "",
            names: &[],
        }
    }

    /// Returns a stepper over named steps, on the one at index `at`.
    pub fn named(at: usize, names: &'static [&'static str]) -> Self {
        let last = names.len().saturating_sub(1) as i32;
        Self {
            names,
            ..Self::range(at as i32, 0, last)
        }
    }

    /// Returns the same stepper moving by `step` and printing `unit` after its number.
    pub fn by(mut self, step: i32, unit: &'static str) -> Self {
        (self.step, self.unit) = (step.max(1), unit);
        self
    }

    /// Returns what the row prints for the value.
    pub fn shown(&self) -> String {
        let at = (self.value - self.min) as usize;
        match self.names.get(at) {
            Some(name) => name.to_string(),
            None => format!("{}{}", self.value, self.unit),
        }
    }

    /// Returns the value `steps` steps away, stopping at both ends.
    pub fn moved(&self, steps: i32) -> i32 {
        (self.value + steps * self.step).clamp(self.min, self.max)
    }

    /// Returns the value one step up, or the least one from the most.
    pub fn next(&self) -> i32 {
        match self.value >= self.max {
            true => self.min,
            false => self.moved(1),
        }
    }
}

/// Marks the text that prints the value of a stepper or a slider.
#[derive(Component, Debug, Clone, Copy)]
pub struct Readout;

/// One of the two round buttons of a stepper, and the way it steps.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step(pub i32);

/// The value zone of a stepper: the value at its left, then the two buttons.
fn zone(shown: String) -> impl Bundle {
    let node = Node {
        width: px(theme::VALUE_CLUSTER),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::S1),
        ..default()
    };
    let value = (label(shown, Role::Body, Tone::Plain), Readout);
    (
        node,
        children![
            value_cell(JustifyContent::FlexStart, value),
            (step_button(Icon::ChevronLeft), Step(-1)),
            (step_button(Icon::ChevronRight), Step(1)),
        ],
    )
}

/// A stepper row in the tab order of `group`: the icon and the name of a setting, its value and
/// the two buttons that step it.
pub fn stepper<S: Into<Option<Icon>>>(
    group: i32,
    symbol: S,
    name: &str,
    stepper: Stepper,
) -> impl Bundle + use<S> {
    let named = entry(symbol, name, Role::Body, Tone::Muted);
    (stepper, row_with(group, named, zone(stepper.shown())))
}
