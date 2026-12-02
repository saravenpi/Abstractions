//! The phases of the attacks of animals, told as [`Swing`] when they change: the wind-up the player
//! reads, the blow that can land, and the recovery the player can punish. Animation, effects and
//! the camera read one clock.

use bevy::prelude::*;

use super::kinds::Kind;
use super::timing::Attacking;
use crate::combat::{Phase, Swing};

/// Returns the phase of `attack`: the wind-up, then the blow while it can land, then the recovery.
pub fn phase_of(attack: &Attacking) -> Phase {
    if attack.t < attack.wind {
        Phase::Windup
    } else if attack.lands() && !attack.struck {
        Phase::Active
    } else {
        Phase::Recover
    }
}

/// Returns true for an attack that throws the whole body: a charge or a trample.
pub fn heavy(kind: Kind) -> bool {
    matches!(kind, Kind::Charge | Kind::Trample)
}

/// Tells a [`Swing`] for every attack whose phase changed since the last frame. The phases last
/// told are kept by animal, and an animal that no longer attacks is forgotten.
pub fn tell(
    attacks: Query<(Entity, &Attacking)>,
    mut told: Local<Vec<(Entity, Phase)>>,
    mut swings: MessageWriter<Swing>,
) {
    told.retain(|(entity, _)| attacks.contains(*entity));
    for (by, attack) in &attacks {
        let phase = phase_of(attack);
        let last = told.iter_mut().find(|(entity, _)| *entity == by);
        match last {
            Some((_, kept)) if *kept == phase => continue,
            Some((_, kept)) => *kept = phase,
            None => told.push((by, phase)),
        }
        swings.write(Swing {
            by,
            move_id: attack.kind as u16,
            phase,
            heavy: heavy(attack.kind),
        });
    }
}
