//! Tests of the bias the animals of one planet share: it follows from the planet alone, stays in its
//! span, differs between planets, and moves the legs of every species of the planet by its share.

use super::{kind, world};
use crate::life::body::bias::Bias;
use crate::life::body::build;
use crate::life::body::tune::{BUILD_BIAS, LEG_BIAS, SNOUT_BIAS};
use crate::life::{Guild, Habitat, Plan};

/// Returns the length of the first leg of a grazer of species seed `seed` on the planet of seed `planet`,
/// a home-like world.
fn leg(planet: u64, seed: u64) -> f32 {
    let (role, history) = kind(Guild::Grazer, Habitat::Ground, 80.0);
    let w = world(1.0, 1.0, 288.0);
    let body = build((planet, seed), (Plan::Skeletal, 0), &role, &history, &w);
    body.legs[0].lengths.iter().sum()
}

/// The bias of a planet is the same each time it is drawn, each factor stays inside its span, and
/// planets do not all share one bias.
#[test]
fn a_planet_has_one_bias_inside_its_span() {
    let biases: Vec<Bias> = (0..64).map(Bias::of).collect();
    for (planet, bias) in (0..64).zip(&biases) {
        assert_eq!(*bias, Bias::of(planet));
        for (factor, spread) in [
            (bias.leg, LEG_BIAS),
            (bias.snout, SNOUT_BIAS),
            (bias.build, BUILD_BIAS),
        ] {
            assert!(
                (1.0 - spread..=1.0 + spread).contains(&factor),
                "planet {planet}: {bias:?}"
            );
        }
    }
    assert!(
        biases
            .iter()
            .any(|b| (b.leg - biases[0].leg).abs() > 0.5 * LEG_BIAS)
    );
}

/// Two species grown on the planet with the longest legs and on the one with the shortest differ in
/// leg length by the ratio of the two biases, the same for both species: the planet moves every
/// species alike and leaves the dice of each species alone.
#[test]
fn the_planet_moves_every_leg_by_its_share() {
    let by_leg = |a: &u64, b: &u64| Bias::of(*a).leg.total_cmp(&Bias::of(*b).leg);
    let long = (0..64).max_by(by_leg).expect("planets");
    let short = (0..64).min_by(by_leg).expect("planets");
    let share = Bias::of(long).leg / Bias::of(short).leg;
    assert!(share > 1.0 + LEG_BIAS, "{share}");
    for seed in [2, 9] {
        let moved = leg(long, seed) / leg(short, seed);
        assert!(
            (moved - share).abs() < 1e-3,
            "seed {seed}: {moved} against {share}"
        );
    }
    assert!((leg(long, 2) - leg(long, 9)).abs() > 1e-3);
}
