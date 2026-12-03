//! The capsules that keep the limbs of a dead body apart: the torso, each leg bone and each link of a
//! neck, a tail or a spine is a capsule fitted to its mesh, and a limb that goes into another is turned
//! at its own joint until it rests on it. Parts that touch as the body stands, and a part and the part
//! it hangs from, are joined by build and never pushed apart.

use bevy::math::{Quat, Vec3};

use super::super::frame::Role;
use super::super::pose::Placed;
use super::hull::Shape;
use super::tune::{PUSH_MOST, PUSHES, SLACK};

/// Squared lengths under which a segment or a turn is taken as none.
const EPS: f32 = 1e-10;

/// A capsule: the points within `r` metres of the segment from `a` to `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pill {
    /// One end of its segment.
    pub a: Vec3,
    /// The other end of its segment.
    pub b: Vec3,
    /// Its radius in metres.
    pub r: f32,
}

impl Pill {
    /// Returns the capsule along the longest side of the box around `points`, as thick as the thinnest
    /// side, or none when there are no points.
    pub fn fit(points: &[Vec3]) -> Option<Self> {
        let first = *points.first()?;
        let (lo, hi) = points
            .iter()
            .fold((first, first), |(l, h), &p| (l.min(p), h.max(p)));
        let size = hi - lo;
        let k = size.max_position();
        let r = 0.5 * size[(k + 1) % 3].min(size[(k + 2) % 3]);
        let half = Vec3::AXES[k] * (0.5 * size[k] - r).max(0.0);
        let mid = 0.5 * (lo + hi);
        Some(Self {
            a: mid - half,
            b: mid + half,
            r,
        })
    }

    /// Returns this capsule of a part placed at `at` and turned by `rot`.
    pub fn at(self, (at, rot): (Vec3, Quat)) -> Self {
        Self {
            a: at + rot * self.a,
            b: at + rot * self.b,
            r: self.r,
        }
    }
}

/// Returns `n` over `d` within 0 and 1, or 0 when `d` is none.
fn param(n: f32, d: f32) -> f32 {
    if d > EPS {
        (n / d).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Returns the closest points of the segments of `p` and `q`, on `p` then on `q`.
pub fn closest(p: &Pill, q: &Pill) -> (Vec3, Vec3) {
    let (u, v, w) = (p.b - p.a, q.b - q.a, p.a - q.a);
    let (a, b, c, e, f) = (u.dot(u), u.dot(v), u.dot(w), v.dot(v), v.dot(w));
    let s = param(b * f - c * e, a * e - b * b);
    let t = if e > EPS { (b * s + f) / e } else { 0.0 };
    let (s, t) = if t < 0.0 {
        (param(-c, a), 0.0)
    } else if t > 1.0 {
        (param(b - c, a), 1.0)
    } else {
        (s, t)
    };
    (p.a + u * s, q.a + v * t)
}

/// Returns the metres `p` and `q` go into each other, negative when they are apart.
pub fn overlap(p: &Pill, q: &Pill) -> f32 {
    let (on_p, on_q) = closest(p, q);
    p.r + q.r - on_p.distance(on_q)
}

/// Returns the capsule of each part of roles `roles` with the mesh corners `own`, the torso and the
/// limbs only, and for each part the parts it is joined to as a bit set: the part it hangs from, those
/// hanging from it, and those it touches as the body stands, posed `standing`, hanging from `parents`.
pub fn all(
    roles: &[Role],
    own: &[Vec<Vec3>],
    standing: &[Placed],
    parents: &[Option<usize>],
) -> (Vec<Option<Pill>>, Vec<u64>) {
    let fitted = |(i, (role, points)): (usize, (&Role, &Vec<Vec3>))| {
        let limb = i == 0 || matches!(role, Role::Bone(..) | Role::Link(..));
        limb.then(|| Pill::fit(points)).flatten()
    };
    let pills: Vec<Option<Pill>> = roles.iter().zip(own).enumerate().map(fitted).collect();
    let placed = |(p, &(at, rot, _)): (&Option<Pill>, &Placed)| p.map(|p| p.at((at, rot)));
    let world: Vec<Option<Pill>> = pills.iter().zip(standing).map(placed).collect();
    let n = world.len().min(64);
    let mut joined = vec![0u64; pills.len()];
    for i in 0..n {
        for j in 0..n {
            let kin = i == j || parents[i] == Some(j) || parents[j] == Some(i);
            let touch = matches!((world[i], world[j]), (Some(p), Some(q)) if overlap(&p, &q) > 0.0);
            joined[i] |= u64::from(kin || touch) << j;
        }
    }
    (pills, joined)
}

/// Returns, for part `i` of `shape` placed at `held`, the deepest it goes into a part of `pose` laid
/// so far, those of the bit set `done`, and not joined to it: the closest point on it, the closest
/// point on the other and the metres it goes in.
pub fn worst(
    shape: &Shape,
    i: usize,
    held: (Vec3, Quat),
    (pose, done): (&[Placed], u64),
) -> Option<(Vec3, Vec3, f32)> {
    let mine = shape.pills.get(i).copied().flatten()?.at(held);
    let skip = shape.joined.get(i).copied().unwrap_or(u64::MAX);
    let laid = (0..pose.len().min(64)).filter(|&j| (done & !skip) >> j & 1 == 1);
    let into = |j: usize| {
        let other = shape.pills[j]?.at((pose[j].0, pose[j].1));
        let (on_mine, on_other) = closest(&mine, &other);
        let depth = mine.r + other.r - on_mine.distance(on_other);
        (depth > 0.0).then_some((on_mine, on_other, depth))
    };
    laid.filter_map(into).max_by(|a, b| a.2.total_cmp(&b.2))
}

/// Returns the turn of part `i` of `shape`, whose joint is at `at`, turned from `rot` at that joint
/// until it rests on the parts of `near` it went into instead of in them, as far as a few pushes go.
pub fn push(shape: &Shape, i: usize, (at, rot): (Vec3, Quat), near: (&[Placed], u64)) -> Quat {
    let mut rot = rot;
    for _ in 0..PUSHES {
        let Some((on_mine, on_other, depth)) = worst(shape, i, (at, rot), near) else {
            break;
        };
        let lever = on_mine - at;
        let axis = lever.cross((on_mine - on_other).normalize_or(Vec3::Y));
        if axis.length_squared() < EPS {
            break;
        }
        let angle = ((depth + SLACK) / lever.length()).min(PUSH_MOST);
        rot = Quat::from_axis_angle(axis.normalize(), angle) * rot;
    }
    rot
}
