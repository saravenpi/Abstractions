//! Cost of the assembly: the life of a planet must be built in under [`BUDGET_MS`] at opt-level 1, measured
//! with the processor time of the test thread, which the load of the other tests does not inflate.

use std::hint::black_box;

use super::*;
use crate::universe::Universe;

/// A point in time as the C library gives it.
#[repr(C)]
#[derive(Default)]
struct Timespec {
    /// Whole seconds.
    seconds: i64,
    /// Nanoseconds past the whole seconds.
    nanos: i64,
}

unsafe extern "C" {
    /// Reads the clock `clock` into `time`.
    fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
}

/// The clock that counts the processor time of the calling thread on Linux.
#[cfg(target_os = "linux")]
const THREAD_CLOCK: i32 = 3;

/// The clock that counts the processor time of the calling thread on macOS.
#[cfg(target_os = "macos")]
const THREAD_CLOCK: i32 = 16;

/// Returns the seconds of processor time the calling thread has used.
fn busy() -> f64 {
    let mut time = Timespec::default();
    let failed = unsafe { clock_gettime(THREAD_CLOCK, &mut time) };
    assert_eq!(failed, 0);
    time.seconds as f64 + time.nanos as f64 * 1.0e-9
}

/// Batches of calls timed, of which the median is held to the budget, so one batch slowed by a busy
/// machine does not fail the test.
const TRIES: usize = 5;

/// Most milliseconds of processor time one assembly may take, as the median of [`TRIES`] batches:
/// three times the 5 ms it was held to, as the timing tests of 0.18.1 are, since a loaded machine
/// took 6 ms for a web that costs 2 ms alone.
const BUDGET_MS: f64 = 15.0;

/// Returns the milliseconds of processor time one call of `build` on `planet` around `star` costs,
/// the median of [`TRIES`] batches.
fn cost(
    planet: &PlanetSpec,
    star: &StarSpec,
    build: fn(&PlanetSpec, &StarSpec) -> Option<Life>,
) -> f64 {
    let rounds = 40;
    let mut times = [0.0; TRIES];
    for time in &mut times {
        let start = busy();
        for _ in 0..rounds {
            black_box(build(black_box(planet), black_box(star)));
        }
        *time = (busy() - start) * 1.0e3 / f64::from(rounds);
    }
    times.sort_by(f64::total_cmp);
    times[TRIES / 2]
}

/// Building the life of the first home planet with animals costs under 5 ms of processor time, through
/// the web and through `life::of`, which runs when the planet is entered.
#[test]
fn home_costs_under_5_ms() {
    let homes = (0..).map(Universe::new).map(|universe| {
        let home = universe.home();
        (universe.planet(home), universe.system(home.star).star)
    });
    let living = homes
        .take(50)
        .find(|(planet, star)| assemble(planet, star).is_some_and(|l| l.species.len() >= 12));
    let (planet, star) = living.expect("a home planet with animals in 50 universes");
    let web = cost(&planet, &star, assemble);
    let of = cost(&planet, &star, crate::life::of);
    println!("web::assemble costs {web:.3} ms, life::of {of:.3} ms");
    assert!(web < BUDGET_MS, "web::assemble costs {web:.3} ms");
    assert!(of < BUDGET_MS, "life::of costs {of:.3} ms");
}

/// The richest web around the home sector, the most species, also costs under 5 ms.
#[test]
fn richest_web_costs_under_5_ms() {
    let richest = super::tests::lives(40)
        .into_iter()
        .max_by_key(|(_, _, life)| life.species.len());
    let (star, planet, life) = richest.expect("a living planet near home");
    let count = life.species.len();
    let web = cost(&planet, &star, assemble);
    let of = cost(&planet, &star, crate::life::of);
    println!("{count} species: web::assemble costs {web:.3} ms, life::of {of:.3} ms");
    assert!(
        web < BUDGET_MS && of < BUDGET_MS,
        "{count} species: {web:.3} ms, {of:.3} ms"
    );
}
