//! Tests of the cells small life is rolled in: the same cell gives the same group to everyone,
//! groups come only within range, and the pool never holds more than its slots.

use bevy::math::DVec3;

use super::{GROUPS, Slot, Want, around, deal};
use crate::effects::bugs::tune::RANGE;

/// Sea-level radius in metres of the test planet.
const RADIUS: f64 = 600_000.0;

/// Shares of a lush place at dusk: every habit but carrion is out.
const LUSH: [f32; 7] = [0.6, 0.3, 0.2, 0.3, 0.8, 0.2, 0.0];

/// Returns the groups around unit direction `eye` at `level`.
fn groups(eye: DVec3, level: f32) -> Vec<Want> {
    let mut out = Vec::new();
    around(7, (eye, RADIUS), (&LUSH, level), RANGE, &mut out);
    out
}

/// Returns a unit direction `metres` east of a fixed point on the test planet.
fn spot(metres: f64) -> DVec3 {
    let base = DVec3::new(0.3, 0.8, -0.5).normalize();
    let east = DVec3::Y.cross(base).normalize();
    (base + east * metres / RADIUS).normalize()
}

/// Two players twenty metres apart see the same group, of the same habit at the same place, in
/// every cell both have in range, and the same place gives the same groups again.
#[test]
fn the_same_cell_gives_the_same_group() {
    let (a, b) = (groups(spot(0.0), 1.0), groups(spot(20.0), 1.0));
    assert!(!a.is_empty(), "no group in a lush place");
    assert_eq!(a, groups(spot(0.0), 1.0));
    let shared: Vec<_> = a
        .iter()
        .filter_map(|x| b.iter().find(|y| y.key == x.key).map(|y| (x, y)))
        .collect();
    assert!(!shared.is_empty());
    for (x, y) in shared {
        assert_eq!((x.habit, x.dir), (y.habit, y.dir));
    }
}

/// Every group lies within range, nearest first; fewer are drawn at a lower setting, all of them
/// among those of the full one, and none with the setting off or where nothing is out.
#[test]
fn groups_come_only_within_range() {
    let full = groups(spot(0.0), 1.0);
    assert!(full.iter().all(|w| w.metres <= RANGE && w.key != 0));
    assert!(full.windows(2).all(|w| w[0].metres <= w[1].metres));
    let few = groups(spot(0.0), 0.5);
    assert!(few.len() < full.len());
    assert!(few.iter().all(|w| full.contains(w)));
    assert!(groups(spot(0.0), 0.0).is_empty());
    let mut none = Vec::new();
    around(7, (spot(0.0), RADIUS), (&[0.0; 7], 1.0), RANGE, &mut none);
    assert!(none.is_empty());
}

/// However many groups are wanted the pool holds at most its slots; a group wanted again keeps its
/// slot, and one no longer wanted leaves.
#[test]
fn the_pool_never_holds_more_than_its_slots() {
    let wants: Vec<Want> = (1..=40)
        .map(|key| Want {
            key,
            habit: Default::default(),
            dir: DVec3::Y,
            metres: key as f32,
        })
        .collect();
    let mut slots = [Slot::default(); GROUPS];
    let taken = deal(&mut slots, &wants);
    assert_eq!(taken.iter().flatten().count(), GROUPS);
    assert!(slots.iter().all(|s| s.key != 0 && !s.leaving));
    assert!(deal(&mut slots, &wants).iter().all(Option::is_none));
    deal(&mut slots, &wants[1..]);
    assert_eq!(slots.iter().filter(|s| s.leaving).count(), 1);
    assert!(slots.iter().filter(|s| s.key != 0).count() <= GROUPS);
}
