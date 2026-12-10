//! Tests of a server import of a world dug alone: the dug ground file the game writes reads in the
//! network crate, which keeps its own copy of the format.

use std::fs;
use std::sync::Arc;

use abstractions_net::store::import;
use abstractions_net::wire::RegionLog;

use super::op::{Mode, Op};
use super::rig::{dug, globe, middle};
use super::save::{Bodies, Ground4, to_bytes};
use crate::saves::{Carved, WorldSave, write};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};

/// A region told by its face and leaf, how many cuts it holds and its footprint.
type Outline = ((u8, u32, u32), usize, u64);

/// Returns the dug ground of a world with a hole, a filled box, a level and a crater in one region.
fn ground() -> Ground4 {
    let globe = globe();
    let (mut vox, _) = dug(&globe, &Digs::default());
    let at = (BodyId::default(), middle(&globe));
    let (min, max, mode) = ([60, -90, 60], [62, -88, 62], Mode::Fill(3));
    let level = Op::Level {
        centre: [100, -80, 100],
        radius: 3,
        fill: 2,
    };
    for op in [Op::Box { min, max, mode }, level] {
        vox.carve(&globe, at, op, &Digs::default())
            .expect("far from every edge");
    }
    let stamp = DigStamp {
        planet: BodyId::default(),
        dir: [0.0, 1.0, 0.0],
        radius: 1.2,
        depth: 0.6,
    };
    vox.entry(at.0, at.1).absorb(&[stamp]);
    Ground4 {
        stamps: vec![stamp],
        bodies: vox.all(),
    }
}

/// Returns the outline of every region of `bodies`, counting only the ops with a shape.
fn saved(bodies: &Bodies) -> Vec<Outline> {
    let cuts = |ops: &[Op]| ops.iter().filter(|op| op.shape().is_some()).count();
    let mut out = Vec::new();
    for (_, regions) in bodies {
        for (key, region) in regions {
            out.push(((key.face, key.x, key.y), cuts(&region.ops), region.foot));
        }
    }
    out
}

/// Returns the outline of every log of `logs`.
fn imported(logs: &[RegionLog]) -> Vec<Outline> {
    let outline = |log: &RegionLog| {
        let id = log.region;
        ((id.face, id.x, id.y), log.ops.len(), log.foot)
    };
    logs.iter().map(outline).collect()
}

/// A world saved as the game saves it imports with the stamp of its dug ground file and every region
/// with its cuts, without the crater, and its footprint.
#[test]
fn a_server_imports_the_dug_ground_file() {
    let ground = ground();
    let dir = std::env::temp_dir().join(format!("abstractions-import4-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let save = WorldSave {
        carved: Carved {
            ground4: Some(Arc::new(to_bytes(&ground).expect("a pit is small"))),
            ..Carved::default()
        },
        ..WorldSave::default()
    };
    write(&dir, "pit", &save).unwrap();
    let world = import(&dir.join("pit.toml")).unwrap();
    let want = saved(&ground.bodies);
    assert_eq!(imported(&world.regions), want);
    assert!(want.iter().any(|(_, cuts, _)| *cuts == 3));
    assert_eq!(world.digs.len(), 1);
    assert_eq!(world.digs[0].radius, 1.2);
    let _ = fs::remove_dir_all(&dir);
}
