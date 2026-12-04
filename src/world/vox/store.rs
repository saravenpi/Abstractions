//! The dug ground of every body of the world: the regions and their op logs, and the footprints the
//! chunk builders cut out of the height field.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy::prelude::*;

use super::key::RegionKey;
use super::op::Op;
use super::region::Region;
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::mesh::leaf_node;

/// The footprints of the regions of one body, for the chunk builders: cheap to clone into a task.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cuts(Arc<HashMap<RegionKey, u64>>);

impl Cuts {
    /// Returns the footprint cut out of chunk `coord` of the view `terrain`, none when it has no region.
    pub fn of(&self, terrain: &Terrain, coord: IVec2) -> u64 {
        let key = leaf_node(terrain, coord).map(RegionKey::of);
        key.and_then(|key| self.0.get(&key)).copied().unwrap_or(0)
    }
}

/// The regions of every body, and the footprints of each body.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Vox {
    /// The regions of each body, in a stable order.
    pub(super) bodies: HashMap<BodyId, BTreeMap<RegionKey, Region>>,
    /// The footprints of each body, rebuilt when one changes.
    pub(super) cuts: HashMap<BodyId, Cuts>,
}

impl Vox {
    /// Returns the regions of `body`, in a stable order.
    pub fn regions(&self, body: BodyId) -> impl Iterator<Item = (&RegionKey, &Region)> {
        self.bodies.get(&body).into_iter().flatten()
    }

    /// Returns region `key` of `body`, when it exists.
    pub fn region(&self, body: BodyId, key: RegionKey) -> Option<&Region> {
        self.bodies.get(&body)?.get(&key)
    }

    /// Returns the footprints of `body` for the chunk builders.
    pub fn cuts(&self, body: BodyId) -> Cuts {
        self.cuts.get(&body).cloned().unwrap_or_default()
    }

    /// Writes `ops` into region `key` of `body`, in order, and grows its footprint by `foot`, as a carve
    /// that split across regions or a peer that sent them does: one op, none when only the footprint
    /// grew, or a whole log. Nothing else is read: the ops are already in the lattice of that region.
    pub fn push(
        &mut self,
        (body, key): (BodyId, RegionKey),
        ops: impl IntoIterator<Item = Op>,
        foot: u64,
    ) {
        let region = self.entry(body, key);
        region.foot |= foot;
        region.ops.extend(ops);
        self.recut(body);
    }

    /// Rebuilds the footprints of `body`.
    pub(super) fn recut(&mut self, body: BodyId) {
        let feet = self.regions(body).map(|(key, region)| (*key, region.foot));
        let cuts = Cuts(Arc::new(feet.collect()));
        self.cuts.insert(body, cuts);
    }
}
