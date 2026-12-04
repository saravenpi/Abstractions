//! What can be aimed at, and what is: every thing the right mouse button uses carries [`Aimable`], and
//! [`Aimed`] names the one the crosshair is on this frame. Only that one may offer its action.

use bevy::prelude::*;

use super::Verb;
use super::tune::REACH;
use crate::home::Fixture;

/// Marks a thing the robot uses by aiming at it: the workshop, a workbench, a chest, the door, the
/// repair station, the ship, a thing on the ground, a thrown javelin, a part of a carcass.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Aimable {
    /// The action the thing is used for, as the prompt names it.
    pub verb: Verb,
    /// How far from the robot the aim may land on it, in metres.
    pub reach: f32,
    /// The box the aim lands on, its centre and half sides in the frame of the thing. Without one
    /// the box of its mesh is used, and without a mesh only its own collider.
    pub bounds: Option<(Vec3, Vec3)>,
}

impl Aimable {
    /// Returns a thing used for `verb`, within [`REACH`] of the robot, aimed at by its mesh or its
    /// collider.
    pub const fn new(verb: Verb) -> Self {
        Self {
            verb,
            reach: REACH,
            bounds: None,
        }
    }

    /// Returns the thing used from as far as `reach` metres.
    pub const fn within(self, reach: f32) -> Self {
        Self { reach, ..self }
    }

    /// Returns the thing aimed at by the box of half sides `half` around `centre`, in its frame.
    pub const fn bounded(self, centre: Vec3, half: Vec3) -> Self {
        Self {
            bounds: Some((centre, half)),
            ..self
        }
    }
}

/// The thing the crosshair is on, within reach and in sight, this frame.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Aimed {
    /// The thing, or nothing when the aim lands on nothing usable.
    pub entity: Option<Entity>,
}

impl Aimed {
    /// Returns true when `entity` is the thing aimed at.
    pub fn is(&self, entity: Entity) -> bool {
        self.entity == Some(entity)
    }
}

/// Returns the action a fixture of the habitat is used for.
pub fn used(fixture: Fixture) -> Verb {
    match fixture {
        Fixture::Door => Verb::Door,
        Fixture::Workshop => Verb::Open,
        Fixture::Cradle => Verb::Repair,
    }
}

/// Makes each new fixture of the habitat a thing to aim at, for the action it is used for.
pub fn fixture(add: On<Add<Fixture>>, fixtures: Query<&Fixture>, mut commands: Commands) {
    if let Ok(fixture) = fixtures.get(add.entity) {
        commands
            .entity(add.entity)
            .insert(Aimable::new(used(*fixture)));
    }
}
