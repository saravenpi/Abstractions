//! The line of a neck: the rise of each link from the chest to the back of the skull, the girth at
//! each joint, and how the head hangs at its end. It is plain arithmetic on what the builder asks
//! for, so it reads the same for every archetype.

use bevy::math::{Quat, Vec2, Vec3};

use crate::life::body::fine::math::lerp;
use crate::life::body::tune::{
    ARCH, CONDYLE, CREST, FOLLOW, LATCH_IN, NECK_BEND, OCCIPUT, SHOWN, WAIST_AT,
};

/// What a neck is asked to be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ask {
    /// Direction of its first link in the body frame.
    pub dir: Vec3,
    /// Number of its links, at least one.
    pub count: usize,
    /// Length in metres from the chest to the middle of the head.
    pub length: f32,
    /// Width and depth in metres at the chest.
    pub girth: Vec2,
    /// Girth at the waist and at the throat-latch over the girth at the chest.
    pub form: (f32, f32),
    /// Extent of the head in metres.
    pub head: Vec3,
    /// Radians the head hangs under the line [`FOLLOW`] gives it.
    pub hang: f32,
}

/// The line a neck is laid along.
#[derive(Debug, Clone, PartialEq)]
pub struct Spine {
    /// Direction of each link in the body frame, from the chest.
    pub dirs: Vec<Vec3>,
    /// Length of each link in metres: the last runs on into the head, to its middle.
    pub lengths: Vec<f32>,
    /// Girth of each link at its root and at its tip, over the girth at the chest.
    pub girths: Vec<(f32, f32)>,
    /// Rotation of the head in the body frame.
    pub head: Quat,
}

/// Returns the girth of a neck the share `u` of the way from the chest to the back of the skull,
/// over its girth at the chest: from 1 down to `waist` at [`WAIST_AT`], then up again to `latch` at
/// the head, each side a parabola that is flat at the waist.
pub fn girth(u: f32, (waist, latch): (f32, f32)) -> f32 {
    match u < WAIST_AT {
        true => lerp(waist, 1.0, ((WAIST_AT - u) / WAIST_AT).powi(2)),
        false => lerp(waist, latch, ((u - WAIST_AT) / (1.0 - WAIST_AT)).powi(2)),
    }
}

/// Returns how far `dir` rises over level, in radians.
fn elevation(dir: Vec3) -> f32 {
    dir.y.atan2(Vec2::new(dir.x, dir.z).length())
}

/// Returns the rise over level in radians of each link of the neck `ask`, from the chest. From the
/// rise of its first direction a neck of two or more links bends back by [`ARCH`] of it toward the
/// head; each joint is raised by [`CREST`] of the girth the neck loses there, so its top line stays
/// smooth and its waist shows under the throat; no joint bends more than [`NECK_BEND`].
fn rises(ask: &Ask) -> Vec<f32> {
    let n = ask.count.max(1);
    let first = elevation(ask.dir);
    let arch = match n > 1 {
        true => ARCH * first.max(0.0) / (n - 1) as f32,
        false => 0.0,
    };
    let link = (ask.length / n as f32).max(1e-4);
    let lift = |i: usize| CREST * (1.0 - girth(i as f32 / n as f32, ask.form)) * 0.5 * ask.girth.y;
    let mut out: Vec<f32> = Vec::with_capacity(n);
    for i in 0..n {
        let plain = first - arch * i as f32 + ((lift(i + 1) - lift(i)) / link).atan();
        let before = out.last().copied().unwrap_or(first);
        out.push(plain.clamp(before - NECK_BEND, before + NECK_BEND));
    }
    out
}

/// Returns the pitch of a head over level in radians, and the angle under its long axis, behind
/// its middle, at which a neck whose last link rises `last` radians enters it, for a head that
/// hangs `hang` radians under the line it follows. The neck sets the line: the head enters it only
/// between the angles [`OCCIPUT`] allows, through the back and the underside of the skull.
fn carriage(last: f32, hang: f32) -> (f32, f32) {
    let want = FOLLOW * last - hang;
    let enter = (last - want).clamp(OCCIPUT.0, OCCIPUT.1);
    (last - enter, enter)
}

/// Returns how far in metres from the middle of a head of extent `head` its neck ends, entering it
/// `enter` radians under its long axis behind its middle: [`CONDYLE`] of the way to the outline of
/// the head seen from the side.
fn condyle(head: Vec3, enter: f32) -> f32 {
    let half = (0.5 * head).max(Vec3::splat(1e-4));
    let across = (enter.sin() / half.y).hypot(enter.cos() / half.z);
    CONDYLE / across.max(1e-4)
}

/// Returns the girth of each link of the neck `ask` at its root and at its tip, over the girth at
/// the chest. The last link shows the share `shown` of its length, reaches the throat-latch there,
/// and runs on inside the head, never deeper than [`LATCH_IN`] of it.
fn girths(ask: &Ask, shown: f32) -> Vec<(f32, f32)> {
    let n = ask.count.max(1);
    let at = |i: usize| girth(i as f32 / n as f32, ask.form);
    let (root, latch) = (at(n - 1), ask.form.1);
    let most = LATCH_IN * ask.head.y / ask.girth.y.max(1e-4);
    let tip = (root + (latch - root) / shown.max(1e-3))
        .min(most)
        .max(root.min(latch));
    (0..n)
        .map(|i| match i + 1 < n {
            true => (at(i), at(i + 1)),
            false => (root, tip),
        })
        .collect()
}

impl Spine {
    /// Returns the line of the neck `ask`. Its links share what shows of its length; the last runs
    /// on into the head from its back and underside to its middle, so the head hangs forward of
    /// and over the end of the neck, as a skull hangs from the atlas, and turns at its middle.
    pub fn lay(ask: &Ask) -> Self {
        let n = ask.count.max(1);
        let rises = rises(ask);
        let last = rises.last().copied().unwrap_or(0.0);
        let (pitch, enter) = carriage(last, ask.hang);
        let inside = condyle(ask.head, enter);
        let shown = (ask.length - inside).max(SHOWN * ask.length) / n as f32;
        let mut lengths = vec![shown; n];
        lengths[n - 1] += inside;
        let (base, dir) = (elevation(ask.dir), ask.dir.normalize_or(Vec3::NEG_Z));
        let turn = |rise: &f32| Quat::from_rotation_x(rise - base) * dir;
        Self {
            dirs: rises.iter().map(turn).collect(),
            lengths,
            girths: girths(ask, shown / (shown + inside).max(1e-4)),
            head: Quat::from_rotation_x(pitch),
        }
    }
}
