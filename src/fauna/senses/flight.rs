//! The temperament of a species in what it does about a threat: how near it lets one come before it
//! flees, and how long it warns one that stays close before it attacks. Both come from its biology:
//! its guild and its mass.

use super::Stance;
use super::stance::{hunter, plant_eater};
use super::tune::{FLIGHT_KG, FLIGHT_NEAR, FLIGHT_SHY, STAND, WARN};
use crate::fauna::beast::Beast;
use crate::life::Species;

/// Returns the metres from which an animal of `species` flees what alarms it: plant eaters from
/// farthest, scavengers from nearer, hunters from nearest, and a heavy animal from nearer than a
/// light one of its guild.
pub fn flight(species: &Species) -> f32 {
    let guild = species.role.guild;
    let shy = match (plant_eater(guild), hunter(guild)) {
        (true, _) => 1.0,
        (_, true) => 0.3,
        _ => 0.6,
    };
    FLIGHT_NEAR + FLIGHT_SHY * shy / (1.0 + species.history.mass / FLIGHT_KG)
}

/// Returns the stance of an animal that would flee a threat `metres` off: it only watches it while
/// the threat is farther than its `flight` distance, unless it `was` fleeing already, which it goes
/// on doing until it is calm again.
pub fn eased(stance: Stance, was: Stance, (metres, flight): (f32, f32)) -> Stance {
    match stance {
        Stance::Flee if was != Stance::Flee && metres > flight => Stance::Wary,
        other => other,
    }
}

/// Returns the stance of an animal that stands its ground, and the seconds it has warned for, `dt`
/// seconds on: while the threat is `near` it warns, and attacks once it warned for [`WARN`] seconds;
/// when the threat backs off the seconds run down and it only threatens again.
pub fn warned(stance: Stance, near: bool, held: f32, dt: f32) -> (Stance, f32) {
    let held = match (stance, near) {
        (Stance::Threaten | Stance::Attack, true) => (held + dt).min(WARN + dt),
        _ => (held - dt).max(0.0),
    };
    match stance {
        Stance::Threaten if near && held >= WARN => (Stance::Attack, held),
        other => (other, held),
    }
}

/// Fits the stance the senses gave `beast` of `species` to its temperament, `dt` seconds after the
/// last time, its stance having been `was`: the flight distance for an animal that is whole and that
/// nobody hurt, and the warning before an attack for one that stands its ground. The largest animal
/// keeps its own fight.
pub fn temper(beast: &mut Beast, species: &Species, was: Stance, dt: f32) {
    let Some(focus) = beast.wits.focus.filter(|_| !species.boss) else {
        beast.wits.warned = 0.0;
        return;
    };
    let metres = focus.at.distance(beast.motion.root.at);
    let wits = &mut beast.wits;
    if wits.provoked <= 0.0 && !wits.health.wounded() {
        wits.stance = eased(wits.stance, was, (metres, flight(species)));
    }
    let near = metres < STAND.0 + STAND.1 * species.body.length;
    (wits.stance, wits.warned) = warned(wits.stance, near, wits.warned, dt);
}
