//! What each load does to each tissue of the body it strikes: the share of the energy of the round
//! that goes into the body ([`bite`]), and the share of the ailment that takes ([`take`]).
//!
//! The rules follow the matter. A hard point goes through shell, bone and crystal but tears little
//! hide or gel; a burst shatters brittle crystal and shell; venom and sedatives work only in
//! living soft tissue, never in shell, crystal or resin, and the robot has none; fire takes best in
//! resin and fibre and the oils of glands; a shock runs through wet gel and glands and stops at
//! resin, which insulates.

use super::Load;
use super::tune::{BOSS_RESIST, FIRE_SECONDS, POISON_SECONDS, SHOCK_SECONDS, SLEEP_SECONDS};
use crate::combat::Ailing;
use crate::life::TissueKind;

/// Share of the energy of a round each tissue takes, by load in [`super::LOADS`] order, then by
/// tissue in [`TissueKind`] order: bone, hide, shell, gel, crystal, fibre, resin, gland.
pub const BITE: [[f32; 8]; 7] = [
    [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    [1.2, 0.7, 1.5, 0.5, 1.3, 0.8, 1.0, 0.6],
    [0.6, 0.5, 0.8, 0.4, 1.0, 0.5, 0.6, 0.5],
    [0.3, 0.5, 0.1, 0.5, 0.1, 0.5, 0.2, 0.6],
    [0.4, 0.6, 0.3, 0.4, 0.2, 0.7, 0.8, 0.6],
    [0.2, 0.3, 0.05, 0.3, 0.05, 0.3, 0.1, 0.3],
    [0.4, 0.5, 0.4, 0.6, 0.3, 0.4, 0.3, 0.5],
];

/// Share of the ailment of a load each tissue takes, in the order of [`BITE`]. Plain, piercing and
/// explosive rounds leave none.
pub const TAKE: [[f32; 8]; 7] = [
    [0.0; 8],
    [0.0; 8],
    [0.0; 8],
    [0.5, 1.0, 0.0, 1.2, 0.0, 1.0, 0.0, 1.5],
    [0.3, 1.0, 0.4, 0.2, 0.0, 1.3, 2.0, 1.2],
    [0.5, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.3],
    [0.5, 1.0, 0.6, 1.5, 0.2, 0.7, 0.0, 1.2],
];

/// Returns the share of the energy of a round of `load` a tissue of `kind` takes.
pub fn bite(load: Load, kind: TissueKind) -> f32 {
    BITE[load as usize][kind as usize]
}

/// Returns the share of the ailment of `load` a tissue of `kind` takes.
pub fn take(load: Load, kind: TissueKind) -> f32 {
    TAKE[load as usize][kind as usize]
}

/// Returns the ailment a round of `load` leaves in a tissue of `kind` of an animal, halved by
/// [`BOSS_RESIST`] for the largest animal of a planet. An animal with venom of its own shrugs off
/// poison.
pub fn ailment(load: Load, kind: TissueKind, (boss, venomous): (bool, bool)) -> Ailing {
    let resist = if boss { BOSS_RESIST } else { 1.0 };
    let left = |seconds: f32| seconds * take(load, kind) * resist;
    match load {
        Load::Poison if !venomous => Ailing {
            poison: left(POISON_SECONDS),
            ..Ailing::default()
        },
        Load::Fire => Ailing {
            burn: left(FIRE_SECONDS),
            ..Ailing::default()
        },
        Load::Sleep => Ailing {
            sleep: left(SLEEP_SECONDS),
            ..Ailing::default()
        },
        Load::Shock => Ailing {
            stun: left(SHOCK_SECONDS),
            ..Ailing::default()
        },
        _ => Ailing::default(),
    }
}
