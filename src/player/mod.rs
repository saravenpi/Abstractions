//! The player body: walking, jumping, swimming, the flight gear, and what the camera follows.
//!
//! The camera itself belongs to [`crate::view`]: the controller reads the heading the rig
//! holds and tells the rig what to follow.

mod asks;
mod camera;
mod chase;
mod climb;
mod controller;
mod crouch;
mod dash;
mod dive;
mod door;
mod env;
mod eyes;
mod finish;
mod flight;
mod floor;
mod ground;
mod intent;
mod interact;
mod jet;
mod keys;
mod lead;
mod lost;
mod motion;
mod puppet;
pub mod ride;
mod sea;
mod seat;
mod slide;
mod spawn;
mod spread;
mod stand;
mod steer;
mod surface;
mod swim;
mod upright;
mod wake;
mod walk;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_ground;

pub use asks::{Intents, SLING};
pub use camera::Lock;
pub use controller::Motion;
pub use dash::Dash;
pub use floor::Floor;
pub(crate) use intent::JUMP_SPEED;
pub use interact::{
    Aimable, Aimed, Interact, Interacting, Offer, PRIMARY, SECONDARY, Secondary, Verb, hand,
    interacting,
};
pub use keys::Squared;
pub use motion::Feet;
pub use puppet::puppet_body;
pub use ride::Ride;
pub use sea::above_sea;
pub use seat::{place, seat};
pub use spread::Spread;
pub(crate) use steer::wrap;
pub use steer::{Lead, Steer, Turn};
pub use wake::{Others, awake, berth, land};

use bevy::prelude::*;

use crate::sim::PlayerId;

/// Marker for a player body entity.
///
/// In the game exactly one entity carries it: the body of the player at this machine. The robots,
/// ships and companions of the other players of a session are puppets marked `net::Remote`, which
/// never carry `Player` (a robot puppet is an `Avatar` with no `Player` parent), so a query
/// `With<Player>` is the local body and `single()` on it holds in multiplayer. Each machine runs
/// its own robot: its condition, its pack, what it has seen, and the animals that go for it. A
/// test, `net::tests::two_players`, fails if a puppet ever gains this marker.
///
/// The body origin is the capsule center and its +Y is the local up. It carries the
/// [`PlayerId`] of its player, [`PlayerId::LOCAL`] unless it is given another, and the
/// [`Intents`] it moves by. The camera, marked [`crate::render::GameCamera`], is a child of the
/// local body that the camera rig places every frame.
#[derive(Component, Debug, Default, Clone, Copy)]
#[require(PlayerId, Intents, Ride)]
pub struct Player;

/// When the player systems run, in `Update`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerSet {
    /// The keys and the view of this machine are sent as intents of the local player: after
    /// the mouse and the wing keys are read.
    Intend,
    /// The controller moves the body: after the mouse is read, before the camera rig runs.
    Move,
}

/// Radius of the player capsule in world units.
pub(crate) const BODY_RADIUS: f32 = 0.35;

/// Length of the cylindrical part of the player capsule in world units.
pub(crate) const BODY_LENGTH: f32 = 1.1;

/// Height of the eyes above the capsule center.
pub(crate) const EYE_OFFSET: f32 = 0.7;

/// Returns the item of the local player among `players`, paired with their ids. For the camera,
/// the interface and the input code, which follow the player at this machine.
pub fn local<T>(players: impl IntoIterator<Item = (PlayerId, T)>) -> Option<T> {
    players
        .into_iter()
        .find_map(|(id, item)| (id == PlayerId::LOCAL).then_some(item))
}

/// Registers the aim: the fixtures of the habitat made things to aim at, and before the systems of
/// each frame read it, the thing the robot aims at while on foot with the keys, or nothing.
fn aim(app: &mut App) {
    use crate::screens::in_control;
    use crate::space::on_foot;
    let physics = resource_exists::<avian3d::collider_tree::ColliderTrees>;
    app.add_observer(interact::fixture).add_systems(
        PreUpdate,
        (
            interact::target
                .run_if(in_control.and_then(on_foot))
                .run_if(physics),
            interact::forget
                .run_if(not(in_control.and_then(on_foot)))
                .run_if(interact::aiming),
        ),
    );
}

/// Registers the player systems.
pub(super) fn plugin(app: &mut App) {
    interacting(app);
    app.init_resource::<keys::Squared>()
        .init_resource::<crate::view::Heading>()
        .init_resource::<crate::view::Look>()
        .init_resource::<crate::view::ViewPrefs>()
        .add_message::<crate::view::Cut>()
        .add_plugins((
            spawn::plugin,
            controller::plugin,
            camera::combat,
            eyes::plugin,
            wake::plugin,
        ))
        .add_systems(
            Update,
            (
                door::hold.run_if(crate::screens::playing),
                door::press.run_if(crate::screens::in_control),
            )
                .chain()
                .run_if(resource_exists::<crate::home::Base>)
                .run_if(resource_exists::<crate::home::Door>)
                .run_if(resource_exists::<crate::space::Anchor>),
        );
    aim(app);
}
