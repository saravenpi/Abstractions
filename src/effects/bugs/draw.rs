//! Drawing a group: four vertices a member in one mesh per group, rewritten in place each frame.
//! A member is a quad that faces the camera, or two wing triangles hinged on its body that beat for a
//! flutterer, never smaller than [`LEAST_ROWS`] rows of the picture.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::habit::Habit;
use super::swarm::Swarm;
use super::tune::{FLAP, FLASH, GLOW, LEAST_ROWS, MEMBERS, ROW};

/// Vertices of one group mesh.
pub const VERTICES: usize = MEMBERS * 4;

/// The vertices of one group, written here before they are copied into its mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Strip {
    /// Positions in the frame of the home of the group.
    pub positions: [[f32; 3]; VERTICES],
    /// Linear colours with alpha: above 1 for a glow.
    pub colours: [[f32; 4]; VERTICES],
}

impl Default for Strip {
    /// Every vertex at the origin, black: nothing drawn.
    fn default() -> Self {
        Self {
            positions: [[0.0; 3]; VERTICES],
            colours: [[0.0; 4]; VERTICES],
        }
    }
}

/// The camera as a group sees it, in the frame of its home.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Where the camera is.
    pub eye: Vec3,
    /// The right of the picture.
    pub right: Vec3,
    /// The up of the picture.
    pub up: Vec3,
    /// Seconds of the shared clock.
    pub time: f32,
}

/// Builds the mesh of one group once: fixed vertex and index counts, rewritten in place after.
pub fn mesh() -> Mesh {
    let strip = Strip::default();
    let indices = (0..MEMBERS as u16)
        .flat_map(|m| [0, 1, 2, 0, 2, 3].map(|k| m * 4 + k))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, strip.positions.to_vec())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.5, 0.5]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, strip.colours.to_vec())
    .with_inserted_indices(Indices::U16(indices))
}

/// Returns how lit glowing member `i` of a group of `key` is at `time`, from 0 to 1: a short flash
/// once a cycle, each member at its own seeded moment.
fn flash(key: u64, i: usize, time: f32) -> f32 {
    let shift = ((key >> (i % 48)) & 0xFFFF) as f32 / 65_536.0 + i as f32 * 0.37;
    let cycle = (time / FLASH.0 + shift).fract() * FLASH.0;
    (1.0 - cycle / FLASH.1).max(0.0)
}

/// Returns the four corners of member `i` of `swarm` seen from `view`, at least `least` metres across.
fn corners(swarm: &Swarm, i: usize, view: &View, least: f32) -> [Vec3; 4] {
    let at = swarm.at[i];
    let s = swarm.size.max(least * at.distance(view.eye)) * swarm.fade;
    if swarm.habit != Habit::Flutter {
        let (r, u) = (view.right * 0.5 * s, view.up * 0.5 * s);
        return [at - r - u, at + r - u, at + r + u, at - r + u];
    }
    let ahead = swarm.vel[i].with_y(0.0).normalize_or(Vec3::X);
    let side = Vec3::Y.cross(ahead);
    let beat = (view.time * FLAP * std::f32::consts::TAU + i as f32 * 1.9).sin() * 0.9;
    let wing = |way: f32| at + (side * way * beat.cos() + Vec3::Y * beat.sin()) * 0.5 * s;
    [
        at + ahead * 0.35 * s,
        wing(-1.0),
        at - ahead * 0.35 * s,
        wing(1.0),
    ]
}

/// Fills `strip` with the members of `swarm` seen from `view`; the slots past its count are
/// folded to nothing.
pub fn fill(swarm: &Swarm, view: &View, strip: &mut Strip) {
    let least = LEAST_ROWS * ROW;
    let [r, g, b] = swarm.colour;
    for i in 0..MEMBERS {
        let live = i < swarm.count && swarm.key != 0;
        let quad = match live {
            true => corners(swarm, i, view, least),
            false => [Vec3::ZERO; 4],
        };
        let gain = match swarm.habit {
            Habit::Glow => GLOW * flash(swarm.key, i, view.time).max(0.03),
            _ => 1.0,
        };
        for (k, corner) in quad.into_iter().enumerate() {
            strip.positions[i * 4 + k] = corner.to_array();
            strip.colours[i * 4 + k] = [r * gain, g * gain, b * gain, 1.0];
        }
    }
}

/// Writes `strip` into the vertex buffers of `mesh` without changing their size.
pub fn write(mesh: &mut Mesh, strip: &Strip) {
    if let Ok(VertexAttributeValues::Float32x3(positions)) =
        mesh.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        positions.copy_from_slice(&strip.positions);
    }
    if let Ok(VertexAttributeValues::Float32x4(colours)) =
        mesh.try_attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        colours.copy_from_slice(&strip.colours);
    }
}

#[cfg(test)]
#[path = "tests_draw.rs"]
mod tests;
