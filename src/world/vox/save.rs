//! Saving the dug ground: the crater stamps and the regions of every body in `<world>.ground4.bin`
//! beside the world file, in postcard compressed with zstd, which the saves write atomically. A world
//! file from before keeps its stamps in its TOML; they load from there until the next save writes them
//! here. The bytes are made when a world is captured for a save, not on each change.

use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

use abstractions_net::store::{pack, unpack};
use abstractions_net::wire::decode;
use bevy::ecs::change_detection::Tick;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::key::RegionKey;
use super::region::Region;
use super::store::Vox;
use crate::saves::{ActiveWorld, SaveDir, Unsaved, WorldSave, ground_path};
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

/// Most bytes the dug ground file may hold once decompressed: far above a world dug to its cap.
const RAW: usize = 64 << 20;

/// The change ticks of the stamps and of the regions when they were last encoded for a save: nothing
/// before the first time.
#[derive(Resource, Debug, Default)]
pub struct Encoded(pub(super) Option<(Tick, Tick)>);

/// Returns `ground` as the bytes of its file: postcard compressed with zstd.
pub fn to_bytes(ground: &Ground4) -> Option<Vec<u8>> {
    pack(ground).ok()
}

/// Returns the dug ground the bytes of a file hold, or nothing when they are damaged. A file of a
/// development build of 0.17, postcard behind its length and not compressed, still reads.
pub fn from_bytes(bytes: &[u8]) -> Option<Ground4> {
    let plain = || decode::<Ground4>(bytes, usize::MAX).ok().flatten();
    unpack(bytes, RAW)
        .ok()
        .or_else(|| plain().map(|(ground, _)| ground))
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

/// The dug ground as a save takes it: encoded when a world is captured, and only when it changed
/// since the capture before, never on each stroke of the pick.
#[derive(SystemParam)]
pub struct Kept<'w> {
    /// The crater stamps.
    digs: Option<Res<'w, Digs>>,
    /// The regions.
    vox: Option<Res<'w, Vox>>,
    /// What was last encoded.
    encoded: Option<ResMut<'w, Encoded>>,
    /// Present while the world lives on a server, which keeps its dug ground itself.
    unsaved: Option<Res<'w, Unsaved>>,
}

impl Kept<'_> {
    /// Puts the stamps and the regions into `save`, for its writer to write beside the world file,
    /// when either changed since the last time. Ground too large to encode leaves the last one kept.
    pub fn record(&mut self, save: &mut WorldSave) {
        let (Some(digs), Some(vox)) = (self.digs.as_ref(), self.vox.as_ref()) else {
            return;
        };
        let now = Some((digs.last_changed(), vox.last_changed()));
        let encoded = self.encoded.as_deref_mut().filter(|last| last.0 != now);
        let Some(encoded) = encoded.filter(|_| self.unsaved.is_none()) else {
            return;
        };
        let ground = Ground4 {
            stamps: digs.all().to_vec(),
            bodies: vox.all(),
        };
        match to_bytes(&ground) {
            Some(bytes) => save.carved.ground4 = Some(Arc::new(bytes)),
            None => warn!("the dug ground is too large to save: the last saved ground is kept"),
        }
        encoded.0 = now;
    }
}

/// Loads the dug ground file of the world that starts, when it has one: its stamps replace those of the
/// world file. A world without one keeps the stamps of its world file and starts with no region. Either
/// way the regions changed, so the first save writes the ground: the world file no longer holds the
/// stamps. A world that lives on a server is left alone: the server sends its dug ground.
pub fn load(
    active: Option<Res<ActiveWorld>>,
    (dir, unsaved): (Res<SaveDir>, Option<Res<Unsaved>>),
    (mut vox, mut digs): (ResMut<Vox>, ResMut<Digs>),
) {
    if unsaved.is_some() {
        return;
    }
    *vox = Vox::default();
    let Some(active) = active else {
        return;
    };
    let read = fs::read(ground_path(&dir.0, &active.0.id)).ok();
    if let Some(ground) = read.and_then(|bytes| from_bytes(&bytes)) {
        digs.set(ground.stamps);
        vox.set(ground.bodies);
    }
}
