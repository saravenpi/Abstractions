//! Models: the one source of the shape of every thing a robot carries. A model is a list of
//! triangles with their corner normals, their colour and their finish, built from a small kit of
//! solids: turned profiles, bevelled slabs, lofted blades, swept tubes and rough lumps. The hand,
//! the ground and the pictures of the pack all draw the same triangles, so a thing looks the same
//! wherever it shows.

mod clip;
mod crystal;
mod emit;
pub mod goods;
pub mod guns;
mod lathe;
mod loft;
mod lump;
pub mod mesh;
mod part;
mod slab;
pub mod stones;
pub mod tools;
mod tube;
mod turn;

#[cfg(test)]
mod tests;

pub use emit::{bounds, face, flat, quad};
pub use lathe::lathe;
pub use loft::{Edge, blade, loft};
pub use lump::{Rough, hash, lump};
pub use part::{Fit, Part, block, lay, set};
pub use slab::{Cut, Plane, Taper, slab};
pub use tube::{Bore, tube};
pub use turn::Turn;

use bevy::prelude::*;

/// How a surface takes the light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Finish {
    /// Wood, stone, bone, hide: rough, no shine.
    #[default]
    Matte,
    /// Worked metal: a tight bright highlight.
    Metal,
    /// Crystal and glass: smooth and glossy.
    Gem,
}

impl Finish {
    /// Every finish, in the order of the meshes of a model.
    pub const ALL: [Finish; 3] = [Finish::Matte, Finish::Metal, Finish::Gem];
}

/// One triangle of a model, in local space, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tri {
    /// Corner positions, counter-clockwise seen from outside.
    pub v: [Vec3; 3],
    /// The unit normal at each corner: equal on a flat facet, spread on a round surface.
    pub n: [Vec3; 3],
    /// Linear RGB reflectance.
    pub color: [f32; 3],
    /// How it takes the light.
    pub finish: Finish,
}

impl Tri {
    /// Returns a matte flat facet through `v` in `color`.
    pub fn flat(v: [Vec3; 3], color: [f32; 3]) -> Self {
        let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y);
        Self {
            v,
            n: [n; 3],
            color,
            finish: Finish::Matte,
        }
    }
}

/// The colour and the finish of a surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    /// Linear RGB reflectance.
    pub rgb: [f32; 3],
    /// How it takes the light.
    pub finish: Finish,
}

impl Skin {
    /// Returns a matte skin of `rgb`.
    pub const fn matte(rgb: [f32; 3]) -> Self {
        Self {
            rgb,
            finish: Finish::Matte,
        }
    }

    /// Returns a metal skin of `rgb`.
    pub const fn metal(rgb: [f32; 3]) -> Self {
        Self {
            rgb,
            finish: Finish::Metal,
        }
    }

    /// Returns a glossy skin of `rgb`.
    pub const fn gem(rgb: [f32; 3]) -> Self {
        Self {
            rgb,
            finish: Finish::Gem,
        }
    }

    /// Returns the skin with each channel times `gain`, at most 1.
    pub fn lit(self, gain: f32) -> Self {
        Self {
            rgb: self.rgb.map(|c| (c * gain).min(1.0)),
            ..self
        }
    }
}

/// The skin of a part of a table: a fixed one, or the one the model gives a slot of its palette,
/// such as the metal of a barrel's mineral.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ink {
    /// A fixed skin.
    Fixed(Skin),
    /// The skin at this index of the palette the model is drawn with.
    Own(usize),
}

impl Ink {
    /// Returns the skin this ink gives with `palette`.
    pub fn skin(self, palette: &[Skin]) -> Skin {
        match self {
            Ink::Fixed(skin) => skin,
            Ink::Own(slot) => palette[slot],
        }
    }
}
