//! Judging a blow on the robot, on the machine of its player: a dodge in its first moments lets it
//! pass, a guard raised just in time parries it, a guard up blocks part of it, and anything else
//! lands. The harm and the shove read the same verdict.

use bevy::prelude::*;

use super::super::strike::tune::PARRY_FLOOR;
use super::super::strike::{Held, Strike};
use super::dodge::Dodging;
use super::stagger::absorb;
use crate::combat::tune::GUARD_FRONT;
use crate::craft::build::mass;

/// What the robot does against a blow as it arrives.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Defence {
    /// True inside the invulnerability of a dodge.
    pub dodging: bool,
    /// True while a guard is up.
    pub guarding: bool,
    /// True while the guard was raised inside the parry window.
    pub parrying: bool,
    /// The share of a blow the guard takes, from the mass of the tool.
    pub takes: f32,
}

/// What came of a blow on the robot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    /// It passed through a dodge.
    Dodged,
    /// A guard raised in time turned it aside: no harm and no push.
    Parried,
    /// A guard took this share of it.
    Blocked(f32),
    /// It landed in full.
    Taken,
}

impl Defence {
    /// Returns the defence of a body striking with `strike` and `held`, dodging by `dodge`, its
    /// parry window scaled by `parry` from the difficulty and never under [`PARRY_FLOOR`].
    pub fn of(
        strike: Option<&Strike>,
        held: Option<&Held>,
        dodge: Option<&Dodging>,
        parry: f32,
    ) -> Self {
        let window = held.map_or(0.0, |h| (h.parry() * parry).max(PARRY_FLOOR));
        Self {
            dodging: dodge.is_some_and(Dodging::untouchable),
            guarding: strike.is_some_and(|s| s.guarding().is_some()),
            parrying: strike.is_some_and(|s| s.parries(window)) && held.is_some(),
            takes: held.map_or(0.0, |h| absorb(mass(&h.build.pieces()))),
        }
    }

    /// Returns the defence against a blow that a guard may parry when `parryable`, and otherwise
    /// only block: a guard raised in time meets an unparryable blow as any other guard does.
    pub fn against(self, parryable: bool) -> Self {
        Self {
            parrying: self.parrying && parryable,
            ..self
        }
    }

    /// Returns what comes of a blow travelling along `local`, a unit direction in the frame of the
    /// body: a guard meets only a blow that comes from ahead of it.
    pub fn verdict(&self, local: Vec3) -> Verdict {
        let ahead = local.z > GUARD_FRONT;
        match (self.dodging, self.guarding && ahead, self.parrying) {
            (true, _, _) => Verdict::Dodged,
            (false, true, true) => Verdict::Parried,
            (false, true, false) => Verdict::Blocked(self.takes),
            (false, false, _) => Verdict::Taken,
        }
    }
}

impl Verdict {
    /// Returns true when the blow neither harms nor pushes the robot.
    pub fn spares(self) -> bool {
        matches!(self, Verdict::Dodged | Verdict::Parried)
    }
}
