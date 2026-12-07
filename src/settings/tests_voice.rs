//! Tests of the voice settings: the default keys, and the volume and mute of each player.

use bevy::prelude::KeyCode;

use super::voice::PEER_MAX;
use super::{Peers, Settings};

/// Push to talk is the default, on its own key, with the radio beside it.
#[test]
fn push_to_talk_is_the_default() {
    let settings = Settings::default();
    assert!(!settings.audio.open_mic);
    let keys = settings.controls.keys;
    assert_eq!((keys.talk, keys.radio), (KeyCode::KeyI, KeyCode::KeyO));
    assert!(settings.audio.microphone.is_empty());
}

/// A player not set is heard at full volume, a volume stays within its range, and a mute silences
/// without losing the volume.
#[test]
fn each_player_has_a_volume_and_a_mute() {
    let mut peers = Peers::default();
    assert_eq!(peers.of("Ada").gain(), 1.0);
    peers.set("Ada", 70);
    assert!((peers.of("Ada").gain() - 0.7).abs() < 1e-6);
    peers.set("Ada", 900);
    assert_eq!(peers.of("Ada").gain(), PEER_MAX);
    peers.mute("Ada", true);
    assert_eq!(peers.of("Ada").gain(), 0.0);
    peers.mute("Ada", false);
    assert_eq!(peers.of("Ada").gain(), PEER_MAX);
    assert_eq!(peers.of("Bob").gain(), 1.0);
}

/// The voices are saved by name and read back.
#[test]
fn voices_are_saved_by_name() {
    let mut settings = Settings::default();
    settings.voices.mute("Zoé le robot", true);
    let saved = toml::to_string(&settings).expect("the settings are saved");
    let back: Settings = toml::from_str(&saved).expect("the settings are read back");
    assert_eq!(back.voices, settings.voices);
    assert_eq!(back.voices.of("Zoé le robot").gain(), 0.0);
}
