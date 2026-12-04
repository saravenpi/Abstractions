//! What the server knows of the dug ground, region by region: the base of what this machine still has
//! to send, and where what the server sent is noted so it is never sent back.

use std::collections::HashMap;

use abstractions_net::wire::{CarveOp, Cut, RegionLog};
use bevy::prelude::*;

use super::wire::{from_cut, from_region, to_cut, to_region};
use crate::universe::BodyId;
use crate::world::globe::Face;
use crate::world::vox::{Region, RegionKey, Vox};

/// What the server knows of the dug ground: how many ops of each region were sent to it or came from
/// it, craters counted, and the footprint it holds.
#[derive(Resource, Debug, Default)]
pub struct CarveSync {
    /// The length of the log and the footprint of each region, as last sent or received.
    known: HashMap<(BodyId, RegionKey), (usize, u64)>,
}

impl CarveSync {
    /// Takes every region of `vox` as known to the server, as it stands.
    pub(super) fn learn(&mut self, vox: &Vox) {
        let known = |(body, key, region): (BodyId, RegionKey, &Region)| {
            ((body, key), (region.ops.len(), region.foot))
        };
        self.known = vox.each().map(known).collect();
    }

    /// Returns what the server does not know of `vox` yet, in the order to send it, and takes it as
    /// known: each new cut of a region with its footprint, or the footprint alone when only it grew.
    pub(super) fn fresh(&mut self, vox: &Vox) -> Vec<CarveOp> {
        let mut out = Vec::new();
        for (body, key, region) in vox.each() {
            let seen = self.known.entry((body, key)).or_default();
            let from = seen.0.min(region.ops.len());
            let cuts = region.ops[from..].iter().copied().filter_map(to_cut);
            let before = out.len();
            let carve = |op| CarveOp {
                body,
                region: to_region(key),
                op,
                foot: region.foot,
            };
            out.extend(cuts.map(|cut| carve(Some(cut))));
            if out.len() == before && region.foot != seen.1 {
                out.push(carve(None));
            }
            *seen = (region.ops.len(), region.foot);
        }
        out
    }

    /// Writes the valid cuts of `log`, which the server sent, into `vox` and takes its region as known.
    pub(super) fn take(&mut self, vox: &mut Vox, log: &RegionLog) {
        if usize::from(log.region.face) >= Face::ALL.len() {
            return;
        }
        let at = (log.body, from_region(log.region));
        let cuts = log.ops.iter().filter(|cut| cut.valid());
        vox.push(at, cuts.copied().map(from_cut), log.foot);
        if let Some(region) = vox.region(at.0, at.1) {
            self.known.insert(at, (region.ops.len(), region.foot));
        }
    }
}

/// Returns `carve` as the part of a log it is: one cut or none, and the footprint.
pub(super) fn part(carve: &CarveOp) -> RegionLog {
    RegionLog {
        body: carve.body,
        region: carve.region,
        ops: carve.op.into_iter().collect::<Vec<Cut>>(),
        foot: carve.foot,
    }
}
