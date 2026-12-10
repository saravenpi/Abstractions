//! Tests of the world file: it survives toml, and an old file takes defaults.

use super::{Carved, WorldSave};
use crate::render::DayClock;

/// A save survives a trip through toml unchanged.
#[test]
fn round_trips_through_toml() {
    let save = WorldSave {
        name: "Isle \"one\"".to_string(),
        seed: 123_456_789_012_345_678,
        position: Some([1.5, -2.25, 30.0]),
        yaw: 0.5,
        pitch: -0.25,
        day_phase: 0.75,
        play_seconds: 5025.5,
        created: 1_700_000_000,
        last_played: 1_700_000_500,
        ..WorldSave::default()
    };
    let text = toml::to_string(&save).unwrap();
    assert_eq!(toml::from_str::<WorldSave>(&text).unwrap(), save);
}

/// An old file with few keys still loads, and the rest take defaults.
#[test]
fn partial_file_takes_defaults() {
    let save: WorldSave = toml::from_str("name = \"Old\"\nseed = 7\n").unwrap();
    assert_eq!(save.seed, 7);
    assert_eq!(save.position, None);
    assert_eq!(save.day_phase, DayClock::default().phase);
}

/// The felled trees sit flat in the file under their old key, and a file written before the group
/// existed loads into it.
#[test]
fn the_carved_group_sits_flat_in_the_file() {
    let save = WorldSave {
        carved: Carved {
            felled: vec!["7:1".to_string()],
            ..Carved::default()
        },
        ..WorldSave::default()
    };
    let text = toml::to_string(&save).unwrap();
    assert!(text.contains("felled = "), "{text}");
    assert!(!text.contains("carved"), "{text}");
    assert_eq!(toml::from_str::<WorldSave>(&text).unwrap(), save);
    let old: WorldSave = toml::from_str("name = \"Old\"\nfelled = [\"7:1\"]\n").unwrap();
    assert_eq!(old.carved.felled, ["7:1"]);
}
