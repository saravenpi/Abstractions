//! The death sequence: when the robot of this machine is destroyed, the world slows (alone in
//! it, never in a session), a dark veil comes over it, and after a moment a panel says what
//! happened, why and where. The player respawns with the one button, live after a short wait;
//! nothing respawns by itself. A black veil then clears over the base.
//!
//! The fall itself, the cache of the gear and the wake at the base, is `craft::fall`, which runs
//! on the [`Respawn`] this sends.

mod cause;
mod fallen;
mod panel;
mod run;
#[cfg(test)]
mod tests;
pub mod tune;
mod words;

pub use fallen::Fallen;
pub use panel::Again;

use bevy::prelude::*;

use crate::combat::Hit;
use crate::condition::Respawn;
use crate::screens::{Screen, playing};
use cause::LastBlow;
use fallen::Rising;

/// Returns whether the death sequence covers the game: the robot is down and the keys and the
/// mouse belong to its panel.
pub fn shown(fallen: Option<Res<Fallen>>) -> bool {
    fallen.is_some()
}

/// Registers the sequence: the cause of every blow is kept, the fall starts it while the world
/// plays, and it ages, draws and clears on real time.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Hit>()
        .add_message::<Respawn>()
        .init_resource::<LastBlow>()
        .add_observer(run::press)
        .add_systems(OnExit(Screen::Gameplay), run::leave)
        .add_systems(
            Update,
            (
                cause::record.run_if(on_message::<Hit>),
                run::begin.run_if(run::struck).run_if(playing),
                (run::age, run::draw)
                    .chain()
                    .run_if(resource_exists::<Fallen>),
                run::rise.run_if(resource_exists::<Rising>),
            )
                .chain()
                .after(crate::avatar::hurt::take)
                .run_if(in_state(Screen::Gameplay)),
        );
}
