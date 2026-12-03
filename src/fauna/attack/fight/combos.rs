//! Every combo of the largest animal of a planet, by where the robot is when it starts and the phase
//! of the fight it is made in (see `super::combo`).

use super::super::boss_mind::BossSpecial::{Charge, Pounce, Quake, Roar, Spit, Stomp};
use super::combo::Step::{Move as M, Special as S};
use super::combo::{Band, Combo, Step};
use super::moves::Move;

/// Returns a combo of `band` and `phase` of up to three steps.
const fn combo(band: Band, phase: u8, steps: [Option<(Step, f32)>; 3]) -> Combo {
    Combo { band, phase, steps }
}

/// Every combo. The phase 2 combos are faster, longer, and bring the grab: a new attack that hauls a
/// player who stands close into the stomp that follows.
pub const COMBOS: [Combo; 21] = [
    combo(
        Band::Near,
        1,
        [Some((M(Move::Bite), 0.0)), Some((S(Stomp), 0.25)), None],
    ),
    combo(
        Band::Near,
        1,
        [
            Some((M(Move::Swipe), 0.0)),
            Some((M(Move::Bite), 0.6)),
            None,
        ],
    ),
    combo(
        Band::Near,
        1,
        [
            Some((M(Move::Bite), 0.0)),
            Some((M(Move::Sweep), 0.15)),
            None,
        ],
    ),
    combo(Band::Near, 1, [Some((S(Stomp), 0.0)), None, None]),
    combo(
        Band::Behind,
        1,
        [Some((M(Move::Sweep), 0.0)), Some((S(Stomp), 0.2)), None],
    ),
    combo(
        Band::Mid,
        1,
        [Some((S(Charge), 0.0)), Some((S(Stomp), 0.2)), None],
    ),
    combo(
        Band::Far,
        1,
        [Some((S(Spit), 0.0)), Some((S(Charge), 0.3)), None],
    ),
    combo(Band::Far, 1, [Some((S(Spit), 0.0)), None, None]),
    combo(
        Band::Near,
        2,
        [Some((M(Move::Grab), 0.0)), Some((S(Stomp), 0.1)), None],
    ),
    combo(
        Band::Near,
        2,
        [
            Some((M(Move::Rake), 0.0)),
            Some((M(Move::Bite), 0.5)),
            Some((S(Stomp), 0.1)),
        ],
    ),
    combo(
        Band::Near,
        2,
        [Some((S(Stomp), 0.0)), Some((S(Stomp), 0.45)), None],
    ),
    combo(
        Band::Behind,
        2,
        [
            Some((M(Move::Sweep), 0.0)),
            Some((M(Move::Sweep), 0.35)),
            Some((S(Stomp), 0.1)),
        ],
    ),
    combo(
        Band::Mid,
        2,
        [
            Some((S(Charge), 0.0)),
            Some((S(Charge), 0.2)),
            Some((S(Stomp), 0.1)),
        ],
    ),
    combo(
        Band::Far,
        2,
        [
            Some((S(Spit), 0.0)),
            Some((S(Spit), 0.5)),
            Some((S(Charge), 0.2)),
        ],
    ),
    combo(
        Band::Near,
        1,
        [Some((S(Roar), 0.0)), Some((M(Move::Bite), 0.2)), None],
    ),
    combo(
        Band::Near,
        1,
        [Some((M(Move::Rear), 0.0)), Some((M(Move::Bite), 0.3)), None],
    ),
    combo(
        Band::Mid,
        1,
        [Some((S(Pounce), 0.0)), Some((S(Quake), 0.3)), None],
    ),
    combo(
        Band::Behind,
        1,
        [Some((M(Move::Spin), 0.0)), Some((S(Charge), 0.4)), None],
    ),
    combo(
        Band::Near,
        2,
        [
            Some((S(Roar), 0.0)),
            Some((M(Move::Slam), 0.2)),
            Some((S(Quake), 0.3)),
        ],
    ),
    combo(
        Band::Behind,
        2,
        [
            Some((M(Move::Spin), 0.0)),
            Some((M(Move::Spin), 0.3)),
            Some((S(Stomp), 0.1)),
        ],
    ),
    combo(
        Band::Mid,
        2,
        [
            Some((S(Roar), 0.0)),
            Some((S(Pounce), 0.2)),
            Some((S(Quake), 0.2)),
        ],
    ),
];
