//! The aim of a shaped dig: while a pick or a hammer digs in block or level mode, the face of the
//! ground under the crosshair gives the block or the column the next blow works on. The preview
//! shows it and the blow digs it, so what is seen is what is dug. The aim is forgotten while the
//! robot is not the one driven on foot, with the pack, a menu or the map open or in the ship, so
//! the preview never shows through a screen.

use bevy::prelude::*;

use super::super::aim::Aim;
use super::{DigMode, Digging, block_target, level_height, level_target};
use crate::craft::wield::Held;
use crate::space::Anchor;
use crate::world::Terrain;

/// Run condition: the held tool digs in block or level mode, or an aim is left to forget.
pub(super) fn shaping(digging: Res<Digging>, held: Res<Held>) -> bool {
    digging.of(&held) != DigMode::Free || digging.aim.is_some()
}

/// Writes what the crosshair rests on as the aim of the dig: the block behind the face in block
/// mode, the column on the locked height in level mode, or on the height aimed at while none is
/// locked. No ground under the crosshair, or a freeform dig, leaves no aim.
pub(super) fn sight(
    aim: Aim,
    (held, anchor, terrain): (Res<Held>, Option<Res<Anchor>>, Option<Res<Terrain>>),
    mut digging: ResMut<Digging>,
) {
    let mode = digging.of(&held);
    let world = anchor.zip(terrain).filter(|_| mode != DigMode::Free);
    let target = world
        .zip(aim.face())
        .map(|((anchor, terrain), (at, normal))| {
            let globe = terrain.globe();
            let scale = (globe.leaf_level(), globe.radius());
            let hit = anchor.to_frame(at);
            let out = anchor.to_frame(at + normal) - hit;
            let height = digging.level.unwrap_or_else(|| level_height(hit, scale.1));
            match mode {
                DigMode::Level => level_target(hit, height, scale),
                _ => block_target(hit, out, scale),
            }
        });
    if digging.aim != target {
        digging.aim = target;
    }
}

/// Run condition: a shaped dig has an aim.
pub(super) fn aimed(digging: Res<Digging>) -> bool {
    digging.aim.is_some()
}

/// Forgets the aim and keeps the mode and the locked height: the preview goes, and the dig goes on
/// where it was once the robot is driven again.
pub(super) fn rest(mut digging: ResMut<Digging>) {
    digging.aim = None;
}
