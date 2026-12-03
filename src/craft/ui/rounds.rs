//! The action of the held gun beside the hotbar: loading the next kind of round it can fire, with
//! the key that does it, "Load fire bullets Y". It sits right of the six slots in a node of its
//! own, so the slots never move when it shows.

use bevy::prelude::*;

use super::hotbar::SIDE;
use crate::craft::gun::load::round_name;
use crate::craft::gun::next::next_load;
use crate::craft::gun::reload::LOAD_KEY;
use crate::craft::pack::{Pack, SLOTS};
use crate::ui::{key_hint, theme};

/// Returns the words of the action for the held gun of `pack`: loading the next kind of round it
/// fires and the pack holds, "Load fire bullets". A gun with no other kind to load has none.
pub fn rounds_line(pack: &Pack) -> Option<String> {
    let gun = pack.held_gun()?;
    let next = next_load(pack, gun)?;
    Some(format!("Load {}s", round_name(gun.kind.stats().ammo, next)))
}

/// Returns the place of the action: right of the six slots and the gaps between them, centred on
/// their height.
fn beside() -> Node {
    let row = SLOTS as f32 * SIDE + (SLOTS as f32 - 1.0) * theme::S2;
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        margin: UiRect::left(px(row / 2.0 + theme::S3)),
        height: px(SIDE),
        align_items: AlignItems::Center,
        ..default()
    }
}

/// Returns the action for the held gun of `pack`, placed beside the slots, or nothing.
pub(super) fn action(pack: &Pack) -> Option<impl Bundle> {
    let words = rounds_line(pack)?;
    Some((beside(), children![key_hint(words, LOAD_KEY)]))
}
