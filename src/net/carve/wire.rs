//! The dug ground between the game and the wire: region keys and ops as the whole numbers the network
//! carries. A crater has no wire form: it travels as the dig stamp it was, and each machine takes it
//! into its regions itself.

use abstractions_net::wire::{Cut, CutMode, RegionId, RegionLog};

use crate::universe::BodyId;
use crate::world::vox::{Mode, Op, Region, RegionKey, Vox};

/// Returns region key `key` as the wire carries it.
pub(crate) fn to_region(key: RegionKey) -> RegionId {
    RegionId {
        face: key.face,
        x: key.x,
        y: key.y,
    }
}

/// Returns the region key the wire carried as `id`.
pub(crate) fn from_region(id: RegionId) -> RegionKey {
    RegionKey {
        face: id.face,
        x: id.x,
        y: id.y,
    }
}

/// Returns `op` as the wire carries it, or nothing for a crater.
pub(crate) fn to_cut(op: Op) -> Option<Cut> {
    match op {
        Op::Box { min, max, mode } => {
            let mode = match mode {
                Mode::Carve => CutMode::Carve,
                Mode::Fill(matter) => CutMode::Fill(matter),
            };
            Some(Cut::Box { min, max, mode })
        }
        Op::Sphere { centre_q4, r_q4 } => Some(Cut::Sphere { centre_q4, r_q4 }),
        Op::Level {
            centre,
            radius,
            fill,
        } => Some(Cut::Level {
            centre,
            radius,
            fill,
        }),
        Op::Crater { .. } => None,
    }
}

/// Returns the op the wire carried as `cut`.
pub(crate) fn from_cut(cut: Cut) -> Op {
    match cut {
        Cut::Box { min, max, mode } => {
            let mode = match mode {
                CutMode::Carve => Mode::Carve,
                CutMode::Fill(matter) => Mode::Fill(matter),
            };
            Op::Box { min, max, mode }
        }
        Cut::Sphere { centre_q4, r_q4 } => Op::Sphere { centre_q4, r_q4 },
        Cut::Level {
            centre,
            radius,
            fill,
        } => Op::Level {
            centre,
            radius,
            fill,
        },
    }
}

/// Returns the log of every region of `vox` as a server stores it: its cuts and its footprint, without
/// its craters.
pub(crate) fn logs(vox: &Vox) -> Vec<RegionLog> {
    let log = |(body, key, region): (BodyId, RegionKey, &Region)| RegionLog {
        body,
        region: to_region(key),
        ops: region.ops.iter().copied().filter_map(to_cut).collect(),
        foot: region.foot,
    };
    vox.each().map(log).collect()
}
