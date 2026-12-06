//! Pairwise separation of creatures. Two animals meet trunk to trunk, trunk to tail and tail to trunk;
//! the deepest of these overlaps pushes their roots apart, by mass, a tail only by a share of its
//! overlap. Several passes run in one frame, each meeting the bodies where the one before left them.

use bevy::math::{DVec3, Vec2, Vec3Swizzles};
use bevy::prelude::*;

use super::actor::{Actor, Rod};
use super::tune::{LASH_SHARE, PASSES};
use crate::fauna::attack::nearest;

/// Returns the way from the rod `q` of `b` to the rod `p` of `a` along the ground under the unit `up`,
/// and the metres between their axes there. Two axes that cross part along the line of the roots.
fn between((a, p): (&Actor, Rod), (b, q): (&Actor, Rod), up: DVec3) -> (DVec3, f64) {
    let rel = |v: DVec3| (v - a.pos).as_vec3();
    let (on_a, on_b) = nearest((rel(p.0), rel(p.1)), (rel(q.0), rel(q.1)));
    let level = |v: DVec3| v - up * v.dot(up);
    let flat = level((on_a - on_b).as_dvec3());
    let dist = flat.length();
    if dist > 1e-4 {
        return (flat / dist, dist);
    }
    let fallback = (a.spot.rot * DVec3::X).normalize_or(DVec3::X);
    (
        level(a.pos - b.pos).try_normalize().unwrap_or(fallback),
        dist,
    )
}

/// Returns the way `a` leaves `b` and `share` of the metres the rods of the two overlap, when they do.
fn contact(a: (&Actor, Rod), b: (&Actor, Rod), up: DVec3, share: f64) -> Option<(DVec3, f64)> {
    let (away, dist) = between(a, b, up);
    let reach = f64::from(a.1.2 + b.1.2);
    (dist < reach).then_some((away, (reach - dist) * share))
}

/// Returns the deepest contact of `a` and `b` under the unit `up`: trunk to trunk in full, trunk to
/// tail and tail to trunk by [`LASH_SHARE`]. Two tails never push each other.
fn deepest(a: &Actor, b: &Actor, up: DVec3) -> Option<(DVec3, f64)> {
    let lash = |x: &Actor| x.lash.map(|(first, last)| (first, last, x.lash_rad));
    let (ta, tb) = (Some((a.nose, a.tail, a.rad)), Some((b.nose, b.tail, b.rad)));
    let pairs = [
        (ta, tb, 1.0),
        (ta, lash(b), LASH_SHARE),
        (lash(a), tb, LASH_SHARE),
    ];
    pairs
        .into_iter()
        .filter_map(|(p, q, share)| contact((a, p?), (b, q?), up, share))
        .max_by(|x, y| x.1.total_cmp(&y.1))
}

/// Returns the mass-weighted horizontal push vectors in each beast's local XZ plane when the trunks or
/// tails of `a` and `b` overlap both horizontally and radially, or `None` when separated.
pub(in crate::fauna) fn separate_pair(a: &Actor, b: &Actor) -> Option<(Vec2, Vec2)> {
    if a.r_min >= b.r_max || b.r_min >= a.r_max {
        return None;
    }
    let up = (a.pos + b.pos).normalize_or_zero();
    let (away, pen) = deepest(a, b, up)?;
    let (inv_a, inv_b) = (1.0 / f64::from(a.mass), 1.0 / f64::from(b.mass));
    let share_a = inv_a / (inv_a + inv_b);
    let world_a = away * (pen * share_a);
    let world_b = -away * (pen * (1.0 - share_a));
    let push_a = (a.spot.rot.inverse() * world_a).as_vec3().xz();
    let push_b = (b.spot.rot.inverse() * world_b).as_vec3().xz();
    Some((push_a, push_b))
}

/// Pushes apart once every two of `actors` that overlap, moving each by its push at once, and hands
/// every push with its entity to `strip`.
fn pass(actors: &mut [Actor], strip: &mut impl FnMut(Entity, Vec2)) {
    for i in 0..actors.len() {
        for j in (i + 1)..actors.len() {
            let Some((pa, pb)) = separate_pair(&actors[i], &actors[j]) else {
                continue;
            };
            actors[i].nudge(pa);
            actors[j].nudge(pb);
            strip(actors[i].entity, pa);
            strip(actors[j].entity, pb);
        }
    }
}

/// Settles `actors` apart over [`PASSES`] pairwise passes, accumulating each push in the shift of its
/// actor and handing it with its entity to `strip`, which removes the closing speed.
pub(in crate::fauna) fn settle(actors: &mut [Actor], mut strip: impl FnMut(Entity, Vec2)) {
    for _ in 0..PASSES {
        pass(actors, &mut strip);
    }
}
