//! Tests of the drawing of a group: a far member is still a speck of the picture, a flutterer beats
//! its wings, and the slots past the count of a group draw nothing.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{Strip, View, fill};
use crate::effects::bugs::habit::Habit;
use crate::effects::bugs::swarm::Swarm;
use crate::effects::bugs::tune::{LEAST_ROWS, ROW};

/// Returns a fully faded-in group of `habit`.
fn group(habit: Habit) -> Swarm {
    let mut swarm = Swarm::start(3, habit, (DVec3::ZERO, Vec2::ZERO), ([0.6; 3], 1.0), 0.0);
    swarm.fade = 1.0;
    swarm
}

/// Returns the view of a camera `metres` along +Z from the origin at `time`.
fn view(metres: f32, time: f32) -> View {
    View {
        eye: Vec3::Z * metres,
        right: Vec3::X,
        up: Vec3::Y,
        time,
    }
}

/// A midge thirty metres off spans at least the least rows of the picture, and the slots past the
/// count of the swarm are folded to the origin.
#[test]
fn a_far_member_is_still_a_speck() {
    let swarm = group(Habit::Cloud);
    let mut strip = Strip::default();
    fill(&swarm, &view(30.0, 0.0), &mut strip);
    let [a, b] = [strip.positions[0], strip.positions[1]].map(Vec3::from_array);
    let across = a.distance(b);
    let least = LEAST_ROWS * ROW * (30.0 - 3.0);
    assert!(across >= least, "{across} m across, {least} m wanted");
    let folded = &strip.positions[swarm.count * 4..];
    assert!(folded.iter().all(|p| *p == [0.0; 3]));
}

/// The wing tips of a flutterer move between two moments of its beat.
#[test]
fn a_flutterer_beats_its_wings() {
    let swarm = group(Habit::Flutter);
    let (mut early, mut late) = (Strip::default(), Strip::default());
    fill(&swarm, &view(5.0, 0.0), &mut early);
    fill(&swarm, &view(5.0, 0.05), &mut late);
    assert_ne!(early.positions[1], late.positions[1]);
    assert_eq!(early.positions[0], late.positions[0]);
}
