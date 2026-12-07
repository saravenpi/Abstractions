//! The tokens of a fight, as in Doom (2016): each robot has so many melee tokens and so many ranged
//! ones, by the level of the "Combat" setting (see [`super::tune::DIALS`]). An animal asks for a melee
//! token before it closes in to attack and gives it back after. The one that waited longest, the
//! nearer on a tie, takes a free token, and a second animal takes one only once those that hold a
//! token on the robot all swing, so two never close in on the same beat. A waiting animal that
//! faces the robot and stands much nearer than one that holds a token and is still closing takes the
//! token from it. An attack from afar, a spit or a roar of the largest animal, holds a ranged token
//! while one is free, so the animals in melee go on beside it.

use bevy::prelude::*;

use super::brain::tune::STEAL;
use super::tune::{Dial, NEARER};
use super::turns::Seat;
use crate::fauna::mind::stand::Stand;

/// Returns true when `seat` may take a turn: it fights, holds none and is done backing off.
fn ready(seat: &Seat) -> bool {
    seat.engaged && !seat.stand.turn && seat.stand.rest <= 0.0
}

/// Returns true when `seat` holds a token on its robot.
fn holds(seat: &Seat) -> bool {
    (seat.engaged && seat.stand.turn) || seat.elsewhere
}

/// Returns how many melee tokens on the robot `foe` are held among `seats` at `dial`: one for every
/// holder that does not attack from afar, and one for each that does past the ranged tokens.
fn melee(seats: &[Seat], foe: Option<Entity>, dial: &Dial) -> usize {
    let held = seats.iter().filter(|s| s.foe == foe && holds(s));
    let far = held
        .clone()
        .filter(|s| s.attack.is_some_and(|a| a.ranged))
        .count();
    held.count() - far.min(dial.ranged)
}

/// Returns true when no token on the robot `foe` may go out among `seats` at `dial`: every melee
/// token is held, or one that holds a token does not attack yet, so a second never closes in on
/// the beat of the first.
fn shut(seats: &[Seat], foe: Option<Entity>, dial: &Dial) -> bool {
    let waiting = seats
        .iter()
        .any(|s| s.foe == foe && holds(s) && s.attack.is_none());
    waiting || melee(seats, foe, dial) >= dial.melee
}

/// Gives a turn to `seat`.
fn take(seat: &mut Seat) {
    let stand = &mut seat.stand;
    (stand.turn, stand.swung, stand.wait) = (true, false, 0.0);
}

/// Returns the seat `seats[i]` may take a token from: one on the same robot that holds a turn and is
/// still closing, [`STEAL`] metres further off than it, when it faces the robot.
fn victim(seats: &[Seat], i: usize) -> Option<usize> {
    let me = &seats[i];
    let closing = |s: &Seat| s.engaged && s.stand.turn && !s.stand.swung && s.attack.is_none();
    let far = |s: &Seat| s.foe == me.foe && s.dist > me.dist + STEAL;
    seats.iter().position(|s| me.ahead && closing(s) && far(s))
}

/// Gives the free tokens on each robot at `dial` to the animals that waited longest for them, the
/// nearer first, once the holders swing, and lets a near animal take one from a far one still
/// closing.
pub fn grant(seats: &mut [Seat], dial: &Dial) {
    let rank = |s: &Seat| s.stand.wait - NEARER * s.dist;
    for i in 0..seats.len() {
        if !ready(&seats[i]) {
            continue;
        }
        let foe = seats[i].foe;
        if shut(seats, foe, dial) {
            if let Some(j) = victim(seats, i) {
                seats[j].stand = Stand::default();
                take(&mut seats[i]);
            }
            continue;
        }
        let rivals = seats.iter().filter(|s| ready(s) && s.foe == foe);
        let best = rivals.max_by(|a, b| rank(a).total_cmp(&rank(b)));
        if best.is_some_and(|b| b.entity == seats[i].entity) {
            take(&mut seats[i]);
        }
    }
}
