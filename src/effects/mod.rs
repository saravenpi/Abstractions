//! Ambient effects: drifting particles and the small life around the player, the marks of a
//! fight, the soft dust, spray and wet marks it leaves, and the marks of an ailing animal.
//!
//! Everything here lives in render space around the camera of a planet. Heights are read along
//! the local vertical through the anchor, never from render `y`, and the pooled entities are
//! marked `Rebased` so an anchor rebase leaves them where they were on the planet.

mod ail;
mod bugs;
mod combat;
mod disc;
mod eye;
mod fleck;
mod ground;
mod kind;
mod pick;
mod planet;
mod pool;
mod rate;
mod respawn;
#[cfg(test)]
mod rig;
mod rng;
mod sense;
mod shed;
mod sim;
mod sink;
mod sky;
mod soft;
#[cfg(test)]
mod tests_flow;
#[cfg(test)]
mod tests_pool;
#[cfg(test)]
mod tests_source;
mod tune;
mod water;

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

pub use bugs::{Buzz, Carrion};
pub use combat::{Quake, Shock};
pub use disc::soft_disc;
pub use fleck::{Fling, Landed, SLOTS as FLECK_SLOTS, chip};
pub use soft::{Look, Puff, Trail, ramp};
pub use water::Churn;

use crate::screens::{Screen, playing};

/// How often the plants within reach of the particles are read again.
const GATHER: Duration = Duration::from_millis(500);

/// The system that reads the camera of the frame into the eye. Effects run after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sight;

/// Registers the ambient particle pool and its systems.
pub(super) fn plugin(app: &mut App) {
    app.add_plugins((
        water::plugin,
        fleck::plugin,
        bugs::plugin,
        combat::plugin,
        soft::plugin,
        ail::plugin,
    ))
    .init_resource::<rng::Rng>()
    .init_resource::<sense::Sensed>()
    .init_resource::<eye::Eye>()
    .add_systems(Startup, pool::build)
    .add_systems(OnEnter(Screen::Gameplay), pool::spawn)
    .add_systems(
        Update,
        (
            eye::watch.in_set(Sight),
            sense::sense,
            shed::gather.run_if(on_timer(GATHER)),
            sim::step,
        )
            .chain()
            .run_if(playing)
            .run_if(eye::grounded),
    );
}
