//! The robot hurt: a [`Blow`](super::blow::Blow) lands on the part nearest its contact point and
//! lowers its health in [`Condition`](crate::condition::Condition); the body then shows it.
//!
//! - Dents and scorch lie on the plates of a hurt part, more of them the worse it is ([`scar`]).
//! - A badly hurt part hangs a loose panel that swings ([`panel`]) and throws sparks ([`spark`]).
//! - A hurt head dims and flickers its helmet lamp ([`eye`]).
//! - A hurt leg limps, two lost legs crawl and a broken arm hangs ([`limp`]).
//!
//! What a hurt part can no longer do is read by the systems that drive it, from the same
//! condition: see the effects on [`Condition`](crate::condition::Condition).

mod dodge;
pub mod eye;
mod hurtbox;
mod judge;
pub mod limp;
mod panel;
mod pause;
pub mod plates;
mod scar;
mod shove;
mod spark;
mod stagger;
mod take;
pub mod tune;

/// The system that judges each blow: what follows the fall orders after it.
pub(crate) use take::take;

#[cfg(test)]
mod tests_dodge;
#[cfg(test)]
mod tests_judge;
#[cfg(test)]
mod tests_look;
#[cfg(test)]
mod tests_peril;
#[cfg(test)]
mod tests_stagger;
#[cfg(test)]
mod tests_struck;

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::AvatarSet;
use super::animate::Skeleton;
use super::blow::Blow;
use crate::condition::{Condition, Stamina};
use crate::screens::{in_control, playing};
pub use dodge::Dodging;
pub use hurtbox::{Hurtboxes, hurtboxes};
pub use judge::{Defence, Verdict};
use panel::Loose;
pub use scar::Scars;
use spark::Spark;
pub use stagger::{Reel, capacity, impulse, reel};

/// Run condition: the marks' meshes and materials can be made and are not yet.
fn unstocked(
    meshes: Option<Res<Assets<Mesh>>>,
    materials: Option<Res<Assets<StandardMaterial>>>,
    scars: Option<Res<Scars>>,
) -> bool {
    meshes.is_some() && materials.is_some() && scars.is_none()
}

/// Run condition: a body was just spawned, which has none of the marks of the harm it carries.
fn fresh(bodies: Query<(), Added<Skeleton>>) -> bool {
    !bodies.is_empty()
}

/// Registers the defence of the local robot and the hit-stop of every hit: the dodge started by its
/// key before the controller moves the body and aged every frame while one is under way, and the
/// pause each hit of a fight starts.
fn dodges(app: &mut App) {
    app.init_resource::<Stamina>()
        .init_resource::<crate::combat::HitStop>()
        .add_message::<crate::combat::Hit>()
        .add_message::<crate::combat::Evade>()
        .add_systems(
            Update,
            (
                dodge::dodge
                    .run_if(dodge::asked)
                    .run_if(in_control)
                    .before(crate::player::PlayerSet::Move),
                dodge::settle.run_if(any_with_component::<Dodging>),
                dodge::tumble
                    .after(super::dress::wear)
                    .before(super::AvatarSet::Animate)
                    .run_if(any_with_component::<Dodging>),
                pause::pause.run_if(on_message::<crate::combat::Hit>),
            )
                .run_if(playing),
        );
}

/// Registers the harm of blows, the dodge, and how the body shows it.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Condition>();
    dodges(app);
    let ready = resource_exists::<Scars>;
    let changed = resource_changed::<Condition>.or_else(fresh).and_then(ready);
    let drizzle = on_timer(Duration::from_secs_f32(tune::DRIZZLE)).and_then(ready);
    app.add_systems(
        Update,
        (
            scar::stock.run_if(unstocked),
            take::take.run_if(on_message::<Blow>).run_if(playing),
            (scar::mark, panel::hang)
                .run_if(changed)
                .in_set(AvatarSet::Animate),
            panel::sway
                .run_if(any_with_component::<Loose>)
                .in_set(AvatarSet::Animate),
            spark::burst
                .run_if(on_message::<crate::combat::Hit>.and_then(ready))
                .run_if(playing),
            spark::drizzle.run_if(drizzle).run_if(playing),
            spark::fly.run_if(any_with_component::<Spark>),
            shove::shove
                .before(crate::player::PlayerSet::Move)
                .run_if(on_message::<Blow>)
                .run_if(playing),
            shove::recover
                .before(AvatarSet::Animate)
                .run_if(any_with_component::<Reel>),
        ),
    );
}
