//! Tests of the field guide of a guest: the animals met in a server world are still known after
//! leaving and joining again, and two servers that run the same seed keep two guides.

use super::kept::{path, read, write};
use crate::life::SpeciesId;
use crate::saves::{WorldSave, server_key};

/// Returns the world a guest gets from a server named `name` that runs seed 41.
fn joined(name: &str) -> WorldSave {
    WorldSave {
        name: name.to_string(),
        seed: 41,
        ..WorldSave::default()
    }
}

/// A guest who met two animals, left and joins again reads the same two from the file of the
/// machine, though the world the server sends holds none; a server never joined has no file.
#[test]
fn a_guest_who_comes_back_still_knows_the_animals_met() {
    let dir = std::env::temp_dir().join(format!("abstractions-guide-{}", std::process::id()));
    let worlds = dir.join("worlds");
    let species = |index: u16| SpeciesId { planet: 7, index };
    let met = vec![species(1), species(4)];
    let file = path(&worlds, &joined("Friends"));
    write(&file, &met).expect("the guide is written");
    let again = joined("Friends");
    assert!(again.seen.is_empty());
    assert_eq!(read(&path(&worlds, &again)), Some(met));
    assert_eq!(read(&path(&worlds, &joined("Strangers"))), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The key of a server world tells two servers of one seed apart, and is the same every time.
#[test]
fn two_servers_of_one_seed_have_two_keys() {
    let (one, other) = (
        server_key(&joined("Friends")),
        server_key(&joined("Strangers")),
    );
    assert_ne!(one, other);
    assert_eq!(one, server_key(&joined("Friends")));
    assert!(one.starts_with("41-"));
}
