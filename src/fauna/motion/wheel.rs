//! The wheel of a rolling body: how high its axle rides over flat ground at each angle of its roll.
//!
//! A rigid body rolls on the outline of its drawn meshes seen from the side, spikes and horns
//! included. At each angle the axle rides exactly as high as the outline reaches below it, so the
//! lowest point touches the ground and nothing sinks or floats. Rolling without sliding moves the axle
//! by its height for each radian turned. A round ball keeps one height and rolls smoothly; a block
//! rises over its leading edge and drops onto its next face; a ball with stiff spikes rides up on a
//! spike tip and tips over onto the next one.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec2, Vec3};

use super::rest::Frame;
use crate::life::body::Body;
use crate::life::body::shape::geometry;

/// Angles a whole turn is split into for the height table: fine enough that where the lowest point
/// jumps from the core to the tip of a long crystal prism the table is off by about a centimetre at most.
pub const SPOKES: usize = 256;

/// Least axle height in metres the roll divides by.
const LEAST: f32 = 1e-3;

/// Share of the radius the axle must rise by to stop a still body tipping on: a body tips over a lower
/// bump, as over the bevel between two faces, onto the face past it.
const DIP: f32 = 0.01;

/// The side outline of a rigid body that rolls about the centre of its first part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wheel {
    /// The axle in the body frame: the centre of the first part, which the body turns about.
    pub hub: Vec3,
    /// Height in metres of the axle over flat ground at each of [`SPOKES`] angles of a forward roll.
    pub heights: [f32; SPOKES],
    /// Mean height of the axle over a turn, in metres: the distance rolled per radian on average.
    pub radius: f32,
    /// Highest the axle rides, in metres: the outer radius, spike tips included.
    pub reach: f32,
}

/// Returns every corner of the drawn meshes of `body` at rest, seen from the side about `hub`: the
/// height in `x` and the depth along the body in `y`.
fn outline(body: &Body, frame: &Frame, hub: Vec3) -> Vec<Vec2> {
    body.parts
        .iter()
        .zip(&frame.rest)
        .flat_map(|(part, &(at, turn))| {
            let faces = geometry(part).faces;
            faces
                .into_iter()
                .flat_map(|face| face.corners)
                .map(move |corner| at + turn * corner - hub)
        })
        .map(|p| Vec2::new(p.y, p.z))
        .collect()
}

impl Wheel {
    /// Returns the wheel of `body`, whose rest frame is `frame`.
    pub fn of(body: &Body, frame: &Frame) -> Self {
        let hub = frame.rest.first().map_or(Vec3::ZERO, |rest| rest.0);
        let points = outline(body, frame, hub);
        let mut heights = [0.0; SPOKES];
        for (k, height) in heights.iter_mut().enumerate() {
            let (sin, cos) = (k as f32 * TAU / SPOKES as f32).sin_cos();
            *height = points
                .iter()
                .map(|p| -(p.x * cos + p.y * sin))
                .fold(0.0, f32::max);
        }
        Self {
            hub,
            heights,
            radius: heights.iter().sum::<f32>() / SPOKES as f32,
            reach: heights.iter().copied().fold(0.0, f32::max),
        }
    }

    /// Returns the turn of a body rolled forward by `angle` radians about its axle.
    pub fn spin(angle: f32) -> Quat {
        Quat::from_rotation_x(-angle)
    }

    /// Returns the height in metres of the axle over flat ground when the body has rolled `angle`.
    pub fn height(&self, angle: f32) -> f32 {
        let at = angle.rem_euclid(TAU) / TAU * SPOKES as f32;
        let low = (at.floor() as usize) % SPOKES;
        let high = (low + 1) % SPOKES;
        self.heights[low] + (self.heights[high] - self.heights[low]) * at.fract()
    }

    /// Returns the angle of a body at `angle` once it has rolled `distance` metres forward without
    /// sliding: each radian carries it as far as its axle is high.
    pub fn rolled(&self, angle: f32, distance: f32) -> f32 {
        let half = angle + 0.5 * distance / self.height(angle).max(LEAST);
        angle + distance / self.height(half).max(LEAST)
    }

    /// Returns the angle of the face a body at `angle` falls onto: going the way the axle drops, the
    /// lowest angle before the axle rises again by more than [`DIP`] of the radius. A body on a face,
    /// or a round one, stays where it is.
    pub fn rest(&self, angle: f32) -> f32 {
        let step = TAU / SPOKES as f32;
        let level = DIP * self.radius;
        let forward = self.height(angle + 0.5 * step) < self.height(angle - 0.5 * step);
        let (way, first) = if forward {
            (1.0, (angle / step).ceil())
        } else {
            (-1.0, (angle / step).floor())
        };
        let mut best = (angle, self.height(angle));
        for k in 0..SPOKES / 2 {
            let at = (first + way * k as f32) * step;
            let height = self.height(at);
            if height > best.1 + level {
                break;
            }
            if height < best.1 {
                best = (at, height);
            }
        }
        best.0
    }

    /// Returns the angle of a still body at `angle` after `dt` seconds of tipping toward the face it
    /// falls onto, as fast as a pendulum as long as its axle is high under `gravity`.
    pub fn settle(&self, angle: f32, gravity: f32, dt: f32) -> f32 {
        let goal = self.rest(angle);
        let rate = (gravity.max(0.1) / self.height(angle).max(LEAST)).sqrt() * dt;
        angle + (goal - angle).clamp(-rate, rate)
    }
}
