//! What a skull holds and what is drawn of it: how deep a point lies under its surface, which seats
//! the eyes, the horns and the jaw of a head, and the rings its near skin is stretched over.

use bevy::math::{Vec2, Vec3};

use super::Skull;
use crate::life::body::fine::pipe::oval;

/// Shares of the length of a skull at which its rings stand, the nose first.
const ROWS: [f32; 15] = [
    0.0, 0.015, 0.04, 0.08, 0.16, 0.26, 0.36, 0.46, 0.56, 0.66, 0.76, 0.86, 0.93, 0.975, 1.0,
];

/// Shares of the length of a lower jaw at which its rings stand, the chin first.
const JAW_ROWS: [f32; 10] = [0.0, 0.03, 0.1, 0.25, 0.4, 0.55, 0.7, 0.85, 0.95, 1.0];

/// Points around a skull and around its lower jaw.
const AROUND: usize = 16;

impl Skull {
    /// Returns how full the ring of middle and half extents `ring` and squareness `power` is at
    /// `p`: 1 on its middle, 0 on its outline, negative outside it.
    fn full(&self, (heart, half): (Vec3, Vec2), power: f32, p: Vec3) -> f32 {
        let half = half.max(Vec2::splat(1e-5));
        let wide = ((p.x - heart.x).abs() / half.x).powf(power);
        let tall = ((p.y - heart.y).abs() / half.y).powf(power);
        1.0 - (wide + tall).powf(1.0 / power)
    }

    /// Returns how full the head is at `p`, in the frame of the head: 1 on a middle line, 0 on its
    /// surface, negative outside it. A lower jaw that opens is not counted.
    fn fill(&self, p: Vec3) -> f32 {
        let t = (0.5 * (p.z / self.half.z.max(1e-4) + 1.0)).clamp(0.0, 1.0);
        let power = self.face.power(t);
        let skull = self.full(self.upper(t), power, p);
        match self.whole {
            true => skull.max(self.full(self.lower(t), power, p)),
            false => skull,
        }
    }

    /// Returns about how deep in metres `p` lies under the surface of the head, in the frame of the
    /// head, negative outside it: how full the head is there over how fast that falls. What grows
    /// from a head is seated with it, so a horn, an eye or a beak holds on the near skull as well as
    /// on the plain head drawn from afar.
    pub fn depth(&self, p: Vec3) -> f32 {
        let step = 0.01 * self.half.min_element().max(1e-4);
        let fall =
            |axis: Vec3| (self.fill(p + axis * step) - self.fill(p - axis * step)) / (2.0 * step);
        let slope = Vec3::new(fall(Vec3::X), fall(Vec3::Y), fall(Vec3::Z)).length();
        self.fill(p) / slope.max(1.0 / self.half.max_element().max(1e-4))
    }

    /// Returns the rings of the skull, the nose first, or those of its lower jaw when `lower`, the
    /// chin first. The first and the last ring close an end.
    pub fn rings(&self, lower: bool) -> Vec<Vec<Vec3>> {
        let (from, to) = self.span();
        let ring = |t: f32, (heart, half): (Vec3, Vec2)| {
            let axes = [Vec3::X * half.x, Vec3::Y * half.y];
            oval(AROUND, heart, axes, self.face.power(t))
        };
        let jaw = |u: &f32| {
            let t = from * (1.0 - u) + to * u;
            ring(t, self.lower(t))
        };
        match lower {
            true => JAW_ROWS.iter().map(jaw).collect(),
            false => ROWS.iter().map(|&t| ring(t, self.upper(t))).collect(),
        }
    }
}
