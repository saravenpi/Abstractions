//! Stats of a weapon as the catalogue shows them: mass, reach, the energy of its blow, its speed,
//! its stamina cost and the poise it breaks. A hand weapon's numbers come from the physics of its
//! build on the world it is used on; a gun's from its chassis and its round.

use super::form::Form;
use super::tune::{
    POISE_PER_JOULE, POISE_PER_MOMENTUM, STAMINA_BASE, STAMINA_DRAW, STAMINA_PER_KG,
};
use crate::craft::build::{Intent, Place, blow, mass, swing};
use crate::craft::gun::ballistics::bullet_energy;
use crate::craft::gun::tune::{BLAST_JOULES, FLIGHT};
use crate::craft::gun::{Ammo, GunKind};
use crate::craft::matter::Mineral;

/// The numbers of one weapon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    /// Mass in kilograms.
    pub mass: f32,
    /// Reach from the hand to the tip in metres, or the flight of a round for a gun.
    pub reach: f32,
    /// Energy of one blow or one trigger pull, in joules.
    pub joules: f32,
    /// Speed of the head at the blow, or of the round at the muzzle, in metres per second.
    pub speed: f32,
    /// Stamina one light move or one full draw costs, in points out of 100.
    pub stamina: f32,
    /// Poise one blow breaks, in points.
    pub poise: f32,
}

/// Returns the stats of `form` with a head of `head` at `place`.
pub fn hand(form: &Form, head: Mineral, place: &Place) -> Option<Stats> {
    let build = form.build(head)?;
    let swung = swing(&build, place);
    let kg = mass(&build.pieces());
    let speed = match form.intent {
        Intent::Pierce => swung.thrust,
        _ => swung.speed,
    };
    Some(Stats {
        mass: kg,
        reach: build.reach(),
        joules: blow(&build, form.intent, place).energy,
        speed,
        stamina: STAMINA_BASE + STAMINA_PER_KG * kg,
        poise: swung.momentum * POISE_PER_MOMENTUM,
    })
}

/// Returns the stats of a gun of `kind` firing rounds of `ammo` at full power.
pub fn ranged(kind: GunKind, ammo: Mineral) -> Stats {
    let stats = kind.stats();
    let shot = bullet_energy(stats.damage, ammo) * f32::from(stats.pellets);
    let blast = if stats.blast > 0.0 { BLAST_JOULES } else { 0.0 };
    let joules = shot * f32::from(stats.burst) + blast;
    let stamina = match stats.ammo {
        Ammo::Arrow => STAMINA_DRAW,
        _ => 0.0,
    };
    Stats {
        mass: stats.base_mass,
        reach: stats.speed * FLIGHT,
        joules,
        speed: stats.speed,
        stamina,
        poise: joules * POISE_PER_JOULE,
    }
}
