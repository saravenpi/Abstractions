//! Firing the mining laser: the pilot holds the fire key of the ship settings, the reactor must
//! give the power and the coolant loop must be cool enough; the beam then spalls the rock it meets, a bite at a time
//! through the dig path of `craft::pack::burn`, and the loop warms by what runs over what the
//! radiators shed. A beam on the sea boils its water off and takes no ground; one on ice melts it,
//! or sublimates it in thin air, by its latent heat.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::aim::{Beam, Sight};
use super::heat::{tripped, warmed};
use super::rig::Rig;
use super::tune::SPAN;
use super::{Laser, Lens};
use crate::craft::fit::tune::SPALL;
use crate::craft::fit::{boiled, light, spalled, thawed};
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::craft::pack::burn::{bite, need, stone_at};
use crate::effects::Fling;
use crate::home::Base;
use crate::settings::{Persistent, Settings};
use crate::ship::board::{Fleet, piloting};
use crate::space::{Location, Travel};
use crate::world::digs::{Digs, TerrainDug};
use crate::world::vox::Vox;
use crate::world::{Liquid, Terrain};

/// Run condition: a laser is fitted, or the coolant loop is still warm from one.
pub fn armed(rig: Option<Res<Rig>>, laser: Option<Res<Laser>>) -> bool {
    let fitted = rig.is_some_and(|rig| rig.lasers > 0);
    fitted || laser.is_some_and(|laser| laser.warm > 0.0)
}

/// Run condition: the laser fires.
pub fn firing(laser: Option<Res<Laser>>) -> bool {
    laser.is_some_and(|laser| laser.firing)
}

/// Fires the laser while the pilot holds its key in `control` of the game, the reactor gives
/// its power and the coolant loop is cool enough, and warms or cools the loop by what runs.
pub fn trigger(
    In(control): In<bool>,
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (location, fleet): (Res<Location>, Option<Res<Fleet>>),
    (rig, time): (Res<Rig>, Res<Time>),
    mut laser: ResMut<Laser>,
) {
    let pilot = location.travel == Travel::InShip && piloting(fleet);
    let ready = rig.lasers > 0 && rig.short <= 0.0 && !laser.cut;
    let pressed = control && pilot && ready && keys.pressed(settings.controls.keys.ship.fire);
    let watts = [rig.idle, rig.firing][usize::from(pressed)];
    let mut next = *laser;
    next.warm = warmed(laser.warm, watts, time.delta_secs());
    next.cut = tripped(laser.cut, next.warm);
    next.firing = pressed && !next.cut;
    if !next.firing {
        (next.lens, next.held) = (Lens::default(), None);
    }
    laser.set_if_neq(next);
}

/// Adds `volume` cubic metres spalled at `pos` to what `laser` spalled there, from nothing when the
/// spot moved, and returns true once it holds a bite of `need` cubic metres, which it gives up.
pub(super) fn spall(laser: &mut Laser, pos: DVec3, volume: f32, need: f32) -> bool {
    if laser.spot.is_none_or(|spot| spot.distance(pos) > SPAN) {
        (laser.spot, laser.spalled) = (Some(pos), 0.0);
    }
    laser.spalled += volume;
    let ready = laser.spalled >= need;
    if ready {
        laser.spalled -= need;
    }
    ready
}

/// Returns what the beam `beam` of `lasers` lasers does to the `stone` it meets under air of
/// `pressure` Earth atmospheres: the ice it thaws, or the rock it spalls at its range and the light
/// that works it.
fn lens(beam: Beam, lasers: u8, (stone, pressure): (Mineral, f64)) -> Lens {
    let watts = light() * f32::from(lasers);
    if stone == Mineral::Ice {
        let rate = thawed(watts, pressure);
        return Lens {
            beam: Some(beam),
            rate,
            working: 0.0,
        };
    }
    let volume = spalled(watts, beam.from.distance(beam.to));
    Lens {
        beam: Some(beam),
        rate: volume * stone.material().density,
        working: volume * SPALL,
    }
}

/// Returns what the beam `beam` of `lasers` lasers does where it meets no ground: it boils the
/// sea off where it stopped on water, and works nothing else.
fn boil(beam: Option<Beam>, lasers: u8) -> Lens {
    let water = beam.and_then(|beam| beam.sea) == Some(Liquid::WATER);
    let watts = light() * f32::from(lasers) * f32::from(u8::from(water));
    Lens {
        beam,
        rate: boiled(watts),
        working: 0.0,
    }
}

/// What a bite of the beam writes.
type Writers<'w> = (
    MessageWriter<'w, TerrainDug>,
    MessageWriter<'w, Spill>,
    MessageWriter<'w, Fling>,
);

/// Sends the beam where the lasers aim, spalls the rock it meets at the rate of its range, and
/// takes a bite of the ground each time the beam spalled one: the bite stamps or carves the ground
/// for every player and frees its stone as a heap. Says why when the ground there stays whole.
pub fn burn(
    sight: Sight,
    (rig, time): (Res<Rig>, Res<Time>),
    (terrain, base): (Option<Res<Terrain>>, Option<Res<Base>>),
    (mut digs, mut vox, mut laser): (ResMut<Digs>, Option<ResMut<Vox>>, ResMut<Laser>),
    (mut dug, mut spills, mut flings): Writers,
) {
    let beam = sight.beam(rig.turret, &digs);
    let target = beam.and_then(|beam| beam.ground.map(|ground| (beam, ground)));
    let (Some((beam, ground)), Some(terrain)) = (target, terrain) else {
        laser.lens = boil(beam, rig.lasers);
        return;
    };
    let stone = stone_at(&terrain, &digs, ground);
    let pressure = terrain.globe().record().pressure;
    laser.lens = lens(beam, rig.lasers, (stone, pressure));
    let volume = laser.lens.rate / stone.material().density * time.delta_secs();
    if !spall(&mut laser, ground.1, volume, need(stone)) {
        return;
    }
    let seen = (beam.to, sight.up(beam.to));
    let writes = (
        &mut *digs,
        vox.as_deref_mut(),
        &mut dug,
        &mut spills,
        &mut flings,
    );
    laser.held = bite(ground, seen, (&*terrain, base.as_deref()), writes).err();
}
