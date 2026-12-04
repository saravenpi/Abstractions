//! Tests of saving the dug ground: the stamps and the regions come back as they went, beside the world
//! file and never inside it.

use std::fs;

use super::rig::{dug, globe};
use super::save::{Ground4, from_bytes, to_bytes};
use super::store::Vox;
use crate::saves::{WorldSave, ground_path, write};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};

/// The dug ground goes through its bytes and through a world written to disk unchanged, its stamps
/// stay out of the world file, and the regions put back give the same footprints to cut.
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
    let save = WorldSave {
        digs: vec![stamp],
        ground4: Some(std::sync::Arc::new(bytes)),
        ..WorldSave::default()
    };
    write(&dir, "pit", &save).unwrap();
    let read = fs::read(ground_path(&dir, "pit")).unwrap();
    assert_eq!(from_bytes(&read), Some(ground));
    let text = fs::read_to_string(dir.join("pit.toml")).unwrap();
    assert!(!text.contains("digs"));
    let _ = fs::remove_dir_all(&dir);
}
