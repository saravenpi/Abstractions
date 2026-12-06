//! Tests of what the player sees of a shaped dig besides the ground: the preview goes while a screen
//! is open, and a fill says what it took.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::limit::fill_words;
use super::sight::rest;
use super::{DigMode, Digging, Target};
use crate::world::vox::locate;

/// With a screen open the aim is forgotten, so the preview goes, and the mode and the locked height
/// stay for when the robot is driven again.
#[test]
fn a_screen_takes_the_aim_and_keeps_the_lock() {
    let key = locate(DVec3::new(0.01, 1.0, 0.01) * 5215.0, (6, 5215.0)).0;
    let at = IVec3::new(64, 20, 62);
    let digging = Digging {
        mode: DigMode::Level,
        level: Some(20),
        aim: Some(Target { key, at }),
    };
    let mut app = App::new();
    app.insert_resource(digging).add_systems(Update, rest);
    app.update();
    let left = *app.world().resource::<Digging>();
    assert_eq!(
        (left.mode, left.level, left.aim),
        (DigMode::Level, Some(20), None)
    );
}

/// A fill names the stone it took and how much of it.
#[test]
fn a_fill_says_what_it_took() {
    assert_eq!(fill_words(375.0), "Filled with 375 kg of basalt");
}
