//! Tests of where the journey of a guest is kept: one file for each server world.

use std::path::PathBuf;

use super::save::{old_path, remote_path};
use crate::saves::WorldSave;

/// Two servers that run the same seed keep two journeys on this machine, and the file from before the
/// journeys were told apart by server is still named after the seed alone.
#[test]
fn two_servers_of_one_seed_keep_two_journeys() {
    let dir = PathBuf::from("saves").join("worlds");
    let server = |name: &str| WorldSave {
        name: name.to_string(),
        seed: 41,
        ..WorldSave::default()
    };
    let (one, other) = (server("Friends"), server("Strangers"));
    assert_ne!(remote_path(&dir, &one), remote_path(&dir, &other));
    assert_eq!(
        remote_path(&dir, &one),
        remote_path(&dir, &server("Friends"))
    );
    assert!(old_path(&dir, 41).ends_with("journeys/41.toml"));
}
