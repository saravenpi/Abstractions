//! What the server knows of the dug ground, region by region: the base of what this machine still has
//! to send, where what the server sent is noted so it is never sent back, and the newest cuts this
//! machine sent, taken back when the server refuses them.

use std::collections::{HashMap, VecDeque};

use abstractions_net::wire::{CarveOp, Cut, RegionLog};
use bevy::prelude::*;

use super::wire::{from_cut, from_region, to_cut, to_region};
use crate::universe::BodyId;
use crate::world::globe::Face;
use crate::world::vox::{Op, Region, RegionKey, Vox};

/// Most cuts this machine remembers sending, the newest kept: far more than are on their way to the
/// server, the only ones it can still refuse.
const SENT: usize = 1024;

/// What the server knows of the dug ground: how many ops of each region were sent to it or came from
/// it, craters counted, and the footprint it holds.
#[derive(Resource, Debug, Default)]
pub struct CarveSync {
    /// The length of the log and the footprint of each region, as last sent or received.
    known: HashMap<(BodyId, RegionKey), (usize, u64)>,
    /// The newest cuts this machine sent, oldest first, each with its body and its region.
    sent: VecDeque<(BodyId, RegionKey, Op)>,
}

impl CarveSync {
    /// Takes every region of `vox` as known to the server, as it stands.
    pub(super) fn learn(&mut self, vox: &Vox) {
        let known = |(body, key, region): (BodyId, RegionKey, &Region)| {
            ((body, key), (region.ops.len(), region.foot))
        };
        self.known = vox.each().map(known).collect();
        self.sent.clear();
    }

    /// Returns what the server does not know of `vox` yet, in the order to send it, and takes it as
    /// known: each new cut of a region with its footprint, or the footprint alone when only it grew.
    pub(super) fn fresh(&mut self, vox: &Vox) -> Vec<CarveOp> {
        let mut out = Vec::new();
        for (body, key, region) in vox.each() {
            let seen = self.known.entry((body, key)).or_default();
            let from = seen.0.min(region.ops.len());
            let ops = region.ops[from..].iter().copied();
            let cuts: Vec<(Op, Cut)> = ops
                .filter_map(|op| to_cut(op).map(|cut| (op, cut)))
                .collect();
            self.sent
                .extend(cuts.iter().map(|(op, _)| (body, key, *op)));
            let before = out.len();
            let carve = |op| CarveOp {
                body,
                region: to_region(key),
                op,
                foot: region.foot,
            };
            out.extend(cuts.into_iter().map(|(_, cut)| carve(Some(cut))));
            if out.len() == before && region.foot != seen.1 {
                out.push(carve(None));
            }
            *seen = (region.ops.len(), region.foot);
        }
        let over = self.sent.len().saturating_sub(SENT);
        self.sent.drain(..over);
        out
    }

    /// Takes out of `vox` the cuts this machine sent that the server refused, newest first: those the
    /// caps refuse as the newest cut once what the server relayed before its refusal is written in. The
    /// ground then holds what the server keeps, and nothing taken out is sent again.
    pub(super) fn undo(&mut self, vox: &mut Vox) {
        let mut kept = VecDeque::with_capacity(self.sent.len());
        while let Some((body, key, op)) = self.sent.pop_back() {
            if !vox.take_back((body, key), op) {
                kept.push_front((body, key, op));
                continue;
            }
            if let Some(region) = vox.region(body, key) {
                self.known
                    .insert((body, key), (region.ops.len(), region.foot));
            }
        }
        self.sent = kept;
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
