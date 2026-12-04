//! Starter tools, in dev builds only: a key puts a javelin, then a club, then nothing in the hotbar
//! of the pack, each the weapon of the catalogue with a head of basalt, the stone of every world,
//! and held from there.

use bevy::prelude::*;

use crate::craft::arms;
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;
use crate::craft::pack::SLOTS;
use crate::craft::{Burden, Pack};

/// The key that hands over the next starter tool.
pub const KEY: KeyCode = KeyCode::F8;

/// Puts the next starter tool in the pack and holds it: a javelin, a club, then an empty slot,
/// round again.
pub fn give(
    keys: Res<ButtonInput<KeyCode>>,
    burden: Res<Burden>,
    mut pack: ResMut<Pack>,
    mut turn: Local<u8>,
) {
    if !keys.just_pressed(KEY) {
        return;
    }
    *turn = (*turn + 1) % 3;
    let figure = [None, Some(Figure::Javelin), Some(Figure::Club)][usize::from(*turn)];
    let Some(figure) = figure else {
        let empty = pack.bar.slots.iter().position(Option::is_none);
        pack.bar.select(empty.unwrap_or(SLOTS));
        return;
    };
    if let Err(why) = arms::make(&mut pack, figure, Mineral::Basalt, 1) {
        info!("starter {figure:?}: {why}");
        return;
    }
    let id = pack.items.last().map(|item| item.id);
    let slot = pack.bar.slots.iter().position(|s| id.is_some() && *s == id);
    pack.bar.select(slot.unwrap_or(SLOTS));
    info!(
        "starter {figure:?}: carrying {:.1} of {:.1} kg",
        pack.mass(),
        burden.capacity
    );
}
