//! The dug voxel ground kept by the room: the log of each region, stored and relayed as players cut,
//! never built. A cut past the caps is refused and its player told why. A player who joins gets every
//! log in compressed batches.

use std::collections::HashMap;

use super::Room;
use crate::host::{ConnId, Outbox};
use crate::ids::BodyId;
use crate::store::pack;
use crate::wire::{
    CarveOp, CarveRefusal, Cut, REGIONS_BATCH, RegionId, RegionLog, ServerMsg, worn,
};

/// Most cuts in one batch of logs: at 33 bytes a cut at most, half of [`REGIONS_BATCH`].
const BATCH_OPS: usize = 1024;

/// Most logs, or parts of logs, in one batch: their heads stay under a quarter of [`REGIONS_BATCH`].
const BATCH_LOGS: usize = 256;

/// The logs of the dug regions of the world.
#[derive(Debug, Default)]
pub(super) struct Carved {
    /// The log of each region, in the order the regions started.
    pub(super) logs: Vec<RegionLog>,
    /// Where the log of each region is in `logs`.
    index: HashMap<(BodyId, RegionId), usize>,
    /// The cuts of all the logs together.
    total: usize,
}

impl Carved {
    /// Returns the logs of a saved world, those of one region joined into one.
    pub(super) fn new(saved: Vec<RegionLog>) -> Self {
        let mut carved = Self::default();
        for log in saved {
            let at = carved.entry(log.body, log.region);
            carved.total += log.ops.len();
            carved.logs[at].ops.extend(log.ops);
            carved.logs[at].foot |= log.foot;
        }
        carved
    }

    /// Returns where the log of `region` of `body` is, started empty when the region is new.
    fn entry(&mut self, body: BodyId, region: RegionId) -> usize {
        let next = self.logs.len();
        let at = *self.index.entry((body, region)).or_insert(next);
        if at == next {
            let (ops, foot) = (Vec::new(), 0);
            self.logs.push(RegionLog {
                body,
                region,
                ops,
                foot,
            });
        }
        at
    }

    /// Returns why `carve` is not kept, or nothing when it is: a cut needs room in the log of its
    /// region and in the world, and a region that starts needs room in the world.
    fn refusal(&self, carve: &CarveOp) -> Option<CarveRefusal> {
        let known = self.index.get(&(carve.body, carve.region));
        let world = self.total + self.logs.len();
        match (known, carve.op) {
            (Some(at), Some(_)) => worn(self.logs[*at].ops.len(), world),
            (Some(_), None) => None,
            (None, _) => worn(0, world),
        }
    }

    /// Writes `carve` into the log of its region and returns true when it changed anything.
    fn push(&mut self, carve: CarveOp) -> bool {
        let at = self.entry(carve.body, carve.region);
        let log = &mut self.logs[at];
        let grown = log.foot | carve.foot != log.foot;
        log.foot |= carve.foot;
        log.ops.extend(carve.op);
        self.total += usize::from(carve.op.is_some());
        grown || carve.op.is_some()
    }
}

/// Returns `log` in parts of at most [`BATCH_OPS`] cuts that each carry its footprint: one part without
/// a cut for a log without one.
fn parts(log: &RegionLog) -> Vec<RegionLog> {
    let part = |ops: &[Cut]| RegionLog {
        body: log.body,
        region: log.region,
        ops: ops.to_vec(),
        foot: log.foot,
    };
    if log.ops.is_empty() {
        return vec![part(&[])];
    }
    log.ops.chunks(BATCH_OPS).map(part).collect()
}

/// Returns `logs` cut into batches of at most [`BATCH_OPS`] cuts and [`BATCH_LOGS`] parts of logs.
fn batches(logs: &[RegionLog]) -> Vec<Vec<RegionLog>> {
    let mut all: Vec<Vec<RegionLog>> = Vec::new();
    let mut ops = 0;
    for part in logs.iter().flat_map(parts) {
        let full = all.last().is_none_or(|batch| batch.len() >= BATCH_LOGS);
        if full || ops + part.ops.len() > BATCH_OPS {
            all.push(Vec::new());
            ops = 0;
        }
        ops += part.ops.len();
        if let Some(batch) = all.last_mut() {
            batch.push(part);
        }
    }
    all
}

impl Room {
    /// Stores a valid cut of a joined player within the caps and tells the other players, or tells
    /// the player why it is not kept. A carve that changes nothing is not told.
    pub(super) fn carve(&mut self, conn: ConnId, carve: CarveOp, out: &mut Outbox) {
        if self.seat_of(conn).is_none() || !carve.valid() {
            return;
        }
        if let Some(why) = self.carved.refusal(&carve) {
            out.send(conn, ServerMsg::CarveRefused(why));
            return;
        }
        if self.carved.push(carve) {
            self.dirty = true;
            self.send_others(conn, &ServerMsg::Carve(carve), out);
        }
    }

    /// Sends the logs of the dug regions to `conn` in compressed batches of at most
    /// [`REGIONS_BATCH`] bytes. The bounds of a batch keep it under that size.
    pub(in crate::room) fn tell_regions(&self, conn: ConnId, out: &mut Outbox) {
        for batch in batches(&self.carved.logs) {
            match pack(&batch) {
                Ok(bytes) if bytes.len() <= REGIONS_BATCH => {
                    out.send(conn, ServerMsg::Regions(bytes));
                }
                _ => {}
            }
        }
    }
}
