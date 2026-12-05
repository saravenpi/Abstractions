//! The keys under the map, on one line: the six controls used most, each with its key in a
//! keycap. The buttons of the detail panel, the tabs and the search box show their own keys.
//! The keys that move the map are named on a quiet line under the map, and the keys that
//! scroll the facts under the facts while there is more of them to read.

use bevy::prelude::*;

use super::frame::LegendBox;
use super::keys::{BACK_KEY, PageHint};
use crate::map::level::Level;
use crate::ui::{HINT_GAP, KEY_GAP, KeyLine, KeySlot, Role, bound, key_cap, label, theme};

/// What the line under the map says: the keys that move the map and the one that shows it
/// whole again. They are not bound in the settings.
pub const ROAM: &str = "Pan WASD  Zoom wheel or + -  Whole 0";

/// What the line under the facts says while they are taller than their room.
pub const MORE: &str = "More below: Page Up, Page Down";

/// The line under the map that names the keys that move it, in secondary text.
pub fn roam() -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(Role::Small.line()),
        flex_shrink: 0.0,
        ..default()
    };
    (node, children![label(ROAM, Role::Small, theme::TEXT_2)])
}

/// The line under the facts that names the keys that scroll them, hidden until the facts are
/// taller than their room.
pub fn pages() -> impl Bundle {
    let node = Node {
        display: Display::None,
        flex_shrink: 0.0,
        ..default()
    };
    let said = label(MORE, Role::Small, theme::TEXT_2);
    (PageHint, node, children![said])
}

/// Returns the line of `template` that names the fixed keys `keys`.
fn fixed<const N: usize>(template: &'static str, keys: [KeyCode; N]) -> KeyLine {
    KeyLine::new(template, keys.map(KeySlot::Fixed))
}

/// Returns the controls of the map with their keys, in the order they are shown: the six most
/// used, which fit one line. A surface adds the click that drops a pin, which has no button;
/// a chart goes back on that click. Every other key is on its button or its tab.
pub fn controls(surface: bool) -> Vec<(&'static str, KeyLine)> {
    use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape};
    let click = KeySlot::Named("Right click");
    let back = match surface {
        true => fixed("{}", [BACK_KEY]),
        false => KeyLine::new("{} {}", [KeySlot::Fixed(BACK_KEY), click]),
    };
    let mut list = vec![
        ("Select", fixed("{} {}", [ArrowUp, ArrowDown])),
        ("Level", fixed("{} {}", [ArrowLeft, ArrowRight])),
        ("Open", fixed("{}", [Enter])),
        ("Go", KeyLine::new("{}", [bound(|keys| keys.engage)])),
        ("Back", back),
        ("Close", fixed("{}", [Escape])),
    ];
    if surface {
        list.insert(4, ("Pin there", KeyLine::new("{}", [click])));
    }
    list
}

/// Returns one control of the line: what it does in secondary text, so the line stays under
/// the title and the selection, then its key.
fn hint(words: &'static str, key: KeyLine) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(KEY_GAP),
        flex_shrink: 0.0,
        ..default()
    };
    let said = label(words, Role::Small, theme::TEXT_2);
    (node, children![said, key_cap(key)])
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
                row.spawn(hint(words, key));
            }
        });
    });
}

#[cfg(test)]
#[path = "legend_tests.rs"]
mod tests;
