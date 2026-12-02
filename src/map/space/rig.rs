//! Shared setups of the tests of the 3D view: rows of a chart at given places.

use bevy::math::DVec3;

use crate::computer::{Line, Target};
use crate::space::UniPos;
use crate::universe::{BodyId, StarId};

/// Returns the planet `index` of the default star, or its moon `moon` when that is not 0.
pub fn body(index: u8, moon: u8) -> BodyId {
    BodyId {
        star: StarId::default(),
        index,
        moon,
    }
}

/// Returns a row for `target`, `metres` from the origin of the universe.
pub fn line(target: Target, metres: DVec3) -> Line {
    Line {
        title: "Row".to_string(),
        detail: String::new(),
        target,
        distance: metres.length(),
        visited: false,
        at: UniPos::default() + metres,
    }
}

/// Returns the rows of a small system: its star at the origin, a planet a hundred million
/// kilometres east of it, and a moon of that planet.
pub fn system() -> Vec<Line> {
    vec![
        line(Target::Star(StarId::default()), DVec3::ZERO),
        line(Target::Body(body(1, 0)), DVec3::X * 1.0e11),
        line(Target::Body(body(1, 1)), DVec3::new(1.0e11, 0.0, 4.0e8)),
    ]
}
