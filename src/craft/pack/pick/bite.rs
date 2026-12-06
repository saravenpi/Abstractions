//! What one blow on the ground removes: the energy of the blow over the energy a cubic metre of the
//! ground takes to break. Firm soil takes little, so a pick loosens about two litres of it a blow;
//! stone takes the compressive strength of its rock mass, so a pick takes some tens of cubic
//! centimetres of basalt a blow and a few of corundum. A pick above what the stone needs puts more
//! of its blow into the ground. What a blow loosens falls as rubble at once: the hole itself opens
//! when the work its pit takes is done, see [`super::hollow`].

use bevy::prelude::*;

use super::crack::outer_of;
use super::tune::{
    COMPRESSIVE_PER_TENSILE, EDGE_GAIN, ROCK_MASS, SOIL_DENSITY, SOIL_DEPTH, SOIL_ENERGY,
};
use crate::audio::Outer;
use crate::craft::ground::Spill;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::Stack;

/// Returns what a blow on ground of `stone` whose face lies `depth` metres down meets: soil near the
/// first ground, the stone itself under it.
pub fn meets(depth: f32, stone: Mineral) -> Outer {
    match depth < SOIL_DEPTH {
        true => Outer::Soil,
        false => outer_of(stone),
    }
}

/// Returns the energy one cubic metre of the ground takes to break when a blow meets `outer` over
/// `stone`, in joules per cubic metre: [`SOIL_ENERGY`] for soil, the compressive strength of the
/// rock mass for stone.
pub fn fracture(outer: Outer, stone: Mineral) -> f32 {
    match outer {
        Outer::Soil => SOIL_ENERGY,
        _ => stone.material().strength * 1.0e6 * COMPRESSIVE_PER_TENSILE * ROCK_MASS,
    }
}

/// Returns the energy of a blow of `joules` that goes into the ground, in joules, from a pick
/// `surplus` tiers above what the stone needs.
pub fn telling(joules: f32, surplus: u8) -> f32 {
    joules * (1.0 + EDGE_GAIN * f32::from(surplus))
}

/// Returns the cubic metres a blow that puts `joules` into the ground breaks off where it meets
/// `outer` over `stone`.
pub fn bite(joules: f32, (outer, stone): (Outer, Mineral)) -> f32 {
    joules / fracture(outer, stone)
}

/// Returns the kilograms of rubble `volume` cubic metres broken off where a blow meets `outer`
/// over `stone` weigh: loose soil, or the stone itself.
pub fn rubble_mass(volume: f32, (outer, stone): (Outer, Mineral)) -> f32 {
    let density = match outer {
        Outer::Soil => SOIL_DENSITY,
        _ => stone.material().density,
    };
    volume * density
}

/// Returns `kilograms` of `stone` as a stack, the heap the ground lays. The pack holds no soil, so
/// what a blow loosens is told as the stone under it.
pub fn rubble(stone: Mineral, kilograms: f32) -> Stack {
    Stack {
        stuff: Stuff::Mineral(stone),
        material: stone.material(),
        mass: kilograms,
    }
}

/// Returns the heap a blow at `at`, in render space, that puts `joules` into the ground where it
/// meets `outer` over `stone` spills: the rubble it breaks off.
pub fn spill(at: Vec3, joules: f32, (outer, stone): (Outer, Mineral)) -> Spill {
    let volume = bite(joules, (outer, stone));
    Spill {
        at,
        stack: rubble(stone, rubble_mass(volume, (outer, stone))),
    }
}
