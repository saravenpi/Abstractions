//! Tests of the world file: it survives toml, and an old file takes defaults.

use super::WorldSave;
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
