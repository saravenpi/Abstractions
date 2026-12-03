//! One solid part of a hide: an ellipsoid, a rounded box or a round cone in the frame of its part at
//! rest, with its signed distance and the box it fills in the body frame.
//!
//! A ball and a block are centred on their socket. A taper hangs along -Y from it as a round cone
//! whose socket cap rises half its radius over the socket, as the domed cap of the plain taper does,
//! and whose tip ends where the plain taper ends.

use bevy::math::{BVec3, Quat, Vec2, Vec3};

use super::tune::{BLEND, LIMB_BLEND, ROOT_BLEND, ROUNDING};
use crate::life::body::{Part, PartKind, ShapeKind};

/// A round cone along -Y with an elliptic section, made round by squeezing x and z.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cone {
    /// Radius of the sphere at the socket, metres in the squeezed frame.
    top: f32,
    /// Radius of the sphere at the tip, metres in the squeezed frame.
    tip: f32,
    /// Distance between the centres of the two spheres, metres.
    span: f32,
    /// Factors on x and z that make the section round.
    squeeze: Vec2,
}

/// The form of a solid in the frame of its part.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    /// An ellipsoid of these half axes.
    Ball(Vec3),
    /// A box of these half extents, its edges rounded by the radius.
    Block(Vec3, f32),
    /// A round cone.
    Cone(Cone),
}

/// One solid part of a hide, placed at rest in the body frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    /// Index of its part in the body.
    pub part: u8,
    /// What its part is.
    pub kind: PartKind,
    /// Index among the solids of the solid of its parent part, none when its parent is not in the hide.
    pub parent: Option<usize>,
    /// Blend radius in metres of its joint with its parent, 0 without one.
    pub blend: f32,
    /// Smallest radius of its section in metres.
    pub radius: f32,
    /// Where its socket sits in the body frame at rest.
    at: Vec3,
    /// Its rotation in the body frame at rest.
    turn: Quat,
    /// Its form in its own frame.
    form: Form,
}

impl Solid {
    /// Returns the solid of `part`, numbered `index`, placed at `place` in the body frame, no thinner
    /// than `thin` metres in radius.
    pub fn of(part: &Part, index: u8, place: (Vec3, Quat), thin: f32) -> Self {
        let half = (part.size * 0.5).max(Vec3::splat(thin));
        let form = match part.shape {
            ShapeKind::Block => Form::Block(half, ROUNDING * half.min_element()),
            ShapeKind::Taper | ShapeKind::Spike | ShapeKind::Fan => {
                Form::Cone(cone(part, half, thin))
            }
            ShapeKind::Ball => Form::Ball(half),
        };
        let radius = match form {
            Form::Cone(c) => c.top,
            _ => half.min_element(),
        };
        Self {
            part: index,
            kind: part.kind,
            parent: None,
            blend: 0.0,
            radius,
            at: place.0,
            turn: place.1,
            form,
        }
    }

    /// Returns the signed distance in metres from `p`, in the body frame, to the surface of the solid:
    /// negative inside.
    pub fn distance(&self, p: Vec3) -> f32 {
        let q = self.turn.inverse() * (p - self.at);
        match self.form {
            Form::Ball(r) => ellipsoid(q, r),
            Form::Block(half, round) => {
                let d = q.abs() - (half - Vec3::splat(round));
                d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - round
            }
            Form::Cone(c) => round_cone(q, c),
        }
    }

    /// Returns the lowest and highest corners of the box the solid fills in the body frame.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (low, high) = match self.form {
            Form::Ball(r) => (-r, r),
            Form::Block(half, _) => (-half, half),
            Form::Cone(c) => {
                let side = Vec2::splat(c.top) / c.squeeze;
                let low = Vec3::new(-side.x, -(0.5 * c.top + c.span + c.tip), -side.y);
                (low, Vec3::new(side.x, 0.5 * c.top, side.y))
            }
        };
        let corners =
            (0..8).map(|b| Vec3::select(BVec3::new(b & 1 == 1, b & 2 == 2, b & 4 == 4), high, low));
        let placed = corners.map(|c| self.at + self.turn * c);
        placed.fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)))
    }
}

/// Returns the round cone of the taper `part` of half extents `half`, no thinner than `thin` metres.
fn cone(part: &Part, half: Vec3, thin: f32) -> Cone {
    let top = half.x.min(half.z);
    let tip = (top * part.taper.max(0.05)).max(thin.min(top));
    let span = (part.size.y - tip - 0.5 * top).max((top - tip).abs() + 1e-4);
    Cone {
        top,
        tip,
        span,
        squeeze: Vec2::new(top / half.x, top / half.z),
    }
}

/// Returns the signed distance of `q` to the ellipsoid of half axes `r` centred on the origin, a bound
/// that is exact on the surface (Inigo Quilez).
fn ellipsoid(q: Vec3, r: Vec3) -> f32 {
    let k1 = (q / (r * r)).length();
    if k1 < 1e-9 {
        return -r.min_element();
    }
    let k0 = (q / r).length();
    k0 * (k0 - 1.0) / k1
}

/// Returns the signed distance of `q` to the round cone `c` hanging along -Y (Inigo Quilez).
fn round_cone(q: Vec3, c: Cone) -> f32 {
    let p = Vec2::new(
        Vec2::new(q.x * c.squeeze.x, q.z * c.squeeze.y).length(),
        -q.y - 0.5 * c.top,
    );
    let b = (c.top - c.tip) / c.span;
    let a = (1.0 - b * b).max(0.0).sqrt();
    let k = p.dot(Vec2::new(-b, a));
    if k < 0.0 {
        return p.length() - c.top;
    }
    if k > a * c.span {
        return (p - Vec2::new(0.0, c.span)).length() - c.tip;
    }
    p.dot(Vec2::new(a, b)) - c.top
}

/// Returns the share of the smaller radius at the joint of a part of `kind` hung on a part of
/// `parent` that the joint blends over: small at a limb, large where a neck or a tail leaves the trunk.
pub fn share(kind: PartKind, parent: PartKind) -> f32 {
    match (kind, parent) {
        (PartKind::Thigh | PartKind::Shin | PartKind::Foot, _) => LIMB_BLEND,
        (PartKind::Neck | PartKind::Tail, PartKind::Torso | PartKind::Pelvis) => ROOT_BLEND,
        _ => BLEND,
    }
}

/// Returns the smooth minimum of `a` and `b` over the blend radius `k`: the plain minimum beyond it,
/// a fillet as thick as `k` where both are close (Inigo Quilez, the quadratic form).
pub fn smooth(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
