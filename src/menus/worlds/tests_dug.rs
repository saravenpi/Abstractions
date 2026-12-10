//! The dug ground of a saved world survives the operations of the worlds menu.

use std::fs;

use super::ops::{duplicate, rename};
use super::tests::{scratch, world};
use crate::saves::{ground_path, list, write};
use crate::universe::BodyId;
use crate::world::digs::DigStamp;

/// A world of 0.17 keeps its craters through a rename, and a duplicate takes the dug ground file.
#[test]
fn rename_and_duplicate_keep_dug_ground() {
    let dir = scratch("dug");
    let mut isle = world(&dir, "Isle", 1, 10);
    let stamp = DigStamp {
        planet: BodyId::default(),
        dir: [0.0, 1.0, 0.0],
        radius: 1.5,
        depth: 0.4,
    };
    isle.save.carved.digs = vec![stamp];
    write(&dir, &isle.id, &isle.save).unwrap();
    assert_eq!(rename(&dir, &mut isle, "Atoll", &[]), Ok(()));
    let renamed = list(&dir).into_iter().find(|w| w.id == isle.id).unwrap();
    assert_eq!(renamed.save.carved.digs, [stamp]);
    fs::write(ground_path(&dir, &isle.id), b"dug").unwrap();
    let copy = duplicate(&dir, &isle, &["Atoll"]).unwrap();
    assert_eq!(fs::read(ground_path(&dir, &copy.id)).unwrap(), b"dug");
    let _ = fs::remove_dir_all(&dir);
}
