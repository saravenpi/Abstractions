//! Rings: the closed outlines a near skin is stretched over. An oval, a pipe of ovals along a path,
//! and the bow, a curved line from a root to a tip that horns, tines, teeth and beaks follow.

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3};

/// Returns the middle of `ring`.
pub fn heart(ring: &[Vec3]) -> Vec3 {
    ring.iter().sum::<Vec3>() / ring.len().max(1) as f32
}

/// Returns the length of the outline of `ring` in metres.
pub fn around(ring: &[Vec3]) -> f32 {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next).map(|(p, q)| p.distance(*q)).sum()
}

/// Returns the mean distance in metres between the matching points of two rings.
pub fn span(a: &[Vec3], b: &[Vec3]) -> f32 {
    let total: f32 = a.iter().zip(b).map(|(p, q)| p.distance(*q)).sum();
    total / a.len().max(1) as f32
}

/// Returns `n` points of a superellipse around `heart` with the half axes `axes`: `power` 2 is an
/// ellipse, more is squarer.
pub fn oval(n: usize, heart: Vec3, axes: [Vec3; 2], power: f32) -> Vec<Vec3> {
    let curve = |t: f32| t.signum() * t.abs().powf(2.0 / power);
    (0..n)
        .map(|i| (i as f32 + 0.5) / n as f32 * TAU)
        .map(|a| heart + axes[0] * curve(a.cos()) + axes[1] * curve(a.sin()))
        .collect()
}

/// Returns one ring of `n` points around each point of `path`, square to it. `radii` gives the half
/// width, along `side` at the start of the path, and the half depth of the ring at a share of the path
/// from 0 to 1.
pub fn pipe(path: &[Vec3], side: Vec3, n: usize, radii: impl Fn(f32) -> Vec2) -> Vec<Vec<Vec3>> {
    let end = path.len().saturating_sub(1);
    let mut across = side;
    let mut rings = Vec::with_capacity(path.len());
    for (i, at) in path.iter().enumerate() {
        let ahead = path[(i + 1).min(end)] - path[i.saturating_sub(1)];
        let along = ahead.normalize_or(Vec3::NEG_Y);
        across = across
            .reject_from(along)
            .normalize_or(along.any_orthonormal_vector());
        let r = radii(i as f32 / end.max(1) as f32);
        let axes = [across * r.x, along.cross(across) * r.y];
        rings.push(oval(n, *at, axes, 2.0));
    }
    rings
}

/// A curved line from a root to a tip: an arc of a circle whose chord runs along its axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bow {
    /// Where it starts.
    pub from: Vec3,
    /// Unit direction from its root to its tip.
    pub axis: Vec3,
    /// Unit direction, square to the axis, its tip curves towards. Its middle bows the other way.
    pub bend: Vec3,
    /// Metres from its root to its tip, in a straight line.
    pub length: f32,
    /// Radians it turns from root to tip.
    pub curl: f32,
}

impl Bow {
    /// Returns the point at the share `u` of the bow, 0 at its root and 1 at its tip.
    pub fn at(&self, u: f32) -> Vec3 {
        let half = 0.5 * self.curl.max(1e-3);
        let a = 2.0 * half * (u - 0.5);
        let reach = self.length / (2.0 * half.sin());
        let along = self.axis * (a.sin() + half.sin());
        self.from + (along + self.bend * (half.cos() - a.cos())) * reach
    }

    /// Returns the bow as `steps` straight spans, root first.
    pub fn path(&self, steps: usize) -> Vec<Vec3> {
        let steps = steps.max(1);
        (0..=steps)
            .map(|i| self.at(i as f32 / steps as f32))
            .collect()
    }
}
