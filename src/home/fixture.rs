//! The fixtures of the habitat the robot uses by aiming at them: the leaf of the door, the bench of
//! the workshop and the repair station. Each is an entity of its own. The bench and the station
//! are drawn in the one mesh of the furniture, so each also gets a mesh of its own for its outline
//! and the box the aim lands on.

use bevy::prelude::*;

use super::habitat::Piece;
use super::soup::Soup;

/// A fixture of the habitat.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fixture {
    /// The leaf of the door, which opens and closes it.
    Door,
    /// The workbench of the workshop bay, which opens the workshop.
    Workshop,
    /// The gantry and the panel of the repair station, which start and stop it.
    Cradle,
}

/// A fixture drawn in the furniture, in the frame of the habitat.
pub struct Fitting {
    /// Which fixture.
    pub kind: Fixture,
    /// The mesh its outline is drawn from.
    pub mesh: Mesh,
    /// The lowest and the highest corner of the box the aim lands on.
    pub aim: (Vec3, Vec3),
}

impl Fitting {
    /// Returns the fixture `kind` outlined from the boxes `drawn` and aimed at by the box around
    /// the boxes `aimed`.
    pub fn of(kind: Fixture, drawn: &[Piece], aimed: &[Piece]) -> Self {
        let mut soup = Soup::default();
        for (lo, hi, rgb) in drawn {
            soup.slab(Vec3::from(*lo), Vec3::from(*hi), *rgb);
        }
        let lo = aimed
            .iter()
            .map(|p| Vec3::from(p.0))
            .fold(Vec3::MAX, Vec3::min);
        let hi = aimed
            .iter()
            .map(|p| Vec3::from(p.1))
            .fold(Vec3::MIN, Vec3::max);
        Self {
            kind,
            mesh: soup.into_mesh(),
            aim: (lo, hi),
        }
    }
}
