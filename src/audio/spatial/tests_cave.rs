//! Tests of the rooms outside: the ground does not hide a sound in a cave from ears in the same
//! cave but hides the open air above, a cave rings far longer than the open air, which sends back
//! only a few early reflections, a far sound rings more against what arrives straight, and a vacuum
//! rings with nothing.

use bevy::prelude::*;

use super::air::Air;
use super::ground::hidden;
use super::listen::Listener;
use super::rooms::{Place, Rooms};
use super::spot::{Between, Origin, spot};

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Speed of sound of the tests, metres per second: dry air at 20 degrees.
const SOUND: f32 = 343.0;

/// Ears and a source in a cave 20 metres under flat ground hear each other in the open, while a
/// source on the ground above is hidden from those ears, and ears on the ground do not hear a
/// source deep in the rock unhidden.
#[test]
fn a_cave_is_open_inside_and_shut_to_the_sky() {
    let ground = |p: Vec3| p.y;
    let (ears, deep) = (Vec3::new(0.0, -20.0, 0.0), Vec3::new(30.0, -20.0, 0.0));
    let sky = Vec3::new(30.0, 1.0, 0.0);
    assert!(!hidden(ground, ears, deep));
    assert!(hidden(ground, ears, sky));
    assert!(hidden(ground, Vec3::new(0.0, 1.7, 0.0), deep));
}

/// Returns the energy of the reflections of one click sent to the rooms outside, heard from
/// `place`, before and after half a second.
fn ring(place: Place) -> (f32, f32) {
    let mut rooms = Rooms::new(RATE, SOUND);
    let (mut early, mut late) = (0.0, 0.0);
    for i in 0..(2.0 * RATE) as usize {
        let sent = if i == 0 { 1.0 } else { 0.0 };
        let [left, right] = rooms.frame(([0.0; 2], [0.0; 2]), sent, place);
        let power = left * left + right * right;
        match (i as f32) < 0.5 * RATE {
            true => early += power,
            false => late += power,
        }
    }
    (early, late)
}

/// Outside, a click comes back off the ground and the land round about, and is all but gone after
/// half a second; in a cave it still rings strongly then.
#[test]
fn a_cave_rings_long_and_the_open_air_briefly() {
    let (open_early, open_late) = ring(Place::default());
    let (cave_early, cave_late) = ring(Place {
        cave: 1.0,
        ..Place::default()
    });
    assert!(open_early > 0.0 && cave_early > 0.0);
    assert!(open_late < 1.0e-4 * open_early, "{open_late} {open_early}");
    assert!(cave_late > 1.0e-4 * cave_early, "{cave_late} {cave_early}");
    assert!(cave_late > 100.0 * open_late);
}

/// Outside, a far sound sends more of what arrives to the reflections than a near one, and in a
/// vacuum nothing rings, not even the steps the body carries.
#[test]
fn far_sounds_ring_more_and_a_vacuum_rings_not() {
    let ears = Listener::default();
    let at = |metres: f32| Origin::At(Vec3::NEG_Z * metres, 2.0);
    let near = spot(&ears, at(2.0), Between::default());
    let far = spot(&ears, at(16.0), Between::default());
    assert!(
        near.room > 0.0 && far.room > 2.0 * near.room,
        "{near:?} {far:?}"
    );
    let void = Listener {
        air: Air::VACUUM,
        ..ears
    };
    let feet = Origin::Held(Vec3::NEG_Y * 1.7, 1.7, 0.5);
    for from in [at(2.0), feet] {
        assert_eq!(spot(&void, from, Between::default()).room, 0.0);
    }
}
