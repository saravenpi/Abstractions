//! Tests of the ground in the world files: what lies is written beside the world file and read
//! back when the server starts again, and a world from before the ground has none. The dug regions
//! go beside it too, compressed.

use std::fs;

use super::file_tests::scratch;
use super::{GROUND_FILE, REGIONS_FILE, World, load_or_create, pack, save, unpack};
use crate::ground::tests::thing;
use crate::ids::BodyId;
use crate::wire::{Cut, HEAP, RegionId, RegionLog, TOOL};

/// The things on the ground survive a save and a load, as a server that stops and starts again
/// finds them, and a folder without the ground file loads an empty ground.
#[test]
fn the_ground_survives_a_restart() {
    let dir = scratch("ground");
    let world = World {
        ground: vec![thing(TOOL, 1, 1.2, 0.0), thing(HEAP, 2, 4.0, 3.0)],
        ..World::default()
    };
    save(&dir, &world).unwrap();
    assert!(dir.join(GROUND_FILE).exists());
    let back = load_or_create(&dir, "ignored").unwrap();
    assert_eq!(back.ground, world.ground);
    fs::remove_file(dir.join(GROUND_FILE)).unwrap();
    assert!(load_or_create(&dir, "ignored").unwrap().ground.is_empty());
    fs::remove_dir_all(dir).unwrap();
}

/// Returns the log of a pit: a region of the default body with `ops` spheres dug one under the other.
fn pit(ops: i32) -> RegionLog {
    let sphere = |i: i32| Cut::Sphere {
        centre_q4: [250 + (i * 7) % 13, -8 - 3 * i, 262 - (i * 5) % 11],
        r_q4: 10 + (i % 3) as u16,
    };
    let region = RegionId {
        face: 3,
        x: 65_536,
        y: 65_540,
    };
    RegionLog {
        body: BodyId::default(),
        region,
        ops: (0..ops).map(sphere).collect(),
        foot: 0x0000_001c_1c1c_0000,
    }
}

/// The dug regions go through zstd and back unchanged, alone and beside the world file, a pit of 30
/// spheres stays under 1 KB, and bytes damaged or past the cap once decompressed are refused.
#[test]
fn zstd_roundtrip_and_budget() {
    let regions = vec![pit(30), pit(4)];
    let bytes = pack(&regions[..1]).unwrap();
    assert!(bytes.len() < 1024, "{} bytes", bytes.len());
    let back: Vec<RegionLog> = unpack(&bytes, 1 << 20).unwrap();
    assert_eq!(back, regions[..1]);
    assert!(unpack::<Vec<RegionLog>>(&bytes, 16).is_err());
    assert!(unpack::<Vec<RegionLog>>(&bytes[..bytes.len() / 2], 1 << 20).is_err());
    let dir = scratch("regions");
    let world = World {
        regions: regions.clone(),
        ..World::default()
    };
    save(&dir, &world).unwrap();
    assert!(dir.join(REGIONS_FILE).exists());
    assert_eq!(load_or_create(&dir, "ignored").unwrap().regions, regions);
    fs::remove_file(dir.join(REGIONS_FILE)).unwrap();
    let bare = load_or_create(&dir, "ignored").unwrap();
    assert!(bare.regions.is_empty());
    fs::remove_dir_all(dir).unwrap();
}
