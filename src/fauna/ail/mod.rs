//! Ailments of animals: the poison, fire, sleep and shock a special round leaves in the part it
//! struck ([`take`]), and what they do while they last ([`tick`]): poison and fire drain health,
//! sleep slows and calms, shock stops. Every machine keeps the ailments of the animals it draws,
//! from its own rounds and from the doses the others tell; only the machine that steers an animal
//! kills it, breaks off its attack and calms it, as it steers its walk.

mod take;
mod tick;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_size;
#[cfg(test)]
mod tests_steer;

use bevy::prelude::*;

use crate::avatar::strike::Hit;
use crate::combat::Ailing;
use crate::craft::gun::Load;
use crate::screens::playing;

/// A dose of a round of another player, told by the server: the animal it struck, the index of the
/// part and the kind of round.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dosed {
    /// The animal struck.
    pub victim: Entity,
    /// Index of the part struck in the body of its species.
    pub part: u8,
    /// The kind of round.
    pub load: Load,
}

/// Registers the ailments: the doses of the frame after the harm of the blows, then the ailments
/// that run, only while an animal has one.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Dosed>().add_message::<Hit>().add_systems(
        Update,
        (
            take::take
                .run_if(on_message::<Hit>.or_else(on_message::<Dosed>))
                .after(super::attack::harm),
            tick::tick.run_if(any_with_component::<Ailing>),
        )
            .chain()
            .run_if(playing),
    );
}
