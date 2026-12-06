//! The mining laser of the ship: fitted on a mount of the hold, it spalls the rock it points at,
//! fast close and less with range by the diffraction of its mirror (`craft::fit::beam`). Its bites
//! go through the dig path of `craft::pack::burn`, so every player sees the ground it takes. While
//! it fires it draws its power and warms the coolant loop of the ship by the budget of what runs;
//! past what the loop bears it cuts out, and fires again once it cooled.
//!
//! The beam meets what the ground of the planet or the moon underfoot is today: its colliders near
//! the ship, the shape of its ground beyond. A body with ground of another kind, such as an
//! asteroid, plugs in where [`aim::Sight`] finds the ground the beam meets and gives its place to
//! `craft::pack::burn`.

mod aim;
mod fire;
mod heat;
mod meet;
mod rig;
mod show;
pub mod tune;

#[cfg(test)]
mod tests;

pub use aim::Beam;
pub use heat::left;
pub use rig::{Rig, collecting};

use bevy::math::DVec3;
use bevy::prelude::*;

use super::stirred;
use crate::craft::chest::ChestWorld;
use crate::craft::chest::hold::Holds;
use crate::screens::{in_control, playing};
use crate::ship::ShipSet;
use crate::ship::board::Fleet;
use crate::ship::body::Ship;
use crate::view::ViewSet;

/// What the beam does this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lens {
    /// Where the beam goes, while the laser fires.
    pub beam: Option<Beam>,
    /// Kilograms of rock spalled per second.
    pub rate: f32,
    /// Watts of the light that work the rock: they spall it and make the spot glow.
    pub working: f32,
}

/// The state of the mining laser of the ship flown.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Laser {
    /// True while it fires.
    pub firing: bool,
    /// Kelvin the coolant loop is over its working temperature.
    pub warm: f32,
    /// True while it cut out for heat, until the loop cooled.
    pub cut: bool,
    /// What the beam does.
    pub lens: Lens,
    /// The words why the ground the beam works stays whole, if it does.
    pub held: Option<&'static str>,
    /// Where on the planet the rock spalls, in its turning frame.
    pub spot: Option<DVec3>,
    /// Cubic metres spalled there toward the next bite.
    pub spalled: f32,
}

/// Registers the mining laser: its rig read from the hold, the trigger and the coolant loop, the
/// beam and its bites, and its look, after the camera moved this frame.
pub(super) fn plugin(app: &mut App) {
    let ready = resource_exists::<Holds>.and_then(resource_exists::<ChestWorld>);
    app.init_resource::<Rig>()
        .init_resource::<Laser>()
        .add_systems(
            Update,
            (
                rig::read
                    .run_if(ready.and_then(stirred.or_else(resource_exists_and_changed::<Fleet>))),
                in_control.pipe(fire::trigger).run_if(fire::armed),
                fire::burn.run_if(fire::firing),
                show::spawn.run_if(show::unspawned),
                show::show.run_if(resource_changed::<Laser>),
            )
                .chain()
                .after(ShipSet::Place)
                .after(ViewSet::Rig)
                .run_if(playing.and_then(any_with_component::<Ship>)),
        );
}
