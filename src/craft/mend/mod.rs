//! Mending the robot. At the home base the repair station of the habitat mends every part for free
//! while the robot stands in its cradle. In the field the robot patches the worst part with what it
//! carries, through the same grammar the tools use: a plate needs a hard material, a joint needs a
//! binding.

mod field;
mod station;
#[cfg(test)]
mod tests;
pub mod tune;

pub use field::{patch, supply, worst};
#[cfg(test)]
pub(crate) use station::tend;

use bevy::prelude::*;

use crate::home::{Base, Bay};
use crate::player::interacting;
use crate::screens::{in_control, playing};

/// Registers the repair station of the base and the mend key.
pub(super) fn plugin(app: &mut App) {
    interacting(app);
    let home = (resource_exists::<Base>, resource_exists::<Bay>);
    app.add_systems(
        Update,
        (
            station::press
                .run_if(home.0)
                .run_if(home.1)
                .run_if(in_control),
            station::tend.run_if(home.0).run_if(home.1).run_if(playing),
            field::press.run_if(in_control),
        ),
    );
}
