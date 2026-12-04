//! Saving the dug ground: the crater stamps and the regions of every body in `<world>.ground4.bin`
//! beside the world file, in postcard, which the saves write atomically. A world file from before keeps
//! its stamps in its TOML; they load from there until the next save writes them here.

use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

use abstractions_net::wire::{decode, encode};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::key::RegionKey;
use super::region::Region;
use super::store::Vox;
use crate::saves::{ActiveWorld, SaveDir, Unsaved, ground_path};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};

/// The regions of each body, as the file holds them.
pub type Bodies = Vec<(BodyId, Vec<(RegionKey, Region)>)>;

/// What `ground4.bin` holds.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Ground4 {
    /// The crater stamps of every body.
    pub stamps: Vec<DigStamp>,
    /// The regions of every body.
    pub bodies: Bodies,
}

/// Returns `ground` as the bytes of its file, or nothing when it is past the 4 MB a file may hold.
pub fn to_bytes(ground: &Ground4) -> Option<Vec<u8>> {
    encode(ground).ok()
}

/// Returns the dug ground the bytes of a file hold, or nothing when they are damaged.
pub fn from_bytes(bytes: &[u8]) -> Option<Ground4> {
    decode::<Ground4>(bytes, usize::MAX)
        .ok()
        .flatten()
        .map(|(ground, _)| ground)
}

impl Vox {
    /// Replaces every region with `bodies`, as a file holds them.
    pub fn set(&mut self, bodies: Bodies) {
        self.bodies = bodies
            .into_iter()
            .map(|(body, regions)| (body, regions.into_iter().collect()))
            .collect();
        let all: Vec<BodyId> = self.bodies.keys().copied().collect();
        self.cuts.clear();
        all.into_iter().for_each(|body| self.recut(body));
    }

    /// Returns every region of every body, as a file holds them.
    pub fn all(&self) -> Bodies {
        let regions = |map: &BTreeMap<RegionKey, Region>| -> Vec<(RegionKey, Region)> {
            map.iter()
                .map(|(key, region)| (*key, region.clone()))
                .collect()
        };
        self.bodies
            .iter()
            .map(|(body, map)| (*body, regions(map)))
            .collect()
    }
}

/// Puts the stamps of `digs` and the regions of `vox` into `active`, for the next save to write beside it.
fn keep(digs: &Digs, vox: &Vox, active: &mut ActiveWorld) {
    let ground = Ground4 {
        stamps: digs.all().to_vec(),
        bodies: vox.all(),
    };
    match to_bytes(&ground) {
        Some(bytes) => active.0.save.ground4 = Some(Arc::new(bytes)),
        None => warn!("the dug ground is too large to save: the last saved ground is kept"),
    }
}

/// Loads the dug ground file of the world that starts, when it has one: its stamps replace those of the
/// world file. A world without one keeps the stamps of its world file, starts with no region, and has
/// them ready for its first save, since the world file no longer holds them.
pub fn load(
    active: Option<ResMut<ActiveWorld>>,
    (dir, unsaved): (Res<SaveDir>, Option<Res<Unsaved>>),
    mut vox: ResMut<Vox>,
    mut digs: ResMut<Digs>,
) {
    *vox = Vox::default();
    let Some(mut active) = active.filter(|_| unsaved.is_none()) else {
        return;
    };
    let read = fs::read(ground_path(&dir.0, &active.0.id)).ok();
    if let Some(ground) = read.and_then(|bytes| from_bytes(&bytes)) {
        digs.set(ground.stamps);
        vox.set(ground.bodies);
    }
    keep(&digs, &vox, &mut active);
}

/// Puts the stamps and the regions into the active world when either changed.
pub fn store(digs: Res<Digs>, vox: Res<Vox>, active: Option<ResMut<ActiveWorld>>) {
    if let Some(mut active) = active {
        keep(&digs, &vox, &mut active);
    }
}
