//! Grown plants: parametric low-poly meshes of the eight growth architectures, turned by the dials of a
//! producer group of a living planet.
//!
//! A grown plant rides on a carrier [`Plant`] whose collider and room suit it, and names its look by a
//! variant past [`VARIANTS`]: the page of the [`book`] that holds its mesh.

mod bits;
mod book;
mod bulb;
mod bulk;
mod kit;
mod low;
mod rosette;
mod seed;
mod tall;
#[cfg(test)]
pub(super) mod tests;
#[cfg(test)]
mod tests_bulk;
#[cfg(test)]
pub(super) mod tests_joined;
mod tree;

pub use book::{edition, look, page, tris};
pub(in crate::world::propmesh) use book::{foot, soup};
pub use bulk::spread;
pub use tree::{clump, share};

use super::tune::{NARROW, OLD_GREY, STOUT, TAPER};
use super::{Plant, VARIANTS};
use crate::life::flora::Dials;
use crate::world::shapes::FlatMesh;
use kit::Kit;

/// Ages a species is built at: young, grown and old.
pub const AGES: usize = 3;

/// Individuals of one tree species built at each age, each with its own branches and crown, so a stand of
/// one species is no row of clones.
pub const KIN: usize = 5;

/// The look of one grown plant: the dials of its species and the age it is built at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Dials of its species at this stage of the year.
    pub dials: Dials,
    /// Age, below [`AGES`]: 0 young, 1 grown, 2 old.
    pub variant: u8,
    /// Which individual of its species and age it is, below [`KIN`]: each draws its jitter from its own seed.
    pub kin: u8,
}

/// How a growth architecture stands in the scatter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Habit {
    /// The plant whose collider, room and pass it takes.
    pub carrier: Plant,
    /// Height in metres its mesh is built at; its placement scale is its height over this.
    pub reference: f32,
}

/// The habit of every architecture, in architecture order.
const HABITS: [Habit; 8] = [
    Habit {
        carrier: Plant::Oak,
        reference: 4.0,
    },
    Habit {
        carrier: Plant::Bush,
        reference: 1.0,
    },
    Habit {
        carrier: Plant::MushroomRing,
        reference: 1.0,
    },
    Habit {
        carrier: Plant::MushroomRing,
        reference: 1.5,
    },
    Habit {
        carrier: Plant::MushroomRing,
        reference: 0.6,
    },
    Habit {
        carrier: Plant::Oak,
        reference: 4.0,
    },
    Habit {
        carrier: Plant::Sponge,
        reference: 4.0,
    },
    Habit {
        carrier: Plant::Oak,
        reference: 2.5,
    },
];

/// Returns the habit of architecture `arch`.
pub fn habit(arch: u8) -> Habit {
    HABITS[usize::from(arch.min(7))]
}

/// Returns how slender the trunk of a tree `height` metres tall is against its reference mesh: 1 up to
/// [`STOUT`], then less by the power [`TAPER`], so the trunk of a tall tree thickens with its height but more
/// slowly, and a tall tree is slender and not a small one blown up.
pub fn slim(height: f32) -> f32 {
    (STOUT / height.max(STOUT)).powf(TAPER)
}

/// Returns the girth of the trunk of a tree of `dials` at `age` against its reference mesh: as slender as its
/// height makes it, and as stout as the gravity and the wind of its world.
pub fn girth(dials: &Dials, age: u8) -> f32 {
    slim(dials.stature(age)) * dials.form.stout
}

/// Returns the linear RGB of the wood of a plant of `dials` at `age`: the bark of a tree turns greyer and
/// paler as it grows old, by [`OLD_GREY`], as weathered bark and lichen make it; other plants keep their
/// stem colour.
pub fn bark(dials: &Dials, age: u8) -> [f32; 3] {
    let stem = dials.paint.stem;
    if dials.architecture != 0 {
        return stem;
    }
    let grey = (0.2126 * stem[0] + 0.7152 * stem[1] + 0.0722 * stem[2]) * OLD_GREY.1;
    let share = OLD_GREY.0 * [0.0, 0.35, 1.0][usize::from(age.min(2))];
    stem.map(|c| c + (grey - c) * share)
}

/// Returns the width of the crown of a tree whose trunk is `slim` against its reference crown: a tall
/// slender tree grown among others spreads less for its height, by [`NARROW`].
pub fn narrow(slim: f32) -> f32 {
    NARROW.0 + NARROW.1 * slim.min(1.0)
}

/// Returns the girth of the trunk of the plant of placement variant `variant` against the reference one:
/// that of its height and its world for a grown tree, and 1 for every other prop, whose collider keeps its
/// width.
pub fn slender(variant: u16) -> f32 {
    match look(variant) {
        Some(look) if look.dials.architecture == 0 => girth(&look.dials, look.variant),
        _ => 1.0,
    }
}

/// Returns true when `variant` names a page of the book rather than a shared mesh of home.
pub fn grown(variant: u16) -> bool {
    usize::from(variant) >= VARIANTS
}

/// Builds the mesh of `look` at the reference height of its architecture, base at the origin.
pub fn build(look: &Look) -> FlatMesh {
    let mut kit = Kit::new(look);
    match look.dials.architecture {
        0 => tree::tree(&mut kit),
        1 => rosette::rosette(&mut kit),
        2 => low::mat(&mut kit),
        3 => low::vine(&mut kit),
        4 => bulb::bulb(&mut kit),
        5 => tall::stalk(&mut kit),
        6 => bulb::kelp(&mut kit),
        _ => tall::lattice(&mut kit),
    }
    kit.mesh
}
