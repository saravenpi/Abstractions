//! Two-radius tangent-corner geometry around gravity wells for 3D obstacle avoidance.

use std::f64::consts::{PI, TAU};

use bevy::math::DVec3;

use super::super::warp::DROP_MARGIN;
use super::super::wells::Well;

/// Lock radii within which a straight segment is treated as blocked, just outside drop-out.
pub(in crate::ship) const DETECT_BERTH: f64 = 1.15;

/// Lock radii cleared by a tangent corner around a blocking well.
const CLEAR_BERTH: f64 = 1.55;

/// Maximum multi-obstacle refinement passes before returning the latest corner.
pub(super) const MAX_REFINES: usize = 6;

/// Returns the detection radius in metres for `well` given endpoint distances `d_a_sq` and `d_b_sq`.
fn detect_radius(well: &Well, d_a_sq: f64, d_b_sq: f64) -> f64 {
    let berth = well.lock * DETECT_BERTH;
    let berth_sq = berth * berth;
    if d_a_sq > berth_sq && d_b_sq > berth_sq {
        berth
    } else {
        well.lock * (1.0 + DROP_MARGIN)
    }
}

/// Returns the entry distance along unit ray `u` of length `len` from `from` into `well`, or
/// nothing when the segment clears `well`.
fn entry_distance(well: &Well, from: DVec3, u: DVec3, len: f64) -> Option<f64> {
    let to_c = well.pos - from;
    let d_a_sq = to_c.length_squared();
    let along = to_c.dot(u);
    if along <= 1.0e-9 * d_a_sq.sqrt() {
        return None;
    }
    let d_b_sq = (to_c - u * len).length_squared();
    let r_detect = detect_radius(well, d_a_sq, d_b_sq);
    let r_sq = r_detect * r_detect;
    let t = along.min(len);
    let perp_sq = (to_c - u * t).length_squared();
    (perp_sq < r_sq).then(|| (along - (r_sq - perp_sq).sqrt()).max(0.0))
}

/// Returns the index in `wells` of the blocking well with minimum entry distance along `from` to
/// `to`, skipping `skip` when set.
pub(super) fn nearest_blocker(
    wells: &[Well],
    from: DVec3,
    to: DVec3,
    skip: Option<usize>,
) -> Option<usize> {
    let seg = to - from;
    let len = seg.length();
    let u = seg.try_normalize()?;
    wells
        .iter()
        .enumerate()
        .filter(|(i, _)| skip != Some(*i))
        .filter_map(|(i, well)| entry_distance(well, from, u, len).map(|d| (i, d)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Returns the tangent plane `(u_a, r_a)` from the origin side `v_a` in the `(e1, e2)` plane.
fn side_a(v_a: DVec3, e1: DVec3, e2: DVec3, r: f64) -> (DVec3, f64) {
    let d_a = v_a.length();
    if d_a <= r {
        return (e1, d_a);
    }
    let cos_a = r / d_a;
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    (e1 * cos_a + e2 * sin_a, r)
}

/// Returns the tangent plane `(u_b, r_b)` from the destination side `v_b` in the `(e1, e2)` plane.
fn side_b(v_b: DVec3, e1: DVec3, e2: DVec3, r: f64) -> (DVec3, f64) {
    let d_b = v_b.length();
    let Some(e_b) = v_b.try_normalize() else {
        return (e2, r);
    };
    if d_b <= r {
        return (e_b, d_b);
    }
    let phi_cos = e_b.dot(e1);
    let phi_sin = e_b.dot(e2);
    let t_b = e1 * phi_sin - e2 * phi_cos;
    let cos_b = r / d_b;
    let sin_b = (1.0 - cos_b * cos_b).max(0.0).sqrt();
    (e_b * cos_b + t_b * sin_b, r)
}

/// Returns the unit bisector between `u_a` and `u_b` in the `(e1, e2)` plane through the `+e2` arc.
fn bisect_u(u_a: DVec3, u_b: DVec3, e1: DVec3, e2: DVec3) -> DVec3 {
    let theta_a = u_a.dot(e2).atan2(u_a.dot(e1));
    let mut theta_b = u_b.dot(e2).atan2(u_b.dot(e1));
    if theta_a - theta_b > PI {
        theta_b += TAU;
    }
    let theta_m = 0.5 * (theta_a + theta_b);
    e1 * theta_m.cos() + e2 * theta_m.sin()
}

/// Intersects the two tangent lines `(P - center)·a.0 = a.1` and `(P - center)·b.0 = b.1` in their
/// span, returning `fallback` when the normals are nearly collinear.
fn intersect(center: DVec3, a: (DVec3, f64), b: (DVec3, f64), fallback: DVec3) -> DVec3 {
    let m = a.0.dot(b.0);
    let det = 1.0 - m * m;
    if det < 1.0e-12 {
        return fallback;
    }
    center + a.0 * ((a.1 - m * b.1) / det) + b.0 * ((b.1 - m * a.1) / det)
}

/// Returns a tangent corner around `well` in the `(from, to, well.pos)` plane on the `+e2 * side`
/// side of the obstacle, or nothing when `from` coincides with `well.pos`.
pub(super) fn corner(well: &Well, from: DVec3, to: DVec3, side: f64) -> Option<DVec3> {
    let v_a = from - well.pos;
    let e1 = v_a.try_normalize()?;
    let v_b = to - well.pos;
    let e2 = (v_b - e1 * v_b.dot(e1))
        .try_normalize()
        .unwrap_or_else(|| e1.any_orthonormal_vector())
        * side;
    let r = well.lock * CLEAR_BERTH;
    let a = side_a(v_a, e1, e2, r);
    let b = side_b(v_b, e1, e2, r);
    let fallback = if a.1 < r {
        well.pos + a.0 * a.1 + e2 * r
    } else {
        well.pos + a.0 * a.1
    };
    let second = if a.0.dot(b.0) < -0.5 {
        (bisect_u(a.0, b.0, e1, e2), r)
    } else {
        b
    };
    Some(intersect(well.pos, a, second, fallback))
}
