//! Tests of the hit indicators option: a new file and a file from before it show them whole,
//! every step survives a save, and the steps move and stop at both ends.

use super::{HitIndicators, Settings};

/// A new settings file and one written before the option show the indicators whole.
#[test]
fn hit_indicators_are_full_by_default() {
    assert_eq!(
        Settings::default().gameplay.hit_indicators,
        HitIndicators::Full
    );
    let old: Settings = toml::from_str("[gameplay]\nblood = false\n").unwrap();
    assert_eq!(old.gameplay.hit_indicators, HitIndicators::Full);
}

/// Every step survives a TOML round trip, Off shows nothing and Subtle less than Full.
#[test]
fn every_hit_indicator_step_survives_a_save() {
    for step in HitIndicators::ALL {
        let mut settings = Settings::default();
        settings.gameplay.hit_indicators = step;
        let text = toml::to_string(&settings).unwrap();
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.gameplay.hit_indicators, step);
    }
    assert_eq!(HitIndicators::Off.strength(), 0.0);
    assert!(HitIndicators::Subtle.strength() < HitIndicators::Full.strength());
    assert_eq!(HitIndicators::Full.strength(), 1.0);
}

/// The steps move one at a time and stop at Off and at Full.
#[test]
fn the_hit_indicator_steps_stop_at_both_ends() {
    assert_eq!(HitIndicators::Subtle.moved(1), HitIndicators::Full);
    assert_eq!(HitIndicators::Full.moved(1), HitIndicators::Full);
    assert_eq!(HitIndicators::Subtle.moved(-1), HitIndicators::Off);
    assert_eq!(HitIndicators::Off.moved(-1), HitIndicators::Off);
}
