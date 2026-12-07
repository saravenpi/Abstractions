//! Keys that older settings files bound where a newer key now sits, moved as the file is read.
//! A key the player chose stays where they put it; only a default that a newer version moved
//! follows it.

use bevy::prelude::*;
use serde::Deserialize;

use super::model::Keymap;

/// The bindings as a file holds them, with the drop key apart: a file without it was written
/// before the controls followed Minecraft.
#[derive(Deserialize)]
struct Read {
    /// Every binding the file holds, the drop key aside.
    #[serde(flatten)]
    keys: Keymap,
    /// The drop key, missing from files written before it existed.
    drop: Option<KeyCode>,
}

/// Reads the key bindings and moves the keys that older files bound where a newer key now sits:
/// the minimap to N in files written before the map had M, the wings from R, which the held gun
/// reloads with, to G, the dig mode from T, which opens the chat, to F when F is free, else the chat to Enter,
/// older pre-drop files as [`older`] says, and `pack` off E onto I when it collides with steering right.
pub(super) fn moved_keys<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Keymap, D::Error> {
    let Read { mut keys, drop } = Read::deserialize(reader)?;
    if keys.minimap == KeyCode::KeyM && keys.map == KeyCode::KeyM {
        keys.minimap = KeyCode::KeyN;
    }
    if keys.wings == KeyCode::KeyR {
        keys.wings = KeyCode::KeyG;
    }
    if keys.dig_mode == KeyCode::KeyT && taken(&keys, KeyCode::KeyF) == 0 {
        keys.dig_mode = KeyCode::KeyF;
    }
    if keys.dig_mode == keys.chat && taken(&keys, KeyCode::Enter) == 0 {
        keys.chat = KeyCode::Enter;
    }
    match drop {
        Some(key) => keys.drop = key,
        None => older(&mut keys),
    }
    separate_pack(&mut keys);
    Ok(keys)
}

/// Moves a default pack key on E onto I when it overlaps steering the ship right on E.
fn separate_pack(keys: &mut Keymap) {
    if keys.pack != KeyCode::KeyE || keys.pack != keys.ship.turn_right {
        return;
    }
    if keys.talk == KeyCode::KeyI && taken(keys, KeyCode::KeyH) == 0 {
        keys.talk = KeyCode::KeyH;
    }
    if taken(keys, KeyCode::KeyI) == 0 {
        keys.pack = KeyCode::KeyI;
    }
}

/// Moves the drop key of a file written before the drop key off Q to X when another action on
/// the ground holds Q, as a custom strafe key may.
fn older(keys: &mut Keymap) {
    if taken(keys, keys.drop) > 1 && taken(keys, KeyCode::KeyX) == 0 {
        keys.drop = KeyCode::KeyX;
    }
}

/// Returns how many actions used on the ground `key` is bound to in `keys`. The turn keys of the
/// wingsuit are not counted: they act only in the air with the wings spread.
fn taken(keys: &Keymap, key: KeyCode) -> usize {
    let ground = [
        keys.forward,
        keys.back,
        keys.left,
        keys.right,
        keys.jump,
        keys.sprint,
        keys.crouch,
        keys.wings,
        keys.view,
        keys.minimap,
        keys.map,
        keys.waypoint,
        keys.guide,
        keys.pack,
        keys.drop,
        keys.mend,
        keys.journey,
        keys.dodge,
        keys.dig_mode,
        keys.chat,
        keys.talk,
        keys.radio,
    ];
    ground.iter().filter(|bound| **bound == key).count()
}
