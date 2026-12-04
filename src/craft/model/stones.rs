//! The stones: each mineral as a piece of what it is. Crystals stand as spires on a bed of rock,
//! pyrite and galena grow as cubes, native metals are smooth nuggets, glass breaks into sharp
//! shards, malachite swells in grapes, jade is a worn pebble and plain rock is a rough lump.

use bevy::prelude::*;

use super::crystal::{cubes, grown, heap};
use super::{Finish, Rough, Skin, Tri, lump};
use crate::craft::matter::Mineral;

/// The way a mineral grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    /// Six-sided spires on a bed of rock.
    Spires,
    /// Short six-sided barrels on a bed of rock.
    Barrels,
    /// Cubes grown into each other.
    Cubes,
    /// Pointed double pyramids on a bed of rock.
    Points,
    /// A sharp glassy shard.
    Shard,
    /// A smooth nugget of metal.
    Nugget,
    /// Round grapes.
    Grapes,
    /// A worn pebble.
    Pebble,
    /// A rough lump.
    Rock,
}

/// Returns the way `mineral` grows.
pub fn habit(mineral: Mineral) -> Habit {
    match mineral {
        Mineral::Quartz | Mineral::Amethyst | Mineral::Cryolite | Mineral::Lonsdaleite => {
            Habit::Spires
        }
        Mineral::Corundum | Mineral::Moissanite => Habit::Barrels,
        Mineral::Pyrite | Mineral::Galena | Mineral::Cobaltite => Habit::Cubes,
        Mineral::Brimstone | Mineral::Cinnabar => Habit::Points,
        Mineral::Obsidian | Mineral::Flint | Mineral::Ice => Habit::Shard,
        Mineral::Copper | Mineral::Siderite | Mineral::Osmium => Habit::Nugget,
        Mineral::Malachite => Habit::Grapes,
        Mineral::Jade => Habit::Pebble,
        _ => Habit::Rock,
    }
}

/// Returns the skin of `mineral`: its colour, glossy for a crystal or a glass, bright for a metal
/// or an ore with a metal lustre, matte for plain rock.
pub fn skin(mineral: Mineral) -> Skin {
    let finish = match habit(mineral) {
        Habit::Spires | Habit::Barrels | Habit::Points | Habit::Grapes | Habit::Pebble => {
            Finish::Gem
        }
        Habit::Cubes | Habit::Nugget => Finish::Metal,
        Habit::Shard if mineral != Mineral::Flint => Finish::Gem,
        Habit::Rock
            if matches!(
                mineral,
                Mineral::Ilmenite | Mineral::Chromite | Mineral::Wolframite
            ) =>
        {
            Finish::Metal
        }
        _ => Finish::Matte,
    };
    Skin {
        rgb: mineral.linear(),
        finish,
    }
}

/// The profile of a spire, of a barrel and of a point: distance along the crystal, then radius.
const PROFILES: [&[[f32; 2]]; 3] = [
    &[[0.0, 0.05], [0.3, 0.046], [0.4, 0.0]],
    &[[0.0, 0.05], [0.1, 0.075], [0.2, 0.07], [0.24, 0.045]],
    &[[0.0, 0.0], [0.14, 0.07], [0.3, 0.0]],
];

/// Returns the triangles of a piece of `mineral`, about half a metre across before it is scaled.
pub fn stone(mineral: Mineral) -> Vec<Tri> {
    let skin = skin(mineral);
    let mut out = Vec::with_capacity(900);
    let seed = mineral as u32 * 7 + 1;
    let flake = [Vec3::ZERO, Vec3::new(0.3, 0.1, 0.19)];
    let worn = [Vec3::ZERO, Vec3::new(0.24, 0.13, 0.18)];
    match habit(mineral) {
        Habit::Spires => grown(&mut out, skin, (7, 6), PROFILES[0]),
        Habit::Barrels => grown(&mut out, skin, (5, 6), PROFILES[1]),
        Habit::Points => grown(&mut out, skin, (6, 4), PROFILES[2]),
        Habit::Cubes => cubes(&mut out, skin, 6),
        Habit::Shard => lump(&mut out, flake, Rough::cut(seed, 1, 0.55, false), skin),
        Habit::Nugget => heap(&mut out, skin, 5, Rough::cut(seed, 1, 0.3, true)),
        Habit::Grapes => heap(&mut out, skin, 9, Rough::cut(seed, 1, 0.03, true)),
        Habit::Pebble => lump(&mut out, worn, Rough::pebble(seed), skin),
        Habit::Rock => heap(&mut out, skin, 4, Rough::cut(seed, 1, 0.3, false)),
    }
    out
}
