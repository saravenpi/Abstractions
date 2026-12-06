//! The frame the living flora of a cave is turned around, and the parts the flesh shader paints, see
//! `caves/flesh.wesl`.

use std::f32::consts::TAU;

use bevy::prelude::*;

/// What a part of the living flora is, which the flesh shader paints it by. The vertex colour carries
/// it in its alpha, the `k`-th part as `k / 5`, and the shader reads it back by the same rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The skin of a cap: speckled, its spots glowing.
    Cap,
    /// The gills under a cap and the underside they hang from: lined, and glowing.
    Gill,
    /// A stem and its ring: fibrous, dark.
    Stem,
    /// The bark of a hanging root: fibrous, dark.
    Bark,
    /// A leaf or a tuft of moss on a root: veined, and glowing.
    Leaf,
    /// A glow-worm thread: beaded with droplets, its larva glowing on the roof.
    Thread,
}

impl Part {
    /// Returns the alpha of the vertex colour that carries this part.
    pub fn alpha(self) -> f32 {
        f32::from(self as u8) / 5.0
    }
}

/// A frame to turn rings around: a centre, the unit axis `w` and a unit `u` square to it. A ring turns
/// from `u` toward `u × w`, so a sheet whose rows run along `w` faces out of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    /// The centre of the ring.
    pub centre: Vec3,
    /// The unit axis.
    pub w: Vec3,
    /// A unit vector square to the axis, where a ring starts.
    pub u: Vec3,
}

impl Axis {
    /// Returns the frame at `centre` along the unit `w`, its `u` the share of `near` square to `w`, so
    /// rings along a bending stem do not twist.
    pub fn along(centre: Vec3, w: Vec3, near: Vec3) -> Self {
        let u = (near - w * w.dot(near)).normalize_or(w.any_orthonormal_vector());
        Self { centre, w, u }
    }

    /// Returns the point `r` metres out from the axis at the turn `share`, from 0 to 1, and `h` metres
    /// along it.
    pub fn at(&self, share: f32, r: f32, h: f32) -> Vec3 {
        let v = self.u.cross(self.w);
        let (sin, cos) = (share * TAU).sin_cos();
        self.centre + (self.u * cos + v * sin) * r + self.w * h
    }
}
