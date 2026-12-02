//! Tests of the outline option: a new file and a file from before it outline subtly, every step
//! survives a save, and the steps move and stop at both ends.

use super::{Outline, Settings};

/// A new settings file and one written before the option outline the aimed thing subtly.
#[test]
fn the_outline_is_subtle_by_default() {
    assert_eq!(Settings::default().gameplay.outline, Outline::Subtle);
    let old: Settings = toml::from_str("[gameplay]\nblood = false\n").unwrap();
    assert_eq!(old.gameplay.outline, Outline::Subtle);
}

/// Every step survives a TOML round trip, Off draws no halo, and Strong is wider and more opaque
/// than Subtle.
#[test]
fn every_outline_step_survives_a_save() {
    for step in Outline::ALL {
        let mut settings = Settings::default();
        settings.gameplay.outline = step;
        let text = toml::to_string(&settings).unwrap();
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.gameplay.outline, step);
    }
    assert_eq!(Outline::Off.halo(), None);
    let (thin, faint) = Outline::Subtle.halo().unwrap();
    let (wide, bold) = Outline::Strong.halo().unwrap();
    assert!(thin < wide && faint < bold && bold <= 1.0);
}

/// The steps move one at a time and stop at Off and at Strong.
#[test]
fn the_outline_steps_stop_at_both_ends() {
    assert_eq!(Outline::Subtle.moved(1), Outline::Strong);
    assert_eq!(Outline::Strong.moved(1), Outline::Strong);
    assert_eq!(Outline::Subtle.moved(-1), Outline::Off);
    assert_eq!(Outline::Off.moved(-1), Outline::Off);
}
