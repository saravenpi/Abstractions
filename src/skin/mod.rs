//! Shared mesh building for the robot and the companion: a soup of flat triangles with one colour
//! each, and the small vocabulary that shapes it: a loft through cross-sections, a chamfered
//! plate, a drum and a ball, and the level of detail they are built at. A base area: it imports
//! no other area of the game.

mod blank;
mod block;
mod detail;
mod loft;
mod model;
mod plate;
mod round;
mod smooth;
mod soup;
mod tint;

#[cfg(test)]
pub mod rig;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_model;

pub use blank::empty_mesh;
pub use block::{Block, block};
pub use detail::{Detail, LARGE, SMALL};
pub use loft::{Ring, Section, loft};
pub use model::{
    GltfStores, HandleSwaps, asset_exists, first_mesh, gltf_ready, into_standard_material,
    resolve_named_part, rewrite_mats, rewrite_meshes,
};
pub use plate::{Plate, plates};
pub use round::{Disc, discs, orb};
pub use smooth::smooth;
pub use soup::Soup;
pub use tint::{shift_red_to_orange, shift_red_to_orange_rgba};

/// An sRGB colour.
pub type Rgb = [f32; 3];
