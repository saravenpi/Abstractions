//! How an attack runs and the blow it lands on the robot: where on its body, how hard, and which way
//! it pushes. A grab pulls the robot toward the jaws that seized it instead of pushing it away.

use bevy::prelude::*;

use super::fight::Rhythm;
use super::foe::{Foe, shape};
use super::force::{contact, joules, meets};
use super::kinds::Kind;
use super::ring::heard;
use super::timing::Attacking;
use super::touch::{Rod, blow_of, carries, gap_to, standing};
use super::tune::{CONTACT, SPREAD, STRIKE};
use crate::audio::Impact;
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::life::Species;

/// Returns the height in metres over the ground at which an attack of `kind` of a body of `height`
/// lands.
fn height(kind: Kind, height: f32) -> f32 {
    match kind {
        Kind::Bite | Kind::Lunge => 1.2 * height,
        Kind::Swipe => height,
        Kind::Charge => 0.7 * height,
        Kind::Sweep | Kind::Trample => 0.2,
    }
}

/// Returns the blow of `attack` by an animal of `species` on `foe` under `gravity`. A dash arrives at
/// the speed its run so far allows, the other attacks at the speed their part is thrown at in a
/// plain blow of [`STRIKE`] seconds, whatever the beat of the move. The energy and the momentum are
/// those the robot takes as a free body: see [`joules`].
pub fn landing(by: Entity, attack: &Attacking, species: &Species, foe: &Foe, gravity: f32) -> Blow {
    let (kind, body) = (attack.kind, &species.body);
    let speed = if kind.dashes() {
        let run = species.history.speed * (attack.t - attack.wind).max(0.0);
        contact(kind, (species.history.speed, run), (body.length, gravity))
    } else {
        kind.throw(body) / STRIKE
    };
    let lift = (height(kind, body.height) - 1.0).clamp(-SPREAD, SPREAD);
    let way = if attack.mv.pulls() { -1.0 } else { 1.0 };
    Blow {
        at: foe.render + foe.up * lift,
        joules: joules(kind, species.history.mass, speed),
        cut: kind.cuts(),
        dir: foe.away * way,
        momentum: meets(kind, species.history.mass) * speed,
        by: Some(by),
        kind: blow_of(kind),
        parryable: true,
    }
}

/// Returns true when a part that carries an attack of `kind`, as the body of `beast` is drawn now,
/// is within a hand of the hurtboxes `hurt` of the robot, or of the capsule of `foe` without them.
/// A broken part carries nothing.
fn touching(
    kind: Kind,
    (beast, species): (&Beast, &Species),
    foe: &Foe,
    hurt: Option<&[Rod]>,
) -> bool {
    let body = &species.body;
    let pose = beast.motion.pose(body);
    let strikes = |i: usize| carries(kind, body, i) && !beast.wits.broken.has(i);
    let whole = [standing(foe.local)];
    gap_to(body, &pose, hurt.unwrap_or(&whole), strikes) <= CONTACT
}

/// Moves the attack of the animal `entity` on `dt` seconds under `gravity`: the second blow of a move
/// of two starts once the first is done, each new phase is told, a dash drives the body forward at
/// its top speed through its velocity so that its legs run and the walk carries it, and a blow lands
/// once, when the part that carries it touches the robot: the hurtboxes `hurt` of the local robot
/// in the frame of the animal, or the capsule of another. A blow on another robot is heard here; one
/// on the local robot is heard once it is judged, from its [`crate::combat::Hit`], so a dodged blow
/// makes no sound.
pub fn advance(
    (entity, beast, attack): (Entity, &mut Beast, &mut Attacking),
    species: &Species,
    ((foe, hurt), local, dt, gravity): ((&Foe, Option<&[Rod]>), bool, f32, f32),
    (blows, sounds, rhythm): (
        &mut MessageWriter<Blow>,
        &mut MessageWriter<Impact>,
        &mut Rhythm,
    ),
) {
    attack.t += dt;
    attack.chain();
    rhythm.tell(attack.told(entity));
    if attack.striking() && attack.kind.dashes() {
        let (_, facing) = shape(beast, foe.local);
        let run = facing * species.history.speed;
        beast.motion.root.vel.at = Vec3::new(run.x, 0.0, run.y);
        beast.motion.root.vel.vel = Vec3::ZERO;
    }
    if !attack.struck && attack.lands() && touching(attack.kind, (beast, species), foe, hurt) {
        attack.struck = true;
        let blow = landing(entity, attack, species, foe, gravity);
        if local {
            blows.write(blow);
        } else {
            sounds.write(heard(attack.kind, species, &blow));
        }
    }
}
