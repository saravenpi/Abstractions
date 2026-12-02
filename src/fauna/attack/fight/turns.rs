//! Turns to attack. The animals that fight one robot share [`ATTACKERS`] turns: the one that holds a
//! turn closes to its strike and attacks, the others wait on a ring around the robot, circling and
//! feinting, and an animal that attacked gives its turn up and backs off before it asks again. The
//! one that waited longest, the nearer on a tie, takes the next turn. A turn held for [`PATIENCE`]
//! seconds without an attack is given up, so a blocked animal never holds the others back.
//!
//! In a session each machine shares the turns of the animals it steers. An animal another machine
//! steers holds a turn on its robot here while it attacks, so two machines that steer one pack
//! rarely send two attackers at one robot. The one it goes for is the robot nearest it here, and
//! two machines can still each grant a turn in the moment before they hear of the other's attack.

use bevy::prelude::*;

use super::tune::{
    ATTACKERS, BACK, BACK_OFF, CIRCLE, FEINT, FEINT_HOLD, NEARER, PATIENCE, RING, SWAP, TRACK,
};
use crate::fauna::mind::stand::Stand;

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
    /// True when another machine steers it and it attacks: it holds a turn on its robot here too.
    pub elsewhere: bool,
    /// The attack it makes, if any: true for one that runs at the robot, and true once it is late
    /// enough in its wind-up to be committed.
    pub attack: Option<(bool, bool)>,
    /// Where the robot stands in its frame.
    pub at: Vec3,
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

/// Moves the stand of `seat` on `dt` seconds: an animal that attacks holds its turn, and one that held
/// a turn and attacked, or held it too long, gives it up and backs off. One that does not fight
/// stands at rest.
fn settle(seat: &mut Seat, dt: f32) {
    let stand = &mut seat.stand;
    if !seat.engaged {
        *stand = Stand::default();
        return;
    }
    stand.rest = (stand.rest - dt).max(0.0);
    stand.wait += dt;
    if seat.attack.is_some() {
        (stand.turn, stand.swung) = (true, true);
    } else if stand.turn && (stand.swung || stand.wait > PATIENCE) {
        *stand = Stand {
            rest: BACK_OFF,
            ..Stand::default()
        };
    }
}

/// Returns true when `seat` may take a turn: it fights, holds none and is done backing off.
fn ready(seat: &Seat) -> bool {
    seat.engaged && !seat.stand.turn && seat.stand.rest <= 0.0
}

/// Gives the free turns on each robot to the animals that waited longest for them, the nearer first.
/// An animal that attacks for another machine holds one of them.
fn grant(seats: &mut [Seat]) {
    let rank = |s: &Seat| s.stand.wait - NEARER * s.dist;
    for i in 0..seats.len() {
        let foe = seats[i].foe;
        let held = seats
            .iter()
            .filter(|s| s.foe == foe && ((s.engaged && s.stand.turn) || s.elsewhere));
        if !ready(&seats[i]) || held.count() >= ATTACKERS {
            continue;
        }
        let rivals = seats.iter().filter(|s| ready(s) && s.foe == foe);
        let best = rivals.max_by(|a, b| rank(a).total_cmp(&rank(b)));
        if best.is_some_and(|b| b.entity == seats[i].entity) {
            let stand = &mut seats[i].stand;
            (stand.turn, stand.swung, stand.wait) = (true, false, 0.0);
        }
    }
}

/// Sets where the animal of `seat` keeps itself: at its strike with a turn, on its ring circling and
/// now and then feinting without, further out while it backs off; planted while it winds up or
/// strikes in place, and committed to where the robot stood once late in its wind-up.
fn shape(seat: &mut Seat) {
    let stand = &mut seat.stand;
    stand.still = seat.attack.is_some_and(|(dash, _)| !dash);
    stand.aim = match seat.attack {
        Some((_, true)) => stand.aim.or(Some(seat.at)),
        _ => None,
    };
    if stand.turn || !seat.engaged {
        (stand.hold, stand.side) = (0.0, 0.0);
        return;
    }
    let ring = RING.0 + RING.1 * seat.length + if stand.rest > 0.0 { BACK } else { 0.0 };
    stand.hold = if feinting(stand.wait, seat.seed) {
        FEINT_HOLD
    } else {
        ring
    };
    stand.side = circling(stand.wait, seat.seed);
}

/// Shares the turns among `seats` for a frame of `dt` seconds and sets the stand of each.
pub fn share(seats: &mut [Seat], dt: f32) {
    for seat in seats.iter_mut() {
        settle(seat, dt);
    }
    grant(seats);
    for seat in seats.iter_mut() {
        shape(seat);
    }
}

/// Returns true once `t` seconds into a wind-up of `wind` seconds an attack is committed: past
/// [`TRACK`] of it, or past the wind-up.
pub fn committed(t: f32, wind: f32) -> bool {
    t >= TRACK * wind
}
