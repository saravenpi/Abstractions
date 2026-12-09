//! Tests of the guide hints: the three steps, the default, and the files that still set the
//! quest tracker switch of 0.20.

use super::{GuideHints, Settings};

/// A file that still sets the quest tracker switch loads: on reads as Briefly and off as Never.
#[test]
fn the_old_switch_maps_to_a_step() {
    let on: Settings = toml::from_str("[gameplay]\nquest_tracker = true\n").unwrap();
    let off: Settings = toml::from_str("[gameplay]\nquest_tracker = false\n").unwrap();
    assert_eq!(on.gameplay.guide_hints, GuideHints::Briefly);
    assert_eq!(off.gameplay.guide_hints, GuideHints::Never);
}

/// A step by its name loads as that step, a file without the setting gets Briefly, and saving
/// the file again drops the old switch.
#[test]
fn a_step_by_name_and_the_default_load() {
    let named: Settings = toml::from_str("[gameplay]\nguide_hints = \"Always\"\n").unwrap();
    let missing: Settings = toml::from_str("[gameplay]\nhitstop = 0.5\n").unwrap();
    assert_eq!(named.gameplay.guide_hints, GuideHints::Always);
    assert_eq!(missing.gameplay.guide_hints, GuideHints::Briefly);
    assert!(!toml::to_string(&named).unwrap().contains("quest_tracker"));
}

/// The steps move one place at a time and stop at the first and the last.
#[test]
fn the_steps_move_and_stop_at_the_ends() {
    assert_eq!(GuideHints::Always.moved(1), GuideHints::Briefly);
    assert_eq!(GuideHints::Briefly.moved(-1), GuideHints::Always);
    assert_eq!(GuideHints::Never.moved(1), GuideHints::Never);
}
