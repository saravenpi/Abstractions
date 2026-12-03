//! The keys of the map at the foot of the side panel: one table of what each key and gesture
//! does on each view of the map, of which the legend shows the hints of the view shown. A
//! gesture means the same on every view: a click selects, a drag pans, the wheel zooms around
//! the pointer and Backspace goes up one level. The keys come from the constants and bindings
//! the hands read, so the legend never names a key that does something else.

use bevy::prelude::*;

use super::level::Level;
use super::nav::BACK_KEY;
use super::space::{FLAT_KEY, Orbit, TOP_KEY};
use crate::computer::RESET_KEY;
use crate::settings::Keymap;
use crate::ui::{HINT_GAP, KeyLine, KeySlot, Legend, key_hint};

/// The views of the map, each with its own hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A chart in 3D.
    Space,
    /// A flat chart.
    Flat,
    /// The flat map of a planet.
    Planet,
}

impl Mode {
    /// Returns the view of `level`, the charts being in 3D when `space` is true.
    pub fn of(level: Level, space: bool) -> Mode {
        match (level, space) {
            (Level::Planet(_), _) => Mode::Planet,
            (Level::Chart, true) => Mode::Space,
            (Level::Chart, false) => Mode::Flat,
        }
    }
}

/// One line of the table: what it does, the words of its key with a `{}` for each key named,
/// the keys, and the views it is shown on. Each word of the key words is a keycap but the words
/// that join them, such as "or", and keys named with nothing between them share one keycap.
pub type Control = (
    &'static str,
    &'static str,
    &'static [KeySlot],
    &'static [Mode],
);

/// Returns the key that drops a pin, as the player bound it.
fn pin(keys: &Keymap) -> KeyCode {
    keys.waypoint
}

/// Every view.
const ALL: &[Mode] = &[Mode::Space, Mode::Flat, Mode::Planet];

/// The charts, in 3D or flat.
const CHARTS: &[Mode] = &[Mode::Space, Mode::Flat];

/// The keys that pan, in their places on the keyboard.
const PAN: &[KeySlot] = &[
    KeySlot::Fixed(KeyCode::KeyW),
    KeySlot::Fixed(KeyCode::KeyA),
    KeySlot::Fixed(KeyCode::KeyS),
    KeySlot::Fixed(KeyCode::KeyD),
];

/// The controls of the map, in the order the legend shows them.
pub const CONTROLS: [Control; 14] = [
    ("Select", "Click", &[], ALL),
    ("Go in", "Dbl-click", &[], CHARTS),
    ("Focus", "Dbl-click", &[], &[Mode::Planet]),
    ("Pan", "{}{}{}{}", PAN, ALL),
    ("Turn", "R-drag", &[], &[Mode::Space]),
    ("Pin there", "R-click", &[], &[Mode::Planet]),
    ("Top", "{}", &[KeySlot::Fixed(TOP_KEY)], &[Mode::Space]),
    ("Zoom", "Wheel", &[], ALL),
    ("Centre", "{}", &[KeySlot::Fixed(RESET_KEY)], ALL),
    ("Flat", "{}", &[KeySlot::Fixed(FLAT_KEY)], &[Mode::Space]),
    ("3D", "{}", &[KeySlot::Fixed(FLAT_KEY)], &[Mode::Flat]),
    ("Pin", "{}", &[KeySlot::Bound(pin)], ALL),
    ("Up", "{}", &[KeySlot::Fixed(BACK_KEY)], ALL),
    ("Close", "{}", &[KeySlot::Fixed(KeyCode::Escape)], ALL),
];

/// Returns the key line of `control`.
pub fn keys(control: &Control) -> KeyLine {
    KeyLine::new(control.1, control.2.iter().copied())
}

/// Marks a hint of the legend with its line of [`CONTROLS`].
#[derive(Component, Debug, Clone, Copy)]
pub struct Shown(pub usize);

/// The keys of the map at the foot of the panel, each after what it does, in a row that wraps
/// to the lines the panel keeps for it. Only the hints of the view shown show.
pub fn legend() -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        ..default()
    };
    let row = Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(HINT_GAP),
        ..default()
    };
    let hints = CONTROLS
        .iter()
        .enumerate()
        .map(|(at, control)| (Shown(at), key_hint(control.0, keys(control))));
    (
        node,
        children![(Legend, row, Children::spawn(SpawnIter(hints)))],
    )
}

/// Shows the hints of the view shown and hides the others, when the view changed or the
/// legend was just spawned.
pub(super) fn show(
    (level, orbit): (Res<Level>, Res<Orbit>),
    fresh: Query<(), Added<Shown>>,
    mut hints: Query<(&Shown, &mut Node)>,
    mut last: Local<Option<Mode>>,
) {
    let mode = Mode::of(*level, orbit.on);
    if *last == Some(mode) && fresh.is_empty() {
        return;
    }
    *last = Some(mode);
    for (Shown(at), mut node) in &mut hints {
        let on = CONTROLS[*at].3.contains(&mode);
        let display = [Display::None, Display::Flex][usize::from(on)];
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
#[path = "legend_tests.rs"]
mod tests;
