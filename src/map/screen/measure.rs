//! The measures of the map screen, in logical pixels at the 720 pixel reference, which the
//! interface scale turns into the pixels of any window.
//!
//! Three columns stand side by side under a bar of tabs and over one line of keys: the list of
//! the level, the square map and the detail panel. At 1280 by 720 the list is 304 wide, the
//! map panel 464 and the detail 400, with 24 between them and 32 at the edges. A window scaled
//! from 1920 by 1080 lays out the same. A wider window gives the map the room.

use bevy::prelude::*;

use crate::ui::{Role, theme};

/// Width of the list of the level.
pub const LIST: f32 = 304.0;

/// Width of the detail panel.
pub const DETAIL: f32 = 400.0;

/// Width the detail panel leaves for a row of facts, inside its padding.
pub const INNER: f32 = DETAIL - 2.0 * theme::S4;

/// Space between the label of a fact and its value at the least, in a row of the detail panel.
pub const FACT_GAP: f32 = theme::S2;

/// Space between two columns and between two bands.
pub const GAP: f32 = theme::S4;

/// Height of the bar of tabs: one control.
pub const BAR: f32 = theme::ROW_HEIGHT;

/// Height of the keys at the bottom: one line of small text and the room its keycaps take.
pub const KEYS: f32 = Role::Small.line() + theme::S1;

/// Height of a row of the list: the smallest hit target of the kit.
pub const ROW: f32 = theme::ROW_HEIGHT;

/// The smallest side the map is given.
pub const SMALLEST_MAP: f32 = 240.0;

/// The measures of the screen in one window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measures {
    /// Height of the three columns.
    pub height: f32,
    /// Width of the panel the map is in.
    pub area: f32,
    /// Side of the square map inside its panel.
    pub map: f32,
}

/// The window the measures are given for: the smallest the game supports at scale 1.
pub const REFERENCE: Vec2 = Vec2::new(1280.0, 720.0);

/// Height under the map of the line that says what is under the pointer and the scale, with
/// the space over it.
pub const STATUS: f32 = Role::Small.line() + theme::S2;

/// Returns the measures of the screen in a window of `window` logical pixels. The columns
/// take what the edges, the bar and the keys leave. The map is the largest square that fits
/// its panel with the padding of a panel around it and the status line under it.
pub fn measure(window: Vec2) -> Measures {
    let height = window.y - 2.0 * theme::EDGE - BAR - KEYS - 2.0 * GAP;
    let area = window.x - 2.0 * theme::EDGE - LIST - DETAIL - 2.0 * GAP;
    let inner = Vec2::new(area, height - STATUS) - 2.0 * theme::S4;
    Measures {
        height,
        area,
        map: inner.min_element().max(SMALLEST_MAP),
    }
}

#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
