//! The jets of a comet: a few narrow streams that the sunlit side of the nucleus throws out,
//! drawn as tubes in system axes from the nucleus.

use std::f64::consts::TAU;

use bevy::math::DVec3;

use super::comets::coma_reach;
use super::tails::Knot;
use super::tune::{JET_REACH, JET_START, JET_TILT, JET_WIDTH, JETS};
use crate::universe::Comet;

/// Share of a turn between the first jets of two neighbouring comets, the golden ratio's part:
/// no two comets throw their jets the same way.
const TWIST: f64 = 0.618;

/// Returns the knots of each jet of `comet` at `time` seconds, one track per jet. A jet leaves
/// the nucleus on the sunlit side, [`JET_TILT`] away from the star, and reaches as far as the
/// coma does.
pub(super) fn jets(comet: &Comet, time: f64) -> Vec<Vec<Knot>> {
    let sunward = -comet.orbit.position(time).normalize();
    let (side, up) = sunward.any_orthonormal_pair();
    let reach = coma_reach(comet.activity(time)) * JET_REACH;
    let start = comet.radius * JET_START;
    (0..JETS)
        .map(|j| {
            let turn = TAU * (f64::from(j) + TWIST * f64::from(comet.index)) / f64::from(JETS);
            let around = side * turn.cos() + up * turn.sin();
            let dir = sunward * JET_TILT.cos() + around * JET_TILT.sin();
            track(dir, start, reach)
        })
        .collect()
}

/// Returns the knots of one jet along `dir`, from `start` metres from the nucleus centre out to
/// `start` plus `reach` metres, widening and fading as it goes.
fn track(dir: DVec3, start: f64, reach: f64) -> Vec<Knot> {
    [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]
        .map(|share: f64| Knot {
            at: (dir * (start + reach * share)).as_vec3(),
            radius: (reach * JET_WIDTH * (1.0 + share)) as f32,
            light: (1.0 - share) as f32,
        })
        .to_vec()
}
