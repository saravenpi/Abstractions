//! What the player carved out of the ground of a world: the trees felled and the craters dug.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::world::digs::DigStamp;

/// The marks the player left on the ground of a world. They sit flat in the world file, as keys of
/// [`super::WorldSave`], so files written before this group existed load as they are.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Carved {
    /// Choppable tree damage and felled tree ids. A file from before 0.13 has none.
    #[serde(default)]
    pub felled: Vec<String>,
    /// Player-dug terrain crater stamps. The dug ground file beside the world file holds them too and
    /// wins on load, see [`Carved::ground4`]; the world file keeps them so a world of 0.17 that has no
    /// dug ground file yet keeps its craters when the menu renames it.
    #[serde(default)]
    pub digs: Vec<DigStamp>,
    /// The bytes of the dug ground file written beside the world file: the stamps and the voxel regions.
    /// Never in the world file itself; nothing when the world has no dug ground to write.
    #[serde(skip)]
    pub ground4: Option<Arc<Vec<u8>>>,
}
