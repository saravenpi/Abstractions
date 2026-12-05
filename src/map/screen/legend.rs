//! The keys under the map, on one quiet line: the three a player cannot find by looking or
//! clicking. W, A, S and D pan and = and - zoom, which no button does, and Go flies to the place
//! selected. Every other action is a button, a tab or a row, which shows no key, and the full
//! list of keys is in Options, Controls.

use bevy::prelude::*;

use super::frame::LegendBox;
use crate::ui::{HINT_GAP, KEY_GAP, KeyLine, KeySlot, Role, bound, key_cap, label, theme};

/// The most key hints the screen shows.
pub const MOST: usize = 3;

/// Returns the hints of the line in the order they are shown: what each does and its keys.
/// They are the same on a surface and on a chart: both pan, zoom and go.
pub fn controls() -> [(&'static str, KeyLine); MOST] {
    let pan = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD].map(KeySlot::Fixed);
    let zoom = [KeyCode::Equal, KeyCode::Minus].map(KeySlot::Fixed);
    [
        ("Pan", KeyLine::new("{}{}{}{}", pan)),
        ("Zoom", KeyLine::new("{} {}", zoom)),
        ("Go", KeyLine::new("{}", [bound(|keys| keys.engage)])),
    ]
}

/// Returns one hint of the line: what it does in secondary text, so the line stays under the
/// title and the selection, then its key.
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

/// The row of the hints, which keeps to one line.
fn row() -> impl Bundle {
    let node = Node {
        width: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(HINT_GAP),
        ..default()
    };
    let hints = controls().into_iter().map(|(words, key)| hint(words, key));
    (node, Children::spawn(SpawnIter(hints)))
}

/// Writes the hints when the screen was just spawned.
pub(super) fn write(boxes: Query<Entity, Added<LegendBox>>, mut commands: Commands) {
    for line in &boxes {
        commands.entity(line).despawn_children().with_child(row());
    }
}

#[cfg(test)]
#[path = "legend_tests.rs"]
mod tests;
