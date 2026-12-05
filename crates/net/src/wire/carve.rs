//! Dug ground on the reliable wire: the cuts of the voxel regions, in whole numbers only, so the same
//! cuts in the same order give the same ground on every machine. The server stores and relays them and
//! never builds ground.

use serde::{Deserialize, Serialize};

use crate::ids::BodyId;

/// Most cuts the server keeps in the log of one region.
pub const REGION_OPS_MAX: usize = 4096;

/// Most cuts and regions the server keeps for one world.
pub const WORLD_OPS_MAX: usize = 262_144;

/// Most bytes of one [`super::ServerMsg::Regions`] batch, compressed.
pub const REGIONS_BATCH: usize = 64 << 10;

/// Most bytes a [`super::ServerMsg::Regions`] batch may hold once decompressed.
pub const REGIONS_RAW: usize = 1 << 20;

/// Faces of the cube a region lies on.
const FACES: u8 = 6;

/// Farthest a cut may lie from the low corner of its region along the ground, in cells: its own region
/// and the regions around it.
const SPAN: i32 = 512;

/// Farthest a cut may lie from sea level, in cells.
const HEIGHT: i32 = 1 << 20;

/// Most cells one cut spans along an axis, and the largest radius of a cut, in cells.
const REACH: i32 = 128;

/// The name of a region: a face of the cube of its body and a leaf of that face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RegionId {
    /// Index of the face, 0 to 5.
    pub face: u8,
    /// Column of the leaf on its face.
    pub x: u32,
    /// Row of the leaf on its face.
    pub y: u32,
}

/// Whether a box takes ground away or puts it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CutMode {
    /// Takes the ground inside the box away.
    Carve,
    /// Fills the box with solid ground of this material.
    Fill(u8),
}

/// One cut of a region, in lattice cells counted from the low corner of the region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cut {
    /// A box between two lattice points, carved or filled.
    Box {
        /// Low corner.
        min: [i32; 3],
        /// High corner.
        max: [i32; 3],
        /// Carve or fill.
        mode: CutMode,
    },
    /// A sphere carved out. Its centre and radius are in quarter cells.
    Sphere {
        /// Centre, in quarter cells.
        centre_q4: [i32; 3],
        /// Radius, in quarter cells.
        r_q4: u16,
    },
    /// A column levelled at the height of its centre: carved above, filled with `fill` under.
    Level {
        /// Centre of the column on the level height.
        centre: [i32; 3],
        /// Radius of the column, in cells.
        radius: u16,
        /// Material laid under the level.
        fill: u8,
    },
}

/// Returns true when lattice point `p` lies where a cut of a region may.
fn near(p: [i32; 3]) -> bool {
    p[0].abs() <= SPAN && p[2].abs() <= SPAN && p[1].abs() <= HEIGHT
}

impl Cut {
    /// Returns true when the cut lies near its region and is no larger than a cut may be: what a
    /// server checks before it stores and relays one.
    pub fn valid(&self) -> bool {
        match *self {
            Cut::Box { min, max, .. } => {
                let fits = |i: usize| min[i] <= max[i] && max[i].saturating_sub(min[i]) <= REACH;
                (0..3).all(fits) && near(min) && near(max)
            }
            Cut::Sphere { centre_q4, r_q4 } => {
                let size = (1..=REACH * 4).contains(&i32::from(r_q4));
                size && near(centre_q4.map(|c| c.div_euclid(4)))
            }
            Cut::Level { centre, radius, .. } => {
                (1..=REACH).contains(&i32::from(radius)) && near(centre)
            }
        }
    }
}

/// A change of one region of a body by a player: a cut written into its log, the brick columns it now
/// draws, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarveOp {
    /// Body the region is on.
    pub body: BodyId,
    /// The region.
    pub region: RegionId,
    /// The cut added to the log of the region, or nothing when only its footprint grew.
    pub op: Option<Cut>,
    /// The brick columns the region draws, bit `x * 8 + z` for column `(x, z)`: added to those it has.
    pub foot: u64,
}

impl CarveOp {
    /// Returns true when the region is on a face of the cube and the cut, if any, is valid.
    pub fn valid(&self) -> bool {
        self.region.face < FACES && self.op.as_ref().is_none_or(Cut::valid)
    }
}

/// The log of one region of a body, or a part of it: what a server stores and sends after joining.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionLog {
    /// Body the region is on.
    pub body: BodyId,
    /// The region.
    pub region: RegionId,
    /// The cuts, oldest first.
    pub ops: Vec<Cut>,
    /// The brick columns the region draws.
    pub foot: u64,
}

/// Why a server refuses a cut. New reasons are added at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CarveRefusal {
    /// The log of the region holds [`REGION_OPS_MAX`] cuts.
    Region,
    /// The world holds [`WORLD_OPS_MAX`] cuts and regions.
    World,
}

/// Returns why a region whose log holds `region` cuts takes no more, in a world that holds `world` cuts
/// and regions, or nothing while it does. The game asks before it digs and the server before it stores.
pub fn worn(region: usize, world: usize) -> Option<CarveRefusal> {
    if region >= REGION_OPS_MAX {
        Some(CarveRefusal::Region)
    } else if world >= WORLD_OPS_MAX {
        Some(CarveRefusal::World)
    } else {
        None
    }
}
