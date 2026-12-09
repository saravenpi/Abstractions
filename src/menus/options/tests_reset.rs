//! Tests of the reset row of each tab: it puts back the settings the tab shows and leaves the
//! other tabs alone.

use bevy::prelude::KeyCode;

use super::Tab;
use super::field::{Bind, Field, set_key, step};
use super::reset::reset;
use super::rig::display;
use super::tests_width::FIELDS;
use crate::settings::{GuideHints, Settings};

/// Returns settings with every setting moved off its default and two keys rebound: one the
/// controls tab shows and one only the ship tab shows.
fn moved() -> Settings {
    let mut settings = Settings::default();
    for field in FIELDS {
        step(&mut settings, field, 1);
    }
    set_key(&mut settings, Bind::Forward, KeyCode::KeyP);
    set_key(&mut settings, Bind::Thrust, KeyCode::KeyO);
    settings
}

/// Each tab puts back what it shows, and nothing a different tab shows: the controls tab keeps
/// the keys of the ship, the accessibility tab keeps the audio, and every tab together puts
/// every setting back.
#[test]
fn each_tab_resets_only_its_own_rows() {
    let base = Settings::default();
    let mut controls = moved();
    reset(&mut controls, Tab::Controls);
    assert_eq!(Bind::Forward.key(&controls.controls.keys), KeyCode::KeyW);
    assert_eq!(Bind::Thrust.key(&controls.controls.keys), KeyCode::KeyO);
    assert_eq!(
        controls.controls.mouse_sensitivity,
        base.controls.mouse_sensitivity
    );
    let mut access = moved();
    reset(&mut access, Tab::Access);
    assert_eq!(access.gameplay.shake, base.gameplay.shake);
    assert_eq!(access.gameplay.guide_hints, base.gameplay.guide_hints);
    assert_ne!(access.audio, base.audio);
    assert_ne!(access.graphics, base.graphics);
    let mut all = moved();
    for tab in Tab::ALL {
        reset(&mut all, tab);
    }
    let shown = |settings: &Settings| FIELDS.map(|field| display(settings, field));
    assert_eq!(shown(&all), shown(&base));
    assert_eq!(all.controls.keys, base.controls.keys);
}

/// The guide hints have their row, which steps through Always, Briefly and Never.
#[test]
fn the_guide_hints_has_a_row() {
    let mut settings = Settings::default();
    assert_eq!(settings.gameplay.guide_hints, GuideHints::Briefly);
    step(&mut settings, Field::GuideHints, -1);
    assert_eq!(settings.gameplay.guide_hints, GuideHints::Always);
    step(&mut settings, Field::GuideHints, 2);
    assert_eq!(settings.gameplay.guide_hints, GuideHints::Never);
}
