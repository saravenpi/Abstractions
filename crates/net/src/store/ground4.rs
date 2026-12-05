//! The dug ground file of a single-player world, `<id>.ground4.bin` beside its world file, read for an
//! import: its crater stamps and the logs of its dug regions. The game writes its `Ground4` in postcard
//! compressed with zstd, and postcard keeps no names, so the types here follow the game's field for field
//! and variant for variant: `Ground4`, `DigStamp`, `RegionKey`, `Region` and `Op` in `src/world`.

use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;

use super::ground::{FILE_RAW, unpack};
use super::import::ImportDig;
use crate::ids::BodyId;
use crate::wire::{Cut, CutMode, RegionId, RegionLog};

/// Extension of the dug ground file, put in place of the `toml` of the world file.
const EXTENSION: &str = "ground4.bin";

/// One edit of a region as the game saves it: the three cuts of the wire, in their order, then the
/// crater stamps a region took in, which a server does not keep.
#[derive(Debug, Deserialize)]
enum SavedOp {
    /// A box between two lattice points, carved or filled.
    Box {
        /// Low corner.
        min: [i32; 3],
        /// High corner.
        max: [i32; 3],
        /// Carve or fill.
        mode: CutMode,
    },
    /// A sphere carved out, in quarter cells.
    Sphere {
        /// Centre, in quarter cells.
        centre_q4: [i32; 3],
        /// Radius, in quarter cells.
        r_q4: u16,
    },
    /// A column levelled at the height of its centre.
    Level {
        /// Centre of the column on the level height.
        centre: [i32; 3],
        /// Radius of the column, in cells.
        radius: u16,
        /// Material laid under the level.
        fill: u8,
    },
    /// A crater stamp the region took in: each machine takes it in again from the dig stamps, so its
    /// fields are read past and never used.
    #[allow(dead_code)]
    Crater {
        /// Unit direction of the centre from the centre of the planet.
        dir: [f64; 3],
        /// Radius along the surface, in metres.
        radius: f32,
        /// Depth at the centre, in metres.
        depth: f32,
    },
}

/// A region as the game saves it: its ops, oldest first, and the brick columns it draws.
#[derive(Debug, Deserialize)]
struct SavedRegion {
    /// The ops, oldest first.
    ops: Vec<SavedOp>,
    /// The brick columns it draws.
    foot: u64,
}

/// What the dug ground file holds.
#[derive(Debug, Deserialize)]
pub(super) struct Ground4 {
    /// The crater stamps of every body.
    stamps: Vec<ImportDig>,
    /// The regions of each body.
    bodies: Vec<(BodyId, Vec<(RegionId, SavedRegion)>)>,
}

impl SavedOp {
    /// Returns the op as the cut the wire carries, or nothing for a crater.
    fn cut(self) -> Option<Cut> {
        match self {
            SavedOp::Box { min, max, mode } => Some(Cut::Box { min, max, mode }),
            SavedOp::Sphere { centre_q4, r_q4 } => Some(Cut::Sphere { centre_q4, r_q4 }),
            SavedOp::Level {
                centre,
                radius,
                fill,
            } => Some(Cut::Level {
                centre,
                radius,
                fill,
            }),
            SavedOp::Crater { .. } => None,
        }
    }
}

impl Ground4 {
    /// Returns the crater stamps, and the log of every region as a server keeps it: its valid cuts
    /// without its craters, and its footprint.
    pub(super) fn split(self) -> (Vec<ImportDig>, Vec<RegionLog>) {
        let log = |body: BodyId, (region, saved): (RegionId, SavedRegion)| RegionLog {
            body,
            region,
            ops: saved
                .ops
                .into_iter()
                .filter_map(SavedOp::cut)
                .filter(Cut::valid)
                .collect(),
            foot: saved.foot,
        };
        let logs = self
            .bodies
            .into_iter()
            .flat_map(|(body, regions)| regions.into_iter().map(move |region| log(body, region)))
            .collect();
        (self.stamps, logs)
    }
}

/// Returns the dug ground file beside the world file at `path`, nothing when there is none, or an error
/// when it is damaged.
pub(super) fn read(path: &Path) -> io::Result<Option<Ground4>> {
    match fs::read(path.with_extension(EXTENSION)) {
        Ok(bytes) => unpack(&bytes, FILE_RAW).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
