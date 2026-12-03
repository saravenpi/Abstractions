//! The kinds of ground cover a clump of blades grows as: short turf, tall prairie, reeds at the water, moss
//! where it is cold and tussocks where it is dry, picked from the biome the climate gives a place.
//!
//! The species, their colours and the tallest blade come from the turf of the planet; a kind only shapes the
//! blades and thins them. Where the canopy of trees shades the ground, or where a finer reading of what a
//! place is exists, this is the one function to feed it: [`Kind::of`].

use crate::world::Biome;

/// Metres above the sea level under which a clump grows as reeds, on a planet with a sea.
const SHORE: f32 = 1.2;

/// A kind of ground cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Short dense turf.
    Turf,
    /// Tall grass of open plains.
    Prairie,
    /// Tall, narrow, upright blades at the water.
    Reeds,
    /// A low cushion where it is cold.
    Moss,
    /// Sparse tight tufts whose blades arch outward, where it is dry.
    Tussock,
}

/// How a kind shapes its blades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Form {
    /// Height of its blades as a share of the tallest blade of the turf.
    pub height: f32,
    /// Width of its blades as a share of the usual width.
    pub width: f32,
    /// How far its blades lean at the tip, as a share of their height.
    pub lean: f32,
    /// Share of the way from its root to the middle of its clump a blade is drawn, 0 to 1.
    pub pull: f32,
    /// Share of the blades of fully covered ground that grow, 0 to 1.
    pub density: f32,
}

impl Kind {
    /// Returns how the kind shapes its blades.
    pub const fn form(self) -> Form {
        let [height, width, lean, pull, density] = match self {
            Self::Turf => [0.6, 1.0, 0.18, 0.3, 1.0],
            Self::Prairie => [1.25, 0.9, 0.22, 0.25, 0.85],
            Self::Reeds => [2.4, 0.7, 0.08, 0.5, 0.6],
            Self::Moss => [0.2, 2.0, 0.1, 0.1, 1.0],
            Self::Tussock => [1.0, 0.8, 0.32, 0.65, 0.4],
        };
        Form {
            height,
            width,
            lean,
            pull,
            density,
        }
    }

    /// Returns the two kinds `biome` grows and the share of its clumps that grow as the first.
    pub const fn mix(biome: Biome) -> (Kind, Kind, f32) {
        match biome {
            Biome::Meadow => (Self::Prairie, Self::Turf, 0.7),
            Biome::Forest => (Self::Turf, Self::Moss, 0.7),
            Biome::Cherry => (Self::Turf, Self::Tussock, 0.6),
            Biome::Desert => (Self::Tussock, Self::Tussock, 1.0),
            Biome::Taiga => (Self::Moss, Self::Turf, 0.6),
            Biome::Tropical => (Self::Prairie, Self::Turf, 0.8),
        }
    }

    /// Returns the kind of a clump in `biome` whose middle stands `rise` metres above the sea of a planet that
    /// has one (none on a dry planet), with `roll`, 0 to 1, drawn for the clump: reeds by the water, else one
    /// of the two kinds of the biome by their shares.
    pub fn of(biome: Biome, rise: Option<f32>, roll: f32) -> Kind {
        if rise.is_some_and(|r| r < SHORE) {
            return Self::Reeds;
        }
        let (first, second, share) = Self::mix(biome);
        if roll < share { first } else { second }
    }
}

/// Returns the share of the blades of fully covered ground that grow in `biome`, its two kinds weighed by
/// their shares.
#[cfg(test)]
pub fn thickness(biome: Biome) -> f32 {
    let (first, second, share) = Kind::mix(biome);
    first.form().density * share + second.form().density * (1.0 - share)
}
