//! The keys under the map, on two lines: every control of the screen that has no button of its own,
//! each with its key in a keycap. The buttons of the detail panel and the tabs show their own
//! keys, so they are not said twice.

use bevy::prelude::*;

use super::frame::LegendBox;
use super::keys::BACK_KEY;
use super::search::SEARCH_KEY;
use crate::computer::RESET_KEY;
use crate::map::level::Level;
use crate::ui::{HINT_GAP, KeyLine, KeySlot, bound, key_hint, theme};

/// Returns the line of `template` that names the fixed keys `keys`.
fn fixed<const N: usize>(template: &'static str, keys: [KeyCode; N]) -> KeyLine {
    KeyLine::new(template, keys.map(KeySlot::Fixed))
}

/// Returns the controls every level has, with their keys.
fn shared() -> Vec<(&'static str, KeyLine)> {
    use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, KeyA, KeyD, KeyS, KeyW};
    use KeyCode::{Equal, Minus, PageDown, PageUp};
    let zoom = [
        KeySlot::Named("Wheel"),
        KeySlot::Fixed(Equal),
        KeySlot::Fixed(Minus),
    ];
    vec![
        ("Select", fixed("{} {}", [ArrowUp, ArrowDown])),
        ("Level", fixed("{} {}", [ArrowLeft, ArrowRight])),
        ("Search", fixed("{}", [SEARCH_KEY])),
        ("Pan", fixed("{}{}{}{}", [KeyW, KeyA, KeyS, KeyD])),
        ("Zoom", KeyLine::new("{} {} {}", zoom)),
        ("Whole view", fixed("{}", [RESET_KEY])),
        ("Scroll facts", fixed("{} {}", [PageUp, PageDown])),
    ]
}

/// Returns the controls of the map with their keys, in the order they are shown. A surface
/// drops a pin on a right click; a chart goes back on it.
pub fn controls(surface: bool) -> Vec<(&'static str, KeyLine)> {
    let click = KeySlot::Named("Right click");
    let feet = bound(|keys| keys.waypoint);
    let pins = [
        ("Pin there", KeyLine::new("{}", [click])),
        ("Pin at feet", KeyLine::new("{}", [feet])),
        ("Back", fixed("{}", [BACK_KEY])),
    ];
    let back = [KeySlot::Fixed(BACK_KEY), KeySlot::Named("Right click")];
    let mut list = shared();
    match surface {
        true => list.extend(pins),
        false => list.push(("Back", KeyLine::new("{} {}", back))),
    }
    list.push(("Close", fixed("{}", [KeyCode::Escape])));
    list
}

/// Writes the keys when the level changes between a surface and a chart, or the
/// screen was just spawned.
pub(super) fn write(
    level: Res<Level>,
    (boxes, fresh): (Query<Entity, With<LegendBox>>, Query<(), Added<LegendBox>>),
    mut commands: Commands,
    mut last: Local<Option<bool>>,
) {
    let surface = matches!(*level, Level::Planet(_));
    let Some(line) = boxes.iter().next() else {
        return;
    };
    if *last == Some(surface) && fresh.is_empty() {
        return;
    }
    *last = Some(surface);
    let wrap = Node {
        width: percent(100),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: px(HINT_GAP),
        row_gap: px(theme::S1),
        ..default()
    };
    commands.entity(line).despawn_children();
    commands.entity(line).with_children(|line| {
        line.spawn(wrap).with_children(|row| {
            for (words, key) in controls(surface) {
                row.spawn(key_hint(words, key));
            }
        });
    });
}

#[cfg(test)]
#[path = "legend_tests.rs"]
mod tests;
