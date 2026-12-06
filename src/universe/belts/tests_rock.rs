//! Rock tests: kinds follow the snow line, sizes the size distribution, and structure the size.

use super::cell::{Cell, count};
use super::rig::{every, shaped};
use super::tune::{CLASSES, RUBBLE};
use super::{Asteroid, AsteroidKind, Belt, Structure};

/// A key holds every field of its cell and its slot.
#[test]
fn keys_keep_their_cell() {
    let cell = Cell {
        swarm: 5,
        class: 2,
        ring: 201,
        ecc: 40,
        tilt: 63,
        peri: 1000,
        node: 7,
        turn: 1023,
    };
    assert_eq!(Cell::of(cell.key(17)), (cell, 17));
    assert_eq!(cell.key(0) | 17, cell.key(17));
}

/// The Poisson draw of the cell counts has the mean it was given.
#[test]
fn counts_have_their_mean() {
    let n = 20_000;
    let total: u32 = (0..n)
        .map(|i| count(0.7, (f64::from(i) + 0.5) / f64::from(n)))
        .sum();
    let mean = f64::from(total) / f64::from(n);
    assert!((mean - 0.7).abs() < 0.01, "{mean}");
    assert_eq!(count(0.0, 0.999), 0);
}

/// Returns the count of each kind among `rocks` whose semi-major axis over the snow line `snow`
/// lies in `reach`.
fn tally(rocks: &[Asteroid], snow: f64, reach: std::ops::Range<f64>) -> [usize; 3] {
    let mut kinds = [0; 3];
    for rock in rocks
        .iter()
        .filter(|r| reach.contains(&(r.orbit.axis / snow)))
    {
        kinds[rock.kind as usize] += 1;
    }
    kinds
}

/// Returns the share of `kind` in a tally of kinds.
fn share(kinds: [usize; 3], kind: AsteroidKind) -> f64 {
    kinds[kind as usize] as f64 / kinds.iter().sum::<usize>() as f64
}

/// Well inside the snow line most rocks are stony, well past it most are carbon-rich, and metal
/// ones are 5 to 11 percent everywhere.
#[test]
fn kinds_follow_the_snow_line() {
    let belt = Belt::of(&shaped());
    let rocks = every(&belt, 1..2);
    let inside = tally(&rocks, belt.snow, 0.0..0.8);
    let outside = tally(&rocks, belt.snow, 1.3..f64::INFINITY);
    println!("kinds inside the snow line {inside:?}, outside {outside:?}");
    let (c, s) = (AsteroidKind::Carbon, AsteroidKind::Stony);
    if inside.iter().sum::<usize>() > 500 {
        assert!(share(inside, s) > share(inside, c), "{inside:?}");
    }
    if outside.iter().sum::<usize>() > 500 {
        assert!(share(outside, c) > share(outside, s), "{outside:?}");
    }
    let metal = share(
        tally(&rocks, belt.snow, 0.0..f64::INFINITY),
        AsteroidKind::Metal,
    );
    assert!((0.05..0.11).contains(&metal), "{metal}");
}

/// Sizes follow the slope: 28 percent of the rocks between 3 and 30 km are over 5 km. Rubble
/// piles are the stony and carbon-rich rocks between 200 m and 100 km.
#[test]
fn sizes_set_the_structure() {
    let rocks = every(&Belt::of(&shaped()), 1..2);
    for rock in &rocks {
        let rubble = rock.kind != AsteroidKind::Metal && rock.diameter < RUBBLE.1;
        let rubble = rubble && rock.diameter >= RUBBLE.0;
        assert_eq!(rock.structure == Structure::Rubble, rubble);
        assert!(CLASSES[1] <= rock.diameter && rock.diameter <= CLASSES[2]);
        assert!((500.0..8000.0).contains(&rock.density()), "{rock:?}");
    }
    let over = rocks.iter().filter(|r| r.diameter > 5.0e3).count() as f64 / rocks.len() as f64;
    assert!((0.25..0.31).contains(&over), "{over}");
}
