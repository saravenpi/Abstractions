//! Where a beam meets the ground beyond the colliders: a march along the beam over the shape of
//! the ground, by steps that shrink as the beam nears it, then halvings between the last two steps.

use bevy::math::DVec3;

use super::tune::{HALVINGS, MARCH};

/// Returns the distance in metres along the ray from `from` along the unit `dir` at which `gap`,
/// the height over the ground of a point, first falls to zero, looked for from `start` to `range`
/// metres; nothing when the ray stays over the ground.
pub fn march(
    gap: impl Fn(DVec3) -> f64,
    (from, dir): (DVec3, DVec3),
    (start, range): (f64, f64),
) -> Option<f64> {
    let (steps, share, least, most) = MARCH;
    let (mut before, mut t) = (start, start);
    for _ in 0..steps {
        let over = gap(from + dir * t);
        if over <= 0.0 {
            return Some(halve(&gap, (from, dir), (before, t)));
        }
        if t >= range {
            return None;
        }
        before = t;
        t = (t + (over * share).clamp(least, most)).min(range);
    }
    None
}

/// Returns where between `above` and `below` metres along the ray the ground lies, by halving.
fn halve(
    gap: &impl Fn(DVec3) -> f64,
    (from, dir): (DVec3, DVec3),
    (mut above, mut below): (f64, f64),
) -> f64 {
    for _ in 0..HALVINGS {
        let mid = 0.5 * (above + below);
        match gap(from + dir * mid) > 0.0 {
            true => above = mid,
            false => below = mid,
        }
    }
    below
}
