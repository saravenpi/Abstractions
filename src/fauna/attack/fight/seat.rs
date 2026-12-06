//! The seat of each animal in the sharing of the turns: the robot it goes for, whether it fights it,
//! the attack it makes as the turns see it, and the room the ground leaves it around the robot.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::boss_mind::{BossMind, BossSpecial};
use super::super::foe::{Foe, foe_of, shape};
use super::super::pounce::Fight;
use super::super::timing::Attacking;
use super::super::touch::Rod;
use super::brain::ground::{Room, room, under};
use super::brain::tune::{AHEAD, RING_LOOK};
use super::brain::{Brain, bend, committed};
use super::tune::{BACK, CIRCLE, Dial, WATCHED};
use super::turns::{Seat, Swung};
use crate::avatar::hurt::plates::PLATES;
use crate::fauna::beast::Beast;
use crate::fauna::senses::tune::ALARM;
use crate::fauna::shelter::strikes;
use crate::life::Species;

/// The local robot, its place in the frame of the anchor and its hurtboxes there.
pub type Robot<'a> = (&'a Transform, DVec3, Option<&'a [Rod; PLATES]>);

/// The robot an animal goes for: as the animal sees it, true when it is the local robot, and the
/// puppet of another player or nothing for the local robot.
pub type Target = (Foe, bool, Option<Entity>);

/// An animal as the turns read it: its entity, its body, the attack it makes, and its mind when it
/// is a largest animal, whether what ails it holds it, and its brain.
pub type Sitting<'a> = (
    Entity,
    &'a Beast,
    Option<&'a Attacking>,
    (Option<&'a BossMind>, bool, Option<&'a Brain>),
);

/// Returns true when `beast` fights the robot `foe` as `f` sees it: it attacks or stands its ground, is
/// aware of the robot where it stands, and the robot is not inside the habitat.
fn fights(f: &Fight, beast: &Beast, foe: &Foe) -> bool {
    let sheltered = f.blows.shelter.covers(foe.render);
    let aware = beast
        .wits
        .focus
        .is_some_and(|seen| seen.aware >= ALARM && seen.at.distance(foe.local) < 3.0);
    strikes(beast.wits.stance, sheltered) && aware
}

/// Returns the robot an attacking `beast` goes for: the one nearest what it watches.
pub fn target(f: &Fight, beast: &Beast, (robot, here, _): Robot) -> Target {
    let aim = beast.wits.focus.map_or_else(
        || beast.spot.planet(beast.motion.root.at),
        |focus| beast.spot.planet(focus.at),
    );
    let others = f
        .remotes
        .iter()
        .map(|(e, t)| (t, f.anchor.to_frame(t.translation), Some(e)));
    let (picked, pos, key) = others
        .chain(std::iter::once((robot, here, None)))
        .min_by(|a, b| {
            a.1.distance_squared(aim)
                .total_cmp(&b.1.distance_squared(aim))
        })
        .unwrap_or((robot, here, None));
    (foe_of(&f.anchor, beast, (picked, pos)), key.is_none(), key)
}

/// Returns `attack` as the turns see it at `dial`.
fn swung(attack: &Attacking, dial: &Dial) -> Swung {
    Swung {
        dash: attack.mv.dashes(),
        late: committed(attack, dial),
        ranged: false,
        feint: attack.feint,
        bend: bend(attack.mv, dial),
    }
}

/// Returns the special a largest animal of `mind` makes, as the turns see it: a spit or a roar is
/// thrown from afar.
fn special(mind: Option<&BossMind>) -> Option<Swung> {
    let special = mind?.active?;
    Some(Swung {
        dash: special == BossSpecial::Charge,
        ranged: matches!(
            special,
            BossSpecial::Spit | BossSpecial::Roar | BossSpecial::Rift
        ),
        ..Swung::default()
    })
}

/// Returns true when the robot `foe` faces `beast`, within [`WATCHED`], as `f` places them.
fn watched(f: &Fight, beast: &Beast, foe: &Foe) -> bool {
    let here = f.anchor.to_render(beast.spot.planet(beast.motion.root.at));
    foe.look.dot((here - foe.render).normalize_or_zero()) > WATCHED
}

/// Returns the room the ground leaves `beast` of `species` around the robot at `robot` in its frame.
fn ground(f: &Fight, beast: &Beast, species: &Species, robot: Vec3) -> Room {
    let step = (RING_LOOK.0 * CIRCLE * species.history.speed).max(RING_LOOK.1);
    under(beast, species, &f.terrain, |floor| {
        room(floor, (beast.motion.root.at, robot), (step, BACK))
    })
}

/// Returns the seat of the animal of `species` in the sharing of the turns at `dial`: whether it
/// fights, and the attack it makes. A largest animal and one its ailment holds take no turn; the
/// largest animal and one another machine steers hold a token while they attack.
pub fn seat(f: &Fight, me: Sitting, species: &Species, (robot, dial): (Robot, &Dial)) -> Seat {
    let (entity, beast, going, (mind, held, brain)) = me;
    let (foe, _, key) = target(f, beast, robot);
    let steers = !f
        .remote
        .as_deref()
        .is_some_and(|r| r.contains(beast.lead.key()));
    let attack = going.map(|a| swung(a, dial)).or(special(mind));
    let engaged = steers && mind.is_none() && !held && fights(f, beast, &foe);
    let (gap, facing) = shape(beast, foe.local);
    Seat {
        entity,
        foe: key,
        dist: gap.length(),
        length: species.body.length,
        engaged,
        elsewhere: !held && attack.is_some() && (!steers || mind.is_some()),
        attack,
        at: foe.local,
        from: beast.motion.root.at,
        ahead: facing.dot(gap.normalize_or_zero()) > AHEAD,
        watched: engaged && watched(f, beast, &foe),
        room: match engaged {
            true => ground(f, beast, species, foe.local),
            false => Room::default(),
        },
        pace: brain.map_or(1.0, |b| b.rage.pace()),
        seed: beast.motion.beat.seed,
        stand: beast.mood.stand,
    }
}
