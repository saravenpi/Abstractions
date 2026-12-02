//! Shapes of a fight: the capsule that fills a drawn part, of an animal or of the robot, and the
//! nearest points of two segments that every contact test reads.

use bevy::prelude::*;

/// A segment with a thickness: the room a drawn part fills, its hurtbox.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    /// One end of its axis.
    pub from: Vec3,
    /// The other end of its axis.
    pub to: Vec3,
    /// Metres from its axis to its skin.
    pub radius: f32,
}

/// Returns `n` over `d` kept between 0 and 1, and 0 when `d` is nothing.
fn share(n: f32, d: f32) -> f32 {
    if d > 1e-9 {
        (n / d).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Returns the points of the segments `(p, q)` and `(r, s)` nearest each other, the one on the first
/// segment first (Ericson, Real-Time Collision Detection, 5.1.9).
pub fn nearest((p, q): (Vec3, Vec3), (r, s): (Vec3, Vec3)) -> (Vec3, Vec3) {
    let (u, v, w) = (q - p, s - r, p - r);
    let (a, e, f) = (u.length_squared(), v.length_squared(), v.dot(w));
    let (b, c) = (u.dot(v), u.dot(w));
    let first = share(b * f - c * e, a * e - b * b);
    let free = if e > 1e-9 { (b * first + f) / e } else { 0.0 };
    let t = free.clamp(0.0, 1.0);
    let kept = e > 1e-9 && (0.0..=1.0).contains(&free);
    let on = if kept { first } else { share(b * t - c, a) };
    (p + u * on, r + v * t)
}

/// Returns the metres of air between the capsules `a` and `b`, negative when they overlap.
pub fn apart(a: &Capsule, b: &Capsule) -> f32 {
    let (on_a, on_b) = nearest((a.from, a.to), (b.from, b.to));
    on_a.distance(on_b) - a.radius - b.radius
}

impl Capsule {
    /// Returns the capsule that fills the box of half extents `half` about `centre`, in the frame
    /// `placed` puts in render space: it lies along the longest side of the box as `placed` stretches
    /// it, as thick as the mean of the two others.
    pub fn boxed(placed: &GlobalTransform, centre: Vec3, half: Vec3) -> Self {
        let scale = placed.scale().abs().max(Vec3::splat(1e-6));
        let size = half.abs() * scale;
        let long = size.max_element();
        let radius = 0.5 * (size.x + size.y + size.z - long);
        let axis = if size.x >= size.y && size.x >= size.z {
            Vec3::X
        } else if size.y >= size.z {
            Vec3::Y
        } else {
            Vec3::Z
        };
        let reach = axis * (long - radius).max(0.0) / scale.dot(axis);
        Self {
            from: placed.transform_point(centre - reach),
            to: placed.transform_point(centre + reach),
            radius,
        }
    }

    /// Returns the point of the axis nearest `point`.
    pub fn spine(&self, point: Vec3) -> Vec3 {
        nearest((point, point), (self.from, self.to)).1
    }

    /// Returns the middle of the capsule and the radius of the ball that holds it.
    pub fn ball(&self) -> (Vec3, f32) {
        (
            self.from.midpoint(self.to),
            0.5 * self.from.distance(self.to) + self.radius,
        )
    }
}
