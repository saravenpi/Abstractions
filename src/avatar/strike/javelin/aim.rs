//! Aim: where a line meets the drawn ground, the point a javelin is thrown at where the crosshair
//! ray first meets the ground or an animal, and the throw solved from the hand so that it flies
//! through that point though the hand is not where the eyes are and gravity pulls it down.

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;

use super::super::flight::fly;
use super::ground::Ground;
use super::tune::{HALVINGS, LOFT_DT, LOFT_HALVINGS, LOFT_STEPS, MARCH, THROW_SIGHT};

/// Returns the point a javelin is thrown at along the crosshair ray from `eye` along the unit `dir`:
/// the animal `metres` along it when one is there, else where the ray first meets `ground` within
/// [`THROW_SIGHT`], else the ray at that distance.
pub fn far(ground: Option<&impl Ground>, (eye, dir): (Vec3, Vec3), metres: Option<f32>) -> Vec3 {
    let most = metres.unwrap_or(THROW_SIGHT).min(THROW_SIGHT);
    let end = eye + dir * most;
    let Some(ground) = ground else {
        return end;
    };
    let (first, grow) = MARCH;
    let mut at = 0.0;
    while at < most {
        let next = (at + first + grow * at).min(most);
        if let Some(met) = cross(ground, eye + dir * at, eye + dir * next) {
            return met;
        }
        at = next;
    }
    end
}

/// Returns where a javelin of `reach` metres from the hand to the tip held at `grip` starts and the
/// unit way it leaves along to pass through `target`, thrown at `speed` under `gravity` with a drag
/// of `drag` per metre: raised just enough over the line to the target that it flies through it,
/// so the point the crosshair picked is the point it meets. Never steeper than 45 degrees over a
/// target below that, which is beyond the throw; with no gravity it leaves straight for it.
pub fn launch(grip: Vec3, target: Vec3, reach: f32, air: Air) -> (Vec3, Vec3) {
    let (to, up) = (target - grip, (-air.1).normalize_or(Vec3::Y));
    let flat = to.reject_from(up);
    if air.1.length_squared() < 1e-9 || flat.length() < 1e-3 {
        let way = to.normalize_or(Vec3::NEG_Z);
        return (grip + way * reach, way);
    }
    let across = flat.normalize();
    let way = |angle: f32| across * angle.cos() + up * angle.sin();
    let tip = |angle: f32| grip + way(angle) * reach;
    let short = |angle: f32| fall(tip(angle), target, way(angle) * air.0, (air.1, air.2)) > 0.0;
    let direct = to.dot(up).atan2(flat.length());
    let angle = elevation(short, (direct, direct.max(FRAC_PI_4)));
    (tip(angle), way(angle))
}

/// Returns the least angle between `low` and `high` at which a throw no longer falls `short` of its
/// target, found by halving, or `high` when even that falls short.
fn elevation(short: impl Fn(f32) -> bool, (mut low, mut high): (f32, f32)) -> f32 {
    if !short(low) || short(high) {
        return if short(low) { high } else { low };
    }
    for _ in 0..LOFT_HALVINGS {
        let mid = 0.5 * (low + high);
        match short(mid) {
            true => low = mid,
            false => high = mid,
        }
    }
    high
}

/// The air a javelin is thrown through: its speed in metres per second, the gravity in metres per
/// second squared and the drag per metre.
pub type Air = (f32, Vec3, f32);

/// Returns how far under `target` a javelin leaving `from` at `velocity` passes, in metres along
/// the up of `gravity`, once it has come as far across as the target, flown with a drag of `drag`.
fn fall(from: Vec3, target: Vec3, velocity: Vec3, (gravity, drag): (Vec3, f32)) -> f32 {
    let up = (-gravity).normalize_or(Vec3::Y);
    let across = |p: Vec3| (p - from).reject_from(up).length();
    let goal = across(target);
    let (mut at, mut v) = (from, velocity);
    for _ in 0..LOFT_STEPS {
        let (to, next) = fly(at, v, gravity, drag, LOFT_DT);
        if across(to) >= goal {
            let s = (goal - across(at)) / (across(to) - across(at)).max(1e-6);
            return (target - at.lerp(to, s.clamp(0.0, 1.0))).dot(up);
        }
        (at, v) = (to, next);
    }
    (target - at).dot(up)
}

/// Returns where the step from `from` to `to` meets `ground`, when it ends under it: found by
/// halving the step, always on or just above the ground. A step that starts under the ground meets
/// it straight over where it starts.
pub fn cross(ground: &impl Ground, from: Vec3, to: Vec3) -> Option<Vec3> {
    if ground.clearance(to) >= 0.0 {
        return None;
    }
    if ground.clearance(from) < 0.0 {
        return Some(ground.lift(from));
    }
    let (mut above, mut under) = (from, to);
    for _ in 0..HALVINGS {
        let mid = above.lerp(under, 0.5);
        match ground.clearance(mid) >= 0.0 {
            true => above = mid,
            false => under = mid,
        }
    }
    Some(above)
}
