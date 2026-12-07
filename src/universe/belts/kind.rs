//! What an asteroid is made of and how it holds together, from where and how large it is.

use super::super::hash::Rng;
use super::makeup;
use super::tune::{ALBEDO, CARBON_EDGE, METAL_SHARE, RUBBLE};

/// What an asteroid is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AsteroidKind {
    /// Dark carbon-rich rock, the C types: water held in clay, and organics.
    Carbon,
    /// Stony rock, the S types: silicates with grains of iron-nickel and sulfide.
    Stony,
    /// Metal, the M types: iron-nickel from the core of a broken world.
    Metal,
}

impl AsteroidKind {
    /// Returns the rank of the kind in the tables of [`super::tune`].
    fn rank(self) -> usize {
        self as usize
    }

    /// Returns the geometric albedo: the share of sunlight it sends back toward the star.
    pub fn albedo(self) -> f64 {
        ALBEDO[self.rank()]
    }

    /// Returns the density in kilograms per cubic metre of its grains, without voids, from what
    /// it is made of, see [`makeup::grain`].
    pub fn grain(self) -> f64 {
        makeup::grain(self)
    }
}

/// How an asteroid holds together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Structure {
    /// Boulders and gravel held by their own faint gravity, like Bennu: a shot scatters it.
    Rubble,
    /// One solid body: a shot barely marks it.
    Monolith,
}

/// Returns the kind of a rock of semi-major axis `axis` metres in a belt whose snow line lies at
/// `snow` metres: metal at [`METAL_SHARE`], then carbon-rich more often the farther past the snow
/// line, stony inside it.
pub(super) fn kind(axis: f64, snow: f64, rng: &mut Rng) -> AsteroidKind {
    let carbon = 1.0 / (1.0 + (-(axis / snow - 1.0) / CARBON_EDGE).exp());
    let roll = rng.unit();
    if roll < METAL_SHARE {
        AsteroidKind::Metal
    } else if roll < METAL_SHARE + (1.0 - METAL_SHARE) * carbon {
        AsteroidKind::Carbon
    } else {
        AsteroidKind::Stony
    }
}

/// Returns how a rock of `diameter` metres and kind `kind` holds together: metal is always one
/// body, others are rubble piles between the sizes of [`RUBBLE`].
pub(super) fn structure(diameter: f64, kind: AsteroidKind) -> Structure {
    let rubble = kind != AsteroidKind::Metal && RUBBLE.0 <= diameter && diameter < RUBBLE.1;
    match rubble {
        true => Structure::Rubble,
        false => Structure::Monolith,
    }
}
