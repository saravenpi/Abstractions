//! The kit a robot wakes with: a javelin and a knife of the catalogue, their heads of the stone
//! underfoot, so the first animal that goes for the robot can be fought. Each is a real build with
//! its mass and its wear, the same as one made at a workbench.
//!
//! A pack is given its kit once. A new world's pack is not kitted, so it gets one. A world saved
//! before kits were given reads `kitted` as false, so its pack gets the kit too, but only when it
//! holds no tool, in the pack or out in the world; either way it is kitted from then on. In a session
//! every player has a pack of their own and gets a kit of their own.

use bevy::prelude::*;

use super::{Pack, SLOTS};
use crate::craft::arms::{HEADS, form_of};
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;
use crate::universe::PlanetRecord;
use crate::world::Terrain;

/// The weapons of the kit, in the order of the hotbar: a javelin to throw and to stab with, then a
/// knife.
const KIT: [Figure; 2] = [Figure::Javelin, Figure::Knife];

/// Returns the stone the heads of the kit are made of on a planet of `record`: the most common
/// head stone that lies on its ground, basalt on every solid world, or nothing on a world with no
/// ground.
fn head(record: &PlanetRecord) -> Option<Mineral> {
    HEADS.into_iter().find(|stone| stone.lies_on(record))
}

impl Pack {
    /// Returns true when the pack holds a tool, in the pack or out in the world.
    pub fn armed(&self) -> bool {
        !self.items.is_empty() || !self.out.is_empty()
    }

    /// Gives the pack its kit on a planet of `record`, once: unless the pack already holds a tool,
    /// it keeps each weapon of [`KIT`] in the first hotbar slots, and holds the first empty slot,
    /// so the robot wakes empty-handed and draws the javelin with the key of slot 1. The pack is
    /// kitted afterwards either way. Returns how many tools it made.
    pub fn equip(&mut self, record: &PlanetRecord) -> usize {
        if self.kitted {
            return 0;
        }
        self.kitted = true;
        let Some(head) = head(record).filter(|_| !self.armed()) else {
            return 0;
        };
        let forms = KIT.into_iter().filter_map(form_of);
        let made = forms
            .map(|form| {
                let (recipe, materials) = form.made(head);
                self.keep(recipe, materials)
            })
            .count();
        let empty = self.bar.slots.iter().position(Option::is_none);
        self.bar.select(empty.unwrap_or(SLOTS));
        made
    }
}

/// Run condition: the pack has not been given its kit.
pub(crate) fn unkitted(pack: Res<Pack>) -> bool {
    !pack.kitted
}

/// Gives the pack of the local robot its kit from the stone of the planet in view.
pub(crate) fn kit(terrain: Option<Res<Terrain>>, mut pack: ResMut<Pack>) {
    let Some(terrain) = terrain else {
        return;
    };
    let globe = terrain.globe();
    let made = pack.equip(globe.record());
    info!("kit: {made} stone tools in the pack");
}
