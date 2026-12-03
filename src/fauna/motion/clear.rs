//! Room between the legs of one side: a leg whose thigh or shin would touch the leg next to it on the
//! same side swings its knee out of the way.
//!
//! A knee that points forward and an elbow that points back point at each other, and the knees of a
//! many-legged body sweep through the same space as their neighbours. When a hind foot lands near its
//! fore foot, or two neighbours step past each other, their bones meet. The later leg turns its knee
//! about the line from its hip to its ankle, which keeps its foot where it stands and every bone its
//! length, by the least angle that leaves [`CLEAR`] times their radii of air between the two legs:
//! outward first, the way a horse's stifle swings wide of its elbow.

use bevy::math::{Quat, Vec3};

use super::tune::{CLEAR, SWING, SWING_FINE};
use crate::combat::shape::nearest;
use crate::life::body::{Body, Leg};

/// The joints of a leg from its hip: hip, knee, ankle and foot, the last repeated for two bones.
pub type Limb = [Vec3; 4];

/// Returns the mean radius in metres of bone `k` of `leg` of `body`, as its tapered mesh is drawn.
fn girth(body: &Body, leg: &Leg, k: usize) -> f32 {
    leg.bones
        .get(k)
        .and_then(|&b| body.parts.get(usize::from(b)))
        .map_or(0.0, |p| 0.25 * p.size.x.min(p.size.z) * (1.0 + p.taper))
}

/// Returns the metres of air between the bones of `a` posed as `limb` and those of `b` posed as
/// `other`, less [`CLEAR`] times the sum of the radii of each pair of bones: negative when they are
/// closer than that.
fn room(body: &Body, (a, limb): (&Leg, &Limb), (b, other): (&Leg, &Limb)) -> f32 {
    let pairs =
        (0..a.bones.len().min(3)).flat_map(|k| (0..b.bones.len().min(3)).map(move |n| (k, n)));
    pairs
        .map(|(k, n)| {
            let (p, q) = nearest((limb[k], limb[k + 1]), (other[n], other[n + 1]));
            p.distance(q) - CLEAR * (girth(body, a, k) + girth(body, b, n))
        })
        .fold(f32::INFINITY, f32::min)
}

/// Returns true when leg `j` of `body` is a neighbour of leg `i` on its side, one rank ahead or
/// behind, posed before it: its thigh comes earlier among the parts.
fn beside(body: &Body, i: usize, j: usize) -> bool {
    let (a, b) = (&body.legs[i], &body.legs[j]);
    let first = |l: &Leg| l.bones.first().copied().unwrap_or(u8::MAX);
    j != i && a.side == b.side && a.rank.abs_diff(b.rank) == 1 && first(b) < first(a)
}

/// Returns the least room leg `i` of `body` posed as `limb` leaves to its neighbours posed in `posed`,
/// infinite with none.
fn least(body: &Body, (i, limb): (usize, &Limb), posed: &[Limb]) -> f32 {
    let leg = &body.legs[i];
    (0..body.legs.len().min(posed.len()))
        .filter(|&j| beside(body, i, j))
        .map(|j| room(body, (leg, limb), (&body.legs[j], &posed[j])))
        .fold(f32::INFINITY, f32::min)
}

/// Returns `limb` with its knee turned by `angle` radians about the unit line `axis` from its hip.
fn turned(limb: &Limb, axis: Vec3, angle: f32) -> Limb {
    let mut out = *limb;
    out[1] = limb[0] + Quat::from_axis_angle(axis, angle) * (limb[1] - limb[0]);
    out
}

/// Returns the least angle between `low` and `high` radians, of the same sign, by which the knee of
/// leg `i` of `body` turns about `axis` to clear its neighbours in `posed`, `high` known to clear.
fn finest(
    body: &Body,
    (i, limb, axis): (usize, &Limb, Vec3),
    posed: &[Limb],
    (low, high): (f32, f32),
) -> Limb {
    let (mut low, mut high) = (low, high);
    for _ in 0..SWING_FINE {
        let mid = 0.5 * (low + high);
        match least(body, (i, &turned(limb, axis, mid)), posed) >= 0.0 {
            true => high = mid,
            false => low = mid,
        }
    }
    turned(limb, axis, high)
}

/// Returns `limb`, the joints of leg `i` of `body` on a body turned by `turn`, with its knee swung
/// about the line from its hip to its ankle by the least of the angles [`SWING`] tries, outward first,
/// so that it clears its neighbours on the same side already posed in `posed`. A knee none of them
/// clears swings to the one that leaves the most room.
pub fn clear(body: &Body, i: usize, limb: Limb, posed: &[Limb], turn: Quat) -> Limb {
    let axis = (limb[2] - limb[0]).normalize_or_zero();
    let start = least(body, (i, &limb), posed);
    if start >= 0.0 || axis == Vec3::ZERO {
        return limb;
    }
    let out = turn * Vec3::X * f32::from(body.legs[i].side);
    let sign = if axis.cross(limb[1] - limb[0]).dot(out) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let tries = [sign, -sign].into_iter().flat_map(|s| {
        let mut last = 0.0;
        SWING.into_iter().map(move |a| {
            let was = std::mem::replace(&mut last, s * a);
            (was, s * a)
        })
    });
    let mut best = (start, limb);
    for (was, angle) in tries {
        let swung = turned(&limb, axis, angle);
        let space = least(body, (i, &swung), posed);
        if space >= 0.0 {
            return finest(body, (i, &limb, axis), posed, (was, angle));
        }
        if space > best.0 {
            best = (space, swung);
        }
    }
    best.1
}
