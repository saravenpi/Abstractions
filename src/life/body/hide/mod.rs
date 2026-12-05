//! The hide of a body: one continuous skin grown over its solid parts at rest, blended at every
//! joint, with the weights that bend it on the part bones and the colours of its coat.
//!
//! The solid parts become a distance field in the body frame (`field`), the trunk as a loft where the
//! body has one (`loft`), the field is sampled on a
//! grid fitted to the body and meshed by surface nets (`nets`), every point is weighed on the parts
//! around it (`weights`) and painted at its spot (`spot`). Eyes, horns, plates, the prisms of a
//! crystal, wings and fins are not in the hide: they stay rigid pieces on their parts.

mod blend;
mod field;
mod grid;
mod loft;
mod nets;
mod solid;
mod split;
mod spot;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_loft;
#[cfg(test)]
mod tests_plans;
#[cfg(test)]
mod tests_trunk;
#[cfg(test)]
mod tests_web;
mod tune;
mod weights;

use bevy::math::Vec3;

pub use split::split;

use crate::life::Species;
use crate::life::body::Body;
use crate::life::body::fine::tissue;

/// How finely a hide is grown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grain {
    /// For animals near the camera: about 48 cells along the body, 36 on one under 0.3 m.
    Near,
    /// For animals afar: about 20 cells along the body, the head and the jaw in the hide too.
    Far,
}

/// The skin of a body at rest, in the body frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hide {
    /// Points in the body frame at rest.
    pub points: Vec<Vec3>,
    /// Outward unit normals, one per point.
    pub normals: Vec<Vec3>,
    /// Linear RGB colours, one per point, empty before it is painted.
    pub colours: Vec<[f32; 3]>,
    /// Part indices each point follows, heaviest first.
    pub joints: Vec<[u16; 4]>,
    /// The weights of those parts, summing to 1.
    pub weights: Vec<[f32; 4]>,
    /// The finish of each point, its covering's number in `Cover::ALL`, empty before it is painted.
    pub finishes: Vec<u8>,
    /// Three point indices per triangle, counter-clockwise seen from outside.
    pub corners: Vec<u32>,
    /// The parts the hide draws, one bit per part index.
    pub parts: u64,
    /// Edge in metres of the cells it was grown on.
    pub cell: f32,
}

/// Returns the field of `body` at grain `grain` without the parts of `keep` and the mesh of its
/// surface. A far mesh of more than [`tune::FAR_TRIANGLES`] triangles is grown once more on cells
/// wide enough to bring it under them: the triangles of a surface fall with the square of the cell.
fn net(body: &Body, grain: Grain, keep: u64) -> Option<(field::Field, nets::Net)> {
    let field = field::Field::of(body, grain, keep, 1.0)?;
    let net = nets::mesh(&field.grid, &field.sample());
    let triangles = net.corners.len() / 3;
    if grain != Grain::Far || triangles <= tune::FAR_TRIANGLES {
        return Some((field, net));
    }
    let coarse = 1.05 * (triangles as f32 / tune::FAR_TRIANGLES as f32).sqrt();
    let field = field::Field::of(body, grain, keep, coarse)?;
    let net = nets::mesh(&field.grid, &field.sample());
    Some((field, net))
}

/// Returns the unpainted hide of `body` at grain `grain` without the parts of `keep`, one bit per
/// part index, or nothing for a body that grows none: shorter than 5 cm or with no solid part. The
/// lobes of a slime grow one hide, a jelly grows one over its bell and its tentacles, and a crystal
/// over its core, its prisms left rigid.
pub fn shape(body: &Body, grain: Grain, keep: u64) -> Option<Hide> {
    let (field, net) = net(body, grain, keep)?;
    if net.corners.is_empty() {
        return None;
    }
    let (joints, weights): (Vec<_>, Vec<_>) =
        weights::weigh(&field, &net.points).into_iter().unzip();
    Some(Hide {
        points: net.points,
        normals: net.normals,
        colours: Vec::new(),
        finishes: Vec::new(),
        joints,
        weights,
        corners: net.corners,
        parts: field.parts,
        cell: field.grid.cell,
    })
}

/// Returns the painted hide of `species` at grain `grain` without the parts of `keep`, nor the parts
/// with no tissue, or nothing for a body that grows none.
pub fn grow(species: &Species, grain: Grain, keep: u64) -> Option<Hide> {
    let parts = &species.body.parts;
    let bare = (0..parts.len().min(64))
        .filter(|&i| tissue(species, &parts[i]).is_none())
        .fold(0u64, |m, i| m | 1 << i);
    let mut hide = shape(&species.body, grain, keep | bare)?;
    spot::dress(species, &mut hide);
    Some(hide)
}
