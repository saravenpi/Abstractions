//! Soil: the ground of the planet as the terrain meshes draw it.
//!
//! Near the robot the ground has colliders, farther it has none, and a collider is not quite the
//! triangles the player sees: a javelin reads the solid ground as the grid of the mesh shown there
//! draws it, dug where it was dug, so it never sinks into the picture of the ground nor floats over
//! the floor of a hole.

use bevy::prelude::*;

use super::ground::{Ground, Soil};
use super::tune::SLOPE;
use crate::space::Anchor;
use crate::world::{Chunks, Drawn, Solid};

/// The drawn ground of the planet the robot is on.
pub struct Planet<'a> {
    /// Where render space sits on the planet.
    pub anchor: &'a Anchor,
    /// The solid ground, dug where it was dug.
    pub solid: Solid<'a>,
    /// The meshes drawn, when the world has them.
    pub chunks: Option<&'a Chunks>,
}

impl<'a> Planet<'a> {
    /// Returns the drawn ground of `solid` seen from `anchor`, on the meshes of `chunks`.
    pub fn new(anchor: &'a Anchor, solid: Solid<'a>, chunks: Option<&'a Chunks>) -> Self {
        Self {
            anchor,
            solid,
            chunks,
        }
    }

    /// Returns the chart position and height of the render position `at`.
    fn chart(&self, at: Vec3) -> Vec3 {
        self.solid.terrain().locate(self.anchor.to_frame(at))
    }

    /// Returns the height of the solid ground under chart point `chart` as the mesh shown there draws it.
    fn floor(&self, chart: Vec3) -> f32 {
        let terrain = self.solid.terrain();
        let grid = self.chunks.and_then(|c| c.drawn_at(terrain, chart.xz()));
        self.solid.on(grid.unwrap_or(Drawn::FINE), chart)
    }

    /// Returns the render position of the drawn ground straight under or over chart point `chart`.
    fn on(&self, chart: Vec3) -> Vec3 {
        let height = self.floor(chart);
        self.anchor
            .to_render(self.solid.terrain().embed(chart.x, height, chart.z))
    }
}

impl Ground for Planet<'_> {
    /// Returns the height of `at` over the drawn ground.
    fn clearance(&self, at: Vec3) -> f32 {
        let chart = self.chart(at);
        chart.y - self.floor(chart)
    }

    /// Returns the drawn ground straight over or under `at`.
    fn lift(&self, at: Vec3) -> Vec3 {
        self.on(self.chart(at))
    }

    /// Returns the normal of the drawn triangles under `at`, turned to the local up.
    fn normal(&self, at: Vec3) -> Vec3 {
        let chart = self.chart(at);
        let o = self.on(chart);
        let (x, z) = (
            self.on(chart + Vec3::X * SLOPE) - o,
            self.on(chart + Vec3::Z * SLOPE) - o,
        );
        let up = (self.anchor.rotation * self.solid.terrain().up(chart.x, chart.z)).as_vec3();
        let normal = z.cross(x).normalize_or(up);
        normal * normal.dot(up).signum()
    }

    /// Returns what covers the ground under `at`.
    fn soil(&self, at: Vec3) -> Soil {
        let chart = self.chart(at);
        Soil::of(self.solid.terrain().surface(chart.x, chart.z))
    }
}
