//! Turns to attack. The animals that fight one robot share its tokens ([`super::tokens`]): those that
//! hold one close in to their strike and attack, curving in from the flank when the robot watches
//! them, the others wait on a ring around the robot, circling on ground they can stand on and
//! feinting, and an animal that attacked gives its turn up and backs off, each time for its own
//! while, before it asks again. A feint keeps the turn: the real attack follows it. A turn held for
//! [`PATIENCE`] seconds without an attack is given up, so a blocked animal never holds the others
//! back.
//!
//! In a session each machine shares the turns of the animals it steers. An animal another machine
//! steers holds a token on its robot here while it attacks, so two machines that steer one pack
//! rarely send too many attackers at one robot. The one it goes for is the robot nearest it here,
//! and two machines can still each grant a turn in the moment before they hear of the other's attack.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::brain::ground::Room;
use super::tokens::grant;
use super::tune::{
    BACK, BACK_OFF, BACK_SPREAD, CIRCLE, Dial, FEINT, FEINT_HOLD, FLANK, PATIENCE, RING, ROLL, SWAP,
};
use crate::fauna::mind::stand::Stand;

/// The attack an animal makes, as the turns see it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Swung {
    /// True for an attack that runs at the robot: the feet are not planted.
    pub dash: bool,
    /// True once it is late enough in its wind-up to be committed.
    pub late: bool,
    /// True for an attack thrown from afar: it holds a ranged token.
    pub ranged: bool,
    /// True for a feint: the turn is kept for the attack that follows.
    pub feint: bool,
    /// Radians it may still turn toward the robot once committed.
    pub bend: f32,
}

/// One animal in the sharing of the turns, as the attacks see it this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    /// The animal.
    pub entity: Entity,
    /// The robot it fights: the puppet of another player, or nothing for the local robot.
    pub foe: Option<Entity>,
    /// Metres to that robot along the ground.
    pub dist: f32,
    /// Metres of its body.
    pub length: f32,
    /// True when this machine steers it, it fights and it is aware of the robot.
    pub engaged: bool,
    /// True when it attacks outside the turns: steered by another machine, or the largest animal in
    /// its combo. It holds a token on its robot here too.
    pub elsewhere: bool,
    /// The attack it makes, if any.
    pub attack: Option<Swung>,
    /// Where the robot stands in its frame.
    pub at: Vec3,
    /// Where it stands in its frame.
    pub from: Vec3,
    /// True when it faces the robot.
    pub ahead: bool,
    /// True when the robot faces it: it then curves in to strike from the flank.
    pub watched: bool,
    /// The ways around the robot it may keep to.
    pub room: Room,
    /// Share of the wait after its attack it backs off for: less while enraged, more while tired.
    pub pace: f32,
    /// A number from 0 to 1 of its own, which way round it circles and when it feints.
    pub seed: f32,
    /// Its stand, from last frame on, and for this frame once shared.
    pub stand: Stand,
}

/// Returns true when `wait` seconds into its wait an animal with `seed` steps in to feint.
fn feinting(wait: f32, seed: f32) -> bool {
    let phase = (wait + seed * FEINT.0) % FEINT.0;
    wait > FEINT.0 && phase < FEINT.1
}

/// Returns the share of its top speed an animal with `seed` circles at, `wait` seconds into its wait,
/// its sign the way round: it turns about every [`SWAP`] seconds.
fn circling(wait: f32, seed: f32) -> f32 {
    let laps = ((wait + seed * SWAP) / SWAP) as i32 + i32::from(seed > 0.5);
    if laps % 2 == 0 { CIRCLE } else { -CIRCLE }
}

/// Returns the share of [`BACK_OFF`] an animal with `seed` backs off for after a turn it held `wait`
/// seconds: from [`BACK_SPREAD`], a new one each turn.
fn spread(wait: f32, seed: f32) -> f32 {
    BACK_SPREAD.0 + BACK_SPREAD.1 * (wait * ROLL + seed).fract()
}

/// Moves the stand of `seat` on `dt` seconds: an animal that attacks holds its turn, and one that held
/// a turn and attacked, or held it too long, gives it up and backs off. A feint is no attack: the turn
/// stays for the blow that follows. One that does not fight stands at rest.
fn settle(seat: &mut Seat, dt: f32) {
    let stand = &mut seat.stand;
    if !seat.engaged {
        *stand = Stand::default();
        return;
    }
    stand.rest = (stand.rest - dt).max(0.0);
    stand.wait += dt;
    if let Some(swung) = seat.attack {
        stand.turn = true;
        stand.swung |= !swung.feint;
    } else if stand.turn && (stand.swung || stand.wait > PATIENCE) {
        *stand = Stand {
            rest: BACK_OFF * seat.pace * spread(stand.wait, seat.seed),
            ..Stand::default()
        };
    }
}

/// Returns `first`, where the robot stood when an attack from `from` committed, turned about `from`
/// toward `now`, where it stands now, by at most `most` radians.
fn bend(from: Vec3, first: Vec3, now: Vec3, most: f32) -> Vec3 {
    let (was, is) = ((first - from).xz(), (now - from).xz());
    if most <= 0.0 || was.length_squared() < 1e-6 || is.length_squared() < 1e-6 {
        return first;
    }
    let by = was.angle_to(is).clamp(-most, most);
    from + Quat::from_rotation_y(-by) * (first - from)
}

/// Returns the share of its top speed the animal of `seat`, which holds a turn, circles at as it
/// closes in: [`FLANK`] its own way round, on ground it can stand on, while the robot watches it and
/// it does not attack yet, else none.
fn closing(seat: &Seat) -> f32 {
    let curve = seat.engaged && seat.watched && seat.attack.is_none();
    let way = if seat.seed > 0.5 { FLANK } else { -FLANK };
    seat.room.side(way) * f32::from(u8::from(curve))
}

/// Sets where the animal of `seat` keeps itself: at its strike with a turn, curving in at [`FLANK`]
/// when the robot watches it, on its ring circling the
/// way its ground allows and now and then feinting without, further out while it backs off when it
/// may; planted while it winds up or strikes in place, and committed to where the robot stood once
/// late in its wind-up, a bite still bending a little toward the robot.
fn shape(seat: &mut Seat) {
    let stand = &mut seat.stand;
    stand.still = seat.attack.is_some_and(|s| !s.dash);
    let late = seat.attack.filter(|s| s.late);
    stand.first = late.and(stand.first.or(Some(seat.at)));
    stand.aim = late
        .zip(stand.first)
        .map(|(s, first)| bend(seat.from, first, seat.at, s.bend));
    if stand.turn || !seat.engaged {
        let side = closing(seat);
        (seat.stand.hold, seat.stand.side) = (0.0, side);
        return;
    }
    let back = if stand.rest > 0.0 && seat.room.out {
        BACK
    } else {
        0.0
    };
    let ring = RING.0 + RING.1 * seat.length + back;
    stand.hold = if feinting(stand.wait, seat.seed) {
        FEINT_HOLD
    } else {
        ring
    };
    stand.side = seat.room.side(circling(stand.wait, seat.seed));
}

/// Shares the turns among `seats` at the level `dial` for a frame of `dt` seconds and sets the stand
/// of each.
pub fn share(seats: &mut [Seat], dial: &Dial, dt: f32) {
    for seat in seats.iter_mut() {
        settle(seat, dt);
    }
    grant(seats, dial);
    for seat in seats.iter_mut() {
        shape(seat);
    }
}
