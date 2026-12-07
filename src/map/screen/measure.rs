//! The measures of the map screen, in logical pixels at the 720 pixel reference, which the
//! interface scale turns into the pixels of any window.
//!
//! Three columns stand side by side under a bar of tabs and over one line of keys: the list of
//! the level, the square map and the detail panel. At 1280 by 720 the list is 304 wide, the
//! map panel 464 and the detail 400, with 24 between them and 32 at the edges. A window scaled
//! from 1920 by 1080 lays out the same. A wider window gives the map the room. A chart is drawn
//! on the largest square of the panel; the flat map of a planet covers the whole panel.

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

/// Height under the map of its line, with the space over it: the line that says what is under
/// the pointer and the scale.
pub const STATUS: f32 = Role::Small.line() + theme::S2;

/// Height the box of the words over the flat map of a planet takes at its bottom edge, with
/// the space under it: its two lines, the space between them and its padding.
pub const OVERLAY: f32 = STATUS + theme::S2 + theme::S4;

impl Measures {
    /// Returns the size of the inner map container used for charts, filling the full panel width
    /// above the status line.
    pub fn chart(&self) -> Vec2 {
        (Vec2::new(self.area, self.height - STATUS) - 2.0 * theme::S4)
            .max(Vec2::splat(SMALLEST_MAP))
    }

    /// Returns the size of the flat map of a planet, which covers the whole panel of the map.
    pub fn view(&self) -> Vec2 {
        Vec2::new(self.area, self.height)
    }
}

/// Returns the measures of the screen in a window of `window` logical pixels. The columns
/// take what the edges, the bar and the keys leave. The map is the largest square that fits
/// its panel with the padding of a panel around it and its line under it.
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

/// Returns how many characters of small text the name of a row of the list has room for, the
/// row set in by `inset` pixels and ending on a fact of `fact` characters: what the padding of
/// the panel and of the row, the icon and the three gaps of the row leave. A hundredth of a
/// character is added, so rounding does not cut a name that fits exactly.
pub fn name_room(fact: usize, inset: f32) -> usize {
    let glyph = Role::Small.glyph();
    let row = LIST - 2.0 * theme::S4 - 2.0 * theme::S2 - inset;
    let left = row - theme::ICON - 3.0 * theme::ICON_GAP - fact as f32 * glyph;
    (left / glyph + 0.01).max(0.0) as usize
}

/// Returns `name` cut to `room` characters, the last of them an ellipsis when it was cut, so
/// a name too long for its row is seen to go on.
pub fn clipped(name: &str, room: usize) -> String {
    if name.chars().count() <= room {
        return name.to_string();
    }
    let kept: String = name.chars().take(room.saturating_sub(1)).collect();
    format!("{}\u{2026}", kept.trim_end())
}

#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
