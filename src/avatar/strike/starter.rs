//! Starter tools, in dev builds only: a key puts a javelin, then a club, then nothing in the hotbar
//! of the pack, each the weapon of the catalogue with a head of basalt, the stone of every world,
//! and held from there. Another key empties the pack and fills it with the whole arsenal: every
//! hand weapon, every gun and rounds for each.

use bevy::prelude::*;

use crate::craft::arms;
use crate::craft::arms::{FORMS, HEADS};
use crate::craft::build::Figure;
use crate::craft::gun::KINDS;
use crate::craft::matter::Mineral;
use crate::craft::pack::SLOTS;
use crate::craft::{Burden, Pack};

/// The key that fills the pack with the arsenal.
pub const ARSENAL: KeyCode = KeyCode::F10;

/// How many rounds of each kind the arsenal comes with.
const ROUNDS: u16 = 120;

/// Empties the pack and fills it with every gun, rounds for each, then every hand weapon, each with
/// a head of another stone, as far as the pack has room.
pub fn arsenal(keys: Res<ButtonInput<KeyCode>>, mut pack: ResMut<Pack>) {
    if !keys.just_pressed(ARSENAL) {
        return;
    }
    *pack = Pack::default();
    for (at, kind) in KINDS.into_iter().enumerate() {
        let ammo = kind.stats().ammo;
        let stuff = ammo.stuff(ammo.minerals()[0]);
        pack.keep_gun(kind, HEADS[(at * 2 + 3) % HEADS.len()]);
        if let Some(material) = stuff.material(None) {
            pack.add_stack(stuff, material, ROUNDS);
        }
    }
    for (at, form) in FORMS.iter().enumerate() {
        if let Err(why) = arms::make(&mut pack, form.figure, HEADS[at % HEADS.len()], 1) {
            info!("arsenal {:?}: {why}", form.figure);
        }
    }
}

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

/// Adds the two dev keys, read before the blows of the frame are asked for.
pub fn plugin(app: &mut App) {
    let keys = (give, arsenal).run_if(crate::screens::in_control);
    app.add_systems(Update, keys.before(super::input::ask));
}
