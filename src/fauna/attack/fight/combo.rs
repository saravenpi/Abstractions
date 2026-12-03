//! The combos of the largest animal of a planet: strings of one to three of its attacks, picked by
//! where the robot is and how wounded it is, never the same twice running when another fits. The last
//! step of a combo keeps its whole rest, the opening a player punishes; every step before it cuts its
//! rest short, so the next one follows hard on it. Each step waits its own beat before it starts: the
//! rhythm changes, so a player who rolls on the beat is caught by a late blow. A dodged charge is
//! followed by a stomp or another charge, a sweep covers the side a player rolls to, and stomps throw
//! rings of dust that a player who stands still cannot avoid.

use self::BossSpecial::{Charge, Spit, Stomp};
use self::Step::{Move as M, Special as S};
use super::super::boss_mind::BossSpecial;
use super::moves::Move;
use super::tune::BOSS_MOVES;

/// One step of a combo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// One of the attacks only the largest animal makes.
    Special(BossSpecial),
    /// An attack any body like its own makes.
    Move(Move),
}

/// Where the robot is from the animal when a combo starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// Within the ring of a stomp, in front of it.
    Near,
    /// Within the ring of a stomp, behind its shoulders.
    Behind,
    /// Within the run of a charge.
    Mid,
    /// Within the range of its spit.
    Far,
}

/// A combo: where it starts from, the least phase it is made in, and its steps, each with the
/// seconds it waits after the one before.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Combo {
    /// Where the robot is when it starts.
    pub band: Band,
    /// The least phase of the fight it is made in: 2 once the animal is wounded.
    pub phase: u8,
    /// Its steps in order, and the seconds before each after the first.
    pub steps: [Option<(Step, f32)>; 3],
}

/// Returns a combo of `band` and `phase` of up to three steps.
const fn combo(band: Band, phase: u8, steps: [Option<(Step, f32)>; 3]) -> Combo {
    Combo { band, phase, steps }
}

/// Every combo. The phase 2 combos are faster, longer, and bring the grab: a new attack that hauls a
/// player who stands close into the stomp that follows.
pub const COMBOS: [Combo; 14] = [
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
];

impl Step {
    /// Returns true for the steps after which the animal rests long: its stomp and its charge.
    pub fn big(self) -> bool {
        matches!(self, Step::Special(Stomp | Charge))
    }

    /// Returns the number the move or the special of the step has in a swing.
    pub fn code(self) -> u16 {
        match self {
            Step::Special(special) => BOSS_MOVES + u16::from(special.code()),
            Step::Move(mv) => u16::from(mv.code()),
        }
    }
}

/// Returns where a robot `dist` metres off along the ground is from an animal `length` metres long,
/// `behind` its shoulders or not, as `pick` sorts the specials by their reach.
pub fn band(
    (dist, length, behind): (f32, f32, bool),
    pick: impl Fn(f32, f32) -> Option<BossSpecial>,
) -> Option<Band> {
    Some(match pick(dist, length)? {
        Stomp if behind => Band::Behind,
        Stomp | BossSpecial::Quake | BossSpecial::Roar => Band::Near,
        Charge | BossSpecial::Pounce => Band::Mid,
        Spit => Band::Far,
    })
}

/// Returns the number of the combo the animal starts in `band` at `phase`, among those whose every
/// step its body `can` make: not the `last` one when another fits, and the one `roll`, from 0 to 1,
/// falls on among them.
pub fn choose(
    (band, phase): (Band, u8),
    last: Option<u8>,
    roll: f32,
    can: impl Fn(Step) -> bool,
) -> Option<u8> {
    let made = |c: &Combo| c.steps.iter().flatten().all(|(step, _)| can(*step));
    let fits = |i: usize| COMBOS[i].band == band && COMBOS[i].phase <= phase && made(&COMBOS[i]);
    let any = (0..COMBOS.len()).filter(|&i| fits(i));
    let fresh = |i: &usize| Some(*i as u8) != last;
    let count = any.clone().filter(fresh).count();
    let pool = |i: &usize| count == 0 || fresh(i);
    let size = any.clone().filter(pool).count();
    let nth = ((roll.clamp(0.0, 1.0) * size as f32) as usize).min(size.saturating_sub(1));
    any.filter(pool).nth(nth).map(|i| i as u8)
}
