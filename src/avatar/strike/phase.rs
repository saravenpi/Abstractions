//! The phases of the swings of every robot, told as [`Swing`] when they change, for animation,
//! effects and the minds of animals: the wind-up, the swing through, and the recovery.

use bevy::prelude::*;

use super::act::{Act, Strike};
use super::held::{Held, Style};
use crate::combat::{Phase, Swing};

/// Returns the phase of `act`, or nothing for hands that are not striking.
pub fn phase_of(act: Act) -> Option<Phase> {
    match act {
        Act::Windup(_) => Some(Phase::Windup),
        Act::Swing(_) => Some(Phase::Active),
        Act::Recover(_) | Act::Stun(..) => Some(Phase::Recover),
        Act::Ready | Act::Guard(_) | Act::Draw(_) | Act::Stow(_) => None,
    }
}

/// Returns the number of the move of a swing of `style` from the side of `strike`: four sides for
/// each way a tool is swung.
pub fn move_of(style: Style, strike: &Strike) -> u16 {
    style as u16 * 4 + strike.dir as u16
}

/// Tells a [`Swing`] for every body whose swing entered a new phase since the last frame.
pub fn tell(
    bodies: Query<(Entity, &Strike, &Held)>,
    mut told: Local<Vec<(Entity, Option<Phase>)>>,
    mut swings: MessageWriter<Swing>,
) {
    told.retain(|(entity, _)| bodies.contains(*entity));
    for (by, strike, held) in &bodies {
        let phase = phase_of(strike.act);
        let last = told.iter_mut().find(|(entity, _)| *entity == by);
        match last {
            Some((_, kept)) if *kept == phase => continue,
            Some((_, kept)) => *kept = phase,
            None => told.push((by, phase)),
        }
        let Some(phase) = phase else { continue };
        swings.write(Swing {
            by,
            move_id: move_of(held.style, strike),
            phase,
            heavy: held.style == Style::Chop,
        });
    }
}
