//! Tests of saving the dug ground: the stamps and the regions come back as they went, beside the world
//! file and never inside it, compressed, and a save encodes them only when they changed.

use std::fs;

use abstractions_net::wire::encode;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::rig::{dug, globe, middle};
use super::save::{Encoded, Ground4, Kept, from_bytes, to_bytes};
use super::store::Vox;
use crate::saves::{Carved, WorldSave, ground_path, write};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};

/// Returns a world that carries `stamp` and the dug ground `bytes`.
fn carved_save(stamp: DigStamp, bytes: Vec<u8>) -> WorldSave {
    let carved = Carved {
        digs: vec![stamp],
        ground4: Some(std::sync::Arc::new(bytes)),
        ..Carved::default()
    };
    WorldSave {
        carved,
        ..WorldSave::default()
    }
}

/// The dug ground goes through its bytes and through a world written to disk unchanged, its stamps
/// stay in the world file too, so a rename from the menu keeps them, and the regions put back give
/// the same footprints to cut.
#[test]
fn ground4_roundtrip() {
    let globe = globe();
    let (vox, _) = dug(&globe, &Digs::default());
    let stamp = DigStamp {
        planet: BodyId::default(),
        dir: [0.0, 1.0, 0.0],
        radius: 1.2,
        depth: 0.6,
    };
    let ground = Ground4 {
        stamps: vec![stamp],
        bodies: vox.all(),
    };
    let bytes = to_bytes(&ground).expect("a pit is small");
    assert_eq!(from_bytes(&bytes), Some(ground.clone()));
    let mut back = Vox::default();
    back.set(ground.bodies.clone());
    assert_eq!(back, vox);
    let dir = std::env::temp_dir().join(format!("abstractions-ground4-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write(&dir, "pit", &carved_save(stamp, bytes)).unwrap();
    let read = fs::read(ground_path(&dir, "pit")).unwrap();
    assert_eq!(from_bytes(&read), Some(ground));
    let text = fs::read_to_string(dir.join("pit.toml")).unwrap();
    assert!(text.contains("digs"));
    let _ = fs::remove_dir_all(&dir);
}

/// The file is compressed: its bytes are not the plain ones. A plain file of a development build
/// still reads, and damaged bytes read as nothing.
#[test]
fn ground4_is_compressed_and_reads_the_plain_form() {
    let (vox, _) = dug(&globe(), &Digs::default());
    let ground = Ground4 {
        stamps: Vec::new(),
        bodies: vox.all(),
    };
    let bytes = to_bytes(&ground).expect("a pit is small");
    let plain = encode(&ground).expect("a pit is small");
    assert_ne!(bytes, plain);
    assert_eq!(from_bytes(&plain), Some(ground));
    assert_eq!(from_bytes(&bytes[..bytes.len() / 2]), None);
}

/// Returns the bytes a capture puts into a save of `world`, nothing when it leaves the save alone.
fn captured(world: &mut World) -> Option<std::sync::Arc<Vec<u8>>> {
    let record = |mut kept: Kept| {
        let mut save = WorldSave::default();
        kept.record(&mut save);
        save.carved.ground4
    };
    world.run_system_once(record).expect("the capture runs")
}

/// A capture encodes the dug ground the first time and when it changed since the capture before,
/// and not in between.
#[test]
fn a_capture_encodes_changed_ground_once() {
    let globe = globe();
    let (vox, _) = dug(&globe, &Digs::default());
    let mut world = World::new();
    world.insert_resource(Digs::default());
    world.insert_resource(vox.clone());
    world.init_resource::<Encoded>();
    let bytes = captured(&mut world).expect("ground never encoded is encoded");
    let ground = from_bytes(&bytes).expect("the bytes read");
    assert_eq!(ground.bodies, vox.all());
    assert_eq!(captured(&mut world), None);
    let at = (BodyId::default(), middle(&globe));
    world.resource_mut::<Vox>().push(at, None, 1);
    assert!(captured(&mut world).is_some());
    assert_eq!(captured(&mut world), None);
}
