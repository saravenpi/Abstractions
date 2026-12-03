//! How an attack runs and the blow it lands on the robot: where on its body, how hard, and which way
//! it pushes. A grab pulls the robot toward the jaws that seized it instead of pushing it away, and a
//! toss throws it up. A blow lands where the parts that carry it touch the robot now, or touched it
//! on their way since the last frame.

use bevy::prelude::*;

use super::fight::Rhythm;
use super::fight::moves::Move;
use super::fight::moves::fits::blocked;
use super::fight::moves::tune::TOSS_LIFT;
use super::foe::{Foe, shape};
use super::force::{contact, joules, meets};
use super::kinds::Kind;
use super::ring::heard;
use super::span::Drawn;
use super::timing::Attacking;
use super::touch::{Rod, apart, blow_of, rod, standing};
use super::trail::{Trail, swept};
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

/// Returns the speed in metres per second the part that strikes in `attack` by an animal of `species`
/// arrives at under `gravity`: a leap, a rush or a dive at the speed it covers its way, a dash at the
/// speed its run so far allows, the other attacks at the speed their part is thrown at in a plain
/// blow of [`STRIKE`] seconds, whatever the beat of the move.
fn speed(attack: &Attacking, species: &Species, gravity: f32) -> f32 {
    let (kind, body) = (attack.kind, &species.body);
    let travel = attack.mv.travel(body.length, gravity);
    if travel > 0.0 {
        travel / attack.active.max(1e-3)
    } else if kind.dashes() {
        let run = species.history.speed * (attack.t - attack.thrown()).max(0.0);
        contact(kind, (species.history.speed, run), (body.length, gravity))
    } else {
        kind.throw(body) / STRIKE
    }
}

/// Returns the blow of `attack` by an animal of `species` on `foe` under `gravity` (see [`speed`]).
/// The energy and the momentum are those the robot takes as a free body: see [`joules`].
pub fn landing(by: Entity, attack: &Attacking, species: &Species, foe: &Foe, gravity: f32) -> Blow {
    let (kind, body) = (attack.kind, &species.body);
    let speed = speed(attack, species, gravity);
    let lift = (height(kind, body.height) - 1.0).clamp(-SPREAD, SPREAD);
    let dir = match attack.mv {
        Move::Grab => -foe.away,
        Move::Toss => (foe.away + foe.up * TOSS_LIFT).normalize_or(foe.away),
        _ => foe.away,
    };
    Blow {
        at: foe.render + foe.up * lift,
        joules: joules(kind, species.history.mass, speed),
        cut: kind.cuts(),
        dir,
        momentum: meets(kind, species.history.mass) * speed,
        by: Some(by),
        kind: blow_of(kind),
        parryable: true,
    }
}

/// Returns true when a part that carries `attack`, as the body of `beast` of `species` is drawn now,
/// is within a hand of the hurtboxes `target` of the robot, or came within a hand of them on its way
/// since the last frame. Keeps where the parts are now for the next frame. A broken part carries
/// nothing.
fn touching(attack: &mut Attacking, (beast, species): (&Beast, &Species), target: &[Rod]) -> bool {
    let body = &species.body;
    let (pose, mv) = (beast.motion.pose(body), attack.mv);
    let strikes = |i: usize| mv.carries(body, i) && !beast.wits.broken.has(i);
    let parts = body.parts.iter().zip(&pose).enumerate();
    let (mut now, mut hit) = (Trail::default(), false);
    for (_, (part, placed)) in parts.filter(|&(i, _)| strikes(i)) {
        let drawn = rod(part, *placed);
        let near = target.iter().any(|hurt| apart(&drawn, hurt) <= CONTACT);
        let was = attack.trail.get(now.count());
        hit |= near || was.is_some_and(|was| swept(was, &drawn, target));
        now.push(drawn);
    }
    attack.trail = now;
    hit
}

/// Drives the body of `beast` of `species` forward through its velocity while the blow of a move
/// that travels is on its way, so that its legs run and the walk carries it: at the speed it covers
/// its way, or its top speed for a charge or a trample, toward `foe` under `gravity`. It stops at a
/// cliff, a bank or a solid thing ahead.
fn drive(beast: &mut Beast, (attack, species): (&Attacking, &Species), foe: &Foe, gravity: f32) {
    if !attack.striking() || !attack.mv.dashes() {
        return;
    }
    let (_, facing) = shape(beast, foe.local);
    let travel = attack.mv.travel(species.body.length, gravity);
    let pace = if travel > 0.0 {
        travel / attack.active.max(1e-3)
    } else {
        species.history.speed
    };
    let ahead = Drawn::of(beast, species).fore();
    let run = if blocked(beast, facing, ahead) {
        Vec2::ZERO
    } else {
        facing * pace
    };
    beast.motion.root.vel.at = Vec3::new(run.x, 0.0, run.y);
    beast.motion.root.vel.vel = Vec3::ZERO;
}

/// Moves the attack of the animal `entity` on `dt` seconds under `gravity`: the second blow of a move
/// of two starts once the first is done, each new phase is told, a move that travels drives the body
/// (see [`drive`]), and a blow lands once, when the part that carries it touches the robot: the
/// hurtboxes `hurt` of the local robot in the frame of the animal, or the capsule of another. A blow
/// on another robot is heard here; one on the local robot is heard once it is judged, from its
/// [`crate::combat::Hit`], so a dodged blow makes no sound.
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
    drive(beast, (attack, species), foe, gravity);
    if attack.t < attack.wind || attack.struck {
        attack.trail = Trail::default();
        return;
    }
    let whole = [standing(foe.local)];
    let target = hurt.unwrap_or(&whole);
    let touched = touching(attack, (beast, species), target);
    if attack.lands() && touched {
        attack.struck = true;
        let blow = landing(entity, attack, species, foe, gravity);
        if local {
            blows.write(blow);
        } else {
            sounds.write(heard(attack.kind, species, &blow));
        }
    }
}
