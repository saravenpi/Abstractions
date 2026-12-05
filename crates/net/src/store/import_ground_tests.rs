//! Tests of importing the dug ground file the game writes beside a world file: its stamps and the cuts
//! of its regions come across, its craters stay behind, and a damaged file is refused.

use std::fs;
use std::path::PathBuf;

use serde::Serialize;

use super::file_tests::scratch;
use super::{import, pack};
use crate::ids::BodyId;
use crate::wire::{Cut, CutMode, RegionId, RegionLog};

/// An op as the game saves it, its variants and fields in the game's order.
#[derive(Serialize)]
enum Op {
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
    /// A crater stamp the region took in.
    Crater {
        /// Unit direction of the centre.
        dir: [f64; 3],
        /// Radius along the surface, in metres.
        radius: f32,
        /// Depth at the centre, in metres.
        depth: f32,
    },
}

/// A crater stamp as the game saves it: planet, direction, radius and depth.
type Stamp = (BodyId, [f64; 3], f32, f32);

/// The dug ground file as the game saves it: the stamps, then each body with its regions, each region
/// its ops and its footprint.
type Ground4 = (Vec<Stamp>, Vec<(BodyId, Vec<(RegionId, (Vec<Op>, u64))>)>);

/// A world file holding one crater stamp of radius 1.85 m, as a game of 0.17 wrote it.
const WORLD: &str =
    "name = \"Pit\"\nseed = 5\n\n[[digs]]\ndir = [0.0, 1.0, 0.0]\nradius = 1.85\ndepth = 0.48\n";

/// The three cuts the test saves, as the game saves them and as the wire carries them.
fn cuts() -> ([Op; 3], [Cut; 3]) {
    let (min, max, centre_q4, r_q4) = ([60, -90, 60], [62, -88, 62], [160, -320, 256], 12);
    let (centre, radius, fill) = ([100, -80, 100], 3, 2);
    let ops = [
        Op::Box {
            min,
            max,
            mode: CutMode::Fill(3),
        },
        Op::Sphere { centre_q4, r_q4 },
        Op::Level {
            centre,
            radius,
            fill,
        },
    ];
    let wire = [
        Cut::Box {
            min,
            max,
            mode: CutMode::Fill(3),
        },
        Cut::Sphere { centre_q4, r_q4 },
        Cut::Level {
            centre,
            radius,
            fill,
        },
    ];
    (ops, wire)
}

/// Writes the world file in a new folder named after `test`, with `ground` beside it as its dug ground
/// file, and returns the path of the world file.
fn written(test: &str, ground: &[u8]) -> PathBuf {
    let dir = scratch(test);
    let path = dir.join("pit.toml");
    fs::write(&path, WORLD).unwrap();
    fs::write(dir.join("pit.ground4.bin"), ground).unwrap();
    path
}

/// The stamps of the dug ground file replace those of the world file, and each region comes across
/// with its cuts and its footprint, without its craters.
#[test]
fn imports_the_dug_ground_file() {
    let body = BodyId::default();
    let (dir, radius, depth) = ([0.0, 0.0, 1.0], 2.5, 0.75);
    let crater = Op::Crater { dir, radius, depth };
    let region = RegionId {
        face: 2,
        x: 7,
        y: 9,
    };
    let ([boxed, sphere, level], wire) = cuts();
    let ops = vec![boxed, crater, sphere, level];
    let ground: Ground4 = (
        vec![(body, dir, radius, depth)],
        vec![(body, vec![(region, (ops, 0b101))])],
    );
    let path = written("import-ground4", &pack(&ground).unwrap());
    let world = import(&path).unwrap();
    assert_eq!(world.digs.len(), 1);
    assert_eq!(
        (world.digs[0].radius, world.digs[0].dir),
        (radius, [0.0, 0.0, 1.0])
    );
    let ops = wire.to_vec();
    let log = RegionLog {
        body,
        region,
        ops,
        foot: 0b101,
    };
    assert_eq!(world.regions, vec![log]);
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

/// A world without a dug ground file keeps the stamps of its world file and has no region; a damaged
/// dug ground file is refused, not taken as no dug ground.
#[test]
fn falls_back_to_the_world_file_and_refuses_damage() {
    let path = written("import-ground4-none", b"");
    fs::remove_file(path.with_extension("ground4.bin")).unwrap();
    let world = import(&path).unwrap();
    assert_eq!(world.digs.len(), 1);
    assert_eq!(world.digs[0].radius, 1.85);
    assert!(world.regions.is_empty());
    fs::write(path.with_extension("ground4.bin"), b"not zstd").unwrap();
    assert!(import(&path).is_err());
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}
