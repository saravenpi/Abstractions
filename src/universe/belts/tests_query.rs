//! Query tests: a query finds exactly the rocks a full listing finds, gives every caller the
//! same rocks, and visits a bounded number of cells.

use std::time::Instant;

use bevy::math::DVec3;

use super::rig::{every, shaped};
use super::{Asteroid, Belt, Probe, Sweep};

/// Universe time of the tests in seconds: a year, so that rings have drifted apart.
const TIME: f64 = 3.2e7;

/// Returns the keys of `rocks`, sorted.
fn keys(rocks: &[Asteroid]) -> Vec<u64> {
    let mut keys: Vec<u64> = rocks.iter().map(|r| r.id.key).collect();
    keys.sort_unstable();
    keys
}

/// Around a dozen rocks, a query finds exactly the rocks over 3 km of the full listing that lie
/// within 0.1 AU, and the rocks within 5,000 km.
#[test]
fn a_query_finds_every_rock_in_reach() {
    let belt = Belt::of(&shaped());
    let all = every(&belt, 1..3);
    let mut sweep = Sweep::default();
    for rock in all.iter().step_by(all.len() / 12) {
        let at = rock.orbit.position(TIME) + DVec3::new(3.0e6, -2.0e6, 1.0e6);
        for range in [5.0e6, 1.5e10] {
            let probe = Probe::new(at, range, TIME);
            belt.near(&probe, 3.0e3, &mut sweep);
            let near = |r: &&Asteroid| r.orbit.position(TIME).distance(at) <= range;
            let listed: Vec<Asteroid> = all.iter().filter(near).copied().collect();
            assert_eq!(
                keys(&sweep.found),
                keys(&listed),
                "at {at} within {range} m"
            );
        }
    }
}

/// Two belts of the same system and two sweeps give the same rocks, and every rock found comes
/// back from its identity alone.
#[test]
fn every_caller_gets_the_same_rocks() {
    let system = shaped();
    let (a, b) = (Belt::of(&system), Belt::of(&system));
    assert_eq!(a, b);
    let rock = every(&a, 2..3)[0];
    let probe = Probe::new(rock.orbit.position(TIME), 2.0e10, TIME);
    let (mut one, mut two) = (Sweep::default(), Sweep::default());
    a.near(&probe, 1.0e3, &mut one);
    b.near(&probe, 1.0e3, &mut two);
    assert!(!one.found.is_empty());
    assert_eq!(one.found, two.found);
    for found in &one.found {
        assert_eq!(a.asteroid(found.id), Some(*found));
    }
    let mut stray = rock.id;
    stray.key |= 63;
    assert_eq!(a.asteroid(stray), None);
}

/// A query for every rock over 1 km within 5,000 km of a point in the main belt visits a bounded
/// number of cells and draws a bounded number of rocks. Counts and time are printed.
#[test]
fn a_near_query_has_bounded_work() {
    let belt = Belt::of(&shaped());
    let rocks = every(&belt, 2..3);
    let mut sweep = Sweep::default();
    let (mut cells, mut drawn) = (0, 0);
    let start = Instant::now();
    for rock in rocks.iter().take(20) {
        let probe = Probe::new(rock.orbit.position(TIME), 5.0e6, TIME);
        belt.near(&probe, 1.0e3, &mut sweep);
        assert!(sweep.found.iter().any(|f| f.id == rock.id));
        cells = cells.max(sweep.cells);
        drawn = drawn.max(sweep.drawn);
    }
    let each = start.elapsed().as_secs_f64() * 1e3 / 20.0;
    println!("near query: at most {cells} cells, {drawn} rocks drawn, {each:.3} ms each");
    assert!(cells < 120_000, "{cells} cells");
    assert!(drawn < 40_000, "{drawn} rocks drawn");
}
